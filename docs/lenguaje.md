# El lenguaje HyperEZ

Esta referencia usa los nombres en inglés. Cada palabra clave y cada nombre de la biblioteca estándar tiene también
su forma en español; la tabla completa está en [idiomas.md](idiomas.md). Todos los programas completos de este
documento se compilan y se ejecutan en las pruebas del repositorio, y su salida se compara con la que aparece aquí.

## Un programa

Un programa es un archivo `.hez` con una función `main` (en español, `principal`).

```hez
main() {
    print("Hello")
}
```

```salida
Hello
```

Las instrucciones se separan con saltos de línea; no hacen falta puntos y comas. Los comentarios empiezan por `--`.
Los comentarios de documentación, que recoge `hez doc`, empiezan por `---`.

## Valores y variables

Un nombre se declara al asignarle un valor por primera vez. Sin `var`, el nombre no se puede reasignar.

```hez
main() {
    name = "Ada"
    var count = 1
    count += 41
    print(name, count)
}
```

```salida
Ada 42
```

`print` separa sus argumentos con un espacio. El tipo se infiere, aunque también se puede escribir:
`var total: Int = 0`.

### Tipos básicos

| Tipo | Valores |
|---|---|
| `Int` | Entero de 64 bits con signo. También existen `I8`, `I16`, `I32`, `I64`, `U8`, `U16`, `U32` y `U64` |
| `F64`, `F32` | Números reales |
| `Bool` | `true` y `false` |
| `Char` | Un carácter Unicode: `'a'`, `'ñ'`, `'\n'` |
| `Text` | Texto UTF-8 inmutable: `"hola"` |
| `[T]` | Lista de elementos de tipo `T` |
| `T?` | Valor opcional: `some(x)` o `none` |
| `T ! E` | Resultado: `ok(x)` o `err(e)` |
| `(A, B)` | Tupla: `(1, "uno")`; sus campos son `.0`, `.1`… |
| `(A) -> B` | Función |

Los literales enteros admiten `1_000_000`, `0xff` y `0b1010`. Para convertir entre tipos numéricos se usa `as`:
`3 as F64`, `x as U8`. También existen `n.to_float()` y `x.to_int()`.

### Texto

Las llaves dentro de un texto interpolan cualquier expresión:

```hez
main() {
    items = ["pan", "sal"]
    print("{items.len()} items: {join(items, ", ")}")
    print("braces: \{ and \}")
}
```

```salida
2 items: pan, sal
braces: { and }
```

Un texto entre comillas triples puede ocupar varias líneas. Se quita el salto que sigue a las comillas de
apertura, la última línea si solo tiene espacios y, de cada línea, tanta sangría como tenga el cierre `"""`:

```hez
main() {
    name = "Ada"
    card = """
        Name: {name}
          "quoted" text
        """
    print(card)
}
```

```salida
Name: Ada
  "quoted" text
```

`len()` y `slice(desde, hasta)` trabajan con bytes UTF-8. Para trabajar con caracteres, usa `chars()` y
`char_count()`.

## Funciones

```hez
square(x: Int) -> Int = x * x

describe(n: Int) -> Text {
    if n < 0 { return "negative" }
    "non-negative, square {square(n)}"
}

main() {
    print(describe(-1))
    print(describe(7))
}
```

```salida
negative
non-negative, square 49
```

El cuerpo puede ser `= expresión` o un bloque. El valor de un bloque es su última expresión. Una función sin `->`
no devuelve nada.

Los argumentos se pasan por valor. Para que una función modifique la variable de quien llama, el parámetro se marca
con `var` y la llamada también:

```hez
add_one(var xs: [Int]) {
    each i in 0..<xs.len() { xs[i] += 1 }
}

main() {
    var nums = [1, 2, 3]
    add_one(var nums)
    print(nums)
}
```

```salida
[2, 3, 4]
```

### Cierres

