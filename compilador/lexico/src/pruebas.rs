use super::*;

fn clases(texto: &str, idioma: &str) -> Vec<Clase> {
    let l = analizar(texto, IdArchivo(0), idiomas::incluido(idioma).unwrap(), 0);
    assert!(l.diagnosticos.is_empty(), "{:?}", l.diagnosticos);
    l.tokens.into_iter().map(|t| t.clase).collect()
}

fn codigos(texto: &str) -> Vec<&'static str> {
    let l = analizar(texto, IdArchivo(0), idiomas::ingles(), 0);
    l.diagnosticos.iter().map(|d| d.codigo).collect()
}

fn id(s: &str) -> Clase {
    Clase::Identificador(s.into())
}

#[test]
fn palabras_por_idioma() {
    assert_eq!(
        clases("each x in xs", "en"),
        vec![
            Clase::Palabra(Palabra::Each),
            id("x"),
            Clase::Palabra(Palabra::In),
            id("xs"),
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("cada x en xs", "es"),
        vec![
            Clase::Palabra(Palabra::Each),
            id("x"),
            Clase::Palabra(Palabra::In),
            id("xs"),
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("each", "es"),
        vec![id("each"), Clase::NuevaLinea, Clase::Fin]
    );
}

#[test]
fn palabra_tras_punto_es_nombre() {
    assert_eq!(
        clases("p.cada", "es"),
        vec![
            id("p"),
            Clase::Punto,
            id("cada"),
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("`cada`", "es"),
        vec![id("cada"), Clase::NuevaLinea, Clase::Fin]
    );
}

#[test]
fn numeros() {
    assert_eq!(
        clases("1_000 0xFF 0b101 0o17 2.5 1e3 3.0e-2", "en")[..7],
        [
            Clase::Entero(1000),
            Clase::Entero(255),
            Clase::Entero(5),
            Clase::Entero(15),
            Clase::Decimal(2.5),
            Clase::Decimal(1000.0),
            Clase::Decimal(0.03)
        ]
    );
    assert_eq!(
        clases("1..10", "en")[..3],
        [Clase::Entero(1), Clase::Rango, Clase::Entero(10)]
    );
    assert_eq!(
        clases("0..<n", "en")[..3],
        [Clase::Entero(0), Clase::RangoAbierto, id("n")]
    );
    assert_eq!(codigos("12abc"), vec!["E0104"]);
    assert_eq!(codigos("99999999999999999999999"), vec!["E0104"]);
}

#[test]
fn textos_e_interpolacion() {
    assert_eq!(
        clases(r#""a\n\{b\}""#, "en")[0],
        Clase::Texto("a\n{b}".into())
    );
    assert_eq!(
        clases(r#""Hola {nombre}, tienes {años + 1} años""#, "es")[..8],
        [
            Clase::TextoInicio("Hola ".into()),
            id("nombre"),
            Clase::TextoMedio(", tienes ".into()),
            id("años"),
            Clase::Mas,
            Clase::Entero(1),
            Clase::TextoFin(" años".into()),
            Clase::NuevaLinea
        ]
    );
    assert_eq!(
        clases(r#""{f({a: 1})}""#, "en")[..9],
        [
            Clase::TextoInicio("".into()),
            id("f"),
            Clase::AbreParentesis,
            Clase::AbreLlave,
            id("a"),
            Clase::DosPuntos,
            Clase::Entero(1),
            Clase::CierraLlave,
            Clase::CierraParentesis
        ]
    );
    assert_eq!(codigos("\"abc"), vec!["E0102"]);
    assert_eq!(codigos("\"a\\q\""), vec!["E0103"]);
    assert_eq!(clases("\"\\u{1F600}\"", "en")[0], Clase::Texto("😀".into()));
}

#[test]
fn caracteres() {
    assert_eq!(
        clases("'a' '\\n' 'ñ'", "en")[..3],
        [
            Clase::Caracter('a'),
            Clase::Caracter('\n'),
            Clase::Caracter('ñ')
        ]
    );
    assert_eq!(codigos("''"), vec!["E0105"]);
    assert_eq!(codigos("'ab'"), vec!["E0105"]);
}

#[test]
fn saltos_de_linea() {
    assert_eq!(
        clases("x = 1\n\n\ny = (2\n+ 3)\n", "en"),
        vec![
            id("x"),
            Clase::Igual,
            Clase::Entero(1),
            Clase::NuevaLinea,
            id("y"),
            Clase::Igual,
            Clase::AbreParentesis,
            Clase::Entero(2),
            Clase::Mas,
            Clase::Entero(3),
            Clase::CierraParentesis,
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("a = b +\n c", "en"),
        vec![
            id("a"),
            Clase::Igual,
            id("b"),
            Clase::Mas,
            id("c"),
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("xs\n  .len()", "en"),
        vec![
            id("xs"),
            Clase::Punto,
            id("len"),
            Clase::AbreParentesis,
            Clase::CierraParentesis,
            Clase::NuevaLinea,
            Clase::Fin
        ]
    );
    assert_eq!(
        clases("}\nsino {", "es"),
        vec![
            Clase::CierraLlave,
            Clase::Palabra(Palabra::Else),
            Clase::AbreLlave,
            Clase::Fin
        ]
    );
}

#[test]
fn comentarios_y_documentacion() {
    let l = analizar(
        "--- Suma dos números.\nsuma -- nada\n---- regla\n",
        IdArchivo(0),
        idiomas::ingles(),
        0,
    );
    assert_eq!(l.documentacion.len(), 1);
    assert_eq!(l.documentacion[0].1, "Suma dos números.");
    assert_eq!(l.comentarios.len(), 2);
    assert_eq!(l.tokens.len(), 3);
}

#[test]
fn simbolos() {
    assert_eq!(
        clases("-> => == != <= >= << >> && || += ? ! ~ ^ & | @", "en")[..18],
        [
            Clase::Flecha,
            Clase::FlechaDoble,
            Clase::IgualIgual,
            Clase::Distinto,
            Clase::MenorIgual,
            Clase::MayorIgual,
            Clase::DesplazarIzq,
            Clase::DesplazarDer,
            Clase::Y,
            Clase::O,
            Clase::MasIgual,
            Clase::Interrogacion,
            Clase::Exclamacion,
            Clase::Virgulilla,
            Clase::OExclusivo,
            Clase::YBits,
            Clase::Barra,
            Clase::Arroba
        ]
    );
    assert_eq!(codigos("x $ y"), vec!["E0101"]);
}

#[test]
fn identificadores_unicode() {
    assert_eq!(
        clases("año π_2 日本", "es")[..3],
        [id("año"), id("π_2"), id("日本")]
    );
}

#[test]
fn interpolacion_sin_cerrar() {
    assert!(codigos("\"a {b").contains(&"E0107"));
}
