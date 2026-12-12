# std.core

Núcleo de la biblioteca estándar: disponible en todo programa sin `use`.

## `min`

```hez
min[T: Comparable](a: T, b: T) -> T
```

Devuelve el menor de dos valores.

## `max`

```hez
max[T: Comparable](a: T, b: T) -> T
```

Devuelve el mayor de dos valores.

## `clamp`

```hez
clamp[T: Comparable](x: T, lo: T, hi: T) -> T
```

Limita `x` al intervalo cerrado `lo..hi`.

## `abs`

```hez
abs[T: Numeric](x: T) -> T
```

Valor absoluto.

## `Option.is_some`

```hez
Option[T].is_some() -> Bool
```

Indica si hay un valor.

## `Option.is_none`

```hez
Option[T].is_none() -> Bool
```

Indica si no hay valor.

## `Option.map`

```hez
Option[T].map[U](f: (T) -> U) -> U?
```

Transforma el valor, si lo hay.

## `Option.unwrap`

```hez
Option[T].unwrap() -> T
```

El valor; detiene el programa si no lo hay.

## `Option.expect`

```hez
Option[T].expect(message: Text) -> T
```

El valor; detiene el programa con `message` si no lo hay.

## `Result.is_ok`

```hez
Result[T, E].is_ok() -> Bool
```

Indica si el resultado es correcto.

## `Result.is_err`

```hez
Result[T, E].is_err() -> Bool
```

Indica si el resultado es un error.

## `Result.map`

```hez
Result[T, E].map[U](f: (T) -> U) -> U ! E
```

Transforma el valor correcto y deja el error como está.

## `Result.map_err`

```hez
Result[T, E].map_err[F](f: (E) -> F) -> T ! F
```

Transforma el error y deja el valor correcto como está.

## `Result.value`

```hez
Result[T, E].value() -> T?
```

El valor correcto como opcional; `none` si es un error.

## `Result.error`

```hez
Result[T, E].error() -> E?
```

El error como opcional; `none` si el resultado es correcto.

## `Result.value_or`

```hez
Result[T, E].value_or(default: T) -> T
```

El valor correcto, o `default` si es un error.

## `Result.unwrap`

```hez
Result[T, E].unwrap() -> T
```

El valor correcto; detiene el programa si es un error.

## `Result.expect`

```hez
Result[T, E].expect(message: Text) -> T
```

El valor correcto; detiene el programa con `message` si es un error.

## `Int.to_float`

```hez
Int.to_float() -> F64
```

El entero como número real.

## `F64.to_int`

```hez
F64.to_int() -> Int
```

La parte entera del real, truncada hacia cero.

