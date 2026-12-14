/// Textos de la herramienta en cada idioma incluido.
pub struct Textos {
    pub uso: &'static str,
    pub opcion_desconocida: &'static str,
    pub orden_desconocida: &'static str,
    pub sin_errores: &'static str,
    pub construido: &'static str,
    pub ir_en: &'static str,
    pub backend: &'static str,
    pub creado: &'static str,
    pub ya_existe: &'static str,
    pub falta_nombre: &'static str,
    pub siguiente: &'static str,
    pub formateado: &'static str,
    pub sin_formato: &'static str,
    pub no_formateable: &'static str,
    pub documentado: &'static str,
    pub actualizado: &'static str,
}

const ES: Textos = Textos {
    uso: "HyperEZ — uso: hez <orden> [opciones]

Órdenes:
  nuevo <nombre>        crea un paquete nuevo (hez.toml + src/principal)
  comprobar [ruta]      analiza el programa sin generar código
  construir [ruta]      compila a un ejecutable nativo
  ejecutar [ruta] [-- argumentos]
                        compila y ejecuta
  probar [ruta] [filtro...]
                        compila y ejecuta los bloques `prueba`
  formatear [ruta...] [--comprobar]
                        formatea archivos .hez (o comprueba si lo están)
  doc [ruta|std] [-o carpeta]
                        genera documentación Markdown de los elementos públicos
  actualizar [ruta]     descarga de nuevo las dependencias git y renueva hez.lock
  servidor              inicia el servidor de lenguaje (LSP) por stdio
  idiomas               lista los idiomas incluidos
  versión               muestra la versión y el compilador nativo

Opciones:
  --optimizado, -O      compila con optimizaciones (sin comprobación de desbordamiento)
  --objetivo <triple>   compila para otra arquitectura o sistema
  --salida, -o <ruta>   ruta del ejecutable
  --idioma <código>     idioma de los mensajes y de `hez nuevo` (es, en, fr, pt, it, de)
  --ir                  conserva el IR de LLVM generado
  --tiempos             muestra el tiempo de cada fase
  --perfil              mide las llamadas y el tiempo de cada función al ejecutar
  --aislado             sin archivos, procesos ni código nativo, con límites de memoria y CPU

Las órdenes también se aceptan en inglés: new, check, build, run, test, fmt, update, lsp.",
    opcion_desconocida: "opción desconocida",
    orden_desconocida: "orden desconocida",
    sin_errores: "sin errores:",
    construido: "construido:",
    ir_en: "IR de LLVM:",
    backend: "compilador nativo",
    creado: "creado el paquete",
    ya_existe: "ya existe:",
    falta_nombre: "falta el nombre: hez nuevo <nombre>",
    siguiente: "para ejecutarlo:",
    formateado: "formateado:",
    sin_formato: "sin formatear:",
    no_formateable: "no se puede formatear (errores léxicos):",
    documentado: "documentación generada en",
    actualizado: "dependencias actualizadas:",
};

const EN: Textos = Textos {
    uso: "HyperEZ — usage: hez <command> [options]

Commands:
  new <name>            create a new package (hez.toml + src/main.hez)
  check [path]          analyze the program without generating code
  build [path]          compile to a native executable
  run [path] [-- args]  compile and run
  test [path] [filter...]
                        compile and run the `test` blocks
  fmt [path...] [--check]
                        format .hez files (or check that they are formatted)
  doc [path|std] [-o dir]
                        write Markdown documentation of the public items
  update [path]         fetch git dependencies again and refresh hez.lock
  lsp                   start the language server (LSP) over stdio
  languages             list the built-in languages
  version               show the version and the native backend

Options:
  --release, -O         optimize (no overflow checks)
  --target <triple>     cross-compile for another architecture or system
  --output, -o <path>   executable path
  --lang <code>         language for messages and `hez new` (en, es, fr, pt, it, de)
  --emit-ir             keep the generated LLVM IR
  --times               print the time of each phase
  --profile             count calls and time of each function when the program runs
  --sandbox             no files, processes or native code, with memory and CPU limits

Commands are also accepted in Spanish: nuevo, comprobar, construir, ejecutar, probar, formatear, actualizar, servidor.",
    opcion_desconocida: "unknown option",
    orden_desconocida: "unknown command",
    sin_errores: "no errors:",
    construido: "built:",
    ir_en: "LLVM IR:",
    backend: "native backend",
    creado: "created package",
    ya_existe: "already exists:",
    falta_nombre: "missing name: hez new <name>",
    siguiente: "to run it:",
    formateado: "formatted:",
    sin_formato: "not formatted:",
    no_formateable: "cannot format (lexical errors):",
    documentado: "documentation written to",
    actualizado: "dependencies updated:",
};

fn idioma_sistema() -> Option<String> {
    for v in ["HEZ_IDIOMA", "LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(x) = std::env::var(v)
            && !x.is_empty()
        {
            return Some(x.chars().take(2).collect::<String>().to_lowercase());
        }
    }
    None
}

pub fn codigo(pedido: Option<&str>) -> String {
    pedido.map(str::to_string).or_else(idioma_sistema).unwrap_or_else(|| "en".into())
}

/// Textos para un paquete: `--lang` o `HEZ_IDIOMA` mandan; si no, el idioma del paquete.
pub fn del_paquete(pedido: Option<&str>, paquete: &str) -> &'static Textos {
    let forzado = pedido.map(str::to_string).or_else(|| std::env::var("HEZ_IDIOMA").ok().filter(|x| !x.is_empty()));
    textos(Some(forzado.as_deref().unwrap_or(paquete)))
}

pub fn textos(pedido: Option<&str>) -> &'static Textos {
    match codigo(pedido).as_str() {
        "es" => &ES,
        _ => &EN,
    }
}
