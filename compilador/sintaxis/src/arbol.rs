use fuente::Tramo;

#[derive(Clone, Debug, PartialEq)]
pub struct Nombre {
    pub texto: String,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modulo {
    pub elementos: Vec<Elemento>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Atributo {
    pub nombre: Nombre,
    pub argumentos: Vec<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Elemento {
    pub clase: ClaseElemento,
    pub publico: bool,
    pub documentacion: Option<String>,
    pub atributos: Vec<Atributo>,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClaseElemento {
    Uso(Uso),
    Funcion(Funcion),
    Tipo(DefTipo),
    Constante(Constante),
    Externo(Externo),
    Prueba(Prueba),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Uso {
    pub ruta: Vec<Nombre>,
    pub seleccion: Option<Vec<(Nombre, Option<Nombre>)>>,
    pub alias: Option<Nombre>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Receptor {
    pub tipo: Nombre,
    pub genericos: Vec<ParamGenerico>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Funcion {
    pub receptor: Option<Receptor>,
    pub nombre: Nombre,
    pub muta: bool,
    pub genericos: Vec<ParamGenerico>,
    pub parametros: Vec<Parametro>,
    pub retorno: Option<ExprTipo>,
    pub cuerpo: Option<Expr>,
    pub variadica: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parametro {
    pub nombre: Nombre,
    pub tipo: ExprTipo,
    pub mutable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParamGenerico {
    pub nombre: Nombre,
    pub cotas: Vec<ExprTipo>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefTipo {
    pub nombre: Nombre,
    pub genericos: Vec<ParamGenerico>,
    pub cuerpo: CuerpoTipo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CuerpoTipo {
    Registro(Vec<Campo>),
    Eleccion(Vec<Variante>),
    Interfaz(Vec<Funcion>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Campo {
    pub nombre: Nombre,
    pub tipo: ExprTipo,
    pub valor: Option<Expr>,
    pub publico: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Variante {
    pub nombre: Nombre,
    pub campos: Vec<Campo>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Constante {
    pub nombre: Nombre,
    pub tipo: Option<ExprTipo>,
    pub valor: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Externo {
    pub biblioteca: Option<String>,
    pub funciones: Vec<(Funcion, Tramo, Vec<Atributo>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prueba {
    pub nombre: String,
    pub cuerpo: Bloque,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ExprTipo {
    pub clase: ClaseTipo,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClaseTipo {
    Nombre(Vec<Nombre>, Vec<ExprTipo>),
    Lista(Box<ExprTipo>),
    Opcional(Box<ExprTipo>),
    Resultado(Box<ExprTipo>, Box<ExprTipo>),
    Funcion(Vec<ExprTipo>, Option<Box<ExprTipo>>),
    Tupla(Vec<ExprTipo>),
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bloque {
    pub instrucciones: Vec<Instr>,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Instr {
    pub clase: ClaseInstr,
    pub tramo: Tramo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpBinario {
    Suma,
    Resta,
    Producto,
    Division,
    Resto,
    Igual,
    Distinto,
    Menor,
    MenorIgual,
    Mayor,
    MayorIgual,
    Y,
    O,
    YBits,
    OBits,
    OExclusivo,
    DesplazarIzq,
    DesplazarDer,
}

impl OpBinario {
    pub fn simbolo(self) -> &'static str {
        match self {
            OpBinario::Suma => "+",
            OpBinario::Resta => "-",
            OpBinario::Producto => "*",
            OpBinario::Division => "/",
            OpBinario::Resto => "%",
            OpBinario::Igual => "==",
            OpBinario::Distinto => "!=",
            OpBinario::Menor => "<",
            OpBinario::MenorIgual => "<=",
            OpBinario::Mayor => ">",
            OpBinario::MayorIgual => ">=",
            OpBinario::Y => "&&",
            OpBinario::O => "||",
            OpBinario::YBits => "&",
            OpBinario::OBits => "|",
            OpBinario::OExclusivo => "^",
            OpBinario::DesplazarIzq => "<<",
            OpBinario::DesplazarDer => ">>",
        }
    }

    pub fn es_comparacion(self) -> bool {
        matches!(
            self,
            OpBinario::Igual
                | OpBinario::Distinto
                | OpBinario::Menor
                | OpBinario::MenorIgual
                | OpBinario::Mayor
                | OpBinario::MayorIgual
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpUnario {
    Negativo,
    No,
    NoBits,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClaseInstr {
    Declaracion { mutable: bool, nombre: Nombre, tipo: Option<ExprTipo>, valor: Expr },
    Asignacion { destino: Expr, operador: Option<OpBinario>, valor: Expr },
    Expresion(Expr),
    Cada { indice: Option<Nombre>, variable: Nombre, iterable: Expr, cuerpo: Bloque },
    Mientras { condicion: Expr, cuerpo: Bloque },
    Repetir { cuerpo: Bloque },
    Salir,
    Siguiente,
    Devolver(Option<Expr>),
    Fallar(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub clase: ClaseExpr,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ParteTexto {
    Literal(String),
    Expresion(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Argumento {
    pub nombre: Option<Nombre>,
    pub valor: Expr,
    pub mutable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Brazo {
    pub patron: Patron,
    pub guarda: Option<Expr>,
    pub cuerpo: Expr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Patron {
    pub clase: ClasePatron,
    pub tramo: Tramo,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClasePatron {
    Comodin,
    Nombre(Nombre),
    Variante(Vec<Nombre>, Vec<Patron>),
    Literal(Box<Expr>),
    Rango(Box<Expr>, Box<Expr>, bool),
    Nada,
    Alternativas(Vec<Patron>),
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParamCierre {
    pub nombre: Nombre,
    pub tipo: Option<ExprTipo>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ClaseExpr {
    Entero(u64),
    Decimal(f64),
    Texto(String),
    Caracter(char),
    Logico(bool),
    Nada,
    Interpolacion(Vec<ParteTexto>),
    Nombre(Nombre),
    Yo,
    Miembro(Box<Expr>, Nombre),
    MiembroImplicito(Nombre),
    Llamada {
        funcion: Box<Expr>,
        argumentos: Vec<Argumento>,
        muta: bool,
    },
    Indice(Box<Expr>, Box<Expr>),
    /// `Nombre[T, U]` seguido de una llamada: argumentos de tipo explícitos.
    ConTipos(Box<Expr>, Vec<ExprTipo>),
    Unario(OpUnario, Box<Expr>),
    Binario(OpBinario, Box<Expr>, Box<Expr>),
    Rango {
        desde: Box<Expr>,
        hasta: Box<Expr>,
        inclusivo: bool,
    },
    Conversion(Box<Expr>, ExprTipo),
    Propagar(Box<Expr>),
    Alternativa(Box<Expr>, Box<Expr>),
    Lista(Vec<Expr>),
    Tupla(Vec<Expr>),
    Si {
        condicion: Box<Expr>,
        entonces: Bloque,
        sino: Option<Box<Expr>>,
    },
    Segun {
        valor: Box<Expr>,
        brazos: Vec<Brazo>,
    },
    Bloque(Bloque),
    Inseguro(Bloque),
    Cierre {
        parametros: Vec<ParamCierre>,
        retorno: Option<ExprTipo>,
        cuerpo: Box<Expr>,
    },
    Error,
}
