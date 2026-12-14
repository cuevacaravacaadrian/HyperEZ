<p align="center">
  <img src="recursos/icono/banner.png" alt="HyperEZ" width="820">
</p>

<p align="center">
  <a href="#-installation"><img alt="Install" src="https://img.shields.io/badge/install-Windows%20%7C%20Linux%20%7C%20macOS-0d1117?style=for-the-badge"></a>
  <a href="LICENSE-MIT"><img alt="License" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-0d1117?style=for-the-badge"></a>
  <img alt="Backend" src="https://img.shields.io/badge/backend-LLVM-0d1117?style=for-the-badge">
  <img alt="Compiler written in Rust" src="https://img.shields.io/badge/compiler-Rust-0d1117?style=for-the-badge">
</p>

<p align="center">
  <a href="#-installation"><b>Installation</b></a> ·
  <a href="#-getting-started"><b>Getting started</b></a> ·
  <a href="docs/lenguaje.md"><b>Language</b></a> ·
  <a href="docs/biblioteca/README.md"><b>Library</b></a> ·
  <a href="docs/herramientas.md"><b>Tools</b></a> ·
  <a href="README.md"><b>Español</b></a>
</p>

---

**HyperEZ** is a compiled programming language with inferred static types and a short, readable syntax. You can
write it **in English, Spanish, French, Portuguese, Italian or German**, and the languages mix freely in one
project. The compiler produces
**native executables** through LLVM, with no virtual machine and no garbage collector.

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

<details>
<summary><b>The same program in Spanish</b></summary>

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

</details>

> The detailed documentation in `docs/` is written in Spanish. Code examples there use the English keywords.

## ✨ Highlights

<table>
<tr>
<td width="50%" valign="top">

**🗣️ Truly multilingual**<br>
Keywords, standard library and error messages in six languages: English, Spanish, French, Portuguese, Italian
and German. One `#es`, `#fr`, `#pt`, `#it` or `#de` line switches a file's language. A module written in one
language can be used from any other.

</td>
<td width="50%" valign="top">

