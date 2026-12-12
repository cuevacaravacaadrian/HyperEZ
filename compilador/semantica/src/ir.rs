//! Representación intermedia tipada: el resultado del análisis semántico.

use crate::tipos::{IdInterfaz, IdTipo, Tipo};
use fuente::Tramo;
use sintaxis::{OpBinario, OpUnario};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdFuncion(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdLocal(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdGlobal(pub u32);

#[derive(Clone, Debug)]
pub struct Local {
    pub nombre: String,
    pub tipo: Tipo,
    pub mutable: bool,
    pub tramo: Tramo,
    pub referencia: bool,
}

#[derive(Clone, Debug)]
pub struct Bloque {
    pub instrucciones: Vec<Instr>,
    pub valor: Option<Box<Expr>>,
    pub tipo: Tipo,
    pub tramo: Tramo,
}

#[derive(Clone, Debug)]
pub enum Iterable {
    Rango { desde: Expr, hasta: Expr, inclusivo: bool },
    Lista(Expr),
    Texto(Expr),
}

#[derive(Clone, Debug)]
pub enum Instr {
    Declarar { local: IdLocal, valor: Expr },
    Asignar { destino: Lugar, valor: Expr },
    Expresion(Expr),
    Cada { local: IdLocal, indice: Option<IdLocal>, iterable: Iterable, cuerpo: Bloque },
    Mientras { condicion: Expr, cuerpo: Bloque },
    MientrasHay { local: IdLocal, valor: Expr, cuerpo: Bloque },
    Repetir { cuerpo: Bloque },
    Salir(Tramo),
    Siguiente(Tramo),
    Devolver(Option<Expr>, Tramo),
}

#[derive(Clone, Debug)]
pub struct Lugar {
    pub clase: ClaseLugar,
    pub tipo: Tipo,
    pub tramo: Tramo,
}

#[derive(Clone, Debug)]
pub enum ClaseLugar {
    Local(IdLocal),
    Global(IdGlobal),
    Campo(Box<Lugar>, u32),
    Indice(Box<Lugar>, Box<Expr>),
    Desreferencia(Box<Expr>),
}

#[derive(Clone, Debug)]
pub struct Argumento {
    pub valor: Expr,
    pub mutable: Option<Lugar>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nativa {
    Escribir,
    EscribirSinSalto,
    Afirmar,
    Detener,
    Largo,
    Agregar,
    Quitar,
    Insertar,
    Eliminar,
    Vaciar,
    ListaConCapacidad,
    TextoLargo,
    TextoComparar,
    TextoSubtexto,
    TextoByte,
    TextoDesdeBytes,
    TextoBytes,
    TextoCaracteres,
    TextoDesdeCaracter,
    Leer,
    Argumentos,
    Salir,
    Reloj,
    TamanoDe,
    PunteroNulo,
    PunteroDesplazar,
    PunteroLeer,
    PunteroEscribir,
    PunteroDeTexto,
    PunteroDeLista,
    PunteroEsNulo,
    PunteroAEntero,
    Reservar,
    Liberar,
    DecimalATexto,
    EnteroATexto,
    ATexto,
    SumaEnvolvente,
    RestaEnvolvente,
    ProductoEnvolvente,
    Depurar,
    Hash,
    TextoAEntero,
    TextoADecimal,
}

#[derive(Clone, Debug)]
pub struct Brazo {
    pub patron: Patron,
    pub guarda: Option<Expr>,
    pub cuerpo: Expr,
}

#[derive(Clone, Debug)]
pub enum Patron {
    Comodin,
    Enlace(IdLocal),
    Literal(Expr),
    Rango(Expr, Expr, bool),
    Variante { variante: u32, campos: Vec<Patron> },
    Nada,
    Algo(Box<Patron>),
    Bien(Box<Patron>),
    Mal(Box<Patron>),
    Alternativas(Vec<Patron>),
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub clase: ClaseExpr,
    pub tipo: Tipo,
    pub tramo: Tramo,
}

#[derive(Clone, Debug)]
pub enum ClaseExpr {
    Entero(i128),
    Decimal(f64),
    Logico(bool),
    Caracter(char),
    Texto(String),
    Unidad,
    Nada,
    Local(IdLocal),
    Global(IdGlobal),
    Funcion { funcion: IdFuncion, genericos: Vec<Tipo> },
    Llamada { funcion: IdFuncion, genericos: Vec<Tipo>, argumentos: Vec<Argumento> },
    LlamadaInterfaz { interfaz: IdInterfaz, metodo: String, argumentos: Vec<Argumento> },
    LlamadaValor { funcion: Box<Expr>, argumentos: Vec<Argumento> },
    LlamadaNativa { nativa: Nativa, argumentos: Vec<Argumento> },
    Campo(Box<Expr>, u32),
    Construir(Vec<Expr>),
    Variante { variante: u32, campos: Vec<Expr> },
    Tupla(Vec<Expr>),
    Lista(Vec<Expr>),
    Indice(Box<Expr>, Box<Expr>),
    Binario(OpBinario, Box<Expr>, Box<Expr>),
    Unario(OpUnario, Box<Expr>),
    Conversion(Box<Expr>),
    Envolver(Box<Expr>),
    EnvolverBien(Box<Expr>),
    EnvolverMal(Box<Expr>),
    Propagar(Box<Expr>),
    Alternativa(Box<Expr>, Box<Expr>),
    ATexto(Box<Expr>),
    Interpolacion(Vec<Expr>),
    Si { condicion: Box<Expr>, entonces: Bloque, sino: Option<Box<Expr>> },
    SiHay { local: IdLocal, valor: Box<Expr>, entonces: Bloque, sino: Option<Box<Expr>> },
    Segun { valor: Box<Expr>, brazos: Vec<Brazo> },
    Bloque(Bloque),
    Cierre { funcion: IdFuncion, capturas: Vec<IdLocal> },
    Lugar(Box<Lugar>),
    Error,
}

impl Expr {
    pub fn error(tramo: Tramo) -> Expr {
        Expr { clase: ClaseExpr::Error, tipo: Tipo::Error, tramo }
    }
}

#[derive(Clone, Debug)]
pub struct Funcion {
    pub nombre: String,
    pub modulo: String,
    pub genericos: Vec<(String, Vec<IdInterfaz>)>,
    pub parametros: Vec<IdLocal>,
    pub locales: Vec<Local>,
    pub retorno: Tipo,
    pub cuerpo: Option<Bloque>,
    pub externo: Option<Externo>,
    pub receptor: Option<Tipo>,
    pub muta: bool,
    pub publica: bool,
    pub tramo: Tramo,
    pub capturas: Vec<Tipo>,
    pub es_cierre: bool,
    pub documentacion: Option<String>,
    pub prueba: Option<String>,
}

/// A qué se refiere un nombre del código fuente (para el servidor de lenguaje).
#[derive(Clone, Debug)]
pub enum Referido {
    Local { nombre: String, mutable: bool },
    Global(IdGlobal),
    Funcion(IdFuncion),
    Tipo(IdTipo),
    Interfaz(IdInterfaz),
    Campo { nombre: String },
    Modulo(String),
}

/// Un uso de un nombre: dónde aparece, a qué se refiere y su tipo.
#[derive(Clone, Debug)]
pub struct Referencia {
    pub uso: Tramo,
    pub definicion: Option<Tramo>,
    pub tipo: Tipo,
    pub referido: Referido,
}

#[derive(Clone, Debug)]
pub struct Externo {
    pub simbolo: String,
    pub biblioteca: Option<String>,
    pub variadica: bool,
}

#[derive(Clone, Debug)]
pub struct Campo {
    pub nombre: String,
    pub tipo: Tipo,
    pub valor: Option<sintaxis::Expr>,
    pub tramo: Tramo,
    pub publico: bool,
}

#[derive(Clone, Debug)]
pub struct Variante {
    pub nombre: String,
    pub campos: Vec<Campo>,
    pub tramo: Tramo,
}

#[derive(Clone, Debug)]
pub enum FormaTipo {
    Registro(Vec<Campo>),
    Eleccion(Vec<Variante>),
}

#[derive(Clone, Debug)]
pub struct DefTipo {
    pub nombre: String,
    pub modulo: String,
    pub genericos: Vec<String>,
    pub forma: FormaTipo,
    pub publico: bool,
    pub tramo: Tramo,
    pub documentacion: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Firma {
    pub nombre: String,
    pub parametros: Vec<(String, Tipo, bool)>,
    pub retorno: Tipo,
    pub muta: bool,
}

#[derive(Clone, Debug)]
pub struct DefInterfaz {
    pub nombre: String,
    pub modulo: String,
    pub metodos: Vec<Firma>,
    pub tramo: Tramo,
    pub nativa: Option<InterfazNativa>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterfazNativa {
    Igualable,
    Ordenable,
    Numerica,
}

#[derive(Clone, Debug)]
pub struct Global {
    pub nombre: String,
    pub modulo: String,
    pub tipo: Tipo,
    pub valor: Expr,
    pub tramo: Tramo,
}
