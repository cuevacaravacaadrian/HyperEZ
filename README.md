<p align="center">
  <img src="recursos/icono/banner.png" alt="HyperEZ" width="820">
</p>

<p align="center">
  <a href="#-instalación"><img alt="Instalar" src="https://img.shields.io/badge/instalar-Windows%20%7C%20Linux%20%7C%20macOS-0d1117?style=for-the-badge"></a>
  <a href="LICENSE-MIT"><img alt="Licencia" src="https://img.shields.io/badge/licencia-MIT%20%2F%20Apache--2.0-0d1117?style=for-the-badge"></a>
  <img alt="Backend" src="https://img.shields.io/badge/backend-LLVM-0d1117?style=for-the-badge">
  <img alt="Compilador en Rust" src="https://img.shields.io/badge/compilador-Rust-0d1117?style=for-the-badge">
</p>

<p align="center">
  <a href="#-instalación"><b>Instalación</b></a> ·
  <a href="docs/empezar.md"><b>Primeros pasos</b></a> ·
  <a href="docs/lenguaje.md"><b>El lenguaje</b></a> ·
  <a href="docs/biblioteca/README.md"><b>Biblioteca</b></a> ·
  <a href="docs/herramientas.md"><b>Herramientas</b></a> ·
  <a href="README.en.md"><b>English</b></a>
</p>

---

**HyperEZ** es un lenguaje de programación compilado, con tipos estáticos que se deducen solos y una sintaxis
breve y legible. Se puede escribir **en español, inglés, francés, portugués, italiano o alemán**, y los idiomas se
mezclan sin problema en un mismo proyecto. El compilador genera **ejecutables nativos** a través de LLVM, sin máquina virtual ni recolector de
basura.

```hez
#es

Persona { nombre: Texto, edad: Entero }

Persona.saludo() -> Texto = "Hola, soy {yo.nombre} y tengo {yo.edad} años"

principal() {
    gente = [Persona(nombre: "Ana", edad: 31), Persona(nombre: "Luis", edad: 27)]
    cada p en gente.ordenada_por((a: Persona, b: Persona) => a.edad < b.edad) {
        escribir(p.saludo())
    }
}
```

```salida
Hola, soy Luis y tengo 27 años
Hola, soy Ana y tengo 31 años
```

<details>
<summary><b>El mismo programa en inglés</b></summary>

```hez
Person { name: Text, age: Int }

Person.greeting() -> Text = "Hi, I'm {self.name} and I'm {self.age}"

main() {
    people = [Person(name: "Ana", age: 31), Person(name: "Luis", age: 27)]
    each p in people.sorted_by((a: Person, b: Person) => a.age < b.age) {
        print(p.greeting())
    }
}
```

```salida
Hi, I'm Luis and I'm 27
Hi, I'm Ana and I'm 31
```

</details>

## ✨ Qué ofrece

<table>
<tr>
<td width="50%" valign="top">

**🗣️ Multilingüe de verdad**<br>
Palabras clave, biblioteca estándar y mensajes de error en seis idiomas: español, inglés, francés, portugués,
italiano y alemán. Basta con `#es`, `#fr`, `#pt`, `#it` o `#de` al principio de un archivo. Un módulo escrito en
un idioma se usa desde otro.

</td>
<td width="50%" valign="top">

