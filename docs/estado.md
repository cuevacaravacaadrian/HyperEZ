# Estado y limitaciones

Este documento recoge qué funciona y se ha verificado, qué funciona con limitaciones y qué no existe todavía.
Solo figura como verificado lo que se ha compilado y ejecutado de verdad.

## Plataformas

| Plataforma | Compilador `hez` | Programas generados | Verificado |
|---|---|---|---|
| Windows x86-64 | Sí | Sí (`x86_64-w64-windows-gnu`, clang de MSYS2) | Sí: todas las pruebas pasan en Windows 11 |
| Linux x86-64 | Debería compilar (Rust portable, sin código específico) | El entorno en C usa POSIX y se compila con `-fPIC` | No: falta una máquina o una integración continua con Linux |
| macOS | Igual que Linux | Igual que Linux | No: no se dispone de un Mac |
| Android | No aplica | Requiere el NDK de Android como clang y `--target aarch64-linux-android` | No: el NDK no está instalado |
| iOS | No aplica | Requiere Xcode, que solo existe en macOS | No |

Compilar para otra plataforma (`--target`) depende de que clang tenga las bibliotecas de C de esa plataforma. Sin
ellas, el enlace falla con un error de clang.

## Lenguaje y compilador

Funciona y está cubierto por pruebas:

- Registros, elecciones, genéricos con restricciones, interfaces estructurales y métodos sobre tipos genéricos.
- Opcionales, resultados, `?` y `else`. Cierres con captura por copia y estado propio.
- Módulos, paquetes y dependencias por ruta.
- Bloques `test`. `extern` para llamar a C, punteros en `unsafe`.
- Comprobación de límites y de división entre cero. Desbordamiento comprobado en depuración.
- Mensajes de error con la ubicación y el código fuente subrayado, en inglés y en español.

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
- **Perfilado**: no hay un perfilador propio. Los ejecutables son nativos, así que funcionan con perfiladores
  externos (perf, VTune, Windows Performance Analyzer). Las compilaciones optimizadas no llevan información de
  depuración.
- **Recuperación de errores**: tras un error de sintaxis grave pueden aparecer errores en cascada.
- **Texto**: `len` y `slice` usan posiciones en bytes. `to_upper` y `to_lower` cubren el alfabeto latino, el griego
  y el cirílico, pero no las reglas especiales de otros alfabetos.
- **Booleanos**: se muestran como `true` y `false` también en los programas en español.

## Paquetes

- Solo hay dependencias por ruta local. El manifiesto acepta `git` y `version`, pero todavía no se descargan.
- No hay archivo de bloqueo ni registro central de paquetes.

## Interfaces gráficas

No hay biblioteca gráfica. Un programa puede llamar a cualquier API de C mediante `extern` (por ejemplo, la API de
ventanas de Windows con `extern "user32"`), pero la biblioteca estándar no ofrece ventanas, dibujo ni eventos.

## Herramientas

| Herramienta | Estado |
|---|---|
| `hez` (new, check, build, run, test, fmt, doc, lsp) | Funciona; probado en Windows |
| Servidor de lenguaje | Probado con una sesión LSP completa en las pruebas automáticas |
| Extensión de VS Code | Empaquetada e instalada en VS Code en Windows. Su interfaz no se ha probado de forma automática |
| Depurador | gdb con los *pretty printers* de HyperEZ, probado de forma automática (modo por lotes y modo MI). La depuración desde la interfaz de VS Code (extensión C/C++) no se ha probado de forma automática |
| Scripts de instalación | `instalar.ps1` probado en Windows. `instalar.sh` probado con Git Bash, no en Linux |
| Rendimiento | Comparación medida con C en Windows: [rendimiento/README.md](../rendimiento/README.md) |
