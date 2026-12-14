//! Paquetes lingüísticos: palabras clave, nombres y mensajes de HyperEZ en cada idioma.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Palabras clave del lenguaje, identificadas de forma independiente del idioma.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Palabra {
    Use,
    Pub,
    Var,
    If,
    Else,
    When,
    Each,
    In,
    While,
    Loop,
    Break,
    Next,
    Return,
    Fail,
    True,
    False,
    None,
    SelfValue,
    Extern,
    Unsafe,
    As,
    Test,
}

impl Palabra {
    pub const TODAS: [Palabra; 22] = [
        Palabra::Use,
        Palabra::Pub,
        Palabra::Var,
        Palabra::If,
        Palabra::Else,
        Palabra::When,
        Palabra::Each,
        Palabra::In,
        Palabra::While,
        Palabra::Loop,
        Palabra::Break,
        Palabra::Next,
        Palabra::Return,
        Palabra::Fail,
        Palabra::True,
        Palabra::False,
        Palabra::None,
        Palabra::SelfValue,
        Palabra::Extern,
        Palabra::Unsafe,
        Palabra::As,
        Palabra::Test,
    ];

    /// Clave canónica usada en los archivos de idioma.
    pub fn clave(self) -> &'static str {
        match self {
            Palabra::Use => "use",
            Palabra::Pub => "pub",
            Palabra::Var => "var",
            Palabra::If => "if",
            Palabra::Else => "else",
            Palabra::When => "when",
            Palabra::Each => "each",
            Palabra::In => "in",
            Palabra::While => "while",
            Palabra::Loop => "loop",
            Palabra::Break => "break",
            Palabra::Next => "next",
            Palabra::Return => "return",
            Palabra::Fail => "fail",
            Palabra::True => "true",
            Palabra::False => "false",
            Palabra::None => "none",
            Palabra::SelfValue => "self",
            Palabra::Extern => "extern",
            Palabra::Unsafe => "unsafe",
            Palabra::As => "as",
            Palabra::Test => "test",
        }
    }

    pub fn desde_clave(clave: &str) -> Option<Palabra> {
        Palabra::TODAS.into_iter().find(|p| p.clave() == clave)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum UnaOVarias {
    Una(String),
    Varias(Vec<String>),
}

impl UnaOVarias {
    fn lista(self) -> Vec<String> {
        match self {
            UnaOVarias::Una(s) => vec![s],
            UnaOVarias::Varias(v) => v,
        }
    }
}

#[derive(Deserialize)]
struct ArchivoIdioma {
    language: Cabecera,
    keywords: BTreeMap<String, UnaOVarias>,
    #[serde(default)]
    names: BTreeMap<String, String>,
    #[serde(default)]
    words: BTreeMap<String, String>,
    #[serde(default)]
    messages: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Cabecera {
    code: String,
    name: String,
}

/// Un idioma cargado y validado.
#[derive(Debug)]
pub struct Idioma {
    pub codigo: String,
    pub nombre: String,
    palabras: HashMap<String, Palabra>,
    preferidas: HashMap<Palabra, String>,
    alias: HashMap<String, String>,
    inversos: HashMap<String, String>,
    terminos: HashMap<String, String>,
    mensajes: HashMap<String, String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ErrorIdioma {
    Formato(String),
    FaltaPalabra(String),
    PalabraDesconocida(String),
    PalabraInvalida(String),
    PalabraRepetida(String),
}

impl std::fmt::Display for ErrorIdioma {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorIdioma::Formato(e) => write!(f, "invalid language file: {e}"),
            ErrorIdioma::FaltaPalabra(p) => write!(f, "missing keyword `{p}`"),
            ErrorIdioma::PalabraDesconocida(p) => write!(f, "unknown keyword id `{p}`"),
            ErrorIdioma::PalabraInvalida(p) => write!(f, "`{p}` is not a valid identifier"),
            ErrorIdioma::PalabraRepetida(p) => write!(f, "word `{p}` is used twice"),
        }
    }
}

pub fn es_identificador(s: &str) -> bool {
    let mut c = s.chars();
    match c.next() {
        Some(p) if p == '_' || unicode_ident::is_xid_start(p) => c.all(unicode_ident::is_xid_continue),
        _ => false,
    }
}

impl Idioma {
    pub fn desde_toml(texto: &str) -> Result<Idioma, ErrorIdioma> {
        let archivo: ArchivoIdioma = toml::from_str(texto).map_err(|e| ErrorIdioma::Formato(e.to_string()))?;
        let mut palabras = HashMap::new();
        let mut preferidas = HashMap::new();
        for (clave, valor) in archivo.keywords {
            let palabra = Palabra::desde_clave(&clave).ok_or_else(|| ErrorIdioma::PalabraDesconocida(clave.clone()))?;
            for (i, texto) in valor.lista().into_iter().enumerate() {
                if !es_identificador(&texto) {
                    return Err(ErrorIdioma::PalabraInvalida(texto));
                }
                if i == 0 {
                    preferidas.insert(palabra, texto.clone());
                }
                if palabras.insert(texto.clone(), palabra).is_some() {
                    return Err(ErrorIdioma::PalabraRepetida(texto));
                }
            }
        }
        for p in Palabra::TODAS {
            if !preferidas.contains_key(&p) {
                return Err(ErrorIdioma::FaltaPalabra(p.clave().to_string()));
            }
        }
        let mut inversos = HashMap::new();
        for (alias, canonico) in &archivo.names {
            if !es_identificador(alias) {
                return Err(ErrorIdioma::PalabraInvalida(alias.clone()));
            }
            if palabras.contains_key(alias) {
                return Err(ErrorIdioma::PalabraRepetida(alias.clone()));
            }
            inversos.entry(canonico.clone()).or_insert_with(|| alias.clone());
        }
        Ok(Idioma {
            codigo: archivo.language.code,
            nombre: archivo.language.name,
            palabras,
            preferidas,
            alias: archivo.names.into_iter().collect(),
            inversos,
            terminos: archivo.words.into_iter().collect(),
            mensajes: archivo.messages.into_iter().collect(),
        })
    }

    pub fn palabra_clave(&self, texto: &str) -> Option<Palabra> {
        self.palabras.get(texto).copied()
    }

    pub fn escribir(&self, p: Palabra) -> &str {
        &self.preferidas[&p]
    }

    /// Nombre canónico (de la biblioteca estándar) al que equivale un alias de este idioma.
    pub fn canonico<'a>(&'a self, nombre: &str) -> Option<&'a str> {
        self.alias.get(nombre).map(|s| s.as_str())
    }

    /// Alias preferido en este idioma para un nombre canónico.
    pub fn alias_de<'a>(&'a self, canonico: &str) -> Option<&'a str> {
        self.inversos.get(canonico).map(|s| s.as_str())
    }

    pub fn alias(&self) -> impl Iterator<Item = (&str, &str)> {
        self.alias.iter().map(|(a, c)| (a.as_str(), c.as_str()))
    }

    pub fn palabras(&self) -> impl Iterator<Item = (&str, Palabra)> {
        self.palabras.iter().map(|(t, p)| (t.as_str(), *p))
    }

    pub fn mensaje(&self, codigo: &str) -> Option<&str> {
        self.mensajes.get(codigo).map(|s| s.as_str())
    }

    pub fn numero_mensajes(&self) -> usize {
        self.mensajes.len()
    }

    pub fn codigos_mensajes(&self) -> impl Iterator<Item = &str> {
        self.mensajes.keys().map(|s| s.as_str())
    }
}

