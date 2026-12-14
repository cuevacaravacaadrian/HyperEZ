//! Controlador del compilador: carga proyectos, ejecuta las fases y produce ejecutables nativos.

mod biblioteca;
mod dependencias;
mod herramientas;
mod proyecto;

pub use biblioteca::MODULOS;
pub use dependencias::ARCHIVO_BLOQUEO;
pub use herramientas::{ErrorHerramienta, Herramientas};
pub use proyecto::{Manifiesto, Proyecto, actualizar_dependencias, cargar_proyecto};

use fuente::{Diagnostico, Fuentes, Gravedad, IdArchivo};
use idiomas::Idioma;
use semantica::{ModuloEntrada, Programa};
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Resultado del análisis de un proyecto (sin generar código).
pub struct Analisis {
    pub fuentes: Fuentes,
    pub diagnosticos: Vec<Diagnostico>,
    pub programa: Programa,
    pub idioma: &'static Idioma,
    pub modulos: Vec<(String, IdArchivo)>,
    pub arboles: Vec<sintaxis::Analisis>,
}

impl Analisis {
    pub fn hay_errores(&self) -> bool {
        self.diagnosticos.iter().any(|d| d.gravedad == Gravedad::Error)
    }

    pub fn informe(&self, color: bool) -> String {
        let mut s = String::new();
        for d in &self.diagnosticos {
            s.push_str(&d.representar(&self.fuentes, self.idioma, color));
            s.push('\n');
        }
        s
    }
}

/// Idioma de los mensajes: el pedido explícitamente, el de la variable `HEZ_IDIOMA` o el del proyecto.
pub fn idioma_mensajes(pedido: Option<&str>, proyecto: &str) -> &'static Idioma {
    let desde_entorno = std::env::var("HEZ_IDIOMA").ok();
    for c in [pedido, desde_entorno.as_deref(), Some(proyecto)].into_iter().flatten() {
        if let Some(i) = idiomas::incluido(c) {
            return i;
        }
    }
    idiomas::ingles()
}

/// Analiza un proyecto completo con la biblioteca estándar incluida.
pub fn analizar(proyecto: &Proyecto, textos_abiertos: &[(PathBuf, String)], idioma: Option<&str>) -> Analisis {
    analizar_con(proyecto, textos_abiertos, idioma, false)
}

/// Como `analizar`; con `aislado`, el programa no puede tocar archivos, procesos ni código nativo.
pub fn analizar_con(
    proyecto: &Proyecto,
    textos_abiertos: &[(PathBuf, String)],
    idioma: Option<&str>,
    aislado: bool,
) -> Analisis {
    let mut fuentes = Fuentes::nueva();
    let mut arboles = Vec::new();
    let mut modulos = Vec::new();
    let idioma_proyecto = idiomas::incluido(&proyecto.idioma).unwrap_or_else(idiomas::ingles);
    for (ruta_modulo, archivo) in &proyecto.archivos {
        let texto = textos_abiertos
            .iter()
            .find(|(r, _)| r == archivo)
            .map(|(_, t)| t.clone())
            .or_else(|| std::fs::read_to_string(archivo).ok())
            .unwrap_or_default();
        let id = fuentes.agregar(archivo.clone(), texto);
        let a = sintaxis::analizar_archivo(&fuentes.archivo(id).texto, id, idioma_proyecto);
        arboles.push(a);
        modulos.push((ruta_modulo.clone(), id));
    }
    for (ruta_modulo, texto) in biblioteca::MODULOS {
        let id =
            fuentes.agregar(format!("<std>/{}.hez", ruta_modulo.trim_start_matches("std.").replace('.', "/")), *texto);
        let a = sintaxis::analizar_archivo(texto, id, idiomas::ingles());
        arboles.push(a);
        modulos.push((ruta_modulo.to_string(), id));
    }
    let mut diagnosticos: Vec<Diagnostico> = arboles.iter().flat_map(|a| a.diagnosticos.clone()).collect();
    let entradas: Vec<ModuloEntrada> = arboles
        .iter()
        .zip(&modulos)
        .map(|(a, (ruta, id))| ModuloEntrada { ruta: ruta.clone(), modulo: &a.modulo, idioma: a.idioma, archivo: *id })
        .collect();
    let (programa, semanticos) = semantica::analizar_con(&entradas, aislado);
    if !diagnosticos.iter().any(|d| d.gravedad == Gravedad::Error) {
        diagnosticos.extend(semanticos);
    } else {
        diagnosticos.extend(semanticos.into_iter().filter(|d| d.gravedad == Gravedad::Error && d.codigo != "E0301"));
    }
    diagnosticos.sort_by_key(|d| (d.tramo.archivo, d.tramo.inicio));
    diagnosticos.dedup();
    let idioma_archivo = arboles.first().map(|a| a.idioma.codigo.as_str()).unwrap_or("en");
    let idioma = idioma_mensajes(idioma, idioma_archivo);
    Analisis { fuentes, diagnosticos, programa, idioma, modulos, arboles }
}

