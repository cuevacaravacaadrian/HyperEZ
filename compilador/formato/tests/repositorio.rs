//! El formateador debe ser idempotente y no alterar los tokens de ningún archivo `.hez` del repositorio.

use fuente::IdArchivo;
use std::path::{Path, PathBuf};

fn recoger(ruta: &Path, salida: &mut Vec<PathBuf>) {
    let Ok(lectura) = std::fs::read_dir(ruta) else { return };
    for e in lectura.flatten() {
        let p = e.path();
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if p.is_dir() && nombre != "objetivo" && nombre != "target" && !nombre.starts_with('.') {
            recoger(&p, salida);
        } else if p.extension().is_some_and(|x| x == "hez") {
            salida.push(p);
        }
    }
}

fn tokens(texto: &str) -> Vec<lexico::Clase> {
    let (idioma, inicio) = match idiomas::directiva(texto) {
        Some((c, pos)) => (
            idiomas::incluido(c).unwrap_or_else(idiomas::ingles),
            texto[pos..].find('\n').map(|n| pos + n + 1).unwrap_or(texto.len()),
        ),
        None => (idiomas::ingles(), 0),
    };
    lexico::analizar(texto, IdArchivo(0), idioma, inicio)
        .tokens
        .into_iter()
        .map(|t| t.clase)
        .filter(|c| *c != lexico::Clase::NuevaLinea)
        .collect()
}

#[test]
fn archivos_del_repositorio() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut archivos = Vec::new();
    for carpeta in ["biblioteca", "pruebas", "ejemplos"] {
        recoger(&raiz.join(carpeta), &mut archivos);
    }
    assert!(archivos.len() > 5);
    for a in archivos {
        let texto = std::fs::read_to_string(&a).unwrap_or_default();
        let una = formato::formatear(&texto).unwrap_or_else(|e| panic!("{}: {e:?}", a.display()));
        let dos = formato::formatear(&una).unwrap_or_else(|e| panic!("{}: {e:?}", a.display()));
        assert_eq!(una, dos, "{}: not idempotent", a.display());
        assert_eq!(tokens(&texto), tokens(&una), "{}: tokens changed", a.display());
    }
}
