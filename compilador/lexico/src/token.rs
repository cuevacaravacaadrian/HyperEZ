use fuente::Tramo;
use idiomas::{Idioma, Palabra};

#[derive(Clone, Debug, PartialEq)]
pub enum Clase {
    Identificador(String),
    Palabra(Palabra),
    Entero(u64),
    Decimal(f64),
    Caracter(char),
    Texto(String),
    TextoInicio(String),
    TextoMedio(String),
    TextoFin(String),
    AbreParentesis,
    CierraParentesis,
    AbreCorchete,
    CierraCorchete,
    AbreLlave,
    CierraLlave,
    Coma,
    PuntoYComa,
    DosPuntos,
    Punto,
    Rango,
    RangoAbierto,
    Flecha,
    FlechaDoble,
    Igual,
    IgualIgual,
    Distinto,
    Menor,
    MenorIgual,
    Mayor,
    MayorIgual,
    Mas,
    Menos,
    Por,
    Entre,
    Resto,
    MasIgual,
    MenosIgual,
    PorIgual,
    EntreIgual,
    RestoIgual,
    YBitsIgual,
    OBitsIgual,
    OExclusivoIgual,
    DesplazarIzqIgual,
    DesplazarDerIgual,
    YBits,
    Barra,
    OExclusivo,
    Virgulilla,
    DesplazarIzq,
    DesplazarDer,
    Y,
    O,
    Exclamacion,
    Interrogacion,
    Arroba,
    NuevaLinea,
    Error,
    Fin,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub clase: Clase,
    pub tramo: Tramo,
}

impl Clase {
    /// Indica si un salto de línea tras este token termina la instrucción.
    pub fn puede_terminar(&self) -> bool {
        matches!(
            self,
            Clase::Identificador(_)
                | Clase::Entero(_)
                | Clase::Decimal(_)
                | Clase::Caracter(_)
                | Clase::Texto(_)
                | Clase::TextoFin(_)
                | Clase::CierraParentesis
                | Clase::CierraCorchete
                | Clase::CierraLlave
                | Clase::Interrogacion
                | Clase::Error
                | Clase::Palabra(
                    Palabra::True
                        | Palabra::False
                        | Palabra::None
                        | Palabra::SelfValue
                        | Palabra::Break
                        | Palabra::Next
                        | Palabra::Return
                )
        )
    }

    /// Descripción del token para los mensajes de error, en el idioma del archivo.
    pub fn describir(&self, idioma: &Idioma) -> String {
        match self {
            Clase::Identificador(n) => format!("`{n}`"),
            Clase::Palabra(p) => format!("`{}`", idioma.escribir(*p)),
            Clase::Entero(v) => format!("`{v}`"),
            Clase::Decimal(v) => format!("`{v}`"),
            Clase::Caracter(c) => format!("`'{c}'`"),
            Clase::Texto(_) | Clase::TextoInicio(_) | Clase::TextoMedio(_) | Clase::TextoFin(_) => "\"…\"".into(),
            Clase::NuevaLinea => fuente::Plantillas::palabra(idioma, "salto_linea").into(),
            Clase::Fin => fuente::Plantillas::palabra(idioma, "fin_archivo").into(),
            Clase::Error => "?".into(),
            otro => format!("`{}`", otro.simbolo()),
        }
    }

    pub fn simbolo(&self) -> &'static str {
        match self {
            Clase::AbreParentesis => "(",
            Clase::CierraParentesis => ")",
            Clase::AbreCorchete => "[",
            Clase::CierraCorchete => "]",
            Clase::AbreLlave => "{",
            Clase::CierraLlave => "}",
            Clase::Coma => ",",
            Clase::PuntoYComa => ";",
            Clase::DosPuntos => ":",
            Clase::Punto => ".",
            Clase::Rango => "..",
            Clase::RangoAbierto => "..<",
            Clase::Flecha => "->",
            Clase::FlechaDoble => "=>",
            Clase::Igual => "=",
            Clase::IgualIgual => "==",
            Clase::Distinto => "!=",
            Clase::Menor => "<",
            Clase::MenorIgual => "<=",
            Clase::Mayor => ">",
            Clase::MayorIgual => ">=",
            Clase::Mas => "+",
            Clase::Menos => "-",
            Clase::Por => "*",
            Clase::Entre => "/",
            Clase::Resto => "%",
            Clase::MasIgual => "+=",
            Clase::MenosIgual => "-=",
            Clase::PorIgual => "*=",
            Clase::EntreIgual => "/=",
            Clase::RestoIgual => "%=",
            Clase::YBitsIgual => "&=",
            Clase::OBitsIgual => "|=",
            Clase::OExclusivoIgual => "^=",
            Clase::DesplazarIzqIgual => "<<=",
            Clase::DesplazarDerIgual => ">>=",
            Clase::YBits => "&",
            Clase::Barra => "|",
            Clase::OExclusivo => "^",
            Clase::Virgulilla => "~",
            Clase::DesplazarIzq => "<<",
            Clase::DesplazarDer => ">>",
            Clase::Y => "&&",
            Clase::O => "||",
            Clase::Exclamacion => "!",
            Clase::Interrogacion => "?",
            Clase::Arroba => "@",
            _ => "",
        }
    }
}
