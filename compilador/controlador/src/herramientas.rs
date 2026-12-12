use std::path::{Path, PathBuf};
use std::process::Command;

const ENTORNO: &[(&str, &str)] = &[
    ("entorno.h", include_str!("../../../biblioteca/entorno/entorno.h")),
    ("entorno.c", include_str!("../../../biblioteca/entorno/entorno.c")),
    ("texto.c", include_str!("../../../biblioteca/entorno/texto.c")),
    ("sistema.c", include_str!("../../../biblioteca/entorno/sistema.c")),
    ("lienzo.c", include_str!("../../../biblioteca/entorno/lienzo.c")),
    ("ventana.c", include_str!("../../../biblioteca/entorno/ventana.c")),
    ("perfil.c", include_str!("../../../biblioteca/entorno/perfil.c")),
];

/// Parte del entorno que solo se compila y enlaza si el programa abre ventanas.
const VENTANA: &str = "ventana.c";

/// Error al localizar o ejecutar la cadena de herramientas nativa.
#[derive(Debug)]
pub enum ErrorHerramienta {
    NoEncontrada,
    Fallo { orden: String, salida: String },
    Sistema(String),
}

impl std::fmt::Display for ErrorHerramienta {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorHerramienta::NoEncontrada => write!(
                f,
                "clang was not found. Install LLVM/clang (https://llvm.org or MSYS2 `mingw-w64-ucrt-x86_64-clang`) \
                 or set HEZ_CLANG to the clang executable"
            ),
            ErrorHerramienta::Fallo { orden, salida } => write!(f, "native toolchain failed:\n  {orden}\n{salida}"),
            ErrorHerramienta::Sistema(e) => write!(f, "{e}"),
        }
    }
}

/// Cadena de herramientas nativa (clang) usada para convertir el IR de LLVM en ejecutables.
#[derive(Debug, Clone)]
pub struct Herramientas {
    pub clang: PathBuf,
}

/// Carpeta de caché de HyperEZ para el usuario actual.
pub fn carpeta_cache() -> PathBuf {
    if let Ok(c) = std::env::var("HEZ_CACHE") {
        return PathBuf::from(c);
    }
    if cfg!(windows) {
        if let Ok(l) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(l).join("HyperEZ").join("cache");
        }
    } else if cfg!(target_os = "macos") {
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join("Library").join("Caches").join("HyperEZ");
        }
    } else {
        if let Ok(x) = std::env::var("XDG_CACHE_HOME") {
            return PathBuf::from(x).join("hyperez");
        }
        if let Ok(h) = std::env::var("HOME") {
            return PathBuf::from(h).join(".cache").join("hyperez");
        }
    }
    std::env::temp_dir().join("hyperez-cache")
}

