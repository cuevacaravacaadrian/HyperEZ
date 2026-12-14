//! `hez`: la herramienta de línea de órdenes de HyperEZ.

/// Escribe una línea en la salida estándar sin detenerse si quien la lee ya la ha cerrado.
macro_rules! salida {
    () => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout());
    }};
    ($($argumento:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stdout(), $($argumento)*);
    }};
}

mod documentar;
mod formatear;
mod nuevo;
mod textos;

use controlador::{OpcionesConstruccion, cargar_proyecto};
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;
use textos::textos;

struct Argumentos {
    orden: String,
    posicionales: Vec<String>,
    optimizar: bool,
    objetivo: Option<String>,
    salida: Option<PathBuf>,
    idioma: Option<String>,
    conservar_ir: bool,
    tiempos: bool,
    comprobar_formato: bool,
    perfil: bool,
    aislado: bool,
    resto: Vec<String>,
}

fn leer_argumentos() -> Result<Argumentos, String> {
    let mut entrada = std::env::args().skip(1);
    let mut a = Argumentos {
        orden: String::new(),
        posicionales: Vec::new(),
        optimizar: false,
        objetivo: None,
        salida: None,
        idioma: None,
        conservar_ir: false,
        tiempos: false,
        comprobar_formato: false,
        perfil: false,
        aislado: false,
        resto: Vec::new(),
    };
    while let Some(x) = entrada.next() {
        if canonica(&a.orden) == "run" && a.posicionales.iter().any(|p| p.ends_with(".hez")) {
            if x != "--" {
                a.resto.push(x);
            }
            a.resto.extend(entrada.by_ref());
            break;
        }
        match x.as_str() {
            "--" => {
                a.resto.extend(entrada.by_ref());
            }
            "--release" | "--optimizado" | "-O" => a.optimizar = true,
            "--emit-ir" | "--ir" => a.conservar_ir = true,
            "--times" | "--tiempos" => a.tiempos = true,
            "--profile" | "--perfil" => a.perfil = true,
            "--sandbox" | "--aislado" => a.aislado = true,
            "--check" | "--comprobar" => a.comprobar_formato = true,
            "--stdio" => {}
            "--target" | "--objetivo" => a.objetivo = Some(entrada.next().ok_or(format!("{x} <triple>"))?),
            "-o" | "--output" | "--salida" => {
                a.salida = Some(PathBuf::from(entrada.next().ok_or(format!("{x} <file>"))?))
            }
            "--lang" | "--idioma" => a.idioma = Some(entrada.next().ok_or(format!("{x} <code>"))?),
            "-h" | "--help" | "--ayuda" => a.orden = "help".into(),
            "-V" | "--version" => a.orden = "version".into(),
            _ if x.starts_with('-') && x.len() > 1 => return Err(x),
            _ if a.orden.is_empty() => a.orden = x,
            _ => a.posicionales.push(x),
        }
    }
    Ok(a)
}

fn canonica(orden: &str) -> &str {
    match orden {
        "nuevo" => "new",
        "construir" | "compilar" => "build",
        "ejecutar" => "run",
        "comprobar" | "revisar" => "check",
        "probar" | "pruebas" => "test",
        "versión" | "version" => "version",
        "ayuda" | "help" | "" => "help",
        "idiomas" | "languages" => "languages",
        "formatear" | "fmt" | "format" => "fmt",
        "servidor" | "lsp" => "lsp",
        "doc" | "documentar" => "doc",
        "actualizar" | "update" => "update",
        _ => orden,
    }
}

fn color() -> bool {
    std::env::var_os("NO_COLOR").is_none() && std::io::stderr().is_terminal()
}

