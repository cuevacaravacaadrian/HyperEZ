# std.time

Tiempo: reloj del sistema y medición de duraciones.

## `now_ms`

```hez
now_ms() -> Int
```

Milisegundos desde el 1 de enero de 1970 (UTC).

## `Stopwatch`

```hez
Stopwatch { start: Int }
```

Cronómetro basado en el reloj monótono.

## `stopwatch`

```hez
stopwatch() -> Stopwatch
```

Crea un cronómetro que empieza a contar ahora.

## `Stopwatch.elapsed_ns`

```hez
Stopwatch.elapsed_ns() -> Int
```

Nanosegundos transcurridos.

## `Stopwatch.elapsed_ms`

```hez
Stopwatch.elapsed_ms() -> F64
```

Milisegundos transcurridos.

## `Stopwatch.restart`

```hez
Stopwatch.restart!()
```

Vuelve a empezar desde cero.

