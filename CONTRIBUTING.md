# Contribuir a HyperEZ

Gracias por tu interés. Esta guía resume cómo está organizado el proyecto y qué se espera de un cambio.

## Preparar el entorno

- [Rust](https://rustup.rs). `rust-toolchain.toml` fija la versión y rustup la instala sola.
- clang. En Windows, el de MSYS2 (`pacman -S mingw-w64-ucrt-x86_64-clang`). En Linux, el paquete `clang`, más
  `libx11-dev` para las ventanas.
- gdb (opcional) para la prueba del depurador.
- Node.js (opcional) para empaquetar la extensión de VS Code.

```sh
cargo build
cargo test --workspace
```

## Antes de enviar un cambio

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
cargo run -q -p hez -- fmt --check ejemplos pruebas biblioteca/std
```

- Si cambias las palabras clave de un idioma, regenera los archivos de Vim, Sublime Text y Notepad++ con
  `python herramientas/editores/generar.py`.
- Si cambias la biblioteca estándar, regenera su documentación con `cargo run -q -p hez -- doc std -o docs/biblioteca`.
  Una prueba comprueba que está al día.
- Todo comportamiento nuevo lleva una prueba. Para el lenguaje, lo más sencillo es un programa en
  `pruebas/ejecucion/` con su salida esperada en un archivo `.salida` del mismo nombre.
- Los ejemplos de `README.md`, `README.en.md` y `docs/` se compilan y ejecutan en las pruebas. Si un bloque `hez`
  tiene `main` o `principal`, el bloque `salida` que lo sigue debe ser su salida exacta.
- Si algo no funciona en una plataforma o no se ha podido probar, se indica en `docs/estado.md`.

## Convenciones

- Los nombres de carpetas, archivos e identificadores del compilador están en español.
- El código no lleva comentarios explicativos. Solo se usan comentarios de documentación (`///`, `//!` en Rust y
  `---` en HyperEZ).
- Ningún archivo debería crecer sin control: si un módulo se hace muy grande, se divide.
- Líneas de 120 columnas como máximo (`rustfmt.toml`).

## Dónde está cada cosa

| Carpeta | Contenido |
|---|---|
| `compilador/lexico` | Análisis léxico |
| `compilador/sintaxis` | Árbol sintáctico y recuperación de errores |
| `compilador/semantica` | Nombres, tipos, genéricos, patrones e IR |
| `compilador/generacion` | LLVM IR e información de depuración |
| `compilador/controlador` | Proyectos, dependencias, clang y enlace |
| `compilador/formato` | Formateador |
| `herramientas/hez` | La orden `hez` |
| `herramientas/servidor` | Servidor de lenguaje |
| `biblioteca/entorno` | Entorno de ejecución en C |
| `biblioteca/std` | Biblioteca estándar en HyperEZ |
| `idiomas` | Palabras clave, nombres y mensajes de cada idioma |

## Añadir un idioma

Copia `idiomas/es.toml`, traduce las palabras clave, los nombres y los mensajes, y regístralo en
`compilador/idiomas`. Los detalles están en [docs/idiomas.md](docs/idiomas.md).

## Publicar una versión

Al subir una etiqueta `v*`, el flujo `.github/workflows/publicar.yml` compila `hez` para Windows, Linux y macOS y
la extensión de VS Code, y los adjunta a una publicación en GitHub.

```sh
git tag v2.0.0
git push origin v2.0.0
```
