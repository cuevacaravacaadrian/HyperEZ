# Rendimiento

`programas/` contiene seis programas, cada uno escrito en HyperEZ y en C de forma equivalente: mismo algoritmo y
misma salida. `medir.py` compila los dos lados, comprueba que la salida coincide y mide el tiempo de ejecución.

```sh
python rendimiento/medir.py              # 5 ejecuciones por programa
HEZ_REPETICIONES=10 python rendimiento/medir.py
```

El resultado se guarda en `rendimiento/objetivo/resultados.md`.

| Programa | Qué mide |
|---|---|
| `fibonacci` | Llamadas recursivas: `fib(35)` |
| `criba` | Criba de Eratóstenes hasta 20 millones: escritura en una lista grande |
| `nbody` | Simulación de cinco cuerpos, 5 millones de pasos: aritmética real y campos de registros dentro de una lista |
| `diccionario` | 2 millones de inserciones y búsquedas en `Map[Int, Int]` |
| `textos` | Construir un millón de textos, unirlos, dividir el resultado y buscar en él |
| `ordenar` | Ordenar 2 millones de enteros aleatorios |

## Resultados

Medido el 13 de diciembre de 2026:

- Procesador Intel Core de 11.ª generación (Intel64 familia 6, modelo 140), Windows 11.
- C: clang 23.1.5 con `-O2`. HyperEZ: `hez build --release`, que usa el mismo clang.
- Mediana de 9 ejecuciones (`HEZ_REPETICIONES=9`), en tiempo real, incluido el arranque del proceso.

| Programa | HyperEZ (s) | C (s) | Relación |
|---|---:|---:|---:|
| criba | 0.197 | 0.144 | 1.37× |
| diccionario | 0.480 | 0.231 | 2.08× |
| fibonacci | 0.033 | 0.031 | 1.08× |
| nbody | 0.443 | 0.253 | 1.75× |
| ordenar | 0.248 | 0.277 | 0.90× |
| textos | 0.176 | 0.095 | 1.86× |

Una relación de 1,27× significa que HyperEZ tarda un 27 % más que C. Por debajo de 1, HyperEZ es más rápido.

## Comparación con Python

Cada programa tiene también una versión en Python con el mismo algoritmo y la misma salida.
`comparar_python.py` la ejecuta una vez, comprueba la salida y la pone junto a la última medición de `medir.py`
en `rendimiento/objetivo/python.md`.

```sh
python rendimiento/comparar_python.py
```

Con Python 3.15.2 en el mismo equipo, una ejecución por programa:

| Programa | HyperEZ (s) | Python (s) | Python / HyperEZ |
|---|---:|---:|---:|
| criba | 0.197 | 5.86 | 30× |
| diccionario | 0.480 | 1.19 | 2× |
| fibonacci | 0.033 | 0.86 | 26× |
| nbody | 0.443 | 20.84 | 47× |
| ordenar | 0.248 | 1.66 | 7× |
| textos | 0.176 | 0.38 | 2× |

La diferencia es grande donde el trabajo está en bucles de aritmética y pequeña en `diccionario` y `textos`,
porque ahí Python pasa casi todo el tiempo dentro de su `dict` y sus funciones de texto, escritas en C.

## Cómo leerlos

- HyperEZ comprueba los límites en cada acceso a una lista y mantiene recuentos de referencias. C no hace ninguna
  de las dos cosas. Esa es la mayor parte de la diferencia en `criba` y `nbody`.
- `diccionario` compara la tabla hash de la biblioteca estándar, escrita en HyperEZ y genérica, con una tabla
  hecha a medida en C para enteros.
- `textos` reserva memoria para cada texto y cada trozo, igual que la versión en C. Desde que la interpolación
  escribe los enteros directamente en el texto final, con una sola reserva, bajó de 2,92× a 1,86×. El resto de la
  diferencia viene del recuento de referencias.
- `ordenar` usa el ordenamiento de `std.list`: inserción en tramos de 32 y mezcla ascendente, comparando con `<`
  sin llamar a un cierre. La versión en C usa `qsort`, que sí llama a una función en cada comparación.
- En `fibonacci`, clang optimiza la recursión de forma parecida en los dos lados. Ambos tardan unos 30 ms, y una
  parte de ese tiempo es el arranque del proceso.