```hez
make_counter() -> () -> Int {
    var n = 0
    () => {
        n += 1
        n
    }
}

main() {
    double = (x: Int) => x * 2
    print([1, 2, 3].map(double))
    next_id = make_counter()
    next_id()
    print(next_id())
}
```

```salida
[2, 4, 6]
2
```

El tipo de retorno de un cierre se puede escribir tras los parámetros. Así un cierre puede usar `fail` o `?`:

```hez
main() {
    parse = (t: Text) -> Int ! Text => t.to_int() else fail "not a number: {t}"
    print(parse("7"), parse("x"))
}
```

```salida
ok(7) err("not a number: x")
```

Un cierre copia las variables que usa en el momento de crearse. Si captura una variable `var`, esa copia es estado
propio del cierre y persiste entre llamadas.

## Control de flujo

`if` y `when` son expresiones: producen un valor.

```hez
classify(n: Int) -> Text = when n {
    0 => "zero",
    1..9 => "small",
    _ if n < 0 => "negative",
    else => "large",
}

main() {
    each n in [0, 5, -3, 40] {
        print("{n}: {classify(n)}")
    }
    var i = 0
    while i < 3 { i += 1 }
    loop {
        i -= 1
        if i == 0 { break }
    }
    sign = if i >= 0 { "+" } else { "-" }
    print(i, sign)
}
```

```salida
0: zero
5: small
-3: negative
40: large
0 +
```

- `a..b` es un rango que incluye `b`; `a..<b` lo excluye.
- `each x in lista`, `each i, x in lista` (con índice) y `each i in 0..<n`.
- `break` sale del bucle y `next` pasa a la siguiente vuelta.
- En `when`, `_` acepta cualquier valor y `else =>` es el caso por defecto. Un brazo puede llevar una condición
  con `if`.
- `break`, `next`, `return` y `fail` también son expresiones, de tipo `Never`. Se pueden usar en un brazo de `when`
  o detrás de `else`.

## Registros

Un registro agrupa campos con nombre. Los campos pueden tener un valor por defecto.

```hez
Point { x: Int, y: Int = 0 }

Point.sum() -> Int = self.x + self.y
Point.move!(dx: Int) { self.x += dx }

main() {
    var p = Point(x: 1)
    p.move!(10)
    print(p, p.sum())
}
```

```salida
Point(x: 11, y: 0) 11
```

Las constantes pueden ser registros, tuplas, listas y variantes, siempre que todo su contenido se conozca al
compilar: `ORIGIN = Point(x: 0, y: 0)`. Los valores por defecto de los campos se evalúan en el módulo donde se
declara el tipo y pueden usar sus parámetros genéricos: `Queue[T] { items: Stack[T] = Stack[T]() }`.

Los métodos se declaran como `Tipo.nombre()` y reciben `self`. Un método que modifica `self` lleva `!` en su nombre,
tanto al declararlo como al llamarlo. Así, en cada llamada se ve qué cambia.

Los valores tienen semántica de valor: asignar o pasar un registro o una lista crea una copia independiente. Por
dentro, la copia solo se hace si de verdad se modifica.

## Elecciones

Una elección es un tipo cuyos valores son una de varias variantes, que pueden llevar datos.

```hez
Shape {
    | circle(r: F64)
    | rect(w: F64, h: F64)
    | empty
}

area(s: Shape) -> F64 = when s {
    .circle(r) => 3.0 * r * r,
    .rect(w, h) => w * h,
    .empty => 0.0,
}

main() {
    shapes = [Shape.circle(r: 1.0), .rect(w: 2.0, h: 3.0), .empty]
    each s in shapes { print(area(s)) }
}
```

```salida
3.0
6.0
0.0
```

Cuando el tipo esperado se conoce, la variante se escribe con un punto delante (`.empty`). `when` comprueba que
todas las variantes estén cubiertas.

## Opcionales y errores

`T?` representa un valor que puede faltar y `T ! E` una operación que puede fallar.

