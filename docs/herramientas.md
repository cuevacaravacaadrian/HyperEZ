# Herramientas

## La orden `hez`

Cada orden tiene nombre en inglés y en español.

| Orden | Español | Qué hace |
|---|---|---|
| `hez new <nombre>` | `nuevo` | Crea un paquete (`hez.toml`, `src/main.hez` o `src/principal.hez`, `.gitignore`) |
| `hez check [ruta]` | `comprobar` | Analiza el programa y muestra los errores, sin generar código |
| `hez build [ruta]` | `construir` | Compila a un ejecutable nativo |
| `hez run [ruta] [args]` | `ejecutar` | Compila y ejecuta |
| `hez test [ruta] [filtro]` | `probar` | Compila en modo pruebas y ejecuta los bloques `test` |
| `hez fmt [rutas] [--check]` | `formatear` | Formatea archivos o carpetas; con `--check` solo indica cuáles cambiarían |
| `hez doc [ruta\|std] [-o carpeta]` | `documentar` | Genera documentación Markdown de los elementos públicos |
| `hez update [ruta]` | `actualizar` | Vuelve a descargar las dependencias `git` y renueva `hez.lock` |
| `hez lsp` | `servidor` | Inicia el servidor de lenguaje por la entrada y salida estándar |
| `hez languages` | `idiomas` | Lista los idiomas incluidos |
| `hez version` | `versión` | Muestra la versión y el clang que se usará |

Si no se indica una ruta, se busca un `hez.toml` en la carpeta actual o en las superiores.

### Opciones

| Opción | Qué hace |
|---|---|
| `--release`, `-O` | Optimiza (`clang -O2`) y omite la comprobación de desbordamiento |
| `-o <ruta>` | Ruta del ejecutable o de la carpeta de documentación |
| `--target <triple>` | Compila para otro sistema o arquitectura, por ejemplo `x86_64-unknown-linux-gnu` |
| `--lang <código>` | Idioma de los mensajes y de la plantilla de `hez new` |
| `--emit-ir` | Conserva el LLVM IR generado junto al ejecutable |
| `--times` | Muestra el tiempo de cada fase de la compilación |
| `--profile` | Mide las llamadas y el tiempo de cada función mientras se ejecuta el programa |
| `--sandbox`, `--aislado` | Compila en modo aislado para ejecutar código ajeno (ver abajo) |

### Variables de entorno

| Variable | Qué hace |
|---|---|
| `HEZ_CLANG` | Ruta de clang |
| `HEZ_CACHE` | Carpeta de la caché de compilación y de las dependencias `git` |
| `HEZ_IDIOMA` | Idioma de los mensajes |
| `NO_COLOR` | Desactiva los colores en los mensajes |
| `HEZ_LIMITE_MEMORIA` | Memoria máxima en MB de un programa aislado (256 por defecto) |
| `HEZ_LIMITE_CPU` | Segundos de CPU de un programa aislado (10 por defecto) |

### Modo aislado

`hez build --aislado` prepara un programa para ejecutar código que no es de confianza, como hace el bot de Discord
del proyecto:

- El compilador rechaza `std.fs`, `std.os` y `std.window` (E0312) y los bloques `extern` y `unsafe` (E0313) fuera
  de la biblioteca estándar.
- Al arrancar, el programa limita su memoria y su tiempo de CPU (un Job Object en Windows, `setrlimit` en Linux)
  y no puede crear otros procesos.
- Solo puede escribir, como mucho, 8 archivos con nombres simples en la carpeta actual, por ejemplo la imagen de
  `canvas.save_bmp`.

No es una máquina virtual: para un servicio público conviene ejecutarlo además con un usuario sin privilegios o
dentro de un contenedor.

### Códigos de salida

`hez` termina con 0 si todo va bien, con 1 si hay errores de compilación y con 2 si la orden está mal escrita. Con
`run`, devuelve el código de salida del programa. Un programa que se detiene por un error en ejecución, como un
índice fuera de rango, termina con 101.

## Formateador

`hez fmt` aplica un estilo único: sangría de 4 espacios, un espacio alrededor de los operadores, como mucho una
línea en blanco seguida y los textos tal como están. El formateador trabaja sobre los tokens: nunca cambia el
significado del programa, y formatear dos veces da el mismo resultado. Las pruebas del repositorio comprueban ambas
cosas sobre todos los archivos `.hez`.

## Documentación

`hez doc` recorre los módulos de un paquete y escribe un Markdown por módulo en `objetivo/doc`. Cada elemento
`pub` aparece con su firma y con el comentario `---` que lo precede. Un bloque `---` al principio del archivo,
separado por una línea en blanco, describe el módulo entero.

