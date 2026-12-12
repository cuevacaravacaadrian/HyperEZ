use crate::ir::Nativa;
use crate::tipos::{Entero, Tipo};

/// Funciones nativas visibles en todos los módulos.
pub const GLOBALES: &[(&str, Nativa)] = &[
    ("print", Nativa::Escribir),
    ("write", Nativa::EscribirSinSalto),
    ("assert", Nativa::Afirmar),
    ("panic", Nativa::Detener),
    ("read_line", Nativa::Leer),
    ("arguments", Nativa::Argumentos),
    ("exit", Nativa::Salir),
    ("clock_ns", Nativa::Reloj),
    ("size_of", Nativa::TamanoDe),
    ("null_pointer", Nativa::PunteroNulo),
    ("allocate", Nativa::Reservar),
    ("release", Nativa::Liberar),
    ("text_from_bytes", Nativa::TextoDesdeBytes),
    ("text_from_char", Nativa::TextoDesdeCaracter),
    ("list_with_capacity", Nativa::ListaConCapacidad),
];

/// Firma de una función nativa global, dados los tipos de sus argumentos (y el tipo esperado).
pub fn firma_global(n: Nativa, args: &[Tipo], esperado: Option<&Tipo>) -> Option<(Vec<Option<Tipo>>, Tipo)> {
    Some(match n {
        Nativa::Escribir | Nativa::EscribirSinSalto => (args.iter().map(|_| None).collect(), Tipo::Unidad),
        Nativa::Afirmar if args.len() == 2 => (vec![Some(Tipo::Logico), Some(Tipo::Texto)], Tipo::Unidad),
        Nativa::Afirmar => (vec![Some(Tipo::Logico)], Tipo::Unidad),
        Nativa::Detener => (vec![Some(Tipo::Texto)], Tipo::Nunca),
        Nativa::Leer => (vec![], Tipo::Opcional(Box::new(Tipo::Texto))),
        Nativa::Argumentos => (vec![], Tipo::Lista(Box::new(Tipo::Texto))),
        Nativa::Salir => (vec![Some(Tipo::Entero(Entero::I32))], Tipo::Nunca),
        Nativa::Reloj => (vec![], Tipo::INT),
        Nativa::TamanoDe => (vec![None], Tipo::INT),
        Nativa::PunteroNulo => {
            let t = match esperado {
                Some(Tipo::Puntero(t)) => (**t).clone(),
                _ => Tipo::Entero(Entero::U8),
            };
            (vec![], Tipo::Puntero(Box::new(t)))
        }
        Nativa::Reservar => {
            let t = match esperado {
                Some(Tipo::Puntero(t)) => (**t).clone(),
                _ => Tipo::Entero(Entero::U8),
            };
            (vec![Some(Tipo::INT)], Tipo::Puntero(Box::new(t)))
        }
        Nativa::Liberar => (vec![None], Tipo::Unidad),
        Nativa::TextoDesdeBytes => (vec![Some(Tipo::Lista(Box::new(Tipo::Entero(Entero::U8))))], Tipo::Texto),
        Nativa::TextoDesdeCaracter => (vec![Some(Tipo::Caracter)], Tipo::Texto),
        Nativa::ListaConCapacidad => {
            let t = match esperado {
                Some(Tipo::Lista(t)) => (**t).clone(),
                _ => return None,
            };
            (vec![Some(Tipo::INT)], Tipo::Lista(Box::new(t)))
        }
        _ => return None,
    })
}

