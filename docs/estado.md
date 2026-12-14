# Estado y limitaciones

Este documento recoge qué funciona y se ha verificado, qué funciona con limitaciones y qué no existe todavía.
Solo figura como verificado lo que se ha compilado y ejecutado de verdad.

## Plataformas

| Plataforma | Compilador `hez` | Programas generados | Verificado |
|---|---|---|---|
| Windows x86-64 | Sí | Sí (`x86_64-w64-windows-gnu`, clang de MSYS2) | Sí: todas las pruebas pasan en Windows 11 |
| Linux x86-64 | Sí | Sí (clang 21) | Sí: las 57 pruebas pasan en Ubuntu 26.04 (WSL 2), salvo la de gdb, que se omite porque no está instalado. Las ventanas X11 se han comprobado con WSLg |
| macOS | Igual que Linux | Igual que Linux | No: no se dispone de un Mac |
| Android | No aplica | Requiere el NDK de Android como clang y `--target aarch64-linux-android` | No: el NDK no está instalado |
| iOS | No aplica | Requiere Xcode, que solo existe en macOS | No |

Compilar para otra plataforma (`--target`) depende de que clang tenga las bibliotecas de C de esa plataforma. Sin
ellas, el enlace falla con un error de clang.

## Lenguaje y compilador

Funciona y está cubierto por pruebas:

- Registros, elecciones, genéricos con restricciones, interfaces estructurales y métodos sobre tipos genéricos.
- Opcionales, resultados, `?` y `else`. Cierres con captura por copia y estado propio.
- Módulos, paquetes, dependencias por ruta y por git, y `hez.lock`.
- Bloques `test`. `extern` para llamar a C, punteros en `unsafe`.
- Comprobación de límites y de división entre cero. Desbordamiento comprobado en depuración.
- Mensajes de error con la ubicación y el código fuente subrayado, en inglés, español, francés, portugués,
  italiano y alemán.

Limitaciones conocidas:

- **Memoria**: se gestiona por recuento de referencias, sin recolector de ciclos. Registros y listas tienen
  semántica de valor y no forman ciclos. No se ha demostrado que los cierres no puedan formarlos.
- **Concurrencia**: no hay hilos ni asincronía.
- **Interfaces**: solo se usan como restricción de genéricos (`T: Shape`), no como tipo de un valor (no hay
  `[Shape]` con tipos distintos dentro). Para eso se usan elecciones.
- **Depuración**: las compilaciones de depuración llevan DWARF: líneas, funciones, parámetros y variables locales
  con sus tipos. Una prueba automática lo comprueba con gdb, pero solo en Windows. Las variables se ven en el ámbito
  de la función, sin distinguir bloques interiores. Los registros que contienen su propio tipo (en caja) se
  muestran como una dirección.
- **Perfilado**: `--profile` instrumenta cada función, así que mide llamadas y tiempos exactos pero añade un coste
  fijo a cada llamada: medido en Windows con nbody, unos 44 ns por llamada (447 ms sin perfilar, 2880 ms
  perfilado, con 55 millones de llamadas). En funciones muy cortas ese coste domina, y
  la instrumentación impide que se inlineen. No muestra líneas. Para eso sirven los perfiladores externos
  (perf, VTune, Windows Performance Analyzer), aunque las compilaciones optimizadas no llevan información de
  depuración.
- **Recuperación de errores**: el analizador se recupera de paréntesis y llaves sin cerrar, pero un error de
  sintaxis puede producir algún mensaje poco preciso, como `se esperaba {` en una condición incompleta.
- **Texto**: `len` y `slice` usan posiciones en bytes. `to_upper` y `to_lower` cubren el alfabeto latino, el griego
  y el cirílico, pero no las reglas especiales de otros alfabetos.
- **Booleanos**: se muestran como `true` y `false` también en los programas en español.

## Paquetes

- No hay registro central de paquetes: una dependencia con solo `version` da un error. Las dependencias `git`
  necesitan tener `git` instalado.
- No se resuelven versiones. Si dos paquetes piden la misma dependencia desde orígenes distintos, la compilación
  se detiene con un error.
- Dentro de una dependencia, sus módulos se importan con el nombre que le da el paquete que la usa.

## Gráficos

- `std.canvas`: lienzos en memoria con figuras, texto, transparencia y archivos BMP. Es C portable sin dependencias,
  probado en Windows y en Linux.
- `std.window`: ventanas con eventos de teclado y ratón. Win32+GDI en Windows y X11 en Linux. En ambos se ha
  comprobado leyendo los píxeles de una ventana abierta: en Windows con una captura de pantalla, en Linux (WSLg) con
  `XGetImage`. En Linux con Wayland puro funciona mediante XWayland. Los eventos de teclado y ratón se han probado
  con el juego de ejemplo en Windows, no de forma automática.
- No hay aceleración por GPU, widgets (botones, cuadros de texto…), fuentes del sistema ni imágenes PNG o JPEG.
  La fuente incluida es de 5×7 píxeles y cubre ASCII, las vocales con tilde, la ü, la ñ, ¿ y ¡.
- No hay ventanas en macOS, Android ni iOS.

## Herramientas

| Herramienta | Estado |
|---|---|
| `hez` (new, check, build, run, test, fmt, doc, update, lsp) | Funciona; probado en Windows y Linux |
| Servidor de lenguaje | Probado con una sesión LSP completa en las pruebas automáticas |
| Extensión de VS Code | Empaquetada e instalada en VS Code en Windows. Su interfaz no se ha probado de forma automática |
| Depurador | gdb con los *pretty printers* de HyperEZ, probado de forma automática (modo por lotes y modo MI). La depuración desde la interfaz de VS Code (extensión C/C++) no se ha probado de forma automática |
| Scripts de instalación | `instalar.ps1` y `descargar.ps1` probados en Windows. `descargar.sh` probado en Linux (WSL) con un paquete local. `instalar.sh` probado con Git Bash, no en Linux |
| Publicación | [.github/workflows/publicar.yml](../.github/workflows/publicar.yml) compila los binarios de Windows, Linux y macOS y la extensión al subir una etiqueta `v*`. Todavía no se ha ejecutado, así que aún no hay binarios publicados y los instaladores de una sola orden fallarán hasta la primera publicación |
| Perfilador | `hez run --profile`, probado de forma automática en Windows y Linux |
| Integración continua | [.github/workflows/pruebas.yml](../.github/workflows/pruebas.yml), Linux y Windows, solo se lanza a mano. Todavía no se ha ejecutado en GitHub |
| Rendimiento | Comparación medida con C en Windows: [rendimiento/README.md](../rendimiento/README.md) |
