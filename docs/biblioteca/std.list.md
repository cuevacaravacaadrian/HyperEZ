# std.list

Operaciones sobre listas. Disponible en todo programa sin `use`.

## `List.is_empty`

```hez
List[T].is_empty() -> Bool
```

Indica si la lista está vacía.

## `List.first`

```hez
List[T].first() -> T?
```

El primer elemento, si existe.

## `List.last`

```hez
List[T].last() -> T?
```

El último elemento, si existe.

## `List.get`

```hez
List[T].get(i: Int) -> T?
```

El elemento en la posición `i`, si existe.

## `List.map`

```hez
List[T].map[U](f: (T) -> U) -> [U]
```

Aplica `f` a cada elemento.

## `List.filter`

```hez
List[T].filter(keep: (T) -> Bool) -> [T]
```

Los elementos que cumplen `keep`.

## `List.fold`

```hez
List[T].fold[A](start: A, f: (A, T) -> A) -> A
```

Combina los elementos de izquierda a derecha partiendo de `start`.

## `List.any`

```hez
List[T].any(check: (T) -> Bool) -> Bool
```

Indica si algún elemento cumple `check`.

## `List.all`

```hez
List[T].all(check: (T) -> Bool) -> Bool
```

Indica si todos los elementos cumplen `test`.

## `List.find`

```hez
List[T].find(check: (T) -> Bool) -> T?
```

El primer elemento que cumple `check`.

## `List.count`

```hez
List[T].count(check: (T) -> Bool) -> Int
```

Cuántos elementos cumplen `test`.

## `List.contains`

```hez
List[T: Equatable].contains(value: T) -> Bool
```

Indica si la lista contiene `value`.

## `List.index_of`

```hez
List[T: Equatable].index_of(value: T) -> Int?
```

Posición de la primera aparición de `value`.

## `List.slice`

```hez
List[T].slice(from: Int, to: Int) -> [T]
```

Los elementos entre `from` (incluido) y `to` (excluido), ajustados a los límites.

## `List.take`

```hez
List[T].take(n: Int) -> [T]
```

Los primeros `n` elementos.

## `List.skip`

```hez
List[T].skip(n: Int) -> [T]
```

Todos menos los primeros `n` elementos.

## `List.reversed`

```hez
List[T].reversed() -> [T]
```

La lista en orden inverso.

## `List.reverse`

```hez
List[T].reverse!()
```

Invierte la lista en su sitio.

## `List.extend`

```hez
List[T].extend!(other: [T])
```

Añade todos los elementos de `other` al final.

## `List.concat`

```hez
List[T].concat(other: [T]) -> [T]
```

Une dos listas en una nueva.

## `List.sort_by`

```hez
List[T].sort_by!(before: (T, T) -> Bool)
```

Ordena la lista en su sitio con un orden dado por `before` (estable).

## `List.sort`

```hez
List[T: Comparable].sort!()
```

Ordena la lista en su sitio de menor a mayor (estable).

## `List.sorted`

```hez
List[T: Comparable].sorted() -> [T]
```

Una copia ordenada de menor a mayor.

## `List.sorted_by`

```hez
List[T].sorted_by(before: (T, T) -> Bool) -> [T]
```

Una copia ordenada según `before`.

## `List.sum`

```hez
List[T: Numeric].sum() -> T
```

Suma de los elementos.

## `List.min`

```hez
List[T: Comparable].min() -> T?
```

El menor elemento, si la lista no está vacía.

## `List.max`

```hez
List[T: Comparable].max() -> T?
```

El mayor elemento, si la lista no está vacía.

## `List.enumerate`

```hez
List[T].enumerate() -> [(Int, T)]
```

Pares (posición, elemento).

## `List.zip`

```hez
List[T].zip[U](other: [U]) -> [(T, U)]
```

Pares formados con los elementos de ambas listas, hasta la más corta.

## `List.unique`

```hez
List[T: Equatable].unique() -> [T]
```

La lista sin elementos repetidos, conservando el primer orden de aparición.

## `repeat_value`

```hez
repeat_value[T](value: T, n: Int) -> [T]
```

Lista de `n` copias de `value`.

## `range_list`

```hez
range_list(from: Int, to: Int) -> [Int]
```

Lista de enteros de `from` a `to` (excluido).