fn main() -> ExitCode {
    let a = match leer_argumentos() {
        Ok(a) => a,
        Err(x) => {
            let t = textos(None);
            eprintln!("{} `{x}`\n\n{}", t.opcion_desconocida, t.uso);
            return ExitCode::from(2);
        }
    };
    let t = textos(a.idioma.as_deref());
    match canonica(&a.orden) {
        "help" => {
            salida!("{}", t.uso);
            ExitCode::SUCCESS
        }
        "version" => {
            salida!("hez {}", env!("CARGO_PKG_VERSION"));
            match controlador::Herramientas::localizar() {
                Ok(h) => salida!("{}: {}", t.backend, h.version().unwrap_or_else(|| h.clang.display().to_string())),
                Err(e) => salida!("{}: {e}", t.backend),
            }
            ExitCode::SUCCESS
        }
        "languages" => {
            for i in idiomas::incluidos() {
                salida!("{:<4} {}", i.codigo, i.nombre);
            }
            ExitCode::SUCCESS
        }
        "new" => nuevo::crear(&a.posicionales, a.idioma.as_deref(), t),
        "fmt" => formatear::ejecutar(&a.posicionales, a.comprobar_formato, t),
        "doc" => documentar::ejecutar(&a.posicionales, a.salida.as_deref(), t),
        "lsp" => {
            servidor::ejecutar();
            ExitCode::SUCCESS
        }
        "update" => match controlador::actualizar_dependencias(&ruta_entrada(&a)) {
            Ok(p) => {
                eprintln!("{} {}", t.actualizado, p.raiz.join(controlador::ARCHIVO_BLOQUEO).display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        },
        "check" => comprobar(&a),
        "build" => construir(&a, false).map(|_| ExitCode::SUCCESS).unwrap_or_else(|c| c),
        "run" => ejecutar(&a, false),
        "test" => ejecutar(&a, true),
        otra => {
            eprintln!("{} `{otra}`\n\n{}", t.orden_desconocida, t.uso);
            ExitCode::from(2)
        }
    }
}

fn ruta_entrada(a: &Argumentos) -> PathBuf {
    a.posicionales.first().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn comprobar(a: &Argumentos) -> ExitCode {
    let proyecto = match cargar_proyecto(&ruta_entrada(a)) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let t = textos::del_paquete(a.idioma.as_deref(), &proyecto.idioma);
    let analisis = controlador::analizar_con(&proyecto, &[], a.idioma.as_deref(), a.aislado);
    eprint!("{}", analisis.informe(color()));
    if analisis.hay_errores() {
        ExitCode::FAILURE
    } else {
        eprintln!("{} {}", t.sin_errores, proyecto.nombre);
        ExitCode::SUCCESS
    }
}

fn construir(a: &Argumentos, pruebas: bool) -> Result<controlador::Construccion, ExitCode> {
    let mut posicionales = a.posicionales.iter();
    let ruta = posicionales.next().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."));
    let proyecto = cargar_proyecto(&ruta).map_err(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })?;
    let t = textos::del_paquete(a.idioma.as_deref(), &proyecto.idioma);
    let opciones = OpcionesConstruccion {
        optimizar: a.optimizar,
        pruebas,
        filtro_pruebas: if pruebas { posicionales.cloned().collect() } else { Vec::new() },
        objetivo: a.objetivo.clone(),
        idioma: a.idioma.clone(),
        salida: a.salida.clone(),
        conservar_ir: a.conservar_ir,
        perfil: a.perfil,
        aislado: a.aislado,
    };
    match controlador::construir(&proyecto, &opciones, color()) {
        Ok((c, analisis)) => {
            eprint!("{}", analisis.informe(color()));
            if a.tiempos {
                for (fase, s) in &c.tiempos {
                    eprintln!("  {fase:<11} {:>8.1} ms", s * 1000.0);
                }
            }
            if let Some(ir) = &c.ir {
                eprintln!("{} {}", t.ir_en, ir.display());
            }
            if canonica(&a.orden) == "build" || a.objetivo.is_some() {
                eprintln!("{} {}", t.construido, c.ejecutable.display());
            }
            Ok(c)
        }
        Err(e) => {
            eprint!("{e}");
            if !e.to_string().ends_with('\n') {
                eprintln!();
            }
            Err(ExitCode::FAILURE)
        }
    }
}

fn ejecutar(a: &Argumentos, pruebas: bool) -> ExitCode {
    let c = match construir(a, pruebas) {
        Ok(c) => c,
        Err(codigo) => return codigo,
    };
    if a.objetivo.is_some() {
        return ExitCode::SUCCESS;
    }
    match std::process::Command::new(&c.ejecutable).args(&a.resto).status() {
        Ok(s) => match s.code() {
            Some(0) => ExitCode::SUCCESS,
            Some(n) => ExitCode::from(u8::try_from(n & 0xff).unwrap_or(1).max(1)),
            None => ExitCode::FAILURE,
        },
        Err(e) => {
            eprintln!("{}: {e}", c.ejecutable.display());
            ExitCode::FAILURE
        }
    }
}
