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

