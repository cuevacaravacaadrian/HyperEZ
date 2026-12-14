use super::*;
use fuente::IdArchivo;

fn analizar_textos(textos: &[(&str, &str)]) -> (Programa, Vec<Diagnostico>) {
    let analisis: Vec<_> = textos
        .iter()
        .enumerate()
        .map(|(i, (_, t))| sintaxis::analizar_archivo(t, IdArchivo(i as u32), idiomas::ingles()))
        .collect();
    for a in &analisis {
        assert!(a.diagnosticos.is_empty(), "errores sintácticos: {:?}", a.diagnosticos);
    }
    let entradas: Vec<ModuloEntrada> = analisis
        .iter()
        .zip(textos)
        .enumerate()
        .map(|(i, (a, (ruta, _)))| ModuloEntrada {
            ruta: ruta.to_string(),
            modulo: &a.modulo,
            idioma: a.idioma,
            archivo: IdArchivo(i as u32),
        })
        .collect();
    analizar(&entradas)
}

fn errores(texto: &str) -> Vec<&'static str> {
    let (_, d) = analizar_textos(&[("main", texto)]);
    d.iter().filter(|d| d.gravedad == fuente::Gravedad::Error).map(|d| d.codigo).collect()
}

fn todos(texto: &str) -> Vec<&'static str> {
    let (_, d) = analizar_textos(&[("main", texto)]);
    d.iter().map(|d| d.codigo).collect()
}

fn valido(texto: &str) -> Programa {
    let (p, d) = analizar_textos(&[("main", texto)]);
    assert!(d.is_empty(), "{d:#?}");
    p
}

#[test]
fn programa_valido() {
    let p = valido(
        r#"
Point {
    x: F64
    y: F64 = 0.0
}

Shape {
    | circle(radius: F64)
    | rect(w: F64, h: F64)
    | empty
}

PI = 1.5
TWO_PI = PI * 2.0

Point.length() -> F64 = self.x * self.x + self.y * self.y

Point.move!(dx: F64) {
    self.x += dx
}

area(s: Shape) -> F64 {
    when s {
        circle(r) => PI * r * r
        rect(w, h) => w * h
        empty => 0.0
    }
}

biggest[T: Comparable](a: T, b: T) -> T = if a > b { a } else { b }

parse(t: Text) -> Int ! Text {
    if t.len() == 0 {
        fail "empty"
    }
    return 42
}

use_parse() -> Int ! Text {
    n = parse("1")?
    return n + 1
}

find(xs: [Int], v: Int) -> Int? {
    each i, x in xs {
        if x == v {
            return i
        }
    }
    none
}

main() {
    var total = 0.0
    shapes = [Shape.circle(1.0), .rect(w: 2.0, h: 3.0), .empty]
    each s in shapes {
        total += area(s)
    }
    var p = Point(x: 1.0)
    p.move!(2.0)
    var xs = [3, 1, 2]
    xs.push!(4)
    m = biggest(3, 7)
    f = biggest(1.5, 0.5)
    k = find(xs, 2) else -1
    double = (x: Int) => x * 2
    each i in 0..<10 {
        if i % 2 == 0 { next }
    }
    print("total {total} {p.length()} {m} {f} {k} {double(4)} {TWO_PI}")
    print(use_parse() else 0)
}
"#,
    );
    assert!(p.principal.is_some());
    assert_eq!(p.globales.len(), 2);
    assert!(matches!(p.globales[1].valor.clase, ClaseExpr::Decimal(v) if (v - 3.0).abs() < 1e-9));
}

#[test]
fn errores_de_nombres() {
    assert_eq!(errores("main() {\n    print(x)\n}\n"), vec!["E0301"]);
    assert_eq!(errores("f() = 1\nf() = 2\n"), vec!["E0302"]);
    assert_eq!(errores("use no.existe\n"), vec!["E0303"]);
    assert_eq!(errores("T { a: Int }\nmain() {\n    t = T(a: 1)\n    print(t.b)\n}\n"), vec!["E0307"]);
}

#[test]
fn errores_de_tipos() {
    assert_eq!(errores("main() {\n    x: Int = \"hola\"\n    print(x)\n}\n"), vec!["E0401"]);
    assert_eq!(errores("f(a: Int) = a\nmain() {\n    print(f(1, 2))\n}\n"), vec!["E0402"]);
    assert_eq!(errores("main() {\n    print(1 + \"a\")\n}\n"), vec!["E0404"]);
    assert_eq!(errores("main() {\n    if 1 { print(1) }\n}\n"), vec!["E0408"]);
    assert_eq!(errores("f() -> Int {\n    print(1)\n}\n"), vec!["E0412"]);
    assert_eq!(errores("main() {\n    x: U8 = 300\n    print(x)\n}\n"), vec!["E0417"]);
    assert_eq!(errores("f() -> Int {\n    fail 1\n}\n"), vec!["E0411"]);
    assert_eq!(errores("main() {\n    x = []\n    print(x)\n}\n"), vec!["E0405"]);
}