```hez
find(xs: [Int], v: Int) -> Int? {
    each i, x in xs {
        if x == v { return i }
    }
    none
}

divide(a: Int, b: Int) -> Int ! Text {
    if b == 0 { fail "division by zero" }
    a / b
}

calc(a: Int, b: Int) -> Int ! Text {
    q = divide(a, b)?
    q + 1
}

main() {
    print(find([4, 5, 6], 6), find([4, 5, 6], 7))
    print(find([4, 5, 6], 7) else -1)
    print(calc(10, 2), calc(1, 0))
    when divide(7, 0) {
        .ok(v) => print("value {v}"),
        .err(e) => print("error: {e}"),
    }
}
```

```salida
2 none
-1
ok(6) err("division by zero")
error: division by zero
```

- Si la función devuelve `T?`, basta con devolver `x` o `none`. Si devuelve `T ! E`, se devuelve `x` o se usa
  `fail e`.
- `x?` extrae el valor; si falta o es un error, la función actual lo devuelve en el acto.
- `a else b` extrae el valor de `a` o, si falta, evalúa `b`.
- `some(x)`, `ok(x)` y `err(e)` construyen los valores de forma explícita.

Los opcionales y los resultados tienen métodos en la biblioteca estándar. `T ! E` también se escribe `Result[T, E]`,
y `T?`, `Option[T]`.

```hez
parse(text: Text) -> Int ! Text {
    n = text.to_int() else fail "not a number: {text}"
    n
}

main() {
    good = parse("20")
    bad = parse("abc")
    print(good.is_ok(), bad.is_err())
    print(good.map((n) => n * 2).unwrap(), bad.value_or(0))
    print(bad.map_err((e) => e.to_upper()).error())
    print(good.value(), bad.value())
}
```

```salida
true true
40 0
NOT A NUMBER: ABC
20 none
```

| Opcionales `T?` | Resultados `T ! E` |
|---|---|
| `is_some`, `is_none` | `is_ok`, `is_err` |
| `map(f)` | `map(f)`, `map_err(f)` |
| `unwrap`, `expect(mensaje)` | `unwrap`, `expect(mensaje)`, `value_or(x)` |
| | `value() -> T?`, `error() -> E?` |

## Genéricos e interfaces

```hez
Shape {
    area() -> F64
    name() -> Text
}

Square { side: F64 }

Square.area() -> F64 = self.side * self.side
Square.name() -> Text = "square"

describe[T: Shape](s: T) -> Text = "{s.name()}: {s.area()}"

Stack[T] { items: [T] }

Stack.push!(x: T) { self.items.push!(x) }
Stack.pop!() -> T? = self.items.pop!()

main() {
    print(describe(Square(side: 2.0)))
    var s = Stack[Int](items: [])
    s.push!(1)
    s.push!(2)
    print(s.pop!(), s.items)
}
```

```salida
square: 4.0
2 [1]
```

Una interfaz es un tipo que solo contiene firmas de métodos. Un tipo la cumple si tiene esos métodos; no hace
falta declararlo. Las interfaces incluidas son:

- `Equatable`: permite `==`. Se cumple con un método `equals`.
- `Comparable`: permite `<`, `max`, `sort!`… Se cumple con un método `compare` que devuelve negativo, cero o
  positivo.
- `Numeric`: los tipos numéricos.

Todo valor tiene `to_text()` (lo que muestra `print`), `debug()` (con el texto entre comillas) y `hash()`. Un tipo
puede redefinirlos con métodos propios.

## Módulos

Cada archivo es un módulo. En un paquete, `src/formas/circulo.hez` es el módulo `formas.circulo`.

```hez
use std.math
use std.fs.{read_text, FileError}
use formas.circulo as c
```

Solo los elementos marcados con `pub` son visibles desde otros módulos. Los módulos `std.core`, `std.text`,
`std.list` y `std.map` están disponibles siempre, sin `use`.

## Pruebas

