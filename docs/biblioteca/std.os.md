# std.os

Sistema operativo: variables de entorno, órdenes externas y espera.

## `env`

```hez
env(name: Text) -> Text?
```

Valor de una variable de entorno.

## `run`

```hez
run(command: Text) -> Int
```

Ejecuta una orden del sistema y devuelve su código de salida.

## `sleep_ms`

```hez
sleep_ms(ms: Int)
```

Detiene el programa durante `ms` milisegundos.

## `is_windows`

```hez
is_windows() -> Bool
```

Indica si el programa se ejecuta en Windows.

## `args`

```hez
args() -> [Text]
```

Argumentos del programa (sin el nombre del ejecutable).

