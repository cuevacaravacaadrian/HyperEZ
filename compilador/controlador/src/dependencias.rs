use crate::herramientas::{carpeta_cache, huella};
use crate::proyecto::{Dependencia, Manifiesto};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Nombre del archivo de bloqueo que fija las dependencias git.
pub const ARCHIVO_BLOQUEO: &str = "hez.lock";

/// Una dependencia ya resuelta: su nombre y la carpeta con su `src/`.
#[derive(Debug, Clone)]
pub struct Resuelta {
    pub nombre: String,
    pub carpeta: PathBuf,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
struct Bloqueo {
    #[serde(default, rename = "package")]
    paquetes: Vec<Fijada>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
struct Fijada {
    name: String,
    git: String,
    reference: String,
    commit: String,
}

struct Resolutor {
    actualizar: bool,
    anterior: Bloqueo,
    nuevo: Bloqueo,
    origenes: BTreeMap<String, String>,
    resueltas: Vec<Resuelta>,
}

/// Resuelve las dependencias de un paquete y las de sus dependencias.
///
/// Las dependencias git se descargan en la caché la primera vez y quedan fijadas
/// a un commit en `hez.lock`. Con `actualizar`, se ignoran los commits fijados.
pub fn resolver(raiz: &Path, manifiesto: &Manifiesto, actualizar: bool) -> Result<Vec<Resuelta>, String> {
    let ruta_bloqueo = raiz.join(ARCHIVO_BLOQUEO);
    let anterior = match std::fs::read_to_string(&ruta_bloqueo) {
        Ok(t) => toml::from_str(&t).map_err(|e| format!("{}: {e}", ruta_bloqueo.display()))?,
        Err(_) => Bloqueo::default(),
    };
    let mut r =
        Resolutor { actualizar, anterior, nuevo: Bloqueo::default(), origenes: BTreeMap::new(), resueltas: Vec::new() };
    r.paquete(raiz, manifiesto, &manifiesto.package.name)?;
    r.nuevo.paquetes.sort_by(|a, b| a.name.cmp(&b.name));
    if r.nuevo != r.anterior && (!r.nuevo.paquetes.is_empty() || ruta_bloqueo.exists()) {
        let texto = toml::to_string(&r.nuevo).map_err(|e| e.to_string())?;
        std::fs::write(&ruta_bloqueo, texto).map_err(|e| format!("{}: {e}", ruta_bloqueo.display()))?;
    }
    Ok(r.resueltas)
}

impl Resolutor {
    fn paquete(&mut self, raiz: &Path, manifiesto: &Manifiesto, quien: &str) -> Result<(), String> {
        for (nombre, dep) in &manifiesto.dependencies {
            let (carpeta, origen) = self.ubicar(raiz, nombre, dep, quien)?;
            if let Some(previo) = self.origenes.get(nombre) {
                if *previo != origen {
                    return Err(format!("dependency `{nombre}` comes from two sources: {previo} and {origen}"));
                }
                continue;
            }
            self.origenes.insert(nombre.clone(), origen);
            if !carpeta.join("src").is_dir() {
                return Err(format!("dependency `{nombre}`: {} has no src folder", carpeta.display()));
            }
            self.resueltas.push(Resuelta { nombre: nombre.clone(), carpeta: carpeta.clone() });
            let propio = carpeta.join("hez.toml");
            if propio.is_file() {
                let texto = std::fs::read_to_string(&propio).map_err(|e| format!("{}: {e}", propio.display()))?;
                let m: Manifiesto = toml::from_str(&texto).map_err(|e| format!("{}: {e}", propio.display()))?;
                self.paquete(&carpeta, &m, nombre)?;
            }
        }
        Ok(())
    }