impl fuente::Plantillas for Idioma {
    fn plantilla(&self, codigo: &str) -> Option<&str> {
        self.mensaje(codigo).or_else(|| ingles().mensaje(codigo))
    }

    fn palabra(&self, clave: &str) -> &str {
        match self.terminos.get(clave) {
            Some(t) => t,
            None => match ingles().terminos.get(clave) {
                Some(t) => t,
                None => "note",
            },
        }
    }
}

const INCLUIDOS: [(&str, &str); 6] = [
    ("en", include_str!("../../../idiomas/en.toml")),
    ("es", include_str!("../../../idiomas/es.toml")),
    ("fr", include_str!("../../../idiomas/fr.toml")),
    ("pt", include_str!("../../../idiomas/pt.toml")),
    ("it", include_str!("../../../idiomas/it.toml")),
    ("de", include_str!("../../../idiomas/de.toml")),
];

/// Posición de un idioma incluido, usada por el entorno de ejecución para elegir sus mensajes.
pub fn indice(codigo: &str) -> usize {
    INCLUIDOS.iter().position(|(c, _)| *c == codigo).unwrap_or(0)
}

fn tabla() -> &'static Vec<Idioma> {
    static TABLA: OnceLock<Vec<Idioma>> = OnceLock::new();
    TABLA.get_or_init(|| {
        INCLUIDOS
            .iter()
            .map(|(codigo, texto)| {
                Idioma::desde_toml(texto).unwrap_or_else(|e| panic!("built-in language `{codigo}` is invalid: {e}"))
            })
            .collect()
    })
}

