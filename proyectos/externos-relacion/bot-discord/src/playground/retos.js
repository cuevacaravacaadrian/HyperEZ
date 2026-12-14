export const RETOS = [
  {
    id: "suma",
    titulo: "Suma del 1 al 100",
    dificultad: "🟢 Fácil",
    xp: 30,
    enunciado: "Escribe la suma de todos los números del 1 al 100.",
    esperado: "5050",
    pista: "Un bucle `cada n en 1..100` y una variable `var total = 0`.",
    solucion: "#es\n\nprincipal() {\n    var total = 0\n    cada n en 1..100 { total += n }\n    escribir(total)\n}\n",
  },
  {
    id: "pares",
    titulo: "Pares hasta 20",
    dificultad: "🟢 Fácil",
    xp: 30,
    enunciado: "Escribe en una sola línea la lista de los números pares del 2 al 20, con el formato de lista de HyperEZ: `[2, 4, …, 20]`.",
    esperado: "[2, 4, 6, 8, 10, 12, 14, 16, 18, 20]",
    pista: "`filtrar` con `(x) => x % 2 == 0` sobre una lista, o `agregar!` en un bucle.",
    solucion: "#es\n\nprincipal() {\n    var xs: Lista[Entero] = []\n    cada n en 1..20 {\n        si n % 2 == 0 { xs.agregar!(n) }\n    }\n    escribir(xs)\n}\n",
  },
  {
    id: "invertir",
    titulo: "Texto al revés",
    dificultad: "🟢 Fácil",
    xp: 40,
    enunciado: "Lee una línea de la entrada y escríbela al revés.\nEntrada de prueba: `HyperEZ`",
    entrada: "HyperEZ\n",
    esperado: "ZErepyH",
    pista: "`leer_linea()` devuelve un `Texto?`; recorre sus caracteres de atrás hacia delante.",
    solucion: "#es\n\nprincipal() {\n    t = leer_linea() sino \"\"\n    cs = t.caracteres()\n    var r = \"\"\n    var i = cs.largo() - 1\n    mientras i >= 0 {\n        r = \"{r}{cs[i]}\"\n        i -= 1\n    }\n    escribir(r)\n}\n",
  },
  {
    id: "fizzbuzz",
    titulo: "FizzBuzz del 1 al 15",
    dificultad: "🟢 Fácil",
    xp: 40,
    enunciado: "Para cada número del 1 al 15 escribe `Fizz` si es múltiplo de 3, `Buzz` si lo es de 5, `FizzBuzz` si de ambos, o el número. Uno por línea.",
    esperado: "1\n2\nFizz\n4\nBuzz\nFizz\n7\n8\nFizz\nBuzz\n11\nFizz\n13\n14\nFizzBuzz",
    pista: "Prueba primero el caso de 15.",
    solucion: "#es\n\nprincipal() {\n    cada n en 1..15 {\n        si n % 15 == 0 { escribir(\"FizzBuzz\") } sino si n % 3 == 0 { escribir(\"Fizz\") } sino si n % 5 == 0 { escribir(\"Buzz\") } sino { escribir(n) }\n    }\n}\n",
  },
  {
    id: "fibonacci",
    titulo: "Fibonacci 30",
    dificultad: "🟡 Medio",
    xp: 60,
    enunciado: "Escribe el número de Fibonacci 30 (con fib(0) = 0 y fib(1) = 1).",
    esperado: "832040",
    pista: "Dos variables que avanzan juntas son mucho más rápidas que la recursión.",
    solucion: "#es\n\nprincipal() {\n    var a = 0\n    var b = 1\n    cada _ en 1..30 {\n        c = a + b\n        a = b\n        b = c\n    }\n    escribir(a)\n}\n",
  },
  {
    id: "primos",
    titulo: "¿Cuántos primos?",
    dificultad: "🟡 Medio",
    xp: 70,
    enunciado: "Escribe cuántos números primos hay menores que 10 000.",
    esperado: "1229",
    pista: "La criba de Eratóstenes: `repetir_valor(verdadero, n)`.",
    solucion: "#es\n\nprincipal() {\n    n = 10000\n    var p = repetir_valor(verdadero, n)\n    var cuenta = 0\n    cada i en 2..<n {\n        si p[i] {\n            cuenta += 1\n            var j = i * i\n            mientras j < n {\n                p[j] = falso\n                j += i\n            }\n        }\n    }\n    escribir(cuenta)\n}\n",
  },
  {
    id: "vocales",
    titulo: "Cuenta vocales",
    dificultad: "🟡 Medio",
    xp: 60,
    enunciado: "Lee una línea y escribe cuántas vocales (a, e, i, o, u, minúsculas) tiene.\nEntrada de prueba: `el lenguaje que habla tu idioma`",
    entrada: "el lenguaje que habla tu idioma\n",
    esperado: "14",
    pista: "`caracteres()` y `contiene` sobre la lista de vocales.",
    solucion: "#es\n\nprincipal() {\n    t = leer_linea() sino \"\"\n    vocales = ['a', 'e', 'i', 'o', 'u']\n    var n = 0\n    cada c en t.caracteres() {\n        si vocales.contiene(c) { n += 1 }\n    }\n    escribir(n)\n}\n",
  },
  {
    id: "palindromo",
    titulo: "¿Palíndromo?",
    dificultad: "🟡 Medio",
    xp: 70,
    enunciado: "Lee tres líneas y, para cada una, escribe `sí` si se lee igual al revés o `no` si no.\nEntrada de prueba: `reconocer`, `hyperez`, `oso`",
    entrada: "reconocer\nhyperez\noso\n",
    esperado: "sí\nno\nsí",
    pista: "Compara cada carácter `i` con el `largo - 1 - i`.",
    solucion: "#es\n\npalindromo(t: Texto) -> Logico {\n    cs = t.caracteres()\n    n = cs.largo()\n    cada i en 0..<n / 2 {\n        si cs[i] != cs[n - 1 - i] { devolver falso }\n    }\n    verdadero\n}\n\nprincipal() {\n    cada _ en 1..3 {\n        t = leer_linea() sino \"\"\n        escribir(si palindromo(t) { \"sí\" } sino { \"no\" })\n    }\n}\n",
  },
  {
    id: "collatz",
    titulo: "Pasos de Collatz",
    dificultad: "🟠 Difícil",
    xp: 90,
    enunciado: "Empezando en 27, si el número es par divídelo entre 2 y si es impar multiplícalo por 3 y súmale 1. Escribe cuántos pasos hacen falta para llegar a 1.",
    esperado: "111",
    pista: "`mientras n != 1 { … }` y un contador.",
    solucion: "#es\n\nprincipal() {\n    var n = 27\n    var pasos = 0\n    mientras n != 1 {\n        n = si n % 2 == 0 { n / 2 } sino { 3 * n + 1 }\n        pasos += 1\n    }\n    escribir(pasos)\n}\n",
  },
  {
    id: "ordenar",
    titulo: "Ordena las palabras",
    dificultad: "🟠 Difícil",
    xp: 90,
    enunciado: "Lee una línea con palabras separadas por espacios y escríbelas ordenadas alfabéticamente, separadas por comas y un espacio.\nEntrada de prueba: `rust llvm hyperez clang compilador`",
    entrada: "rust llvm hyperez clang compilador\n",
    esperado: "clang, compilador, hyperez, llvm, rust",
    pista: "`palabras()`, `ordenar!()` y `unir(…, \", \")`.",
    solucion: "#es\n\nprincipal() {\n    t = leer_linea() sino \"\"\n    var ps = t.palabras()\n    ps.ordenar!()\n    escribir(unir(ps, \", \"))\n}\n",
  },
];

export function retoDelDia(fecha = new Date()) {
  const dia = Math.floor(Date.UTC(fecha.getUTCFullYear(), fecha.getUTCMonth(), fecha.getUTCDate()) / 86400000);
  return RETOS[dia % RETOS.length];
}

export function reto(id) {
  return RETOS.find((r) => r.id === id) ?? null;
}

export function normalizar(texto) {
  return String(texto ?? "")
    .replace(/\r/g, "")
    .split("\n")
    .map((l) => l.trimEnd())
    .join("\n")
    .trim();
}

export function comprobar(r, salida) {
  return normalizar(salida) === normalizar(r.esperado);
}