pub(crate) fn huella(partes: &[&str]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for p in partes {
        for b in p.bytes().chain(std::iter::once(0)) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

fn ejecutable(nombre: &str) -> String {
    if cfg!(windows) { format!("{nombre}.exe") } else { nombre.to_string() }
}

fn buscar_en_path(nombre: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(ejecutable(nombre))).find(|p| p.is_file())
}

fn describir(c: &Command) -> String {
    let mut s = c.get_program().to_string_lossy().to_string();
    for a in c.get_args() {
        s.push(' ');
        s.push_str(&a.to_string_lossy());
    }
    s
}

fn ejecutar(mut c: Command) -> Result<(), ErrorHerramienta> {
    let orden = describir(&c);
    let salida = c.output().map_err(|e| ErrorHerramienta::Sistema(format!("{orden}: {e}")))?;
    if salida.status.success() {
        Ok(())
    } else {
        let mut texto = String::from_utf8_lossy(&salida.stderr).to_string();
        texto.push_str(&String::from_utf8_lossy(&salida.stdout));
        Err(ErrorHerramienta::Fallo { orden, salida: texto })
    }
}

impl Herramientas {
    pub fn localizar() -> Result<Herramientas, ErrorHerramienta> {
        if let Ok(c) = std::env::var("HEZ_CLANG") {
            let p = PathBuf::from(c);
            if p.is_file() {
                return Ok(Herramientas { clang: p });
            }
        }
        if let Some(p) = buscar_en_path("clang") {
            return Ok(Herramientas { clang: p });
        }
        let candidatos: &[&str] = if cfg!(windows) {
            &[
                r"C:\msys64\ucrt64\bin\clang.exe",
                r"C:\msys64\clang64\bin\clang.exe",
                r"C:\Program Files\LLVM\bin\clang.exe",
            ]
        } else {
            &[
                "/usr/bin/clang",
                "/usr/local/bin/clang",
                "/opt/homebrew/opt/llvm/bin/clang",
                "/usr/local/opt/llvm/bin/clang",
            ]
        };
        candidatos
            .iter()
            .map(PathBuf::from)
            .find(|p| p.is_file())
            .map(|clang| Herramientas { clang })
            .ok_or(ErrorHerramienta::NoEncontrada)
    }

    fn orden(&self) -> Command {
        let mut c = Command::new(&self.clang);
        if let Some(d) = self.clang.parent() {
            let mut path = std::env::var_os("PATH").unwrap_or_default();
            let mut rutas: Vec<PathBuf> = std::env::split_paths(&path).collect();
            if !rutas.iter().any(|r| r == d) {
                rutas.insert(0, d.to_path_buf());
                if let Ok(p) = std::env::join_paths(rutas) {
                    path = p;
                }
                c.env("PATH", path);
            }
        }
        c
    }

    pub fn version(&self) -> Option<String> {
        let salida = self.orden().arg("--version").output().ok()?;
        String::from_utf8_lossy(&salida.stdout).lines().next().map(str::to_string)
    }

    /// Compila (una vez por versión, objetivo y perfil) el entorno de ejecución en C.
    pub fn entorno_compilado(
        &self,
        objetivo: Option<&str>,
        optimizar: bool,
        ventanas: bool,
    ) -> Result<Vec<PathBuf>, ErrorHerramienta> {
        let perfil = if optimizar { "O2" } else { "O0" };
        let mut partes: Vec<&str> = ENTORNO.iter().flat_map(|(n, t)| [*n, *t]).collect();
        let clang = self.clang.to_string_lossy();
        partes.extend([objetivo.unwrap_or("nativo"), perfil, &clang]);
        let clave = huella(&partes);
        let carpeta = carpeta_cache().join("entorno").join(&clave);
        let objetos: Vec<PathBuf> = ENTORNO
            .iter()
            .filter(|(n, _)| n.ends_with(".c") && (ventanas || *n != VENTANA))
            .map(|(n, _)| carpeta.join(n.replace(".c", ".o")))
            .collect();
        if objetos.iter().all(|o| o.is_file()) {
            return Ok(objetos);
        }
        std::fs::create_dir_all(&carpeta)
            .map_err(|e| ErrorHerramienta::Sistema(format!("{}: {e}", carpeta.display())))?;
        for (nombre, texto) in ENTORNO {
            std::fs::write(carpeta.join(nombre), texto).map_err(|e| ErrorHerramienta::Sistema(e.to_string()))?;
        }
        for objeto in &objetos {
            if objeto.is_file() {
                continue;
            }
            let fuente = objeto.with_extension("c");
            let temporal = objeto.with_extension(format!("{}.tmp", std::process::id()));
            let mut c = self.orden();
            c.arg("-c").arg(&fuente).arg("-o").arg(&temporal).arg(format!("-{perfil}")).arg("-std=gnu11").arg("-w");
            if optimizar {
                c.arg("-DNDEBUG");
            } else {
                c.arg("-g");
            }
            if let Some(t) = objetivo {
                c.arg(format!("--target={t}"));
            }
            if !objetivo.map(|t| t.contains("windows")).unwrap_or(cfg!(windows)) {
                c.arg("-fPIC");
            }
            ejecutar(c)?;
            std::fs::rename(&temporal, objeto).or_else(|_| {
                if objeto.is_file() {
                    let _ = std::fs::remove_file(&temporal);
                    Ok(())
                } else {
                    Err(ErrorHerramienta::Sistema(format!("{}: could not be written", objeto.display())))
                }
            })?;
        }
        Ok(objetos)
    }

    /// Optimiza y enlaza el IR del programa con el entorno de ejecución.
    pub fn enlazar(
        &self,
        ir: &Path,
        entorno: &[PathBuf],
        salida: &Path,
        optimizar: bool,
        objetivo: Option<&str>,
        bibliotecas: &[String],
    ) -> Result<(), ErrorHerramienta> {
        if let Some(p) = salida.parent() {
            std::fs::create_dir_all(p).map_err(|e| ErrorHerramienta::Sistema(format!("{}: {e}", p.display())))?;
        }
        let mut c = self.orden();
        c.arg(ir).args(entorno).arg("-o").arg(salida).arg("-Wno-override-module");
        c.arg(if optimizar { "-O2" } else { "-O0" });
        if !optimizar {
            c.arg("-g");
        }
        if let Some(t) = objetivo {
            c.arg(format!("--target={t}"));
        }
        let destino_windows = objetivo.map(|t| t.contains("windows")).unwrap_or(cfg!(windows));
        let destino_linux = objetivo.map(|t| t.contains("linux")).unwrap_or(cfg!(target_os = "linux"));
        for b in bibliotecas {
            let nombre = b.strip_suffix(".dll").or_else(|| b.strip_suffix(".lib")).unwrap_or(b);
            let nombre = nombre.strip_prefix("lib").filter(|_| !destino_windows).unwrap_or(nombre);
            if nombre == "c" || nombre == "msvcrt" || nombre == "ucrt" {
                continue;
            }
            c.arg(format!("-l{nombre}"));
        }
        if destino_linux {
            c.arg("-lm");
        }
        ejecutar(c)
    }
}
