use super::*;

fn analizar(texto: &str) -> Analisis {
    analizar_archivo(texto, IdArchivo(0), idiomas::ingles())
}

fn sin_errores(texto: &str) -> Modulo {
    let a = analizar(texto);
    assert!(a.diagnosticos.is_empty(), "{:#?}", a.diagnosticos);
    a.modulo
}

fn codigos(texto: &str) -> Vec<&'static str> {
    analizar(texto).diagnosticos.iter().map(|d| d.codigo).collect()
}

fn cuerpo_de(m: &Modulo, i: usize) -> &Bloque {
    match &m.elementos[i].clase {
        ClaseElemento::Funcion(Funcion { cuerpo: Some(Expr { clase: ClaseExpr::Bloque(b), .. }), .. }) => b,
        otro => panic!("no es una función con bloque: {otro:?}"),
    }
}

#[test]
fn programa_completo_en_ingles() {
    let m = sin_errores(
        r#"
use std.math
use std.collections.{Map, Set as Conjunto}

--- A point in the plane.
Point {
    x: F64
    y: F64 = 0.0
}

Shape {
    | circle(radius: F64)
    | rect(F64, F64)
    | empty
}

Drawable {
    draw(scale: F64) -> Text
}

PI = 3.14159
LIMIT: Int = 10

Point.length() -> F64 = math.sqrt(self.x * self.x + self.y * self.y)

Point.move!(dx: F64, dy: F64) {
    self.x += dx
    self.y += dy
}

area(s: Shape) -> F64 {
    when s {
        circle(r) => PI * r * r
        rect(w, h) => w * h
        else => 0.0
    }
}

max[T: Ordered](a: T, b: T) -> T = if a > b { a } else { b }

parse(text: Text) -> Int ! ParseError {
    if text.len() == 0 {
        fail ParseError.empty
    }
    return 0
}

main() {
    var total = 0.0
    shapes = [Shape.circle(1.0), .rect(2.0, 3.0)]
    each s in shapes {
        total += area(s)
    }
    each i, s in shapes {
        print("{i}: {area(s)}")
    }
    var p = Point(x: 1.0, y: 2.0)
    p.move!(1.0, 1.0)
    n = parse("12") else 0
    double = (x: Int) => x * 2
    while total > 0.0 && n < 10 {
        total -= 1.0
    }
    loop {
        break
    }
    print("Total: {total}")
}

test "area of a circle" {
    assert(area(.circle(1.0)) > 3.0)
}

extern "c" {
    @name("puts")
    put_text(s: Ptr[U8]) -> I32
    printf(format: Ptr[U8], ...) -> I32
}
"#,
    );
    assert_eq!(m.elementos.len(), 15);
    match &m.elementos[2] {
        Elemento {
            clase: ClaseElemento::Tipo(DefTipo { cuerpo: CuerpoTipo::Registro(c), .. }), documentacion, ..
        } => {
            assert_eq!(c.len(), 2);
            assert_eq!(documentacion.as_deref(), Some("A point in the plane."));
        }
        otro => panic!("{otro:?}"),
    }
    match &m.elementos[3].clase {
        ClaseElemento::Tipo(DefTipo { cuerpo: CuerpoTipo::Eleccion(v), .. }) => {
            assert_eq!(v.len(), 3);
            assert_eq!(v[1].campos[0].nombre.texto, "0");
        }
        otro => panic!("{otro:?}"),
    }
    assert!(matches!(&m.elementos[4].clase, ClaseElemento::Tipo(DefTipo { cuerpo: CuerpoTipo::Interfaz(_), .. })));
    match &m.elementos[8].clase {
        ClaseElemento::Funcion(f) => {
            assert!(f.muta);
            assert_eq!(f.receptor.as_ref().map(|r| r.tipo.texto.as_str()), Some("Point"));
        }
        otro => panic!("{otro:?}"),
    }
    match &m.elementos[14].clase {
        ClaseElemento::Externo(e) => {
            assert_eq!(e.funciones.len(), 2);
            assert!(e.funciones[1].0.variadica);
            assert_eq!(e.funciones[0].2[0].nombre.texto, "name");
        }
        otro => panic!("{otro:?}"),
    }
}

#[test]
fn programa_en_espanol() {
    let a = analizar_archivo(
        "#es\nprincipal() {\n    var x = 0\n    cada i en 1..10 {\n        si i % 2 == 0 { x += i } sino { siguiente }\n    }\n    escribir(\"{x}\")\n}\n",
        IdArchivo(0),
        idiomas::ingles(),
    );
    assert!(a.diagnosticos.is_empty(), "{:?}", a.diagnosticos);
    assert_eq!(a.idioma.codigo, "es");
    let b = cuerpo_de(&a.modulo, 0);
    assert_eq!(b.instrucciones.len(), 3);
    assert!(matches!(b.instrucciones[1].clase, ClaseInstr::Cada { .. }));
}