**⚡ Native**<br>
LLVM produces the machine code. Memory is reference counted with copy-on-write, so there are no garbage-collector
pauses. [Measured against C](#-performance).

</td>
</tr>
<tr>
<td valign="top">

**🧠 Types that stay out of the way**<br>
Static types with inference, bounded generics, structural interfaces, choice types that carry data, and an
exhaustive `when`.

</td>
<td valign="top">

**🛡️ Safe by default**<br>
No `null`: optionals `T?` and results `T ! E`, with `?` and `else`. Bounds checks, division-by-zero checks and
overflow checks in debug builds.

</td>
</tr>
<tr>
<td valign="top">

**🧰 Batteries included**<br>
Compiler, package manager, tests, formatter, documentation generator, language server, debugger and profiler,
all in a single command: `hez`.

</td>
<td valign="top">

**🎨 Graphics and windows**<br>
`std.canvas` draws shapes, text and transparency. `std.window` opens windows with keyboard and mouse input on
Windows (Win32) and Linux (X11).

</td>
</tr>
</table>

## 👀 A quick look

**Choices and `when`**: each variant can carry its own data, and `when` must cover them all.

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

**Errors without exceptions**: `T ! E` is a value that may fail. `?` propagates the error and `else` gives a
fallback.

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

**Graphics in a few lines**: an in-memory canvas with shapes and text.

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

## 📦 Installation

HyperEZ needs **clang** to turn code into executables. Pick one way to install `hez`, then install clang
([below](#clang)).

### Prebuilt binary

One command downloads the latest release and sets it up:

<table>
<tr><th>System</th><th>Command</th></tr>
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

- Installs to `%LOCALAPPDATA%\HyperEZ\bin` (Windows) or `~/.hyperez/bin` (Linux and macOS). On Windows it also
  adds the folder to `PATH`. Set `HEZ_DESTINO` to choose another folder.
- You can also download the files from [Releases](https://github.com/cuevacaravacaadrian/HyperEZ/releases):
  `hez-windows-x86_64.zip`, `hez-linux-x86_64.tar.gz`, `hez-macos-arm64.tar.gz` and the `hyperez.vsix` extension.
- The macOS binary is built automatically but has not been tested on a Mac yet.

### With Cargo

With [Rust](https://rustup.rs) installed, on any system:

```sh
cargo install --git https://github.com/cuevacaravacaadrian/HyperEZ hez --locked
```

### From source

The script builds `hez` and installs it. If it finds `code` and `npm`, it also installs the VS Code extension:

```sh
git clone https://github.com/cuevacaravacaadrian/HyperEZ.git
cd HyperEZ

./herramientas/instalar/instalar.ps1   # Windows (PowerShell)
./herramientas/instalar/instalar.sh    # Linux and macOS
```

You can also skip installing: run `cargo build --release`, then use `./target/release/hez`.

### clang

| System | How to install | Status |
|---|---|---|
| Windows | [MSYS2](https://www.msys2.org) (`winget install MSYS2.MSYS2`), then `pacman -S mingw-w64-ucrt-x86_64-clang` | ✅ Tested |
| Ubuntu / Debian | `sudo apt install clang` (plus `libx11-dev` for windows) | ✅ Tested |
| Fedora | `sudo dnf install clang libX11-devel` | Not tested |
| Arch | `sudo pacman -S clang libx11` | Not tested |
| macOS | `xcode-select --install` | Not tested |

`hez` looks for clang in `HEZ_CLANG`, in `PATH` and in the usual install folders (`C:\msys64\ucrt64\bin`…).
To check that everything is ready, run:

```sh
hez version
```

### Visual Studio Code

The extension adds:
- syntax highlighting;
- errors as you type;
- completion, go to definition and rename;
- format on save;
- run and test buttons;
- step-by-step debugging.

The installer scripts set it up automatically. To install it by hand, use the `hyperez.vsix` file from Releases:

```sh
code --install-extension hyperez.vsix
```

### Other editors

[Vim and Neovim](editores/vim), [Sublime Text](editores/sublime) and [Notepad++](editores/notepad++) have syntax
highlighting. Any editor with LSP support (Neovim, Helix, Emacs, Zed…) can use `hez lsp` for errors, completion
and navigation.

## 🚀 Getting started

```sh
hez new hello                # creates a package with hez.toml and src/main.hez
cd hello
hez run                      # build and run
hez build --release          # optimized executable in objetivo/optimizado
hez test                     # run the `test` blocks
```

A single file works too: `hez run hello.hez`.

## 🧰 The `hez` command

| Command | What it does |
|---|---|
| `hez new <name>` | Create a package |
| `hez run [path]` | Build and run |
| `hez build [path]` | Build a native executable (`--release` to optimize, `--target` to cross-compile) |
| `hez check [path]` | Report errors without generating code |
| `hez test [path]` | Run the tests |
| `hez fmt` | Format code |
| `hez doc` | Generate Markdown documentation |
| `hez update` | Refresh git dependencies and `hez.lock` |
| `hez lsp` | Language server for editors |
| `hez run --profile` | Profiler: calls and time per function |

Every command also has a Spanish name (`ejecutar`, `construir`, `probar`…). Packages can depend on paths or git
repositories:

```toml
[package]
name = "notes"

[dependencies]
utils = { path = "../utils" }
colors = { git = "https://example.com/colors.git", tag = "v1.2" }
```

## 📊 Performance

Six programs written the same way in HyperEZ and in C, both compiled with the same clang `-O2`. Median of 9 runs
on Windows 11, with an 11th-gen Intel Core:

| Program | HyperEZ | C | Ratio |
|---|---:|---:|---:|
| sort | 0.248 s | 0.277 s | **0.90×** |
| fibonacci | 0.033 s | 0.031 s | 1.08× |
| sieve | 0.197 s | 0.144 s | 1.37× |
| nbody | 0.443 s | 0.253 s | 1.75× |
| strings | 0.176 s | 0.095 s | 1.86× |
| hash map | 0.480 s | 0.231 s | 2.08× |

The ratio is HyperEZ time divided by C time: 1.27× means 27 % slower, and below 1 means faster. Most of the gap
comes from bounds checks and reference counting, which C does not do. Programs, measuring script and analysis:
[rendimiento/](rendimiento/README.md).

## 🖥️ Platforms

| Platform | Status |
|---|---|
| Windows x86-64 | ✅ Full test suite, windows, debugger and extension |
| Linux x86-64 | ✅ Full test suite and X11 windows (Ubuntu 26.04) |
| macOS | ⚠️ Built when a release is published, not tested |
| Android, iOS | ❌ Not yet |

The exact list of what is missing or unverified is in [docs/estado.md](docs/estado.md) (Spanish).

## 📚 Documentation (Spanish)

| | |
|---|---|
| [Getting started](docs/empezar.md) | Installation, first program, packages and VS Code |
| [The language](docs/lenguaje.md) | Full reference; every example is run by the test suite |
| [Languages](docs/idiomas.md) | Writing code in each of the six languages, and adding a new one |
| [Standard library](docs/biblioteca/README.md) | Every module, generated with `hez doc std` |
| [Tools](docs/herramientas.md) | `hez`, formatter, language server, debugger, profiler and extension |
| [Status and limits](docs/estado.md) | What works, what does not, and where it was tested |
| [Official recognition](docs/reconocimiento.md) | What GitHub needs to recognise HyperEZ, and how to help |
| [Examples](ejemplos/) | Calculator, guessing game, inventory, word counter, a window game and a full package |

## 🤝 Contributing

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

The tests build and run every program in `pruebas/` and every example in this documentation, in debug and
optimized mode. See [CONTRIBUTING.md](CONTRIBUTING.md).

## 📄 License

HyperEZ is dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.

<p align="center">
  <img src="recursos/icono/hyperez-64.png" alt="" width="40">
</p>
