//! Compila y ejecuta cada programa de `pruebas/ejecucion` y compara su salida con la esperada.
//!
//! - `x.hez` + `x.salida`: la salida estándar debe coincidir exactamente y el código de salida ser 0.
//! - `x.hez` + `x.error`: el programa debe detenerse (código 101) y su salida de error contener el texto.
//! - Los archivos que empiezan por `depuracion_` solo se prueban sin optimizar.
//! - `modo_pruebas/x.hez` + `x.salida`: se compila en modo pruebas; el código de salida se ignora.
//! - `paquetes/<nombre>/hez.toml` + `paquetes/<nombre>.salida`: se compila el paquete completo.

use controlador::{OpcionesConstruccion, cargar_proyecto, construir};
use std::path::{Path, PathBuf};
use std::process::Command;

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pruebas/ejecucion")
}

fn normalizar(s: &str) -> String {
    s.replace("\r\n", "\n")
}

struct Caso {
    ruta: PathBuf,
    esperado: PathBuf,
    pruebas: bool,
    optimizar: bool,
}

fn casos() -> Vec<Caso> {
    let mut casos = Vec::new();
    let mut agregar = |carpeta: PathBuf, pruebas: bool| {
        let Ok(lectura) = std::fs::read_dir(&carpeta) else { return };
        let mut rutas: Vec<PathBuf> = lectura.filter_map(|e| e.ok().map(|e| e.path())).collect();
        rutas.sort();
        for r in rutas {
            let es_paquete = r.is_dir() && r.join("hez.toml").is_file();
            if !(es_paquete || r.extension().is_some_and(|e| e == "hez")) {
                continue;
            }
            let base = if es_paquete { r.clone() } else { r.with_extension("") };
            for ext in ["salida", "error"] {
                let esperado = base.with_extension(ext);
                if esperado.is_file() {
                    let solo_depuracion = r.file_name().is_some_and(|n| n.to_string_lossy().starts_with("depuracion_"));
                    let perfiles: &[bool] = if solo_depuracion { &[false] } else { &[false, true] };
                    for &optimizar in perfiles {
                        casos.push(Caso { ruta: r.clone(), esperado: esperado.clone(), pruebas, optimizar });
                    }
                }
            }
        }
    };
    agregar(raiz(), false);
    agregar(raiz().join("modo_pruebas"), true);
    agregar(raiz().join("paquetes"), false);
    casos
}

fn ejecutar(c: &Caso) -> Result<(), String> {
    let proyecto = cargar_proyecto(&c.ruta)?;
    let opciones = OpcionesConstruccion { optimizar: c.optimizar, pruebas: c.pruebas, ..Default::default() };
    let (construccion, _) = construir(&proyecto, &opciones, false).map_err(|e| e.to_string())?;
    let salida = Command::new(&construccion.ejecutable).output().map_err(|e| e.to_string())?;
    let stdout = normalizar(&String::from_utf8_lossy(&salida.stdout));
    let stderr = normalizar(&String::from_utf8_lossy(&salida.stderr));
    let esperado = normalizar(&std::fs::read_to_string(&c.esperado).map_err(|e| e.to_string())?);
    if c.esperado.extension().is_some_and(|e| e == "error") {
        if salida.status.code() != Some(101) {
            return Err(format!("expected exit code 101, got {:?}\nstdout:\n{stdout}", salida.status.code()));
        }
        if !stderr.contains(esperado.trim()) {
            return Err(format!("stderr does not contain `{}`:\n{stderr}", esperado.trim()));
        }
        return Ok(());
    }
    if !c.pruebas && !salida.status.success() {
        return Err(format!("exit code {:?}\nstderr:\n{stderr}", salida.status.code()));
    }
    if stdout != esperado {
        return Err(diferencia(&esperado, &stdout));
    }
    Ok(())
}

fn diferencia(esperado: &str, obtenido: &str) -> String {
    let e: Vec<&str> = esperado.lines().collect();
    let o: Vec<&str> = obtenido.lines().collect();
    for i in 0..e.len().max(o.len()) {
        let a = e.get(i).copied().unwrap_or("<none>");
        let b = o.get(i).copied().unwrap_or("<none>");
        if a != b {
            return format!("line {}:\n  expected: {a}\n  got:      {b}", i + 1);
        }
    }
    "outputs differ only in trailing whitespace".into()
}

#[test]
fn programas() {
    if controlador::Herramientas::localizar().is_err() {
        eprintln!("clang not available: execution tests skipped");
        return;
    }
    let casos = casos();
    assert!(!casos.is_empty(), "no programs found in {}", raiz().display());
    let mut fallos = Vec::new();
    for c in &casos {
        if let Err(e) = ejecutar(c) {
            fallos.push(format!(
                "{} ({}): {e}",
                c.ruta.strip_prefix(raiz()).unwrap_or(&c.ruta).display(),
                if c.optimizar { "release" } else { "debug" }
            ));
        }
    }
    assert!(fallos.is_empty(), "{} of {} failed:\n\n{}", fallos.len(), casos.len(), fallos.join("\n\n"));
    eprintln!("{} program runs ok", casos.len());
}
