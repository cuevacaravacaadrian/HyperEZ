//! Sesión LSP completa contra el servidor: diagnósticos, información, definición, autocompletado,
//! firmas, símbolos y formateo.

use serde_json::{Value, json};
use std::io::{BufReader, Cursor};

fn mensaje(v: Value) -> Vec<u8> {
    let t = v.to_string();
    format!("Content-Length: {}\r\n\r\n{t}", t.len()).into_bytes()
}

fn leer_todos(salida: &[u8]) -> Vec<Value> {
    let mut v = Vec::new();
    let mut resto = salida;
    while let Some(i) = resto.windows(4).position(|w| w == b"\r\n\r\n") {
        let cabecera = std::str::from_utf8(&resto[..i]).unwrap_or("");
        let largo: usize = cabecera.trim_start_matches("Content-Length: ").trim().parse().unwrap_or(0);
        let cuerpo = &resto[i + 4..i + 4 + largo];
        v.push(serde_json::from_slice(cuerpo).unwrap_or(Value::Null));
        resto = &resto[i + 4 + largo..];
    }
    v
}

fn uri(p: &std::path::Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') { format!("file://{s}") } else { format!("file:///{s}") }
}

fn respuesta(mensajes: &[Value], id: i64) -> Value {
    mensajes.iter().find(|m| m["id"] == json!(id)).map(|m| m["result"].clone()).unwrap_or(Value::Null)
}

#[test]
fn sesion_completa() {
    let carpeta = std::env::temp_dir().join(format!("hez-lsp-prueba-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&carpeta);
    let archivo = carpeta.join("prueba.hez");
    let texto = "--- Un punto en el plano.\nPunto { x: Int, y: Int }\n\n--- Suma las coordenadas.\nPunto.suma() -> Int = self.x + self.y\n\nmain() {\n    p = Punto(x: 1, y: 2)\n    total = p.suma()\n    print(total + \"a\")\n}\n";
    std::fs::write(&archivo, texto).unwrap_or_default();
    let u = uri(&archivo);
    let mut entrada = Vec::new();
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "method": "initialized", "params": {}})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "method": "textDocument/didOpen", "params": {
        "textDocument": {"uri": u, "languageId": "hez", "version": 1, "text": texto}}})));
    let pos = |linea: u32, col: u32| json!({"textDocument": {"uri": u}, "position": {"line": linea, "character": col}});
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 2, "method": "textDocument/hover", "params": pos(8, 15)})));
    entrada
        .extend(mensaje(json!({"jsonrpc": "2.0", "id": 3, "method": "textDocument/definition", "params": pos(8, 15)})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 4, "method": "textDocument/hover", "params": pos(8, 6)})));
    let con_punto = texto.replace("total = p.suma()", "total = p.");
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "method": "textDocument/didChange", "params": {
        "textDocument": {"uri": u, "version": 2}, "contentChanges": [{"text": con_punto}]}})));
    entrada
        .extend(mensaje(json!({"jsonrpc": "2.0", "id": 5, "method": "textDocument/completion", "params": pos(8, 14)})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "method": "textDocument/didChange", "params": {
        "textDocument": {"uri": u, "version": 3}, "contentChanges": [{"text": texto}]}})));
    entrada
        .extend(mensaje(json!({"jsonrpc": "2.0", "id": 6, "method": "textDocument/completion", "params": pos(9, 4)})));
    entrada.extend(mensaje(
        json!({"jsonrpc": "2.0", "id": 7, "method": "textDocument/signatureHelp", "params": pos(7, 14)}),
    ));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 8, "method": "textDocument/documentSymbol", "params": {"textDocument": {"uri": u}}})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 9, "method": "textDocument/formatting", "params": {"textDocument": {"uri": u}, "options": {}}})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "id": 10, "method": "shutdown"})));
    entrada.extend(mensaje(json!({"jsonrpc": "2.0", "method": "exit"})));
    let mut salida = Vec::new();
    let codigo = servidor::ejecutar_con(BufReader::new(Cursor::new(entrada)), &mut salida);
    let _ = std::fs::remove_dir_all(&carpeta);
    assert_eq!(codigo, 0);
    let mensajes = leer_todos(&salida);

    assert!(respuesta(&mensajes, 1)["capabilities"]["hoverProvider"].as_bool().unwrap_or(false));

    let diagnosticos: Vec<&Value> =
        mensajes.iter().filter(|m| m["method"] == "textDocument/publishDiagnostics").collect();
    let primero = &diagnosticos[0]["params"]["diagnostics"];
    assert_eq!(primero.as_array().map(|a| a.len()), Some(1), "{primero}");
    assert_eq!(primero[0]["range"]["start"]["line"], json!(9));

    let hover = respuesta(&mensajes, 2)["contents"]["value"].as_str().unwrap_or("").to_string();
    assert!(hover.contains("Punto.suma() -> Int"), "{hover}");
    assert!(hover.contains("Suma las coordenadas."), "{hover}");

    let def = respuesta(&mensajes, 3);
    assert_eq!(def["range"]["start"]["line"], json!(4), "{def}");

    let hover_local = respuesta(&mensajes, 4)["contents"]["value"].as_str().unwrap_or("").to_string();
    assert!(hover_local.contains("total: Int"), "{hover_local}");

    let etiquetas = |r: &Value| -> Vec<String> {
        r["items"]
            .as_array()
            .map(|a| a.iter().filter_map(|i| i["label"].as_str().map(String::from)).collect())
            .unwrap_or_default()
    };
    let miembros = etiquetas(&respuesta(&mensajes, 5));
    for esperado in ["x", "y", "suma", "to_text", "hash"] {
        assert!(miembros.contains(&esperado.to_string()), "{esperado} not in {miembros:?}");
    }
    let generales = etiquetas(&respuesta(&mensajes, 6));
    for esperado in ["p", "total", "Punto", "main", "print", "if", "Map", "min"] {
        assert!(generales.contains(&esperado.to_string()), "{esperado} not in {generales:?}");
    }

    let firma = respuesta(&mensajes, 7);
    assert!(firma["signatures"][0]["label"].as_str().unwrap_or("").starts_with("Punto"), "{firma}");

    let simbolos = respuesta(&mensajes, 8);
    let nombres: Vec<&str> =
        simbolos.as_array().map(|a| a.iter().filter_map(|s| s["name"].as_str()).collect()).unwrap_or_default();
    assert_eq!(nombres, vec!["Punto", "Punto.suma", "main"]);

    assert_eq!(respuesta(&mensajes, 9), json!([]));
}