/// Idioma incluido en el compilador con ese código, si existe.
pub fn incluido(codigo: &str) -> Option<&'static Idioma> {
    tabla().iter().find(|i| i.codigo == codigo)
}

pub fn ingles() -> &'static Idioma {
    &tabla()[0]
}

pub fn incluidos() -> impl Iterator<Item = &'static Idioma> {
    tabla().iter()
}

/// Directiva de idioma de la primera línea significativa de un archivo (`#es`, `#en`...).
pub fn directiva(texto: &str) -> Option<(&str, usize)> {
    let mut desplazamiento = 0;
    for linea in texto.split_inclusive('\n') {
        let limpia = linea.trim();
        if limpia.is_empty() {
            desplazamiento += linea.len();
            continue;
        }
        let codigo = limpia.strip_prefix('#')?;
        if !codigo.is_empty() && codigo.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
            let inicio = desplazamiento + linea.find('#').unwrap_or(0);
            return Some((codigo, inicio));
        }
        return None;
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use fuente::Plantillas;

    #[test]
    fn idiomas_incluidos_validos() {
        let en = incluido("en").unwrap();
        let es = incluido("es").unwrap();
        assert_eq!(en.palabra_clave("each"), Some(Palabra::Each));
        assert_eq!(es.palabra_clave("cada"), Some(Palabra::Each));
        assert_eq!(es.palabra_clave("según"), Some(Palabra::When));
        assert_eq!(es.palabra_clave("segun"), Some(Palabra::When));
        assert_eq!(es.escribir(Palabra::When), "según");
        assert_eq!(es.palabra_clave("each"), None);
    }

    #[test]
    fn todos_los_mensajes_traducidos() {
        let en = ingles();
        for otro in incluidos() {
            for codigo in en.codigos_mensajes() {
                assert!(otro.mensaje(codigo).is_some(), "falta el mensaje {codigo} en {}", otro.codigo);
            }
            for codigo in otro.codigos_mensajes() {
                assert!(en.mensaje(codigo).is_some(), "sobra el mensaje {codigo} en {}", otro.codigo);
            }
            for clave in ["error", "aviso", "nota", "un_nombre", "un_texto", "fin_archivo", "salto_linea"] {
                assert!(otro.terminos.contains_key(clave), "falta la palabra {clave} en {}", otro.codigo);
            }
        }
        assert_eq!(incluido("es").unwrap().palabra("error"), "error");
        assert_eq!(incluidos().count(), 6);
        assert_eq!(indice("de"), 5);
    }

    #[test]
    fn palabras_clave_de_los_nuevos_idiomas() {
        assert_eq!(incluido("fr").unwrap().palabra_clave("tantque"), Some(Palabra::While));
        assert_eq!(incluido("pt").unwrap().palabra_clave("senão"), Some(Palabra::Else));
        assert_eq!(incluido("it").unwrap().palabra_clave("altrimenti"), Some(Palabra::Else));
        assert_eq!(incluido("de").unwrap().palabra_clave("für"), Some(Palabra::Each));
        assert_eq!(incluido("de").unwrap().canonico("ausgeben"), Some("print"));
    }

    #[test]
    fn alias_de_nombres() {
        let es = incluido("es").unwrap();
        assert_eq!(es.canonico("escribir"), Some("print"));
        assert_eq!(es.alias_de("print"), Some("escribir"));
    }

    #[test]
    fn rechaza_idioma_incompleto() {
        let r = Idioma::desde_toml("[language]\ncode = \"x\"\nname = \"X\"\n[keywords]\nuse = \"u\"\n");
        assert!(matches!(r, Err(ErrorIdioma::FaltaPalabra(_))));
    }

    #[test]
    fn rechaza_palabra_repetida() {
        let mut texto = String::from("[language]\ncode = \"x\"\nname = \"X\"\n[keywords]\n");
        for p in Palabra::TODAS {
            texto.push_str(&format!("{} = \"k\"\n", p.clave()));
        }
        assert!(matches!(Idioma::desde_toml(&texto), Err(ErrorIdioma::PalabraRepetida(_))));
    }

    #[test]
    fn lee_directiva() {
        assert_eq!(directiva("\n  #es\nx = 1"), Some(("es", 3)));
        assert_eq!(directiva("x = 1\n#es"), None);
        assert_eq!(directiva("-- hola\n#es"), None);
    }
}
