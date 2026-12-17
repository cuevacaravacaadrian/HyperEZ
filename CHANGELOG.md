# Cambios

## 2.1.0 (2026-12-14)

### Idiomas
- Cuatro idiomas nuevos: francés (`#fr`), portugués (`#pt`), italiano (`#it`) y alemán (`#de`), con sus palabras
  clave, unos 120 nombres de la biblioteca cada uno y todos los mensajes del compilador y de ejecución traducidos.
- `hez new --lang fr|pt|it|de` crea el proyecto en ese idioma.
- Los errores muestran los tipos con los nombres del idioma del archivo: en un archivo `#es` dicen `Entero` y
  `Texto` en lugar de `Int` y `Text`.
- `hez build`, `run`, `test` y `check` hablan el idioma del paquete (`language` en `hez.toml`) cuando no se
  indica `--lang` ni `HEZ_IDIOMA`.

### Lenguaje
- Textos de varias líneas con `"""…"""`, con interpolación y la sangría del cierre recortada.
- Los cierres pueden declarar su tipo de retorno: `(t: Text) -> Int ! Text => …`, y así usar `fail` y `?`.
- Las constantes pueden ser registros, tuplas, listas y variantes.
- Los valores por defecto de los campos se evalúan en el módulo del tipo y pueden usar sus parámetros genéricos.
- Un `if … else if …` usado como instrucción ya no exige que las ramas tengan el mismo tipo.

### Herramientas
- `hez build --aislado` (`--sandbox`): rechaza `std.fs`, `std.os`, `std.window`, `extern` y `unsafe`, y el
  programa limita su memoria, su CPU, sus procesos y los archivos que escribe. Ver [herramientas](docs/herramientas.md).
- [`proyectos/externos-relacion/bot-discord`](proyectos/externos-relacion/bot-discord): el bot del servidor de
  Discord oficial, con un playground que compila HyperEZ en modo aislado.
- [`proyectos/externos-relacion/web`](proyectos/externos-relacion/web): la web oficial, con portada en los
  seis idiomas, toda la documentación, un traductor de código, el diccionario completo y el catálogo de errores.

### Correcciones
- `hez run archivo.hez -- args` ya no pasa `--` al programa.
- `hez fmt` conserva la sangría de un cuerpo `= expresión` partido en dos líneas.
- El plegado de constantes reconoce `!=`, `<=` y `>=` entre reales.

### Rendimiento
- `sort!` compara directamente en las listas `Comparable`, ordena tramos cortos por inserción y salta mezclas de
  tramos ya ordenados: el benchmark `ordenar` pasa de 0,98× a 0,89× el tiempo de C.

### Limitador
- [`limitador/`](limitador): una aplicación gráfica completa en HyperEZ (3D por software, interfaz, partículas,
  física, fractales, el juego de la vida y un laboratorio de rendimiento) que sirve de prueba de carga del lenguaje.
- `--automatico` maneja cada escena sola y `--escena <n>` graba solo una, para capturas y vídeos.

### Rendimiento y difusión
- Versiones en Python de los seis benchmarks y `rendimiento/comparar_python.py`: HyperEZ va de 2× a 47× más rápido.
- [`publicidad/`](publicidad): siete vídeos verticales generados por código, con voz, subtítulos y fragmentos
  ejecutados de verdad.

## 2.0.0 (2026-12-13)

HyperEZ 2.0 está escrito desde cero, con sintaxis, compilador y herramientas nuevos.

### Lenguaje
- Sintaxis nueva, en inglés y en español (`#es`). Los módulos de los dos idiomas se pueden usar entre sí.
- Registros, elecciones con datos, genéricos con restricciones, interfaces estructurales y métodos.
- Opcionales `T?` y resultados `T ! E` con `?`, `else`, `fail` y métodos (`map`, `value_or`, `unwrap`…).
- `when` exhaustivo con guardas, alternativas y rangos. `break`, `next`, `return` y `fail` como expresiones.
- Cierres con captura, inferencia de tipos de sus parámetros, parámetros `var`, interpolación de textos.
- Bloques `test`, `extern` para llamar a C y punteros dentro de `unsafe`.

### Compilador
- Generación de LLVM IR y ejecutables nativos con clang, también para otros sistemas (`--target`).
- Recuento de referencias con copia al escribir.
- Comprobación de límites, división entre cero y desbordamiento en depuración.
- Información de depuración DWARF.
- Mensajes de error en inglés y en español, con el código fuente subrayado. El analizador se recupera de
  paréntesis y llaves sin cerrar.

### Biblioteca estándar
- Texto, listas, diccionarios, matemáticas, archivos, sistema, tiempo y números aleatorios.
- `std.canvas` para dibujar y `std.window` para ventanas con teclado y ratón (Win32 y X11).

### Herramientas
- `hez`: `new`, `run`, `build`, `check`, `test`, `fmt`, `doc`, `update` y `lsp`, con nombres también en español.
- Paquetes con `hez.toml`, dependencias por ruta y por git, y `hez.lock`.
- Servidor de lenguaje y extensión de VS Code con depuración mediante gdb.
- Perfilador instrumentado: `hez run --profile`.
- Instaladores para Windows, Linux y macOS, y binarios precompilados al publicar una versión.

### Seguridad y robustez
- El entorno de ejecución comprueba los productos de tamaños antes de reservar memoria, valida las dimensiones de
  los lienzos y rechaza BMP mal formados.
- Las dependencias git validan URL, referencias y commits antes de llamar a git. `HEZ_SIN_DESCARGAS=1` impide
  descargas.
- La extensión de VS Code respeta la confianza de la carpeta y ejecuta `hez` sin intérprete de órdenes.
- Los instaladores comprueban sumas SHA-256.
- 1900 programas mutados al azar no hacen fallar al compilador.

### Rendimiento
- La interpolación de textos reserva memoria una sola vez y escribe los enteros directamente: `textos` pasa de
  2,92× a 1,91× el tiempo de C.
