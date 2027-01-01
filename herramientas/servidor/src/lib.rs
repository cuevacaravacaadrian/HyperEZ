//! Servidor de lenguaje de HyperEZ (LSP por entrada y salida estándar).
//!
//! Ofrece diagnósticos al escribir, información al pasar el cursor, ir a la definición,
//! autocompletado, símbolos del documento, ayuda de firmas y formateo.

mod consultas;
mod protocolo;

use controlador::{Analisis, Proyecto, cargar_proyecto};
use fuente::Gravedad;
use protocolo::{escribir_mensaje, leer_mensaje, rango, ruta_a_uri, uri_a_ruta};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

pub(crate) struct Estado {
    pub abiertos: HashMap<PathBuf, String>,
    pub publicados: HashMap<PathBuf, HashSet<PathBuf>>,
    pub carpeta_std: PathBuf,
}

impl Estado {
    pub fn textos(&self) -> Vec<(PathBuf, String)> {
        self.abiertos.iter().map(|(r, t)| (r.clone(), t.clone())).collect()
    }

    pub fn proyecto_de(&self, ruta: &std::path::Path) -> Option<Proyecto> {
        let mut p = cargar_proyecto(ruta).ok()?;
        if !p.archivos.iter().any(|(_, a)| a == ruta) && p.archivo_suelto {
            p.archivos[0].1 = ruta.to_path_buf();
        }
        Some(p)
    }

    pub fn analizar(&self, ruta: &std::path::Path) -> Option<(Proyecto, Analisis)> {
        let proyecto = self.proyecto_de(ruta)?;
        let analisis = controlador::analizar(&proyecto, &self.textos(), None);
        Some((proyecto, analisis))
    }

    /// Ruta en disco de un archivo de la compilación (los de la biblioteca estándar se copian a la caché).
    pub fn ruta_archivo(&self, ruta: &std::path::Path, texto: &str) -> PathBuf {
        let s = ruta.to_string_lossy();
        match s.strip_prefix("<std>/") {
            Some(r) => {
                let destino = self.carpeta_std.join(r);
                if std::fs::read_to_string(&destino).ok().as_deref() != Some(texto) {
                    if let Some(p) = destino.parent() {
                        let _ = std::fs::create_dir_all(p);
                    }
                    let _ = std::fs::write(&destino, texto);
                }
                destino
            }
            None => ruta.to_path_buf(),
        }
    }
}

fn normalizar(uri: &str) -> Option<PathBuf> {
    let r = uri_a_ruta(uri)?;
    Some(controlador::ruta_absoluta(&r))
}

fn diagnosticos(estado: &mut Estado, salida: &mut impl Write, ruta: &std::path::Path) {
    let Some((proyecto, analisis)) = estado.analizar(ruta) else { return };
    let mut por_archivo: HashMap<PathBuf, Vec<Value>> = HashMap::new();
    for (_, a) in &proyecto.archivos {
        por_archivo.entry(a.clone()).or_default();
    }
    for d in &analisis.diagnosticos {
        let archivo = analisis.fuentes.archivo(d.tramo.archivo);
        if archivo.ruta.to_string_lossy().starts_with("<std>") {
            continue;
        }
        let mensaje = d.mensaje(analisis.idioma);
        let notas: Vec<Value> = d
            .notas
            .iter()
            .filter_map(|n| {
                let t = n.tramo?;
                let a = analisis.fuentes.archivo(t.archivo);
                Some(json!({
                    "location": { "uri": ruta_a_uri(&a.ruta), "range": rango(a, t) },
                    "message": fuente::formatear_mensaje(analisis.idioma, n.codigo, &n.argumentos),
                }))
            })
            .collect();
        let gravedad = match d.gravedad {
            Gravedad::Error => 1,
            Gravedad::Aviso => 2,
        };
        por_archivo.entry(archivo.ruta.clone()).or_default().push(json!({
            "range": rango(archivo, d.tramo),
            "severity": gravedad,
            "code": d.codigo,
            "source": "hez",
            "message": mensaje,
            "relatedInformation": notas,
        }));
    }
    let raiz = proyecto.raiz.clone();
    let anteriores = estado.publicados.remove(&raiz).unwrap_or_default();
    let actuales: HashSet<PathBuf> = por_archivo.keys().cloned().collect();
    for viejo in anteriores.difference(&actuales) {
        notificar(salida, "textDocument/publishDiagnostics", json!({ "uri": ruta_a_uri(viejo), "diagnostics": [] }));
    }
    for (archivo, lista) in por_archivo {
        notificar(
            salida,
            "textDocument/publishDiagnostics",
            json!({ "uri": ruta_a_uri(&archivo), "diagnostics": lista }),
        );
    }
    estado.publicados.insert(raiz, actuales);
}