    fn ubicar(
        &mut self,
        raiz: &Path,
        nombre: &str,
        dep: &Dependencia,
        quien: &str,
    ) -> Result<(PathBuf, String), String> {
        if let Some(p) = &dep.path {
            let carpeta = crate::ruta_absoluta(&raiz.join(p));
            let origen = format!("path {}", carpeta.display());
            return Ok((carpeta, origen));
        }
        let Some(url) = &dep.git else {
            return Err(format!(
                "dependency `{nombre}` of `{quien}`: there is no package registry yet; use `path` or `git`"
            ));
        };
        let referencia = referencia(dep);
        let fijado = self
            .anterior
            .paquetes
            .iter()
            .find(|f| f.name == nombre && f.git == *url && f.reference == referencia)
            .map(|f| f.commit.clone())
            .filter(|_| !self.actualizar);
        let (carpeta, commit) =
            descargar(url, dep, fijado.as_deref()).map_err(|e| format!("dependency `{nombre}`: {e}"))?;
        let origen = format!("git {url} {commit}");
        if !self.nuevo.paquetes.iter().any(|f| f.name == nombre) {
            self.nuevo.paquetes.push(Fijada {
                name: nombre.to_string(),
                git: url.clone(),
                reference: referencia,
                commit,
            });
        }
        Ok((carpeta, origen))
    }
}

fn referencia(dep: &Dependencia) -> String {
    if let Some(r) = &dep.rev {
        format!("rev {r}")
    } else if let Some(t) = &dep.tag {
        format!("tag {t}")
    } else if let Some(b) = &dep.branch {
        format!("branch {b}")
    } else {
        "default".into()
    }
}

fn git(argumentos: &[&str], carpeta: Option<&Path>) -> Result<String, String> {
    let mut c = Command::new("git");
    if let Some(d) = carpeta {
        c.arg("-C").arg(d);
    }
    c.args(argumentos).env("GIT_TERMINAL_PROMPT", "0");
    let salida = c.output().map_err(|e| format!("cannot run git ({e}); install git to use git dependencies"))?;
    if !salida.status.success() {
        let error = String::from_utf8_lossy(&salida.stderr).trim().to_string();
        return Err(format!("git {}: {error}", argumentos.first().copied().unwrap_or("")));
    }
    Ok(String::from_utf8_lossy(&salida.stdout).trim().to_string())
}

fn es_commit(texto: &str) -> bool {
    matches!(texto.len(), 40 | 64) && texto.bytes().all(|b| b.is_ascii_hexdigit())
}

fn validar(url: &str, dep: &Dependencia, fijado: Option<&str>) -> Result<(), String> {
    if url.starts_with('-') || url.contains("::") || url.chars().any(char::is_control) {
        return Err(format!("`{url}` is not a valid git URL"));
    }
    for (clave, valor) in [("rev", &dep.rev), ("tag", &dep.tag), ("branch", &dep.branch)] {
        if let Some(v) = valor
            && (v.is_empty() || v.starts_with('-') || v.contains("..") || v.chars().any(|c| c.is_control() || c == ' '))
        {
            return Err(format!("`{clave} = \"{v}\"` is not a valid git reference"));
        }
    }
    if let Some(c) = fijado
        && !es_commit(c)
    {
        return Err(format!("{ARCHIVO_BLOQUEO}: `{c}` is not a commit id"));
    }
    Ok(())
}

fn descargar(url: &str, dep: &Dependencia, fijado: Option<&str>) -> Result<(PathBuf, String), String> {
    validar(url, dep, fijado)?;
    let base = carpeta_cache().join("git").join(&huella(&[url])[..16]);
    if let Some(commit) = fijado {
        let carpeta = base.join(commit);
        if carpeta.join(".git").exists() {
            return Ok((carpeta, commit.to_string()));
        }
    }
    let espejo = base.join("espejo");
    if std::env::var_os("HEZ_SIN_DESCARGAS").is_some() {
        let commit = fijado.ok_or_else(|| format!("{url}: downloads are disabled (HEZ_SIN_DESCARGAS)"))?;
        if !espejo.join(".git").exists()
            || git(&["cat-file", "-e", &format!("{commit}^{{commit}}")], Some(&espejo)).is_err()
        {
            return Err(format!("{url}: downloads are disabled (HEZ_SIN_DESCARGAS)"));
        }
        let carpeta = base.join(commit);
        let _ = git(&["worktree", "prune"], Some(&espejo));
        let destino = carpeta.to_string_lossy().to_string();
        git(&["worktree", "add", "--quiet", "--force", "--detach", &destino, commit], Some(&espejo))?;
        return Ok((carpeta, commit.to_string()));
    }
    if espejo.join(".git").exists() {
        let necesita =
            fijado.is_none_or(|c| git(&["cat-file", "-e", &format!("{c}^{{commit}}")], Some(&espejo)).is_err());
        if necesita {
            git(
                &["fetch", "--quiet", "--tags", "--force", "origin", "+refs/heads/*:refs/remotes/origin/*"],
                Some(&espejo),
            )?;
            let _ = git(&["remote", "set-head", "origin", "--auto"], Some(&espejo));
        }
    } else {
        std::fs::create_dir_all(&base).map_err(|e| format!("{}: {e}", base.display()))?;
        let destino = espejo.to_string_lossy().to_string();
        git(&["clone", "--quiet", "--no-checkout", "--", url, &destino], None)?;
    }
    let commit = match fijado {
        Some(c) => c.to_string(),
        None => {
            let objetivo = if let Some(r) = &dep.rev {
                r.clone()
            } else if let Some(t) = &dep.tag {
                format!("refs/tags/{t}")
            } else if let Some(b) = &dep.branch {
                format!("refs/remotes/origin/{b}")
            } else {
                "refs/remotes/origin/HEAD".into()
            };
            git(&["rev-parse", "--verify", "--quiet", &format!("{objetivo}^{{commit}}")], Some(&espejo))
                .map_err(|_| format!("{url}: `{objetivo}` not found"))?
        }
    };
    let carpeta = base.join(&commit);
    if !carpeta.join(".git").exists() {
        let _ = std::fs::remove_dir_all(&carpeta);
        let _ = git(&["worktree", "prune"], Some(&espejo));
        let destino = carpeta.to_string_lossy().to_string();
        git(&["worktree", "add", "--quiet", "--force", "--detach", &destino, &commit], Some(&espejo))?;
    }
    Ok((carpeta, commit))
}
