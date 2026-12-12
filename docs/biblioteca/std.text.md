# std.text

Operaciones sobre `Text` y `Char`. Disponible en todo programa sin `use`.

## `Text.contains`

```hez
Text.contains(part: Text) -> Bool
```

Indica si el texto contiene `part`.

## `Text.starts_with`

```hez
Text.starts_with(prefix: Text) -> Bool
```

Indica si el texto empieza por `prefix`.

## `Text.ends_with`

```hez
Text.ends_with(suffix: Text) -> Bool
```

Indica si el texto termina en `suffix`.

## `Text.find`

```hez
Text.find(part: Text) -> Int?
```

Posición en bytes de la primera aparición de `part`, si existe.

## `Text.find_from`

```hez
Text.find_from(part: Text, from: Int) -> Int?
```

Posición en bytes de la primera aparición de `part` a partir de `from`.

## `Text.find_last`

```hez
Text.find_last(part: Text) -> Int?
```

Posición en bytes de la última aparición de `part`, si existe.

## `Text.count`

```hez
Text.count(part: Text) -> Int
```

Cuántas veces aparece `part` sin solaparse.

## `Text.replace`

```hez
Text.replace(from: Text, to: Text) -> Text
```

Sustituye todas las apariciones de `from` por `to`.

## `Text.split`

```hez
Text.split(separator: Text) -> [Text]
```

Divide el texto en cada aparición de `separator` (con separador vacío, en caracteres).

## `Text.words`

```hez
Text.words() -> [Text]
```

Palabras separadas por espacios en blanco.

## `Text.lines`

```hez
Text.lines() -> [Text]
```

Líneas del texto, sin los saltos de línea.

## `Text.trim`

```hez
Text.trim() -> Text
```

Quita los espacios en blanco de ambos extremos.

## `Text.trim_start`

```hez
Text.trim_start() -> Text
```

Quita los espacios en blanco del principio.

## `Text.trim_end`

```hez
Text.trim_end() -> Text
```

Quita los espacios en blanco del final.

## `Text.to_upper`

```hez
Text.to_upper() -> Text
```

El texto en mayúsculas.

## `Text.to_lower`

```hez
Text.to_lower() -> Text
```

El texto en minúsculas.

## `Text.repeat`

```hez
Text.repeat(n: Int) -> Text
```

El texto repetido `n` veces.

## `Text.reversed`

```hez
Text.reversed() -> Text
```

El texto con sus caracteres en orden inverso.

## `Text.char_count`

```hez
Text.char_count() -> Int
```

Número de caracteres (no de bytes).

## `Text.is_empty`

```hez
Text.is_empty() -> Bool
```

Indica si el texto está vacío.

## `join`

```hez
join(parts: [Text], separator: Text) -> Text
```

Une los textos de `parts` intercalando `separator`.

## `Text.pad_start`

```hez
Text.pad_start(width: Int, fill: Char) -> Text
```

Rellena por la izquierda con `fill` hasta tener `width` caracteres.

## `Text.pad_end`

```hez
Text.pad_end(width: Int, fill: Char) -> Text
```

Rellena por la derecha con `fill` hasta tener `width` caracteres.

## `Text.strip_prefix`

```hez
Text.strip_prefix(prefix: Text) -> Text?
```

Elimina `prefix` del principio si está presente.

## `Text.strip_suffix`

```hez
Text.strip_suffix(suffix: Text) -> Text?
```

Elimina `suffix` del final si está presente.

## `F64.to_fixed`

```hez
F64.to_fixed(digits: Int) -> Text
```

Escribe el número con `digits` decimales.

## `Int.to_radix`

```hez
Int.to_radix(base: Int) -> Text
```

Escribe el número en la base indicada (2 a 36).

## `Char.to_upper`

```hez
Char.to_upper() -> Char
```

El carácter en mayúscula.

## `Char.to_lower`

```hez
Char.to_lower() -> Char
```

El carácter en minúscula.

## `Char.is_digit`

```hez
Char.is_digit() -> Bool
```

Indica si es un dígito decimal.

## `Char.is_letter`

```hez
Char.is_letter() -> Bool
```

Indica si es una letra.

## `Char.is_whitespace`

```hez
Char.is_whitespace() -> Bool
```

Indica si es un espacio en blanco.

## `Char.is_upper`

```hez
Char.is_upper() -> Bool
```

Indica si es una letra mayúscula.

## `Char.is_lower`

```hez
Char.is_lower() -> Bool
```

Indica si es una letra minúscula.

## `Char.digit_value`

```hez
Char.digit_value() -> Int?
```

Valor numérico de un dígito decimal.

