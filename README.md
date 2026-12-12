# HyperEZ

HyperEZ es un lenguaje de programación compilado, con tipos estáticos inferidos y sintaxis breve, que se puede
escribir en español o en inglés. El compilador genera código nativo a través de LLVM.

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

El mismo programa en inglés. Las palabras clave y la biblioteca estándar tienen nombres en ambos idiomas, y los
módulos escritos en un idioma se pueden usar desde el otro.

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

## Qué incluye

| Parte | Estado |
|---|---|
| Compilador (`hez build`) | Análisis léxico y sintáctico, comprobación de tipos con genéricos e interfaces, generación de LLVM IR y enlace con clang |
| Ejecución | Recuento de referencias con copia al escribir; comprobación de límites y de desbordamiento en depuración |
| Biblioteca estándar | Texto, listas, diccionarios, matemáticas, archivos, sistema, tiempo, números aleatorios, lienzos y ventanas ([referencia](docs/biblioteca/README.md)) |
| Paquetes | `hez.toml`, módulos por carpetas, dependencias por ruta y por git fijadas en `hez.lock` |
| Pruebas | Bloques `test` / `prueba` y `hez test` |
| Plataformas | Windows y Linux x86-64, verificadas con todas las pruebas ([detalles](docs/estado.md)) |
| Herramientas | Formateador (`hez fmt`), documentación (`hez doc`), servidor de lenguaje (`hez lsp`), depuración con gdb |
| Editor | Extensión de VS Code: resaltado, diagnósticos, autocompletado, ir a la definición, formato, ejecutar y depurar |

Lo que todavía no existe, o no se ha podido verificar, está en [docs/estado.md](docs/estado.md).

## Empezar

Hace falta [Rust](https://rustup.rs) para compilar el compilador y clang para generar ejecutables (se ha
probado con clang 23.1). En Windows, clang de MSYS2 (`pacman -S mingw-w64-ucrt-x86_64-clang`) funciona tal cual.

```sh
cargo build --release
./target/release/hez run ejemplos/hola.hez
./target/release/hez new mi_programa --lang es
```

La guía completa está en [docs/empezar.md](docs/empezar.md).

## Documentación

- [Primeros pasos](docs/empezar.md): instalación, primer programa, paquetes y VS Code
- [El lenguaje](docs/lenguaje.md): referencia completa con ejemplos
- [Idiomas](docs/idiomas.md): cómo funciona la programación en español e inglés
- [Herramientas](docs/herramientas.md): la orden `hez`, el formateador, el servidor de lenguaje y la extensión
- [Biblioteca estándar](docs/biblioteca/README.md): generada a partir del código con `hez doc std`
- [Rendimiento](rendimiento/README.md): comparación medida con C
- [Estado y limitaciones](docs/estado.md)

## Estructura del repositorio

| Carpeta | Contenido |
|---|---|
| `compilador/` | Crates del compilador: `fuente`, `idiomas`, `lexico`, `sintaxis`, `semantica`, `generacion`, `controlador`, `formato` |
| `herramientas/` | La orden `hez` y el servidor de lenguaje |
| `biblioteca/` | El entorno de ejecución en C (`entorno/`) y la biblioteca estándar en HyperEZ (`std/`) |
| `idiomas/` | Paquetes de idioma: palabras clave, nombres y mensajes |
| `editores/vscode/` | Extensión de VS Code |
| `pruebas/` | Programas de prueba con su salida esperada |
| `ejemplos/` | Programas de ejemplo, incluido un paquete completo (`tareas`) |
| `rendimiento/` | Programas equivalentes en HyperEZ y C y el script que los mide |
| `docs/` | Documentación |

## Desarrollo

```sh
cargo test --workspace
cargo clippy --workspace --all-targets
```

Las pruebas de ejecución compilan y ejecutan cada programa de `pruebas/ejecucion` en modo depuración y optimizado.
También se compilan y ejecutan los programas de esta documentación. Si clang no está instalado, esas pruebas se omiten.
