# std.map

Diccionario `Map[K, V]`: tabla hash que conserva el orden de inserción. Disponible sin `use`.

## `Map`

```hez
Map[K: Equatable, V] {
    entries: [Entry[K, V]?] = []
    index: [Int] = []
    live: Int = 0
}
```

Asociación de claves a valores. Se crea con `Map[K, V]()` o con `map_from(pares)`.

## `Map.set`

```hez
Map.set!(key: K, value: V)
```

Asocia `value` a `key`, sustituyendo el valor anterior si lo había.

## `Map.get`

```hez
Map.get(key: K) -> V?
```

El valor asociado a `key`, si existe.

## `Map.get_or`

```hez
Map.get_or(key: K, fallback: V) -> V
```

El valor asociado a `key`, o `fallback` si no existe.

## `Map.contains`

```hez
Map.contains(key: K) -> Bool
```

Indica si existe la clave `key`.

## `Map.remove`

```hez
Map.remove!(key: K) -> V?
```

Elimina `key` y devuelve su valor, si existía.

## `Map.len`

```hez
Map.len() -> Int
```

Número de claves.

## `Map.is_empty`

```hez
Map.is_empty() -> Bool
```

Indica si no hay claves.

## `Map.clear`

```hez
Map.clear!()
```

Elimina todas las claves.

## `Map.keys`

```hez
Map.keys() -> [K]
```

Las claves en orden de inserción.

## `Map.values`

```hez
Map.values() -> [V]
```

Los valores en orden de inserción.

## `Map.pairs`

```hez
Map.pairs() -> [(K, V)]
```

Los pares (clave, valor) en orden de inserción.

## `Map.to_text`

```hez
Map.to_text() -> Text
```

Representación `{clave: valor, ...}` en orden de inserción.

## `map_from`

```hez
map_from[K: Equatable, V](pairs: [(K, V)]) -> Map[K, V]
```

Crea un diccionario a partir de pares (clave, valor).