#[test]
fn precedencia() {
    let m = sin_errores("f() = 1 + 2 * 3 - 4\n");
    let ClaseElemento::Funcion(f) = &m.elementos[0].clase else { panic!() };
    let Some(Expr { clase: ClaseExpr::Binario(OpBinario::Resta, izq, _), .. }) = &f.cuerpo else { panic!("{f:?}") };
    let ClaseExpr::Binario(OpBinario::Suma, _, der) = &izq.clase else { panic!() };
    assert!(matches!(der.clase, ClaseExpr::Binario(OpBinario::Producto, ..)));
}

#[test]
fn alternativa_y_propagacion() {
    let m = sin_errores("f() {\n    a = g()? + 1\n    b = h() else 0\n}\n");
    let b = cuerpo_de(&m, 0);
    let ClaseInstr::Asignacion { valor, .. } = &b.instrucciones[1].clase else { panic!() };
    assert!(matches!(valor.clase, ClaseExpr::Alternativa(..)));
}

#[test]
fn errores_sintacticos() {
    assert_eq!(codigos("f() {\n    x = (1 + \n}\n"), vec!["E0202"]);
    assert_eq!(codigos("f() {\n    1 + 2 = 3\n}\n"), vec!["E0206"]);
    assert_eq!(codigos("f() = a < b < c\n"), vec!["E0207"]);
    assert_eq!(codigos("T {\n    x: Int\n    | v\n}\n"), vec!["E0208"]);
    assert_eq!(codigos("123\n"), vec!["E0203"]);
    assert_eq!(codigos("f() {\n    x = 1 y\n}\n"), vec!["E0209"]);
    assert_eq!(codigos("#xx\nf() = 1\n"), vec!["E0106"]);
}

#[test]
fn recupera_tras_error() {
    let a = analizar("f() {\n    x = )\n    y = 2\n}\ng() = 1\n");
    assert_eq!(a.diagnosticos.len(), 1);
    assert_eq!(a.modulo.elementos.len(), 2);
}

#[test]
fn patrones() {
    let m = sin_errores(
        "f(x: Int) -> Text {\n    when x {\n        0 => \"cero\"\n        1 | 2 => \"poco\"\n        3..9 => \"varios\"\n        -1 => \"menos\"\n        n if n > 100 => \"mucho\"\n        _ => \"otro\"\n    }\n}\n",
    );
    let b = cuerpo_de(&m, 0);
    let ClaseInstr::Expresion(Expr { clase: ClaseExpr::Segun { brazos, .. }, .. }) = &b.instrucciones[0].clase else {
        panic!()
    };
    assert_eq!(brazos.len(), 6);
    assert!(matches!(brazos[1].patron.clase, ClasePatron::Alternativas(_)));
    assert!(matches!(brazos[2].patron.clase, ClasePatron::Rango(..)));
    assert!(brazos[4].guarda.is_some());
}

#[test]
fn tipos_compuestos() {
    let m = sin_errores("f(a: [Int], b: Text?, c: (Int, F64) -> Bool) -> Map[Text, [Int]] ! Error = g()\n");
    let ClaseElemento::Funcion(f) = &m.elementos[0].clase else { panic!() };
    assert!(matches!(f.parametros[0].tipo.clase, ClaseTipo::Lista(_)));
    assert!(matches!(f.parametros[1].tipo.clase, ClaseTipo::Opcional(_)));
    assert!(matches!(f.parametros[2].tipo.clase, ClaseTipo::Funcion(..)));
    assert!(matches!(f.retorno.as_ref().unwrap().clase, ClaseTipo::Resultado(..)));
}

#[test]
fn parentesis_sin_cerrar_no_se_traga_el_resto() {
    let a = analizar("main() {\n    a = point(1, 2\n    print(a)\n    b = [1, 2\n    print(b)\n}\n\nother() = 1\n");
    let lineas: Vec<u32> = a.diagnosticos.iter().map(|d| d.tramo.inicio).collect();
    assert_eq!(a.diagnosticos.len(), 2, "{:#?}", a.diagnosticos);
    assert!(lineas[0] < lineas[1]);
    assert_eq!(a.modulo.elementos.len(), 2);
}

#[test]
fn parentesis_en_varias_lineas_sigue_valiendo() {
    sin_errores(
        "main() {\n    total = sum(\n        1,\n        2\n    )\n    xs = [\n        1,\n    2]\n    print(total, xs)\n}\n",
    );
}

#[test]
fn llave_que_falta_se_detecta_en_la_siguiente_declaracion() {
    let a = analizar(
        "first(x: Int) -> Int {\n    if x > 0 {\n        return x\n    x + 1\n}\n\nsecond(y: Int) -> Int = y * 2\n\nPoint { x: Int }\n",
    );
    assert_eq!(codigos_de(&a), vec!["E0201"]);
    assert_eq!(a.modulo.elementos.len(), 3);
}

#[test]
fn cuerpo_sin_sangria_sigue_valiendo() {
    sin_errores("main() {\nx = 1\nprint(x)\n}\n");
}

fn codigos_de(a: &Analisis) -> Vec<&'static str> {
    a.diagnosticos.iter().map(|d| d.codigo).collect()
}