fn notificar(salida: &mut impl Write, metodo: &str, params: Value) {
    escribir_mensaje(salida, &json!({ "jsonrpc": "2.0", "method": metodo, "params": params }));
}

fn responder(salida: &mut impl Write, id: &Value, resultado: Value) {
    escribir_mensaje(salida, &json!({ "jsonrpc": "2.0", "id": id, "result": resultado }));
}

fn capacidades() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
            "hoverProvider": true,
            "definitionProvider": true,
            "completionProvider": { "triggerCharacters": ["."], "resolveProvider": false },
            "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
        },
        "serverInfo": { "name": "hez", "version": env!("CARGO_PKG_VERSION") },
    })
}

/// Ejecuta el servidor sobre la entrada y salida estándar hasta que el cliente pida salir.
pub fn ejecutar() {
    let entrada = std::io::stdin();
    let salida = std::io::stdout();
    let codigo = ejecutar_con(BufReader::new(entrada.lock()), salida.lock());
    std::process::exit(codigo);
}

/// Ejecuta el servidor sobre una entrada y una salida cualesquiera; devuelve el código de salida.
pub fn ejecutar_con(mut entrada: impl BufRead, mut salida: impl Write) -> i32 {
    let temporal = if cfg!(target_family = "wasm") { PathBuf::from("/") } else { std::env::temp_dir() };
    let carpeta_std = temporal.join(format!("hyperez-std-{}", env!("CARGO_PKG_VERSION")));
    let mut estado = Estado { abiertos: HashMap::new(), publicados: HashMap::new(), carpeta_std };
    let mut cerrando = false;
    while let Some(m) = leer_mensaje(&mut entrada) {
        let metodo = m["method"].as_str().unwrap_or("").to_string();
        let id = m.get("id").cloned();
        let p = &m["params"];
        match metodo.as_str() {
            "initialize" => {
                if let Some(id) = &id {
                    responder(&mut salida, id, capacidades());
                }
            }
            "shutdown" => {
                cerrando = true;
                if let Some(id) = &id {
                    responder(&mut salida, id, Value::Null);
                }
            }
            "exit" => return if cerrando { 0 } else { 1 },
            "textDocument/didOpen" => {
                let doc = &p["textDocument"];
                if let Some(ruta) = doc["uri"].as_str().and_then(normalizar) {
                    estado.abiertos.insert(ruta.clone(), doc["text"].as_str().unwrap_or("").to_string());
                    diagnosticos(&mut estado, &mut salida, &ruta);
                }
            }
            "textDocument/didChange" => {
                if let Some(ruta) = p["textDocument"]["uri"].as_str().and_then(normalizar)
                    && let Some(texto) =
                        p["contentChanges"].as_array().and_then(|c| c.last()).and_then(|c| c["text"].as_str())
                {
                    estado.abiertos.insert(ruta.clone(), texto.to_string());
                    diagnosticos(&mut estado, &mut salida, &ruta);
                }
            }
            "textDocument/didSave" => {
                if let Some(ruta) = p["textDocument"]["uri"].as_str().and_then(normalizar) {
                    diagnosticos(&mut estado, &mut salida, &ruta);
                }
            }
            "textDocument/didClose" => {
                if let Some(ruta) = p["textDocument"]["uri"].as_str().and_then(normalizar) {
                    estado.abiertos.remove(&ruta);
                }
            }
            _ => {
                let Some(id) = &id else { continue };
                let resultado = p["textDocument"]["uri"]
                    .as_str()
                    .and_then(normalizar)
                    .and_then(|ruta| match metodo.as_str() {
                        "textDocument/hover" => consultas::informacion(&estado, &ruta, &p["position"]),
                        "textDocument/definition" => consultas::definicion(&estado, &ruta, &p["position"]),
                        "textDocument/completion" => consultas::completar(&estado, &ruta, &p["position"]),
                        "textDocument/signatureHelp" => consultas::firma(&estado, &ruta, &p["position"]),
                        "textDocument/documentSymbol" => consultas::simbolos(&estado, &ruta),
                        "textDocument/formatting" => consultas::formatear(&estado, &ruta),
                        _ => None,
                    })
                    .unwrap_or(Value::Null);
                if metodo.starts_with("textDocument/") || metodo.starts_with("workspace/") || metodo.is_empty() {
                    responder(&mut salida, id, resultado);
                } else {
                    escribir_mensaje(
                        &mut salida,
                        &json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "method not found" } }),
                    );
                }
            }
        }
    }
    1
}
