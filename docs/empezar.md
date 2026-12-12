# Primeros pasos

## Requisitos

| Herramienta | Para qué | Cómo conseguirla |
|---|---|---|
| Rust 1.99 | Compilar el compilador (no hace falta con el binario precompilado) | [rustup.rs](https://rustup.rs). `rust-toolchain.toml` fija la versión y rustup la instala sola |
| clang | Generar ejecutables nativos a partir del LLVM IR | Windows: MSYS2 (`pacman -S mingw-w64-ucrt-x86_64-clang`). Linux: el paquete `clang` de la distribución. macOS: `xcode-select --install` (sin probar) |
| VS Code (opcional) | Editar con resaltado, diagnósticos y autocompletado | [code.visualstudio.com](https://code.visualstudio.com) |

`hez` busca clang en este orden: la variable `HEZ_CLANG`, el `PATH` y las rutas de instalación habituales
(`C:\msys64\ucrt64\bin`, `C:\Program Files\LLVM\bin`…). `hez version` muestra cuál ha encontrado.

## Instalación

Hay cuatro formas. Todas dejan la orden `hez` lista; clang se instala aparte (ver la tabla de requisitos).

**Binario precompilado.** Descarga la última versión publicada:

```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/cuevacaravacaadrian/HyperEZ/main/herramientas/instalar/descargar.ps1 | iex
```

```sh
# Linux x86-64 y macOS Apple Silicon
curl -fsSL https://raw.githubusercontent.com/cuevacaravacaadrian/HyperEZ/main/herramientas/instalar/descargar.sh | sh
```

**Con Cargo**, en cualquier sistema con Rust:

```sh
cargo install --git https://github.com/cuevacaravacaadrian/HyperEZ hez --locked
```

**Desde el código.** Desde la raíz del repositorio:

```sh
# Windows (PowerShell)
./herramientas/instalar/instalar.ps1

# Linux y macOS
./herramientas/instalar/instalar.sh
```

El script compila `hez` en modo optimizado y lo copia a `%LOCALAPPDATA%\HyperEZ\bin` (Windows) o a
`~/.hyperez/bin` (Linux y macOS). También instala la extensión de VS Code si encuentra `code` y `npm`. Después,
añade esa carpeta al `PATH`.

**Sin instalar nada**: `cargo run --release -p hez -- <orden>` o `target/release/hez`.

| Variable | Para qué |
|---|---|
| `HEZ_DESTINO` | Carpeta donde instalan `hez` los scripts |
| `HEZ_ARCHIVO` | Archivo o URL que descargan `descargar.ps1` y `descargar.sh` en lugar de la última publicación |

## El primer programa

Crea `hola.hez`:

```hez
main() {
    name = "world"
    print("Hello, {name}!")
}
```

```salida
Hello, world!
```

```sh
hez run hola.hez            # compila y ejecuta
hez build hola.hez          # solo compila; muestra la ruta del ejecutable
hez build --release hola.hez -o hola.exe
```

Un archivo suelto se compila en una caché (`%LOCALAPPDATA%\HyperEZ\cache` o `~/.cache/hyperez`) y solo se recompila
si cambia. Los argumentos que van detrás del archivo se pasan al programa: `hez run contar.hez texto.txt`.

## Un paquete

```sh
hez new agenda --lang es
cd agenda
hez run
```

`hez new` crea esta estructura:

```
agenda/
  hez.toml
  src/principal.hez
  .gitignore
```

```toml
[package]
name = "agenda"
version = "0.1.0"
language = "es"

[dependencies]
utilidades = { path = "../utilidades" }
colores = { git = "https://example.com/colores.git", tag = "v1.2" }
```

- El módulo raíz es `src/main.hez` o `src/principal.hez` para un programa, y `src/lib.hez` o
  `src/biblioteca.hez` para una biblioteca.
- Cada archivo de `src/` es un módulo: `src/datos/csv.hez` se importa con `use datos.csv`.
- Una dependencia se indica por `path` o por `git`. El módulo raíz de una dependencia se importa con su nombre, y
  el resto con `use nombre.modulo`. Las dependencias de una dependencia también se cargan.
- En una dependencia `git` se puede fijar `tag`, `branch` o `rev` (un commit). Sin ninguno, se usa la rama principal
  del repositorio.
- La primera compilación descarga cada repositorio en la caché y escribe en `hez.lock` el commit usado. Las
  siguientes usan ese commit sin conectarse a la red. Conviene guardar `hez.lock` en el control de versiones.
- `hez update` (o `hez actualizar`) vuelve a consultar los repositorios y renueva `hez.lock`.
- Los ejecutables se generan en `objetivo/depuracion` y `objetivo/optimizado`.
- En un paquete, los argumentos del programa van después de `--`: `hez run -- añadir "Comprar pan"`.

[ejemplos/tareas](../ejemplos/tareas) es un paquete completo con varios módulos, que guarda sus datos en un archivo.

## Visual Studio Code

1. Instala la extensión (el script de instalación lo hace, o bien: `cd editores/vscode && npm install &&
   npx vsce package` y después *Extensions → Install from VSIX*).
2. Abre una carpeta con archivos `.hez`.
3. Al escribir aparecen los errores subrayados, el autocompletado (también tras un `.`), la ayuda de parámetros y la
   información al pasar el ratón. F12 lleva a la definición, incluso dentro de la biblioteca estándar.
4. El botón ▶ de la barra del editor, o Ctrl+F5, ejecuta el archivo o el paquete. La paleta de órdenes tiene
   *HyperEZ: Construir*, *Probar*, *Comprobar* y *Nuevo proyecto*.
5. Para depurar, pon un punto de ruptura junto al número de línea y pulsa F5. Hace falta gdb (en Windows,
   `pacman -S mingw-w64-ucrt-x86_64-gdb`) y la extensión C/C++ de Microsoft.
6. Al guardar, el archivo se formatea solo (`editor.formatOnSave`, activado por la extensión para `.hez`). También
   se puede formatear con *Format Document* (Mayús+Alt+F).

Si la extensión no encuentra `hez`, indica su ruta en el ajuste `hyperez.compilador`.

## Siguiente paso

[lenguaje.md](lenguaje.md) recorre todo el lenguaje con ejemplos que se pueden ejecutar.
