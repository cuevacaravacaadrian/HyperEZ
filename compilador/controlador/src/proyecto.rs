use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Contenido de `hez.toml`.
#[derive(Deserialize, Debug, Clone)]
pub struct Manifiesto {
    pub package: Paquete,
    #[serde(default)]
    pub dependencies: BTreeMap<String, Dependencia>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Paquete {
    pub name: String,
    #[serde(default = "version_inicial")]
    pub version: String,
    #[serde(default = "idioma_inicial")]
    pub language: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Dependencia {
    pub path: Option<String>,
    pub git: Option<String>,
    pub rev: Option<String>,
    pub tag: Option<String>,
    pub branch: Option<String>,
    pub version: Option<String>,
}

fn version_inicial() -> String {
    "0.1.0".into()
}

fn idioma_inicial() -> String {
    "en".into()
}

/// Un programa a compilar: un archivo suelto o un paquete con `hez.toml`.
#[derive(Debug, Clone)]
pub struct Proyecto {
    pub raiz: PathBuf,
    pub nombre: String,
    pub idioma: String,
    pub archivos: Vec<(String, PathBuf)>,
    pub manifiesto: Option<Manifiesto>,
    pub archivo_suelto: bool,
}

fn nombre_valido(s: &str) -> String {
    let limpio: String = s.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
    if limpio.is_empty() { "programa".into() } else { limpio }
}

fn recorrer(carpeta: &Path, base: &Path, salida: &mut Vec<(String, PathBuf)>) {
    let Ok(lectura) = std::fs::read_dir(carpeta) else { return };
    let mut entradas: Vec<PathBuf> = lectura.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            recorrer(&p, base, salida);
        } else if p.extension().is_some_and(|e| e == "hez") {
            let relativa = p.strip_prefix(base).unwrap_or(&p).with_extension("");
            let modulo: Vec<String> =
                relativa.components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect();
            salida.push((modulo.join("."), p));
        }
    }
}

/// Busca `hez.toml` subiendo desde una carpeta.
pub fn buscar_manifiesto(desde: &Path) -> Option<PathBuf> {
    let mut actual = Some(desde);
    while let Some(c) = actual {
        let m = c.join("hez.toml");
        if m.is_file() {
            return Some(m);
        }
        actual = c.parent();
    }
    None
}

/// Carga un proyecto desde un archivo `.hez` o desde una carpeta con `hez.toml`.
pub fn cargar_proyecto(ruta: &Path) -> Result<Proyecto, String> {
    let ruta = crate::ruta_absoluta(ruta);
    if ruta.is_file() {
        let es_parte_de_paquete = ruta
            .parent()
            .and_then(buscar_manifiesto)
            .filter(|m| m.parent().is_some_and(|p| ruta.starts_with(p.join("src"))));
        if let Some(m) = es_parte_de_paquete {
            return cargar_paquete(m.parent().unwrap_or(Path::new(".")), false);
        }
        let nombre = nombre_valido(&ruta.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
        let texto = std::fs::read_to_string(&ruta).map_err(|e| format!("{}: {e}", ruta.display()))?;
        let idioma = idiomas::directiva(&texto).map(|(c, _)| c.to_string()).unwrap_or_else(|| "en".into());
        return Ok(Proyecto {
            raiz: ruta.parent().map(Path::to_path_buf).unwrap_or_default(),
            nombre,
            idioma,
            archivos: vec![("main".into(), ruta.clone())],
            manifiesto: None,
            archivo_suelto: true,
        });
    }
    if ruta.join("hez.toml").is_file() {
        return cargar_paquete(&ruta, false);
    }
    match buscar_manifiesto(&ruta) {
        Some(m) => cargar_paquete(m.parent().unwrap_or(Path::new(".")), false),
        None => Err(format!("{}: no `hez.toml` and not a .hez file", ruta.display())),
    }
}

/// Vuelve a resolver las dependencias git del paquete que contiene `ruta`
/// sin respetar los commits fijados y actualiza `hez.lock`.
pub fn actualizar_dependencias(ruta: &Path) -> Result<Proyecto, String> {
    let ruta = crate::ruta_absoluta(ruta);
    let inicio = if ruta.is_file() { ruta.parent().map(Path::to_path_buf).unwrap_or_default() } else { ruta };
    match buscar_manifiesto(&inicio) {
        Some(m) => cargar_paquete(m.parent().unwrap_or(Path::new(".")), true),
        None => Err(format!("{}: no `hez.toml`", inicio.display())),
    }
}

fn cargar_paquete(raiz: &Path, actualizar: bool) -> Result<Proyecto, String> {
    let ruta_manifiesto = raiz.join("hez.toml");
    let texto = std::fs::read_to_string(&ruta_manifiesto).map_err(|e| format!("{}: {e}", ruta_manifiesto.display()))?;
    let manifiesto: Manifiesto = toml::from_str(&texto).map_err(|e| format!("{}: {e}", ruta_manifiesto.display()))?;
    let src = raiz.join("src");
    let mut archivos = Vec::new();
    recorrer(&src, &src, &mut archivos);
    let posicion =
        ["main", "principal", "lib", "biblioteca"].iter().find_map(|r| archivos.iter().position(|(m, _)| m == r));
    match posicion {
        Some(i) => {
            let raiz_modulo = archivos.remove(i);
            archivos.insert(0, ("main".into(), raiz_modulo.1));
        }
        None => return Err(format!("{}: src/main.hez (or src/principal.hez) not found", raiz.display())),
    }
    for dep in crate::dependencias::resolver(raiz, &manifiesto, actualizar)? {
        let dsrc = dep.carpeta.join("src");
        let mut propios = Vec::new();
        recorrer(&dsrc, &dsrc, &mut propios);
        if propios.is_empty() {
            return Err(format!("dependency `{}`: {} has no .hez files", dep.nombre, dsrc.display()));
        }
        for (m, ruta) in propios {
            let modulo =
                if m == "lib" || m == "biblioteca" { dep.nombre.clone() } else { format!("{}.{m}", dep.nombre) };
            archivos.push((modulo, ruta));
        }
    }
    Ok(Proyecto {
        raiz: raiz.to_path_buf(),
        nombre: nombre_valido(&manifiesto.package.name),
        idioma: manifiesto.package.language.clone(),
        archivos,
        manifiesto: Some(manifiesto),
        archivo_suelto: false,
    })
}

impl Proyecto {
    pub fn carpeta_objetivo(&self, optimizado: bool, objetivo: Option<&str>) -> PathBuf {
        let perfil = if optimizado { "optimizado" } else { "depuracion" };
        let base = if self.archivo_suelto {
            let clave = crate::herramientas::huella(&[&self.raiz.to_string_lossy()]);
            crate::herramientas::carpeta_cache().join("programas").join(format!("{}-{}", self.nombre, &clave[..8]))
        } else {
            self.raiz.join("objetivo")
        };
        match objetivo {
            Some(t) => base.join(t).join(perfil),
            None => base.join(perfil),
        }
    }
}
