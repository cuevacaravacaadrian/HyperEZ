export const EJEMPLOS = [
  {
    clave: "hola",
    titulo: "Hola, mundo",
    emoji: "👋",
    descripcion: "Tu primer programa: textos e interpolación",
    codigo: `#es

principal() {
    nombre = "comunidad de HyperEZ"
    escribir("¡Hola, {nombre}!")
    cada i en 1..3 {
        escribir("{i} al cuadrado es {i * i}")
    }
}
`,
  },
  {
    clave: "fizzbuzz",
    titulo: "FizzBuzz",
    emoji: "🔢",
    descripcion: "El clásico con según y rangos",
    codigo: `#es

fizzbuzz(n: Entero) -> Texto = según 0 {
    _ si n % 15 == 0 => "FizzBuzz",
    _ si n % 3 == 0 => "Fizz",
    _ si n % 5 == 0 => "Buzz",
    sino => "{n}",
}

principal() {
    cada n en 1..15 {
        escribir(fizzbuzz(n))
    }
}
`,
  },
  {
    clave: "tipos",
    titulo: "Tipos y métodos",
    emoji: "🧱",
    descripcion: "Registros, valores por defecto y métodos que cambian",
    codigo: `#es

Jugador {
    nombre: Texto
    vida: Entero = 100
    puntos: Entero = 0
}

Jugador.herir!(daño: Entero) {
    yo.vida = max(yo.vida - daño, 0)
}

Jugador.ganar!(p: Entero) {
    yo.puntos += p
}

principal() {
    var ana = Jugador(nombre: "Ana")
    ana.herir!(30)
    ana.ganar!(50)
    escribir(ana)
    escribir("{ana.nombre} tiene {ana.vida} de vida y {ana.puntos} puntos")
}
`,
  },
  {
    clave: "errores",
    titulo: "Errores como valores",
    emoji: "🛟",
    descripcion: "Opcionales y resultados en lugar de null y excepciones",
    codigo: `#es

dividir(a: Entero, b: Entero) -> Entero ! Texto {
    si b == 0 { fallar "no se puede dividir entre cero" }
    a / b
}

buscar(xs: [Texto], v: Texto) -> Entero? {
    cada i, x en xs {
        si x == v { devolver i }
    }
    nada
}

principal() {
    escribir(dividir(10, 2))
    escribir(dividir(1, 0))
    escribir(buscar(["rojo", "verde"], "verde"))
    pos = buscar(["rojo", "verde"], "azul") sino -1
    escribir("posición: {pos}")
}
`,
  },
  {
    clave: "primos",
    titulo: "Criba de primos",
    emoji: "🧮",
    descripcion: "Listas grandes y bucles rápidos",
    codigo: `#es

principal() {
    n = 100
    var es_primo = repetir_valor(verdadero, n + 1)
    es_primo[0] = falso
    es_primo[1] = falso
    var i = 2
    mientras i * i <= n {
        si es_primo[i] {
            var j = i * i
            mientras j <= n {
                es_primo[j] = falso
                j += i
            }
        }
        i += 1
    }
    var primos: Lista[Entero] = []
    cada k en 2..n {
        si es_primo[k] { primos.agregar!(k) }
    }
    escribir("Hay {primos.largo()} primos hasta {n}:")
    escribir(primos)
}
`,
  },
  {
    clave: "palabras",
    titulo: "Contar palabras",
    emoji: "📖",
    descripcion: "Diccionarios y textos",
    codigo: `#es

principal() {
    texto = "el lenguaje que habla tu idioma es el lenguaje de todos"
    var cuenta: Diccionario[Texto, Entero] = diccionario_de([])
    cada p en texto.palabras() {
        cuenta.poner!(p, cuenta.obtener_o(p, 0) + 1)
    }
    cada p en ["el", "lenguaje", "idioma"] {
        escribir("{p}: {cuenta.obtener_o(p, 0)}")
    }
}
`,
  },
  {
    clave: "dibujo",
    titulo: "Dibujar una imagen",
    emoji: "🎨",
    descripcion: "std.canvas: el bot te devuelve la imagen",
    codigo: `#es

usar std.lienzo

principal() {
    var l = lienzo.lienzo(320, 200)
    l.limpiar!(lienzo.rgb(13, 17, 23))
    cada i en 0..<10 {
        l.círculo!(30 + i * 29, 100, 14 + i, lienzo.rgb(40 + i * 20, 200, 120 - i * 8))
    }
    l.rectángulo!(20, 160, 280, 6, lienzo.rgb(98, 217, 98))
    l.poner_texto!(20, 20, "HyperEZ", lienzo.rgb(255, 255, 255), 3)
    l.guardar_bmp("dibujo.bmp")
    escribir("Imagen dibujada: 320 x 200")
}
`,
  },
  {
    clave: "entrada",
    titulo: "Leer la entrada",
    emoji: "⌨️",
    descripcion: "Usa el campo «Entrada» del editor",
    entrada: "Ana\n7\n",
    codigo: `#es

principal() {
    nombre = leer_linea() sino "desconocido"
    n = (leer_linea() sino "0").a_entero() sino 0
    escribir("Hola, {nombre}. La tabla del {n}:")
    cada i en 1..5 {
        escribir("{n} x {i} = {n * i}")
    }
}
`,
  },
  {
    clave: "english",
    titulo: "In English",
    emoji: "🇬🇧",
    descripcion: "The same language, English keywords",
    codigo: `#en

Shape {
    | circle(radius: F64)
    | rect(w: F64, h: F64)
}

area(s: Shape) -> F64 = when s {
    .circle(r) => 3.14159 * r * r,
    .rect(w, h) => w * h,
}

main() {
    shapes = [Shape.circle(radius: 1.0), .rect(w: 2.0, h: 3.0)]
    each s in shapes {
        print("area: {area(s)}")
    }
}
`,
  },
];

export function ejemplo(clave) {
  return EJEMPLOS.find((e) => e.clave === clave) ?? null;
}