**⚡ Nativo**<br>
LLVM genera el código máquina. La memoria se gestiona con recuento de referencias y copia al escribir, sin pausas
de un recolector de basura. [Medido frente a C](#-rendimiento).

</td>
</tr>
<tr>
<td valign="top">

**🧠 Tipos que no estorban**<br>
Tipos estáticos con inferencia, genéricos con restricciones, interfaces estructurales, elecciones con datos y
`when`, que comprueba que cubres todos los casos.

</td>
<td valign="top">

**🛡️ Seguro por defecto**<br>
Sin `null`: opcionales `T?` y resultados `T ! E`, con `?` y `else`. Comprobación de límites, de división entre
cero y de desbordamiento en depuración.

</td>
</tr>
<tr>
<td valign="top">

**🧰 Todo incluido**<br>
Compilador, gestor de paquetes, pruebas, formateador, generador de documentación, servidor de lenguaje,
depurador y perfilador, todo en una sola orden: `hez`.

</td>
<td valign="top">

**🎨 Gráficos y ventanas**<br>
`std.canvas` dibuja figuras, texto y transparencias. `std.window` abre ventanas con teclado y ratón en Windows
(Win32) y Linux (X11).

</td>
</tr>
</table>

## 👀 Un vistazo al lenguaje

**Elecciones y `when`**: cada variante puede llevar sus propios datos, y `when` exige cubrirlas todas.

```hez
Shape {
    | circle(r: F64)
    | rect(w: F64, h: F64)
    | empty
}

area(s: Shape) -> F64 = when s {
    .circle(r) => 3.0 * r * r,
    .rect(w, h) => w * h,
    .empty => 0.0,
}

main() {
    shapes = [Shape.circle(r: 1.0), .rect(w: 2.0, h: 3.0), .empty]
    each s in shapes { print(area(s)) }
}
```

```salida
3.0
6.0
0.0
```

**Errores sin excepciones**: `T ! E` es un valor que puede fallar. `?` propaga el error y `else` da una
alternativa.

```hez
parse(text: Text) -> Int ! Text {
    n = text.to_int() else fail "not a number: {text}"
    n
}

main() {
    good = parse("20")
    bad = parse("abc")
    print(good.is_ok(), bad.is_err())
    print(good.map((n) => n * 2).unwrap(), bad.value_or(0))
    print(bad.map_err((e) => e.to_upper()).error())
    print(good.value(), bad.value())
}
```

```salida
true true
40 0
NOT A NUMBER: ABC
20 none
```

**Gráficos en pocas líneas**: un lienzo en memoria, con figuras y texto.

```hez
use std.canvas

main() {
    var c = canvas.canvas(64, 32)
    c.clear!(canvas.WHITE)
    c.rect!(4, 4, 20, 10, canvas.RED)
    c.disc!(48, 16, 8, canvas.rgb(0, 128, 255))
    c.line!(0, 31, 63, 0, canvas.BLACK)
    width = c.text!(4, 18, "¡Hola!", canvas.BLACK, 1)
    print(width, c.get(10, 8) == some(canvas.RED), c.get(48, 16))
}
```

```salida
36 true 33023
```

La referencia completa, con registros, genéricos, interfaces, cierres, módulos, pruebas y código nativo, está en
[docs/lenguaje.md](docs/lenguaje.md).

## 📦 Instalación

HyperEZ necesita **clang** para convertir el código en ejecutables. Elige una de estas formas de instalar `hez` y
después instala clang ([más abajo](#clang)).

### Binario precompilado

Una sola orden descarga la última versión publicada y la deja lista para usar:

<table>
<tr><th>Sistema</th><th>Orden</th></tr>
<tr><td>🪟 <b>Windows</b> (PowerShell)</td><td>

```powershell
irm https://raw.githubusercontent.com/cuevacaravacaadrian/HyperEZ/main/herramientas/instalar/descargar.ps1 | iex
```

</td></tr>
<tr><td>🐧 <b>Linux</b> x86-64<br>🍎 <b>macOS</b> Apple Silicon</td><td>

```sh
curl -fsSL https://raw.githubusercontent.com/cuevacaravacaadrian/HyperEZ/main/herramientas/instalar/descargar.sh | sh
```

</td></tr>
</table>

- Instala en `%LOCALAPPDATA%\HyperEZ\bin` (Windows) o en `~/.hyperez/bin` (Linux y macOS). En Windows también lo
  añade al `PATH`. La variable `HEZ_DESTINO` cambia la carpeta.
- Los archivos también se pueden descargar a mano desde
  [Releases](https://github.com/cuevacaravacaadrian/HyperEZ/releases): `hez-windows-x86_64.zip`,
  `hez-linux-x86_64.tar.gz`, `hez-macos-arm64.tar.gz` y la extensión `hyperez.vsix`.
- El binario de macOS se compila automáticamente, pero todavía no se ha probado en un Mac.

### Con Cargo

Con [Rust](https://rustup.rs) instalado, en cualquier sistema:

```sh
cargo install --git https://github.com/cuevacaravacaadrian/HyperEZ hez --locked
```

### Desde el código

El script compila `hez` y lo instala. Si encuentra `code` y `npm`, también instala la extensión de VS Code:

```sh
git clone https://github.com/cuevacaravacaadrian/HyperEZ.git
cd HyperEZ

./herramientas/instalar/instalar.ps1   # Windows (PowerShell)
./herramientas/instalar/instalar.sh    # Linux y macOS
```

También se puede usar sin instalar nada: `cargo build --release` y después `./target/release/hez`.

### clang

| Sistema | Cómo instalarlo | Estado |
|---|---|---|
| Windows | [MSYS2](https://www.msys2.org) (`winget install MSYS2.MSYS2`) y después `pacman -S mingw-w64-ucrt-x86_64-clang` | ✅ Probado |
| Ubuntu / Debian | `sudo apt install clang` (y `libx11-dev` para ventanas) | ✅ Probado |
| Fedora | `sudo dnf install clang libX11-devel` | Sin probar |
| Arch | `sudo pacman -S clang libx11` | Sin probar |
| macOS | `xcode-select --install` | Sin probar |

`hez` busca clang en `HEZ_CLANG`, en el `PATH` y en las rutas habituales (`C:\msys64\ucrt64\bin`…). Para
comprobar que todo está listo:

```sh
hez version
```

### Visual Studio Code

La extensión añade:
- resaltado de sintaxis;
- errores mientras escribes;
- autocompletado, ir a la definición y renombrar;
- formato al guardar;
- botones de ejecutar y probar;
- depuración paso a paso.

Se instala sola con `instalar.ps1` o `instalar.sh`. También se puede instalar a mano con el archivo
`hyperez.vsix` de Releases:

```sh
code --install-extension hyperez.vsix
```

### Otros editores

[Vim y Neovim](editores/vim), [Sublime Text](editores/sublime) y [Notepad++](editores/notepad++) tienen resaltado de
sintaxis. Cualquier editor compatible con LSP (Neovim, Helix, Emacs, Zed…) puede usar `hez lsp` para errores,
autocompletado y navegación.

## 🚀 Primeros pasos

```sh
hez new saludo --lang es     # crea un paquete con hez.toml y src/principal.hez
cd saludo
hez run                      # compila y ejecuta
hez build --release          # ejecutable optimizado en objetivo/optimizado
hez test                     # ejecuta los bloques `prueba`
```

Un archivo suelto también vale: `hez run hola.hez`. La guía completa está en [docs/empezar.md](docs/empezar.md).

## 🧰 La orden `hez`

| Orden | Español | Qué hace |
|---|---|---|
| `hez new <nombre>` | `nuevo` | Crea un paquete |
| `hez run [ruta]` | `ejecutar` | Compila y ejecuta |
| `hez build [ruta]` | `construir` | Compila a un ejecutable nativo (`--release` para optimizar, `--target` para otro sistema) |
| `hez check [ruta]` | `comprobar` | Busca errores sin generar código |
| `hez test [ruta]` | `probar` | Ejecuta las pruebas |
| `hez fmt` | `formatear` | Formatea el código |
| `hez doc` | `documentar` | Genera documentación Markdown |
| `hez update` | `actualizar` | Actualiza las dependencias git y `hez.lock` |
| `hez lsp` | `servidor` | Servidor de lenguaje para editores |
| `hez run --profile` | | Perfilador: llamadas y tiempo de cada función |

Los paquetes pueden tener dependencias por ruta o por git:

```toml
[package]
name = "agenda"
language = "es"

[dependencies]
utilidades = { path = "../utilidades" }
colores = { git = "https://example.com/colores.git", tag = "v1.2" }
```

Las herramientas, el depurador y el perfilador se explican en [docs/herramientas.md](docs/herramientas.md).

## 📊 Rendimiento

Seis programas escritos igual en HyperEZ y en C, compilados con el mismo clang `-O2`. Mediana de 9 ejecuciones en
Windows 11, con un Intel Core de 11.ª generación:

| Programa | HyperEZ | C | Relación |
|---|---:|---:|---:|
| ordenar | 0.248 s | 0.277 s | **0.90×** |
| fibonacci | 0.033 s | 0.031 s | 1.08× |
| criba | 0.197 s | 0.144 s | 1.37× |
| nbody | 0.443 s | 0.253 s | 1.75× |
| textos | 0.176 s | 0.095 s | 1.86× |
| diccionario | 0.480 s | 0.231 s | 2.08× |

La relación es el tiempo de HyperEZ dividido entre el de C: 1.27× significa un 27 % más lento, y por debajo de 1,
más rápido. La diferencia viene sobre todo de la comprobación de límites y del recuento de referencias, que C no
hace. Los programas, el script de medida y el análisis están en [rendimiento/](rendimiento/README.md).

## 🖥️ Plataformas

| Plataforma | Estado |
|---|---|
| Windows x86-64 | ✅ Todas las pruebas, ventanas, depurador y extensión |
| Linux x86-64 | ✅ Todas las pruebas y ventanas X11 (Ubuntu 26.04) |
| macOS | ⚠️ Se compila al publicar una versión, pero no se ha probado |
| Android, iOS | ❌ Todavía no |

Qué falta exactamente y qué no se ha podido verificar: [docs/estado.md](docs/estado.md).

## 📚 Documentación

| | |
|---|---|
| [Primeros pasos](docs/empezar.md) | Instalación, primer programa, paquetes y VS Code |
| [El lenguaje](docs/lenguaje.md) | Referencia completa con ejemplos que se ejecutan en las pruebas |
| [Idiomas](docs/idiomas.md) | Cómo se programa en cada uno de los seis idiomas, y cómo añadir otro |
| [Biblioteca estándar](docs/biblioteca/README.md) | Todos los módulos, generada con `hez doc std` |
| [Herramientas](docs/herramientas.md) | La orden `hez`, el formateador, el servidor de lenguaje, el depurador, el perfilador y la extensión |
| [Rendimiento](rendimiento/README.md) | Comparación medida con C |
| [Estado y limitaciones](docs/estado.md) | Qué funciona, qué no y en qué plataformas se ha probado |
| [Reconocimiento oficial](docs/reconocimiento.md) | Qué falta para que GitHub reconozca HyperEZ y cómo ayudar |
| [Ejemplos](ejemplos/) | Calculadora, juego de adivinar, inventario, contador de palabras, un juego con ventana y un paquete completo |

## 🗂️ Estructura del repositorio

| Carpeta | Contenido |
|---|---|
| [`compilador/`](compilador) | El compilador: `lexico`, `sintaxis`, `semantica`, `generacion` (LLVM IR), `controlador`, `formato`… |
| [`herramientas/`](herramientas) | La orden `hez`, el servidor de lenguaje, el depurador y los instaladores |
| [`biblioteca/`](biblioteca) | Entorno de ejecución en C y biblioteca estándar escrita en HyperEZ |
| [`idiomas/`](idiomas) | Paquetes de idioma: palabras clave, nombres y mensajes |
| [`editores/vscode/`](editores/vscode) | Extensión de VS Code |
| [`pruebas/`](pruebas) | Programas de prueba con su salida esperada |
| [`ejemplos/`](ejemplos) | Programas de ejemplo |
| [`rendimiento/`](rendimiento) | Comparación con C |
| [`docs/`](docs) | Documentación |

## 🤝 Contribuir

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

Las pruebas compilan y ejecutan, en modo depuración y optimizado, cada programa de `pruebas/` y todos los ejemplos
de esta documentación. Más detalles en [CONTRIBUTING.md](CONTRIBUTING.md).

## 📄 Licencia

HyperEZ se distribuye bajo la licencia [MIT](LICENSE-MIT) o la [Apache 2.0](LICENSE-APACHE), a elección de quien lo
use.

<p align="center">
  <img src="recursos/icono/hyperez-64.png" alt="" width="40">
</p>
