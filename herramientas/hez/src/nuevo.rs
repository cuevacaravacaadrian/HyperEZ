use crate::textos::{Textos, codigo};
use std::path::Path;
use std::process::ExitCode;

fn plantilla(idioma: &str, nombre: &str) -> (String, String) {
    match idioma {
        "es" => (
            "principal.hez".into(),
            format!(
                "#es\n\nprincipal() {{\n    escribir(\"¡Hola desde {nombre}!\")\n}}\n\nprueba \"suma básica\" {{\n    afirmar(1 + 1 == 2)\n}}\n"
            ),
        ),
        "en" => (
            "main.hez".into(),
            format!(
                "main() {{\n    print(\"Hello from {nombre}!\")\n}}\n\ntest \"basic sum\" {{\n    assert(1 + 1 == 2)\n}}\n"
            ),
        ),
        otro => {
            let i = idiomas::incluido(otro).unwrap_or_else(idiomas::ingles);
            let (saludo, prueba) = match otro {
                "fr" => ("Bonjour depuis", "addition simple"),
                "pt" => ("Olá de", "soma básica"),
                "it" => ("Ciao da", "somma semplice"),
                "de" => ("Hallo aus", "einfache Summe"),
                _ => ("Hello from", "basic sum"),
            };
            let principal = i.alias_de("main").unwrap_or("main");
            let escribir = i.alias_de("print").unwrap_or("print");
            let afirmar = i.alias_de("assert").unwrap_or("assert");
            let clave = i.escribir(idiomas::Palabra::Test);
            (
                "main.hez".into(),
                format!(
                    "#{otro}\n\n{principal}() {{\n    {escribir}(\"{saludo} {nombre}!\")\n}}\n\n{clave} \"{prueba}\" {{\n    {afirmar}(1 + 1 == 2)\n}}\n"
                ),
            )
        }
    }
}

pub fn crear(posicionales: &[String], idioma: Option<&str>, t: &Textos) -> ExitCode {
    let Some(nombre) = posicionales.first() else {
        eprintln!("{}", t.falta_nombre);
        return ExitCode::from(2);
    };
    let carpeta = Path::new(nombre);
    if carpeta.join("hez.toml").exists() {
        eprintln!("{} {}", t.ya_existe, carpeta.join("hez.toml").display());
        return ExitCode::FAILURE;
    }
    let idioma = codigo(idioma);
    let idioma = if idiomas::incluido(&idioma).is_some() { idioma } else { "en".into() };
    let paquete = carpeta.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| nombre.clone());
    let (archivo, codigo_fuente) = plantilla(&idioma, &paquete);
    let manifiesto =
        format!("[package]\nname = \"{paquete}\"\nversion = \"0.1.0\"\nlanguage = \"{idioma}\"\n\n[dependencies]\n");
    let resultado = std::fs::create_dir_all(carpeta.join("src"))
        .and_then(|_| std::fs::write(carpeta.join("hez.toml"), manifiesto))
        .and_then(|_| std::fs::write(carpeta.join("src").join(archivo), codigo_fuente))
        .and_then(|_| std::fs::write(carpeta.join(".gitignore"), "/objetivo/\n"));
    match resultado {
        Ok(()) => {
            eprintln!("{} {paquete}", t.creado);
            eprintln!("{} cd {nombre} && hez {}", t.siguiente, if idioma == "es" { "ejecutar" } else { "run" });
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}: {e}", carpeta.display());
            ExitCode::FAILURE
        }
    }
}