```hez
add(a: Int, b: Int) -> Int = a + b

test "addition" {
    assert(add(2, 2) == 4)
    assert(add(-1, 1) == 0, "inverse")
}
```

`hez test archivo.hez` compila el programa en modo pruebas y ejecuta cada bloque `test`. Un filtro opcional
selecciona las pruebas por nombre.

## Código nativo

Las funciones de C se declaran en un bloque `extern`. El texto indica la biblioteca con la que se enlaza; `"c"` es
la biblioteca estándar de C.

```hez
extern "c" {
    @name("abs") c_abs(x: I32) -> I32
}

main() {
    print(c_abs(-5))
}
```

```salida
5
```

Los punteros (`Ptr[T]`), `allocate`, `release` y las conversiones entre punteros y enteros solo se permiten dentro
de un bloque `unsafe { }`.

## Gráficos

`std.canvas` dibuja en imágenes en memoria y `std.window` las muestra en una ventana. Los colores son enteros
`0xRRGGBB`; `rgb` y `rgba` los construyen a partir de sus componentes.

```hez
use std.canvas

main() {
    var c = canvas.canvas(64, 32)
    c.clear!(canvas.WHITE)
    c.rect!(4, 4, 20, 10, canvas.RED)
    c.disc!(48, 16, 8, canvas.rgb(0, 128, 255))
    c.line!(0, 31, 63, 0, canvas.BLACK)
    width = c.text!(4, 18, "¡Hola!", canvas.BLACK, 1)
    print(width, c.get(10, 8) == some(canvas.RED), c.get(48, 16))
}
```

```salida
36 true 33023
```

Una ventana tiene su propio lienzo (`canvas`), que `show()` muestra en pantalla. `events()` devuelve lo que ha
ocurrido desde la última llamada:

```hez
use std.window
use std.canvas
use std.os

main() {
    var w = window.open("Demo", 320, 240) else {
        print("no display")
        exit(1)
    }
    var x = 160
    while w.is_open() {
        each e in w.events() {
            when e {
                .key_down(k) => when k {
                    "left" => x -= 10,
                    "right" => x += 10,
                    "escape" => w.close(),
                    _ => {},
                },
                .mouse_down(mx, _, _) => x = mx,
                _ => {},
            }
        }
        w.canvas.clear!(canvas.BLACK)
        w.canvas.disc!(x, 120, 20, canvas.YELLOW)
        w.show()
        os.sleep_ms(16)
    }
}
```

[ejemplos/atrapa.hez](../ejemplos/atrapa.hez) es un juego completo, escrito en español.

## Comprobaciones en ejecución

- Acceder a una lista fuera de sus límites detiene el programa con un mensaje que indica el archivo y la línea.
- Dividir un entero entre cero también lo detiene.
- En modo depuración, el desbordamiento de enteros detiene el programa. Con `--release` se omite esa comprobación.
  `wrapping_add`, `wrapping_sub` y `wrapping_mul` dan aritmética modular explícita.
- `panic("mensaje")` detiene el programa con código de salida 101.

## Métodos incluidos en el compilador

Estos métodos no están escritos en HyperEZ, así que no aparecen en la [referencia generada](biblioteca/README.md):

| Tipo | Métodos |
|---|---|
| `Text` | `len`, `slice`, `byte`, `bytes`, `chars`, `compare`, `to_int`, `to_float`, `pointer` |
| `[T]` | `len`, `push!`, `pop!`, `insert!`, `remove!`, `clear!`, `pointer` |
| `Ptr[T]` | `read`, `write`, `offset`, `address`, `is_null` |
| Enteros | `wrapping_add`, `wrapping_sub`, `wrapping_mul` |
| Todos | `to_text`, `debug`, `hash` |

Funciones globales: `print`, `write` (sin salto de línea), `read_line`, `arguments`, `exit`, `assert`, `panic`,
`clock_ns`, `list_with_capacity`, `size_of`, `text_from_char` y `text_from_bytes`.