#[test]
fn exhaustividad() {
    let base = "C {\n    | a\n    | b(Int)\n}\n";
    assert_eq!(
        errores(&format!("{base}f(c: C) -> Int {{\n    when c {{\n        a => 1\n    }}\n}}\n")),
        vec!["E0414"]
    );
    assert!(
        errores(&format!("{base}f(c: C) -> Int {{\n    when c {{\n        a => 1\n        b(n) => n\n    }}\n}}\n"))
            .is_empty()
    );
    assert_eq!(errores("f(x: Int?) -> Int {\n    when x {\n        some(v) => v\n    }\n}\n"), vec!["E0414"]);
    assert!(errores("f(x: Bool) -> Int {\n    when x {\n        true => 1\n        false => 0\n    }\n}\n").is_empty());
}

#[test]
fn mutabilidad() {
    assert_eq!(errores("main() {\n    x = 1\n    x = 2\n}\n"), vec!["E0501"]);
    assert_eq!(errores("main() {\n    xs = [1]\n    xs.push!(2)\n}\n"), vec!["E0501"]);
    assert_eq!(errores("main() {\n    var xs = [1]\n    xs.push(2)\n}\n"), vec!["E0502"]);
    assert_eq!(errores("main() {\n    var xs = [1]\n    print(xs.len!())\n}\n"), vec!["E0503"]);
    assert_eq!(errores("inc(n: var Int) {\n    n += 1\n}\nmain() {\n    var a = 1\n    inc(a)\n}\n"), vec!["E0505"]);
    assert!(
        errores("inc(n: var Int) {\n    n += 1\n}\nmain() {\n    var a = 1\n    inc(var a)\n    print(a)\n}\n")
            .is_empty()
    );
    assert_eq!(errores("main() {\n    break\n}\n"), vec!["E0506"]);
    assert_eq!(errores("P { x: Int }\nP.f() {\n    self.x = 1\n}\n"), vec!["E0508"]);
}

#[test]
fn avisos_de_variables_sin_usar() {
    assert_eq!(todos("main() {\n    x = 1\n}\n"), vec!["W0301"]);
}

#[test]
fn cotas_genericas() {
    assert_eq!(
        errores(
            "big[T: Comparable](a: T, b: T) -> T = if a > b { a } else { b }\nP { x: Int }\nmain() {\n    print(big(P(x: 1), P(x: 2)))\n}\n"
        ),
        vec!["E0415"]
    );
    assert_eq!(errores("add[T](a: T, b: T) -> T = a + b\n"), vec!["E0404"]);
}

#[test]
fn modulos_y_visibilidad() {
    let (_, d) = analizar_textos(&[
        ("main", "use geo\nuse geo.{area}\nmain() {\n    print(geo.PI)\n    print(area(2.0))\n}\n"),
        ("geo", "pub PI = 3.14\npub area(r: F64) -> F64 = PI * r * r\nsecret() = 1\n"),
    ]);
    assert!(d.is_empty(), "{d:?}");
    let (_, d) =
        analizar_textos(&[("main", "use geo\nmain() {\n    print(geo.secret())\n}\n"), ("geo", "secret() = 1\n")]);
    assert_eq!(d.iter().map(|d| d.codigo).collect::<Vec<_>>(), vec!["E0304"]);
}

#[test]
fn programa_en_espanol_con_alias() {
    let a = sintaxis::analizar_archivo(
        "#es\nprincipal() {\n    var lista: Lista[Entero] = [1, 2]\n    lista.agregar!(3)\n    cada x en lista {\n        escribir(x)\n    }\n    escribir(lista.largo())\n}\n",
        IdArchivo(0),
        idiomas::ingles(),
    );
    assert!(a.diagnosticos.is_empty());
    let entradas = [ModuloEntrada { ruta: "main".into(), modulo: &a.modulo, idioma: a.idioma, archivo: IdArchivo(0) }];
    let (p, d) = analizar(&entradas);
    assert!(d.is_empty(), "{d:?}");
    assert!(p.principal.is_some());
}

#[test]
fn cierres_capturan_valores() {
    let p = valido("main() {\n    base = 10\n    sumar = (x: Int) => x + base\n    print(sumar(5))\n}\n");
    let cierre = p.funciones.iter().find(|f| f.nombre.contains("cierre")).expect("cierre");
    assert_eq!(cierre.capturas.len(), 1);
}

#[test]
fn tipos_en_el_idioma_del_archivo() {
    let (_, d) = analizar_textos(&[("main", "#es\nprincipal() {\n    x: [Entero?] = \"a\"\n    escribir(x)\n}\n")]);
    let e = d.iter().find(|d| d.codigo == "E0401").expect("E0401");
    assert_eq!(e.argumentos, vec!["[Entero?]".to_string(), "Texto".to_string()]);
    let (_, d) = analizar_textos(&[("main", "main() {\n    x: [Int?] = \"a\"\n    print(x)\n}\n")]);
    let e = d.iter().find(|d| d.codigo == "E0401").expect("E0401");
    assert_eq!(e.argumentos, vec!["[Int?]".to_string(), "Text".to_string()]);
}
