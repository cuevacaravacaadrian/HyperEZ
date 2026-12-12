use super::formatear;

fn f(s: &str) -> String {
    formatear(s).unwrap_or_else(|e| panic!("{e:?}"))
}

#[test]
fn normaliza_espacios_y_sangria() {
    let entrada = "main(){\nx=1+2*3\n  if x>3{print( x )}\n}\n";
    assert_eq!(f(entrada), "main() {\n    x = 1 + 2 * 3\n    if x > 3 { print(x) }\n}\n");
}

#[test]
fn conserva_comentarios_y_una_linea_en_blanco() {
    let entrada = "-- cabecera\n\n\n\nmain() {   -- final\n        print(1)\n}";
    assert_eq!(f(entrada), "-- cabecera\n\nmain() { -- final\n    print(1)\n}\n");
}

#[test]
fn operadores_unarios_y_miembros() {
    let entrada = "f(a:Int)->Int=-a+ -1\nP{x:Int}\nP.mover!(d : Int){self.x+=d}\nmain(){var p=P(x:-2)\np.mover!(3)\nok=!true\n}\n";
    let esperado = "f(a: Int) -> Int = -a + -1\nP { x: Int }\nP.mover!(d: Int) { self.x += d }\nmain() { var p = P(x: -2)\n    p.mover!(3)\n    ok = !true\n}\n";
    assert_eq!(f(entrada), esperado);
}

#[test]
fn genericos_rangos_y_miembros_implicitos() {
    let entrada = "S[T]{items:[T]}\nmain(){\neach i in 0 ..< 3 {print(i)}\nx: Int? = none\nt = when x { some(v)=>.a(v) , none=>.b }\nl = List[Int].vacia()\n}\n";
    let esperado = "S[T] { items: [T] }\nmain() {\n    each i in 0..<3 { print(i) }\n    x: Int? = none\n    t = when x { some(v) => .a(v), none => .b }\n    l = List[Int].vacia()\n}\n";
    assert_eq!(f(entrada), esperado);
}

#[test]
fn textos_interpolados_intactos() {
    let entrada = "main() {\n  print(\"a {1+2}  b {  x }\")\n}\n";
    assert_eq!(f(entrada), "main() {\n    print(\"a {1+2}  b {  x }\")\n}\n");
}

#[test]
fn directiva_de_idioma_y_palabras_en_espanol() {
    let entrada = "#es\nprincipal(){\nsi verdadero{escribir(\"sí\")}sino{escribir(\"no\")}\n}\n";
    assert_eq!(f(entrada), "#es\nprincipal() {\n    si verdadero { escribir(\"sí\") } sino { escribir(\"no\") }\n}\n");
}

#[test]
fn varias_aperturas_en_una_linea_sangran_un_nivel() {
    let entrada = "main() {\nf(1, (x: Int) => {\nprint(x)\n})\n}\n";
    assert_eq!(f(entrada), "main() {\n    f(1, (x: Int) => {\n        print(x)\n    })\n}\n");
}

#[test]
fn continuaciones_y_resultados() {
    let entrada = "f() -> Int ! Text {\nx = lista\n.filtrar(g)\n&& b\nx?\n}\n";
    assert_eq!(f(entrada), "f() -> Int ! Text {\n    x = lista\n        .filtrar(g)\n        && b\n    x?\n}\n");
}

#[test]
fn es_idempotente() {
    let entrada =
        "Forma {\n| circulo(r: F64)\n|vacia\n}\n\nmain() {\n    xs = [1, 2, 3]\n    print(xs[0], -xs[1])\n}\n";
    let una = f(entrada);
    assert_eq!(f(&una), una);
    assert!(una.contains("    | circulo(r: F64)\n    | vacia\n"));
}

#[test]
fn brazos_con_miembro_implicito_y_usos() {
    let entrada =
        "use std.math.{ sqrt , PI }\nf(s: S) -> Int = when s {\n.a => 1,\n.b(x) => x,\n}\nR.elegir![T](xs: [T]) {}\n";
    let esperado = "use std.math.{sqrt, PI}\nf(s: S) -> Int = when s {\n    .a => 1,\n    .b(x) => x,\n}\nR.elegir![T](xs: [T]) {}\n";
    assert_eq!(f(entrada), esperado);
}
