# Limitador

Una aplicación gráfica completa escrita solo en HyperEZ, pensada para llevar el lenguaje al límite y descubrir qué
hay que mejorar. Tiene unas 2700 líneas repartidas en 17 módulos, 25 pruebas y siete escenas que se manejan con el
ratón y el teclado.

![Terreno](capturas/terreno.png)

| | |
|---|---|
| ![Galería 3D](capturas/galeria.png) | ![Física](capturas/fisica.png) |
| ![Fractal](capturas/fractal.png) | ![Partículas](capturas/particulas.png) |
| ![Vida](capturas/vida.png) | ![Laboratorio](capturas/laboratorio.png) |

## Ejecutar

```sh
hez run limitador --release
```

| Tecla | Acción |
|---|---|
| `1`…`7`, `Tab` | Cambiar de escena |
| Ratón | Cada escena responde a clics, arrastres y rueda |
| `P` | Guardar una captura en BMP |
| `F1`, `H` | Ayuda |
| `Esc` | Salir |

Opciones, después de `--`:

| Opción | Efecto |
|---|---|
| `--demo <s>` | Recorre las escenas, `s` segundos cada una, y sale |
| `--sin-ventana` | Dibuja sin ventana y mide cada escena |
| `--fotogramas <n>` | Fotogramas por escena sin ventana (120 por defecto) |
| `--capturas <carpeta>` | Guarda los fotogramas en BMP |
| `--cada <n>` | Guarda uno de cada `n` fotogramas |
| `--estres` | Pone todas las escenas al máximo |
| `--automatico` | Maneja cada escena sola: gira la cámara, acerca el fractal, lanza planeadores |
| `--escena <n>` | Solo la escena `n` (1 a 7) sin ventana |

```sh
hez test limitador
hez run limitador --release -- --sin-ventana --estres
hez run limitador --release -- --sin-ventana --automatico --escena 5 --capturas fotos --cada 10
```

## Escenas

| Escena | Qué pone a prueba |
|---|---|
| Galería 3D | Rasterizador por software con búfer de profundidad, iluminación, niebla y alambre; hasta 9 mallas con 64 segmentos |
| Terreno | Ruido fractal, mallas de hasta 160 × 160 vértices, agua animada, cierres que capturan otros valores |
| Partículas | Hasta 100 000 partículas en listas paralelas, mezcla aditiva y estelas píxel a píxel |
| Física | Hasta 3000 bolas con choques elásticos y rejilla espacial (listas de listas) |
| Fractal | Mandelbrot suavizado, cálculo progresivo por filas, zoom con clic y rueda |
| Vida | Juego de la vida de Conway, patrones leídos de textos de varias líneas |
| Laboratorio | Doce pruebas de rendimiento: ordenar, diccionarios, texto, cierres, recursión, genéricos, errores, patrones, reales, matrices y archivos |

## Organización

```
limitador/
├── hez.toml
└── src/
    ├── main.hez              aplicación, pestañas, panel, modos sin ventana y de demostración
    ├── motor/                vectores y matrices (en inglés), color, ruido, mallas y rasterizador
    ├── ui/                   entrada de teclado y ratón, botones, deslizadores, casillas y gráficas
    ├── escenas/              las siete escenas y lo que comparten
    └── sistemas/             opciones de la línea de órdenes y pruebas del laboratorio
```

`motor/vec.hez` está escrito en inglés (`#en`) y el resto en español: los dos idiomas se mezclan en el mismo paquete.

## Rendimiento

Con `--sin-ventana --estres --fotogramas 60 --release`, en un Intel Core de 11.ª generación con Windows 11, cada
fotograma de 1024 × 640 tarda:

| Escena | ms por fotograma |
|---|---:|
| Galería 3D (9 mallas, ≈ 40 000 triángulos) | 5.8 |
| Terreno (160 × 160) | 10.3 |
| Partículas | 0.9 |
| Física (3000 bolas, 8 subpasos) | 7.1 |
| Fractal (3000 iteraciones) | 4.2 |
| Vida (600 generaciones/s) | 2.5 |
| Laboratorio | 9.0 |

## Lo que encontró

Escribir esta aplicación sacó a la luz fallos y carencias del lenguaje que ya están corregidos:

- Las constantes no admitían registros, tuplas, listas ni variantes.
- No había textos de varias líneas: ahora existen `"""…"""`, con interpolación y sangría recortada.
- Un `if … else if …` usado como instrucción exigía que todas las ramas tuvieran el mismo tipo.
- Los valores por defecto de los campos se resolvían en el módulo de quien construía el valor y no podían usar
  los parámetros genéricos del tipo.
- Los cierres no podían declarar su tipo de retorno, así que no podían usar `fail` ni `?`.
- `hez run archivo.hez -- args` pasaba el `--` al programa.
- `hez fmt` quitaba la sangría a una función `= expresión` partida en dos líneas.
- Ordenar listas `Comparable` llamaba a un cierre en cada comparación; ahora es un 10 % más rápido que `qsort` de C.
- El plegado de constantes no conocía `!=`, `<=` ni `>=` entre reales.