/// Métodos nativos de los tipos incorporados: (nombre, nativa, muta).
pub fn metodo(receptor: &Tipo, nombre: &str) -> Option<(Nativa, bool, Vec<Tipo>, Tipo)> {
    let u8_ = Tipo::Entero(Entero::U8);
    Some(match (receptor, nombre) {
        (Tipo::Lista(_), "len") => (Nativa::Largo, false, vec![], Tipo::INT),
        (Tipo::Lista(t), "push") => (Nativa::Agregar, true, vec![(**t).clone()], Tipo::Unidad),
        (Tipo::Lista(t), "pop") => (Nativa::Quitar, true, vec![], Tipo::Opcional(t.clone())),
        (Tipo::Lista(t), "insert") => (Nativa::Insertar, true, vec![Tipo::INT, (**t).clone()], Tipo::Unidad),
        (Tipo::Lista(t), "remove") => (Nativa::Eliminar, true, vec![Tipo::INT], (**t).clone()),
        (Tipo::Lista(_), "clear") => (Nativa::Vaciar, true, vec![], Tipo::Unidad),
        (Tipo::Lista(t), "pointer") => (Nativa::PunteroDeLista, false, vec![], Tipo::Puntero(t.clone())),
        (Tipo::Texto, "len") => (Nativa::TextoLargo, false, vec![], Tipo::INT),
        (Tipo::Texto, "byte") => (Nativa::TextoByte, false, vec![Tipo::INT], u8_),
        (Tipo::Texto, "slice") => (Nativa::TextoSubtexto, false, vec![Tipo::INT, Tipo::INT], Tipo::Texto),
        (Tipo::Texto, "compare") => (Nativa::TextoComparar, false, vec![Tipo::Texto], Tipo::INT),
        (Tipo::Texto, "bytes") => (Nativa::TextoBytes, false, vec![], Tipo::Lista(Box::new(u8_))),
        (Tipo::Texto, "chars") => (Nativa::TextoCaracteres, false, vec![], Tipo::Lista(Box::new(Tipo::Caracter))),
        (Tipo::Texto, "pointer") => (Nativa::PunteroDeTexto, false, vec![], Tipo::Puntero(Box::new(u8_))),
        (Tipo::Texto, "to_int") => (Nativa::TextoAEntero, false, vec![], Tipo::Opcional(Box::new(Tipo::INT))),
        (Tipo::Texto, "to_float") => (Nativa::TextoADecimal, false, vec![], Tipo::Opcional(Box::new(Tipo::F64))),
        (Tipo::Puntero(t), "offset") => (Nativa::PunteroDesplazar, false, vec![Tipo::INT], Tipo::Puntero(t.clone())),
        (Tipo::Puntero(t), "read") => (Nativa::PunteroLeer, false, vec![], (**t).clone()),
        (Tipo::Puntero(t), "write") => (Nativa::PunteroEscribir, false, vec![(**t).clone()], Tipo::Unidad),
        (Tipo::Puntero(_), "is_null") => (Nativa::PunteroEsNulo, false, vec![], Tipo::Logico),
        (Tipo::Puntero(_), "address") => (Nativa::PunteroAEntero, false, vec![], Tipo::INT),
        (t @ Tipo::Entero(_), "wrapping_add") => (Nativa::SumaEnvolvente, false, vec![t.clone()], t.clone()),
        (t @ Tipo::Entero(_), "wrapping_sub") => (Nativa::RestaEnvolvente, false, vec![t.clone()], t.clone()),
        (t @ Tipo::Entero(_), "wrapping_mul") => (Nativa::ProductoEnvolvente, false, vec![t.clone()], t.clone()),
        (t, "to_text") if !t.es_error() => (Nativa::ATexto, false, vec![], Tipo::Texto),
        (t, "debug") if !t.es_error() => (Nativa::Depurar, false, vec![], Tipo::Texto),
        (t, "hash") if !t.es_error() && !matches!(t, Tipo::Funcion(..)) => (Nativa::Hash, false, vec![], Tipo::INT),
        _ => return None,
    })
}

const NOMBRES_METODOS: &[&str] = &[
    "len",
    "push",
    "pop",
    "insert",
    "remove",
    "clear",
    "pointer",
    "byte",
    "slice",
    "compare",
    "bytes",
    "chars",
    "to_int",
    "to_float",
    "offset",
    "read",
    "write",
    "is_null",
    "address",
    "wrapping_add",
    "wrapping_sub",
    "wrapping_mul",
    "to_text",
    "debug",
    "hash",
];

/// Métodos nativos disponibles para un tipo: (nombre, muta, parámetros, retorno).
pub fn metodos_nativos(t: &Tipo) -> Vec<(&'static str, bool, Vec<Tipo>, Tipo)> {
    NOMBRES_METODOS
        .iter()
        .filter_map(|n| metodo(t, n).filter(|m| !es_insegura(m.0)).map(|(_, muta, p, r)| (*n, muta, p, r)))
        .collect()
}

/// Indica si una operación nativa solo puede usarse dentro de `unsafe`.
pub fn es_insegura(n: Nativa) -> bool {
    matches!(
        n,
        Nativa::PunteroDesplazar
            | Nativa::PunteroLeer
            | Nativa::PunteroEscribir
            | Nativa::Reservar
            | Nativa::Liberar
            | Nativa::PunteroDeLista
            | Nativa::PunteroDeTexto
    )
}