#[derive(Clone, Debug, Default)]
pub struct OpcionesConstruccion {
    pub optimizar: bool,
    pub pruebas: bool,
    pub filtro_pruebas: Vec<String>,
    pub objetivo: Option<String>,
    pub idioma: Option<String>,
    pub salida: Option<PathBuf>,
    pub conservar_ir: bool,
    pub perfil: bool,
    pub aislado: bool,
}

pub struct Construccion {
    pub ejecutable: PathBuf,
    pub ir: Option<PathBuf>,
    pub tiempos: Vec<(&'static str, f64)>,
}

#[derive(Debug)]
pub enum ErrorConstruccion {
    Diagnosticos(String),
    Herramienta(ErrorHerramienta),
    Proyecto(String),
}

impl std::fmt::Display for ErrorConstruccion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorConstruccion::Diagnosticos(s) => write!(f, "{s}"),
            ErrorConstruccion::Herramienta(e) => write!(f, "{e}"),
            ErrorConstruccion::Proyecto(e) => write!(f, "{e}"),
        }
    }
}

/// Compila un proyecto a un ejecutable nativo.
pub fn construir(
    proyecto: &Proyecto,
    opciones: &OpcionesConstruccion,
    color: bool,
) -> Result<(Construccion, Analisis), ErrorConstruccion> {
    let mut tiempos = Vec::new();
    let inicio = Instant::now();
    let analisis = analizar_con(proyecto, &[], opciones.idioma.as_deref(), opciones.aislado);
    tiempos.push(("analisis", inicio.elapsed().as_secs_f64()));
    if analisis.hay_errores() {
        return Err(ErrorConstruccion::Diagnosticos(analisis.informe(color)));
    }
    if !opciones.pruebas && analisis.programa.principal.is_none() {
        return Err(ErrorConstruccion::Proyecto(match analisis.idioma.codigo.as_str() {
            "es" => "el programa no tiene una función `principal` (o `main`)".into(),
            _ => "the program has no `main` function".into(),
        }));
    }
    let herramientas = Herramientas::localizar().map_err(ErrorConstruccion::Herramienta)?;
    let t = Instant::now();
    let modulo = generacion::generar(
        &analisis.programa,
        &analisis.fuentes,
        generacion::Opciones {
            comprobar_desbordamiento: !opciones.optimizar,
            pruebas: opciones.pruebas,
            triple: opciones.objetivo.clone(),
            nombre_pruebas: opciones.filtro_pruebas.clone(),
            idioma: analisis.arboles.first().map(|a| a.idioma.codigo.clone()).unwrap_or_default(),
            raiz: Some(proyecto.raiz.clone()),
            depuracion: !opciones.optimizar,
            perfil: opciones.perfil,
            aislado: opciones.aislado,
        },
    );
    tiempos.push(("generacion", t.elapsed().as_secs_f64()));
    let carpeta = proyecto.carpeta_objetivo(opciones.optimizar, opciones.objetivo.as_deref());
    std::fs::create_dir_all(&carpeta)
        .map_err(|e| ErrorConstruccion::Proyecto(format!("{}: {e}", carpeta.display())))?;
    let sufijo = match (opciones.pruebas, opciones.perfil) {
        (true, _) => "_pruebas",
        (false, true) => "_perfil",
        (false, false) => "",
    };
    let ruta_ir = carpeta.join(format!("{}{sufijo}.ll", proyecto.nombre));
    std::fs::write(&ruta_ir, &modulo.ir).map_err(|e| ErrorConstruccion::Proyecto(e.to_string()))?;
    let es_windows = opciones.objetivo.as_deref().map(|t| t.contains("windows")).unwrap_or(cfg!(windows));
    let ejecutable = match &opciones.salida {
        Some(s) => s.clone(),
        None => carpeta.join(format!("{}{sufijo}{}", proyecto.nombre, if es_windows { ".exe" } else { "" })),
    };
    let t = Instant::now();
    let ventanas = analisis.modulos.iter().any(|(m, _)| m == "std.window");
    let mut bibliotecas = modulo.bibliotecas.clone();
    if ventanas {
        let sistema: &[&str] = if es_windows { &["user32", "gdi32"] } else { &["X11"] };
        bibliotecas.extend(sistema.iter().map(|b| b.to_string()));
    }
    let entorno = herramientas
        .entorno_compilado(opciones.objetivo.as_deref(), opciones.optimizar, ventanas)
        .map_err(ErrorConstruccion::Herramienta)?;
    tiempos.push(("entorno", t.elapsed().as_secs_f64()));
    let t = Instant::now();
    herramientas
        .enlazar(&ruta_ir, &entorno, &ejecutable, opciones.optimizar, opciones.objetivo.as_deref(), &bibliotecas)
        .map_err(ErrorConstruccion::Herramienta)?;
    tiempos.push(("llvm", t.elapsed().as_secs_f64()));
    let ir = if opciones.conservar_ir { Some(ruta_ir) } else { None };
    Ok((Construccion { ejecutable, ir, tiempos }, analisis))
}

pub fn ruta_absoluta(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).map(limpiar_ruta).unwrap_or_else(|_| p.to_path_buf())
}

fn limpiar_ruta(p: PathBuf) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(r) => PathBuf::from(r),
        None => p,
    }
}
