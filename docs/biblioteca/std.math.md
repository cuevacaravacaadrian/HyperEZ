# std.math

Matemáticas: constantes, funciones trigonométricas, exponenciales y enteras.

## `PI`

```hez
PI = 3.141592653589793
```

π

## `TAU`

```hez
TAU = 6.283185307179586
```

τ = 2π

## `E`

```hez
E = 2.718281828459045
```

Número de Euler

## `sqrt`

```hez
sqrt(x: F64) -> F64
```

Raíz cuadrada.

## `cbrt`

```hez
cbrt(x: F64) -> F64
```

Raíz cúbica.

## `sin`

```hez
sin(x: F64) -> F64
```

Seno (en radianes).

## `cos`

```hez
cos(x: F64) -> F64
```

Coseno (en radianes).

## `tan`

```hez
tan(x: F64) -> F64
```

Tangente (en radianes).

## `asin`

```hez
asin(x: F64) -> F64
```

Arcoseno, en radianes.

## `acos`

```hez
acos(x: F64) -> F64
```

Arcocoseno, en radianes.

## `atan`

```hez
atan(x: F64) -> F64
```

Arcotangente, en radianes.

## `atan2`

```hez
atan2(y: F64, x: F64) -> F64
```

Ángulo del punto (`x`, `y`) respecto al eje X, en radianes, entre -π y π.

## `exp`

```hez
exp(x: F64) -> F64
```

e elevado a `x`.

## `ln`

```hez
ln(x: F64) -> F64
```

Logaritmo natural.

## `log10`

```hez
log10(x: F64) -> F64
```

Logaritmo en base 10.

## `log2`

```hez
log2(x: F64) -> F64
```

Logaritmo en base 2.

## `pow`

```hez
pow(x: F64, y: F64) -> F64
```

`x` elevado a `y`.

## `floor`

```hez
floor(x: F64) -> F64
```

Redondea hacia abajo.

## `ceil`

```hez
ceil(x: F64) -> F64
```

Redondea hacia arriba.

## `round`

```hez
round(x: F64) -> F64
```

Redondea al entero más cercano (los medios se alejan del cero).

## `trunc`

```hez
trunc(x: F64) -> F64
```

Quita la parte decimal (redondea hacia el cero).

## `hypot`

```hez
hypot(x: F64, y: F64) -> F64
```

Hipotenusa: la raíz de `x² + y²`, sin desbordamientos intermedios.

## `fmod`

```hez
fmod(x: F64, y: F64) -> F64
```

Resto de la división real con el signo del dividendo.

## `radians`

```hez
radians(degrees: F64) -> F64
```

Grados a radianes.

## `degrees`

```hez
degrees(radians: F64) -> F64
```

Radianes a grados.

## `is_nan`

```hez
is_nan(x: F64) -> Bool
```

Indica si `x` no es un número.

## `is_infinite`

```hez
is_infinite(x: F64) -> Bool
```

Indica si `x` es infinito.

## `gcd`

```hez
gcd(a: Int, b: Int) -> Int
```

Máximo común divisor.

## `lcm`

```hez
lcm(a: Int, b: Int) -> Int
```

Mínimo común múltiplo.

## `ipow`

```hez
ipow(base: Int, exponent: Int) -> Int
```

Potencia entera (con comprobación de desbordamiento en depuración).

## `isqrt`

```hez
isqrt(n: Int) -> Int
```

Raíz cuadrada entera (parte entera).

## `is_prime`

```hez
is_prime(n: Int) -> Bool
```

Indica si `n` es primo.

## `F64.sqrt`

```hez
F64.sqrt() -> F64
```

Raíz cuadrada.

## `F64.floor`

```hez
F64.floor() -> F64
```

Redondea hacia abajo.

## `F64.ceil`

```hez
F64.ceil() -> F64
```

Redondea hacia arriba.

## `F64.round`

```hez
F64.round() -> F64
```

Redondea al entero más cercano (los medios se alejan del cero).

## `F64.trunc`

```hez
F64.trunc() -> F64
```

Quita la parte decimal.

## `F64.pow`

```hez
F64.pow(y: F64) -> F64
```

El número elevado a `y`.

## `F64.abs`

```hez
F64.abs() -> F64
```

Valor absoluto.

## `Int.abs`

```hez
Int.abs() -> Int
```

Valor absoluto.

## `Int.pow`

```hez
Int.pow(exponent: Int) -> Int
```

Potencia entera.

