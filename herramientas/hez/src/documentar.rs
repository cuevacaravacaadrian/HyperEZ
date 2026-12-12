use crate::textos::Textos;
use fuente::IdArchivo;
use idiomas::Idioma;
use sintaxis::{ClaseElemento, Elemento};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Documentación Markdown de un módulo: sus elementos públicos con firma y comentario `---`.
pub fn generar(modulo: &str, texto: &str, idioma: &'static Idioma) -> String {
    let analisis = sintaxis::analizar_archivo(texto, IdArchivo(0), idioma);
    let elementos = &analisis.modulo.elementos;
    let mut salida = format!("# {modulo}\n\n");
    if let Some(doc) = documentacion_modulo(texto, &analisis.lexico.documentacion, elementos.first()) {
        salida.push_str(doc.trim());
        salida.push_str("\n\n");
    }
    for e in elementos.iter().filter(|e| e.publico) {
        let Some((titulo, firma)) = describir(texto, e) else { continue };
        salida.push_str(&format!("## `{titulo}`\n\n```hez\n{firma}\n```\n\n"));
        if let Some(doc) = &e.documentacion {
            salida.push_str(doc.trim());
            salida.push_str("\n\n");
        }
    }
    while salida.ends_with("\n\n") {
        salida.pop();
    }
    salida
}

fn documentacion_modulo(texto: &str, docs: &[(fuente::Tramo, String)], primero: Option<&Elemento>) -> Option<String> {
    let (inicial, _) = docs.first()?;
    let mut lineas = Vec::new();
    let mut fin = inicial.inicio;
    for (t, linea) in docs {
        let hueco = texto.get(fin as usize..t.inicio as usize).unwrap_or("x");
        if !lineas.is_empty() && !(hueco.chars().all(char::is_whitespace) && hueco.matches('\n').count() <= 1) {
            break;
        }
        lineas.push(linea.as_str());
        fin = t.fin;
    }
    let bloque = lineas.join("\n");
    match primero {
        Some(e) if e.tramo.inicio < inicial.inicio => None,
        Some(e) if e.documentacion.as_deref().is_some_and(|d| d.starts_with(&bloque)) => None,
        _ => Some(bloque),
    }
}

fn describir(texto: &str, e: &Elemento) -> Option<(String, String)> {
    let inicio = e.tramo.inicio as usize;
    let (titulo, fin) = match &e.clase {
        ClaseElemento::Funcion(f) => {
            let titulo = match &f.receptor {
                Some(r) => format!("{}.{}", r.tipo.texto, f.nombre.texto),
                None => f.nombre.texto.clone(),
            };
            (titulo, f.cuerpo.as_ref().map_or(e.tramo.fin, |c| c.tramo.inicio) as usize)
        }
        ClaseElemento::Tipo(t) => (t.nombre.texto.clone(), e.tramo.fin as usize),
        ClaseElemento::Constante(c) => (c.nombre.texto.clone(), e.tramo.fin as usize),
        _ => return None,
    };
    let bruto = texto.get(inicio..fin.min(texto.len()))?;
    let lineas: Vec<&str> =
        bruto.lines().filter(|l| !l.trim_start().starts_with("---") && !l.trim_start().starts_with('@')).collect();
    let mut firma = lineas.join("\n").trim().to_string();
    if let Some(resto) = firma.strip_prefix("pub ") {
        firma = resto.trim_start().to_string();
    }
    let firma = firma.trim_end_matches(['=', '{']).trim_end().to_string();
    Some((titulo, firma))
}

fn escribir(carpeta: &Path, documentos: &[(String, String)], titulo: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(carpeta)?;
    let mut indice = format!("# {titulo}\n\n");
    for (modulo, contenido) in documentos {
        std::fs::write(carpeta.join(format!("{modulo}.md")), format!("{contenido}\n"))?;
        indice.push_str(&format!("- [{modulo}]({modulo}.md)\n"));
    }
    std::fs::write(carpeta.join("README.md"), indice)
}

/// Documentos de la biblioteca estándar, en el orden en que se incluye.
pub fn biblioteca() -> Vec<(String, String)> {
    controlador::MODULOS.iter().map(|(m, texto)| (m.to_string(), generar(m, texto, idiomas::ingles()))).collect()
}

pub fn ejecutar(posicionales: &[String], salida: Option<&Path>, t: &Textos) -> ExitCode {
    let objetivo = posicionales.first().map(String::as_str).unwrap_or(".");
    let (documentos, titulo, carpeta) = if objetivo == "std" {
        (biblioteca(), "std".to_string(), salida.map_or_else(|| PathBuf::from("doc-std"), Path::to_path_buf))
    } else {
        let proyecto = match controlador::cargar_proyecto(Path::new(objetivo)) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        };
        let idioma = idiomas::incluido(&proyecto.idioma).unwrap_or_else(idiomas::ingles);
        let mut documentos = Vec::new();
        for (modulo, ruta) in &proyecto.archivos {
            let Ok(texto) = std::fs::read_to_string(ruta) else { continue };
            documentos.push((modulo.clone(), generar(modulo, &texto, idioma)));
        }
        let carpeta = salida.map_or_else(|| proyecto.raiz.join("objetivo").join("doc"), Path::to_path_buf);
        (documentos, proyecto.nombre.clone(), carpeta)
    };
    match escribir(&carpeta, &documentos, &titulo) {
        Ok(()) => {
            eprintln!("{} {}", t.documentado, carpeta.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}: {e}", carpeta.display());
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn firma_y_documentacion() {
        let texto = "--- Módulo de prueba.\n\n--- Privada.\nayuda() {}\n\n--- Suma dos números.\npub sumar(a: Int, b: Int) -> Int = a + b\n\n--- Un punto.\npub Punto { x: Int, y: Int }\n\n--- Distancia.\npub Punto.norma() -> Int {\n    self.x + self.y\n}\n\noculta() {}\n";
        let doc = generar("demo", texto, idiomas::ingles());
        assert_eq!(
            doc,
            "# demo\n\nMódulo de prueba.\n\n## `sumar`\n\n```hez\nsumar(a: Int, b: Int) -> Int\n```\n\nSuma dos números.\n\n## `Punto`\n\n```hez\nPunto { x: Int, y: Int }\n```\n\nUn punto.\n\n## `Punto.norma`\n\n```hez\nPunto.norma() -> Int\n```\n\nDistancia.\n"
        );
    }

    #[test]
    fn biblioteca_documentada_al_dia() {
        let carpeta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/biblioteca");
        for (modulo, contenido) in biblioteca() {
            let guardado = std::fs::read_to_string(carpeta.join(format!("{modulo}.md"))).unwrap_or_default();
            assert_eq!(
                guardado.replace("\r\n", "\n"),
                format!("{contenido}\n"),
                "regenera con `hez doc std -o docs/biblioteca`"
            );
        }
    }
}