`hez doc std -o docs/biblioteca` genera la [referencia de la biblioteca estándar](biblioteca/README.md). Una prueba
falla si esa referencia no coincide con el código.

## Servidor de lenguaje

`hez lsp` implementa el protocolo LSP, así que sirve para cualquier editor compatible (VS Code, Neovim, Helix,
Zed…). Ofrece:

- Diagnósticos al abrir, al escribir y al guardar.
- Información al pasar el ratón: el tipo de cualquier expresión y la documentación de funciones y tipos.
- Ir a la definición, incluso de la biblioteca estándar.
- Autocompletado: miembros después de `.`, variables locales, elementos del módulo, palabras clave y nombres en el
  idioma del archivo.
- Ayuda de parámetros en las llamadas a funciones y constructores.
- Lista de símbolos del documento.
- Formateo del documento.

En Neovim, por ejemplo:

```lua
vim.lsp.start({ name = "hez", cmd = { "hez", "lsp" }, root_dir = vim.fs.root(0, { "hez.toml" }) })
```

## Depurador

Sin `--release`, `hez build` genera información de depuración DWARF: líneas, funciones, parámetros y variables
locales con sus tipos. Cualquier depurador que entienda DWARF puede usarla. Con gdb:

```sh
hez build programa.hez
gdb -x herramientas/depurador/hez_gdb.py <ejecutable>
(gdb) break total
(gdb) run
(gdb) info locals
```

`hez_gdb.py` enseña a gdb a mostrar los valores de HyperEZ: los textos como texto, las listas con sus elementos y
los opcionales como su valor o `none`. Los registros, las tuplas y las elecciones (con el nombre de la variante) se
ven sin necesidad del script.

```
xs = len 3 = {1, 2, 3}
name = "ana"
p = {x = 3, y = 1.5}
shape = {variant = circle}
maybe = 7
```

## Perfilador

`--profile` compila el programa con un contador en la entrada y la salida de cada función. Al terminar, el programa
escribe en la salida de error una tabla ordenada por tiempo propio:

```sh
hez run -O --profile rendimiento/programas/nbody.hez
```

```text
profile: 2863.577 ms total
  % self        calls      self ms     total ms  function
  55.69%      5000000     1594.732     2738.212  main.advance
  39.93%     50000020     1143.480     1143.480  std.math.sqrt
   4.38%            1      125.300     2863.543  main.main
```

- **calls**: veces que se llamó a la función.
- **self**: tiempo dentro de la función sin contar las funciones a las que llama.
- **total**: tiempo incluyendo las llamadas. En una función recursiva se cuenta una sola vez.

Cada llamada medida cuesta unos 44 ns (medido en Windows: nbody tarda 447 ms sin perfilar y 2880 ms perfilado). Las funciones muy cortas y muy llamadas, como `sqrt` en el
ejemplo, parecen más caras de lo que son. Los genéricos aparecen una vez por cada tipo con el que se usan, por
ejemplo `std.list.sort[Int]`. El ejecutable perfilado se guarda aparte, con el sufijo `_perfil`.

## Extensión de VS Code

La carpeta [`editores/vscode`](../editores/vscode) contiene la extensión `hyperez.hyperez`:

- Gramática de resaltado con las palabras clave de todos los idiomas.
- Fragmentos de código (`main`, `principal`, `record`, `choice`, `method`, `when`, `each`, `test` y sus formas en español).
- Cliente del servidor de lenguaje.
- Órdenes *Ejecutar* (Ctrl+F5 y botón ▶), *Depurar*, *Construir*, *Construir optimizado*, *Probar*, *Comprobar*,
  *Nuevo proyecto* y *Reiniciar servidor*.
- Depuración con F5 o con la orden *Depurar*: compila en modo depuración y lanza gdb mediante la extensión C/C++ de
  Microsoft (`ms-vscode.cpptools`), con los *pretty printers* ya cargados. Los puntos de ruptura se ponen en los
  archivos `.hez`. En `launch.json`, el tipo es `hez` y admite `programa`, `args` y `cwd`.
- Tareas de tipo `hez` y el detector de problemas `$hez`, para `tasks.json`.

| Ajuste | Valor por defecto | Qué hace |
|---|---|---|
| `hyperez.compilador` | vacío | Ruta de `hez`. Si está vacío, se busca en el `PATH`, en las carpetas de instalación y en `target/` |
| `hyperez.idioma` | vacío | Idioma de los mensajes |
| `hyperez.depurador` | vacío | Ruta de gdb. Si está vacío, se busca en el `PATH` y en `C:\msys64\ucrt64\bin` |

La extensión activa `editor.formatOnSave` para los archivos `.hez`. Se puede desactivar en los ajustes de VS Code,
dentro de `[hez]`.

Para empaquetarla: `cd editores/vscode && npm install && npx vsce package`.
