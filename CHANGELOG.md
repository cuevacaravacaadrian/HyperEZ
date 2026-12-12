# Cambios

## 2.0.0 (sin publicar)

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
