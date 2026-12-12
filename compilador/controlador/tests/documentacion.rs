//! Compila y ejecuta los programas completos de la documentación (`README.md`, `README.en.md` y `docs/`).
//!
//! Un bloque ```hez que define `main()` o `principal()` es un programa completo. Si le sigue un bloque
//! ```salida, la salida estándar del programa debe coincidir con él.
//! Los programas que abren ventanas (`std.window`) solo se comprueban, sin ejecutarlos.

use controlador::{Herramientas, OpcionesConstruccion, cargar_proyecto, construir};
use std::path::{Path, PathBuf};
use std::process::Command;

struct Programa {
    origen: String,
    codigo: String,
    salida: Option<String>,
}

fn documentos() -> Vec<PathBuf> {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut rutas = vec![raiz.join("README.md"), raiz.join("README.en.md")];
    let mut pendientes = vec![raiz.join("docs")];
    while let Some(carpeta) = pendientes.pop() {
        let Ok(lectura) = std::fs::read_dir(&carpeta) else { continue };
        for e in lectura.flatten() {
            let p = e.path();
            if p.is_dir() {
                pendientes.push(p);
            } else if p.extension().is_some_and(|x| x == "md") {
                rutas.push(p);
            }
        }
    }
    rutas.sort();
    rutas
}

fn bloques(texto: &str) -> Vec<(String, String, usize)> {
    let mut resultado = Vec::new();
    let mut lineas = texto.lines().enumerate();
    while let Some((n, linea)) = lineas.next() {
        let Some(lenguaje) = linea.trim_start().strip_prefix("```") else { continue };
        let lenguaje = lenguaje.trim().to_string();
        let mut contenido = String::new();
        for (_, l) in lineas.by_ref() {
            if l.trim_start().starts_with("```") {
                break;
            }
            contenido.push_str(l);
            contenido.push('\n');
        }
        resultado.push((lenguaje, contenido, n + 1));
    }
    resultado
}

fn programas() -> Vec<Programa> {
    let mut lista = Vec::new();
    for ruta in documentos() {
        let texto = std::fs::read_to_string(&ruta).unwrap_or_default().replace("\r\n", "\n");
        let todos = bloques(&texto);
        for (i, (lenguaje, codigo, linea)) in todos.iter().enumerate() {
            let completo = codigo.lines().any(|l| l.starts_with("main()") || l.starts_with("principal()"));
            if lenguaje != "hez" || !completo {
                continue;
            }
            let salida = todos.get(i + 1).filter(|(l, _, _)| l == "salida").map(|(_, s, _)| s.clone());
            lista.push(Programa { origen: format!("{}:{linea}", ruta.display()), codigo: codigo.clone(), salida });
        }
    }
    lista
}

#[test]
fn programas_de_la_documentacion() {
    if Herramientas::localizar().is_err() {
        eprintln!("clang no disponible: se omite");
        return;
    }
    let carpeta = std::env::temp_dir().join("hez-documentacion");
    std::fs::create_dir_all(&carpeta).unwrap();
    let mut fallos = Vec::new();
    let lista = programas();
    assert!(!lista.is_empty());
    for (i, p) in lista.iter().enumerate() {
        let archivo = carpeta.join(format!("doc{i}.hez"));
        std::fs::write(&archivo, &p.codigo).unwrap();
        let resultado = (|| -> Result<(), String> {
            let proyecto = cargar_proyecto(&archivo)?;
            let (c, _) = construir(&proyecto, &OpcionesConstruccion::default(), false).map_err(|e| e.to_string())?;
            if p.codigo.contains("std.window") || p.codigo.contains("std.ventana") {
                return Ok(());
            }
            let out = Command::new(&c.ejecutable).output().map_err(|e| e.to_string())?;
            let stdout = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
            if let Some(esperada) = &p.salida
                && &stdout != esperada
            {
                return Err(format!("salida esperada:\n{esperada}\nobtenida:\n{stdout}"));
            }
            Ok(())
        })();
        if let Err(e) = resultado {
            fallos.push(format!("{}\n{e}", p.origen));
        }
    }
    let _ = std::fs::remove_dir_all(&carpeta);
    assert!(fallos.is_empty(), "{} de {} programas fallan:\n\n{}", fallos.len(), lista.len(), fallos.join("\n\n"));
}
