# std.random

Números pseudoaleatorios (xoshiro256**). No aptos para criptografía.

## `Random`

```hez
Random { a: U64, b: U64, c: U64, d: U64 }
```

Generador de números pseudoaleatorios.

## `seeded`

```hez
seeded(seed: Int) -> Random
```

Generador con una semilla fija: siempre produce la misma secuencia.

## `new_random`

```hez
new_random() -> Random
```

Generador con una semilla distinta en cada ejecución.

## `Random.next`

```hez
Random.next!() -> U64
```

Siguientes 64 bits aleatorios.

## `Random.int`

```hez
Random.int!(from: Int, to: Int) -> Int
```

Entero en el intervalo cerrado `from..to`.

## `Random.float`

```hez
Random.float!() -> F64
```

Número real en el intervalo `[0, 1)`.

## `Random.bool`

```hez
Random.bool!() -> Bool
```

Verdadero o falso con la misma probabilidad.

## `Random.choose`

```hez
Random.choose![T](xs: [T]) -> T?
```

Un elemento al azar de la lista.

## `Random.shuffle`

```hez
Random.shuffle![T](var xs: [T])
```

Mezcla la lista en su sitio (Fisher-Yates).

