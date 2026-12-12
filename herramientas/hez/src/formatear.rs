use crate::textos::Textos;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn recoger(ruta: &Path, salida: &mut Vec<PathBuf>) {
    if ruta.is_file() {
        if ruta.extension().is_some_and(|e| e == "hez") {
            salida.push(ruta.to_path_buf());
        }
        return;
    }
    let Ok(lectura) = std::fs::read_dir(ruta) else { return };
    let mut entradas: Vec<PathBuf> = lectura.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entradas.sort();
    for p in entradas {
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if nombre.starts_with('.') || nombre == "objetivo" || nombre == "target" || nombre == "node_modules" {
            continue;
        }
        recoger(&p, salida);
    }
}

pub fn ejecutar(posicionales: &[String], comprobar: bool, t: &Textos) -> ExitCode {
    let raices: Vec<PathBuf> = if posicionales.is_empty() {
        vec![PathBuf::from(".")]
    } else {
        posicionales.iter().map(PathBuf::from).collect()
    };
    let mut archivos = Vec::new();
    for r in &raices {
        recoger(r, &mut archivos);
    }
    let mut fallo = false;
    for archivo in archivos {
        let Ok(texto) = std::fs::read_to_string(&archivo) else { continue };
        match formato::formatear(&texto) {
            Ok(nuevo) if nuevo != texto => {
                if comprobar {
                    eprintln!("{} {}", t.sin_formato, archivo.display());
                    fallo = true;
                } else if std::fs::write(&archivo, nuevo).is_ok() {
                    eprintln!("{} {}", t.formateado, archivo.display());
                }
            }
            Ok(_) => {}
            Err(_) => {
                eprintln!("{} {}", t.no_formateable, archivo.display());
                fallo = true;
            }
        }
    }
    if fallo { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
