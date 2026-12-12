# Programar en varios idiomas

HyperEZ trae dos idiomas: inglés (`en`) y español (`es`). Cada idioma es un archivo TOML de
[`idiomas/`](../idiomas) con tres partes:

- `[keywords]`: las palabras clave (`if` → `si`).
- `[names]`: nombres alternativos para la biblioteca estándar (`print` → `escribir`).
- `[messages]`: los mensajes de error del compilador y del programa en ejecución.

## Elegir el idioma de un archivo

La primera línea `#es` indica que el archivo está escrito en español. Sin ella, se usa el idioma del paquete
(`language` en `hez.toml`) o, en un archivo suelto, el inglés.

```hez
#es

Cuenta { titular: Texto, saldo: Entero }

Cuenta.ingresar!(cantidad: Entero) -> Entero ! Texto {
    si cantidad <= 0 { fallar "cantidad no válida" }
    yo.saldo += cantidad
    yo.saldo
}

principal() {
    var c = Cuenta(titular: "Ana", saldo: 100)
    escribir(c.ingresar!(50))
    escribir(c.ingresar!(-1))
    cada n en [1, 2, 3] {
        según n {
            1 => escribir("uno"),
            _ => escribir("otro"),
        }
    }
}
```

```salida
ok(150)
err("cantidad no válida")
uno
otro
otro
```

## Cómo se combinan

- Un archivo en español reconoce los nombres en español y también los ingleses. Un archivo en inglés solo
  reconoce los ingleses.
- Los nombres que define el programa se usan tal como se escribieron, desde cualquier idioma. Un módulo en español
  que exporta `Tarea` se usa como `Tarea` desde un módulo en inglés.
- Cada palabra clave tiene una forma por idioma, y algunas admiten variantes sin tilde: `según` o `segun`.
- Los mensajes del compilador se muestran en el idioma de `--lang`, de la variable `HEZ_IDIOMA` o del paquete, en
  ese orden de preferencia. Los mensajes en tiempo de ejecución, como un índice fuera de rango, usan el idioma del
  archivo principal.
- `true` y `false` se escriben siempre así al mostrarse, sea cual sea el idioma.

## Palabras clave

| Inglés | Español |
|---|---|
| `use` | `usar` |
| `pub` | `pub` |
| `var` | `var` |
| `if` / `else` | `si` / `sino` |
| `when` | `según` |
| `each` … `in` | `cada` … `en` |
| `while` | `mientras` |
| `loop` | `repetir` |
| `break` / `next` | `salir` / `siguiente` |
| `return` | `devolver` |
| `fail` | `fallar` |
| `true` / `false` | `verdadero` / `falso` |
| `none` | `nada` |
| `self` | `yo` |
| `extern` | `externo` |
| `unsafe` | `inseguro` |
| `as` | `como` |
| `test` | `prueba` |

## Nombres de la biblioteca

Algunos ejemplos de la tabla `[names]` de [`idiomas/es.toml`](../idiomas/es.toml):

| Inglés | Español |
|---|---|
| `main`, `print`, `read_line` | `principal`, `escribir`, `leer_linea` |
| `Int`, `F64`, `Bool`, `Text`, `Char` | `Entero`, `Real`, `Lógico`, `Texto`, `Carácter` |
| `some`, `ok`, `err` | `algo`, `bien`, `mal` |
| `len`, `push`, `pop`, `contains` | `largo`, `agregar`, `quitar`, `contiene` |
| `map`, `filter`, `sorted_by`, `sum` | `mapear`, `filtrar`, `ordenada_por`, `suma` |
| `Map`, `set`, `get_or` | `Diccionario`, `poner`, `obtener_o` |
| `std.math`, `std.fs`, `std.os`, `std.time`, `std.random` | `std.matemáticas`, `std.archivos`, `std.sistema`, `std.tiempo`, `std.azar` |

El servidor de lenguaje también ofrece estos nombres al autocompletar en un archivo en español.

## Añadir un idioma

1. Copia `idiomas/en.toml` con el código del idioma nuevo y traduce `[keywords]`, `[words]` y `[messages]`.
2. Añade los nombres que quieras en `[names]`, siempre en la forma `nombre_traducido = "nombre_inglés"`.
3. Registra el archivo en `compilador/idiomas/src/lib.rs`, junto a `en` y `es`.
4. `cargo test -p idiomas` comprueba que estén todos los mensajes y que la gramática de VS Code conozca las palabras
   clave.
