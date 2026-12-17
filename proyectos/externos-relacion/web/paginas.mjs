import fs from "node:fs";
import path from "node:path";
import { AQUI, SAL, fragmento, markdown } from "./comun.mjs";
import * as S from "./sitio.mjs";

const cercado = (lengua, t) => `\`\`\`${lengua}\n${t}\n\`\`\``;
const hez = (n) => cercado("hez", fragmento(n));
const conSalida = (n) => `${hez(n)}\n\n${cercado("salida", SAL[n])}`;
const comparar = (n) => fs.readFileSync(path.join(AQUI, "comparar", n), "utf8").replace(/\r/g, "").trimEnd();

export const PREGUNTAS = [
  ["Sobre el lenguaje", [
    ["¿Qué es HyperEZ?", "Un lenguaje de programación compilado, con tipos estáticos que se deducen solos. Sus palabras clave, su biblioteca y los mensajes del compilador existen en seis idiomas: español, inglés, francés, portugués, italiano y alemán."],
    ["¿Existe un lenguaje de programación en español?", "Sí, HyperEZ es uno. Con `#es` en la primera línea escribes `si`, `cada`, `según` o `devolver`, usas `escribir` y `ordenar`, y los errores salen en español."],
    ["¿Puedo mezclar idiomas en un proyecto?", "Sí. Cada archivo indica su idioma y todos comparten tipos y funciones. Los nombres que defines se usan tal como los escribiste. Hay un ejemplo en [programar en varios idiomas](docs/idiomas.md)."],
    ["¿HyperEZ es interpretado o compilado?", "Compilado. Genera código de LLVM y clang lo convierte en un ejecutable nativo. No hay máquina virtual."],
    ["¿Tiene recolector de basura?", "No. La memoria se libera por recuento de referencias y las listas y los registros se copian solo cuando alguien los modifica."],
    ["¿Hay `null` o excepciones?", "No. Un valor que puede faltar es `T?` y una operación que puede fallar es `T ! E`. El compilador te obliga a tratar los dos casos."],
    ["¿Es un lenguaje orientado a objetos?", "Tiene registros con métodos, elecciones, genéricos e interfaces, pero no clases ni herencia."],
  ]],
  ["Empezar", [
    ["¿Es gratis?", "Sí. Es de código abierto, con licencia MIT o Apache 2.0, la que prefieras. También puedes usarlo en proyectos comerciales."],
    ["¿Sirve para aprender a programar?", "Puede ayudar si el inglés te frena: las palabras, la biblioteca y los errores están en tu idioma. Es un lenguaje joven, así que hay menos cursos y menos ejemplos que para Python o JavaScript."],
    ["¿En qué sistemas funciona?", "Está probado en Windows 11 y en Ubuntu. En macOS debería compilar, pero no se ha probado. Para móviles todavía no hay soporte verificado."],
    ["¿Con qué editor se usa?", "Hay extensión para Visual Studio Code y resaltado para Vim, Neovim, Sublime Text y Notepad++. Cualquier editor compatible con LSP puede usar `hez lsp`."],
    ["¿Qué significa la extensión `.hez`?", "Es la de los archivos de código HyperEZ. `hez` es también el nombre de la orden que los compila."],
  ]],
  ["Rendimiento y límites", [
    ["¿Es rápido?", "En seis pruebas medidas frente a C con el mismo clang, HyperEZ tarda entre lo mismo y unas dos veces más que C. Frente a Python es entre 2 y 47 veces más rápido. Las cifras están en [rendimiento](rendimiento/README.md)."],
    ["¿Qué le falta?", "No tiene hilos ni asincronía, ni un registro central de paquetes, ni aceleración por GPU. La lista completa está en [estado y limitaciones](docs/estado.md)."],
    ["¿Puedo usarlo en producción?", "Ten en cuenta que es un proyecto joven, de una sola persona y sin versiones publicadas todavía. Es buena idea para aprender, experimentar y hacer herramientas propias. Para algo crítico, valora antes las limitaciones."],
    ["¿Puedo llamar a funciones de C?", "Sí, con un bloque `extern`. Los punteros solo se permiten dentro de `unsafe`."],
  ]],
  ["El proyecto", [
    ["¿Quién hace HyperEZ?", "Adrián Cueva Caravaca. Puedes leer más en la [página del autor](pagina:../autor)."],
    ["¿Cómo puedo ayudar?", "Publica programas con la extensión `.hez`, informa de los fallos que encuentres o envía cambios. La [guía para contribuir](CONTRIBUTING.md) explica cómo está organizado todo."],
    ["¿Se pueden añadir más idiomas?", "Sí. Un idioma es un archivo TOML con palabras clave, nombres y mensajes. Los pasos están en [añadir un idioma](docs/idiomas.md#añadir-un-idioma)."],
  ]],
];

const RECETAS = [
  ["Leer y escribir un archivo", "receta_archivo", "`leer_texto` devuelve un resultado, así que hay que tratar también el caso en que el archivo no se puede abrir."],
  ["Contar las palabras de un texto", "receta_contar", "`obtener_o` da un valor por defecto cuando la palabra aún no está en el diccionario. Cada par es una tupla: `.0` es la clave y `.1`, el valor."],
  ["Ordenar registros por un campo", "receta_ordenar", "`ordenada_por` recibe una función que dice si el primer elemento va antes que el segundo y devuelve una lista nueva."],
  ["Validar un número escrito por alguien", "receta_numero", "`sino fallar` convierte un opcional vacío en un error con su mensaje."],
  ["Resumir una lista de números", "receta_listas", "`filtrar`, `máximo` y `suma` evitan escribir el bucle. `máximo` devuelve un opcional porque la lista podría estar vacía."],
  ["Números al azar que se repiten", "receta_azar", "Dos generadores con la misma semilla dan la misma secuencia. Es útil en pruebas y en juegos."],
  ["Medir cuánto tarda algo", "receta_tiempo", "Para medir un programa entero, función a función, usa `hez run --profile`."],
  ["Crear una cola genérica", "receta_pila", "`Cola[T]` sirve para cualquier tipo. Los métodos que la cambian llevan `!`."],
  ["Dibujar y guardar una imagen", "paseo6", "`std.lienzo` trabaja en memoria y guarda en BMP, sin abrir ninguna ventana."],
];

export function paginasExtra(documento) {
  documento(
    "instalar",
    `# Instalar HyperEZ

Necesitas dos cosas: **clang**, que genera el ejecutable, y **hez**, que es el compilador de HyperEZ con todas sus herramientas. HyperEZ es gratis.

## En Windows

1. Instala [MSYS2](https://www.msys2.org) y, en su terminal, clang:

${cercado("powershell", "winget install MSYS2.MSYS2\npacman -S mingw-w64-ucrt-x86_64-clang")}

2. Instala [Rust](https://rustup.rs) y, en PowerShell, la orden \`hez\`:

${cercado("powershell", `cargo install --locked hez --git ${S.REPO}`)}

## En Ubuntu o Debian

${cercado("sh", `sudo apt install clang libx11-dev\ncargo install --locked hez --git ${S.REPO}`)}

\`libx11-dev\` solo hace falta para abrir ventanas. \`cargo\` llega con [Rust](https://rustup.rs).

## En Fedora

${cercado("sh", `sudo dnf install clang libX11-devel\ncargo install --locked hez --git ${S.REPO}`)}

Todavía no se ha probado en Fedora.

## En macOS

${cercado("sh", `xcode-select --install\ncargo install --locked hez --git ${S.REPO}`)}

Todavía no se ha probado en un Mac, y las ventanas no funcionan ahí.

## Sin Rust

Los binarios ya compilados para Windows, Linux y macOS llegarán con la primera versión publicada en [GitHub Releases](${S.REPO}/releases). Hasta entonces, el camino es Cargo.

## Comprobar que funciona

${cercado("sh", "hez version\nhez new saludo --lang es\ncd saludo\nhez run")}

${cercado("salida", SAL.new_run)}

\`hez version\` muestra también qué clang ha encontrado.

## Si algo falla

- **No se encuentra \`hez\`**: abre una terminal nueva. La carpeta \`.cargo/bin\` de tu usuario tiene que estar en el \`PATH\`.
- **No se encuentra clang**: indica su ruta en la variable \`HEZ_CLANG\`.
- **El antivirus bloquea \`hez\`**: es un programa sin firmar que genera ejecutables, y algunos antivirus desconfían de eso. Descárgalo o compílalo solo desde el [repositorio oficial](${S.REPO}) y decide tú si confías en él.

## Tu editor

Hay extensión para Visual Studio Code y resaltado para Vim, Sublime Text y Notepad++. Los pasos están en [primeros pasos](docs/empezar.md#visual-studio-code).
`,
    "",
  );

  documento(
    "chuleta",
    `# Chuleta de HyperEZ

Lo esencial en una página, en español. El menú de cada bloque lo pasa a los otros cinco idiomas.

## Todo en un programa

${conSalida("chuleta")}

## Símbolos

| Escribes | Significa |
|---|---|
| \`#es\` | El archivo está en español |
| \`x = 1\` | Nombre que no se puede reasignar |
| \`var x = 1\` | Variable que sí puede cambiar |
| \`-> Entero\` | Tipo que devuelve una función |
| \`{nombre}\` dentro de un texto | Se sustituye por su valor |
| \`T?\` | Puede haber un \`T\` o \`nada\` |
| \`T ! E\` | Un \`T\` o un error \`E\` |
| \`x?\` | Saca el valor o devuelve el error a quien llamó |
| \`a sino b\` | El valor de \`a\` o, si falta, \`b\` |
| \`método!()\` | El método modifica el valor |
| \`[T]\` | Lista de \`T\` |
| \`(a, b) => a + b\` | Función sin nombre |
| \`0..9\` y \`0..<9\` | Rango con el último número y sin él |
| \`.variante\` | Una forma de una elección |
| \`--\` y \`---\` | Comentario y comentario de documentación |

## Tipos

| Español | Inglés | Qué guarda |
|---|---|---|
| \`Entero\` | \`Int\` | Entero de 64 bits |
| \`Real\` | \`F64\` | Número con decimales |
| \`Texto\` | \`Text\` | Texto UTF-8 |
| \`Carácter\` | \`Char\` | Un carácter Unicode |
| \`Lógico\` | \`Bool\` | \`verdadero\` o \`falso\` |
| \`[Entero]\` | \`[Int]\` | Lista |
| \`Diccionario[Texto, Entero]\` | \`Map[Text, Int]\` | Claves con su valor |

## Órdenes

| Orden | Qué hace |
|---|---|
| \`hez nuevo agenda --lang es\` | Crea un proyecto |
| \`hez ejecutar\` | Compila y ejecuta |
| \`hez construir --release\` | Ejecutable optimizado |
| \`hez probar\` | Ejecuta las pruebas |
| \`hez formatear\` | Ordena el código |
| \`hez comprobar\` | Busca errores sin compilar |

El [diccionario](pagina:diccionario) tiene todas las palabras en los seis idiomas, y [el lenguaje](docs/lenguaje.md) explica cada parte con calma.
`,
    "",
  );

  documento(
    "recetas",
    `# Recetas

Soluciones cortas a tareas habituales. Cada programa está completo: cópialo, guárdalo con la extensión \`.hez\` y ejecútalo con \`hez run\`. La salida es la real.

${RECETAS.map(([t, f, d]) => `## ${t}\n\n${d}\n\n${conSalida(f)}`).join("\n\n")}

## Más programas

En [ejemplos](pagina:ejemplos) hay una calculadora, un inventario y dos juegos.
`,
    "",
  );

  const faq = PREGUNTAS.flatMap(([, l]) => l).map(([q, a]) => [q.replace(/`/g, ""), markdown(a, "").html.replace(/<\/?a[^>]*>/g, "").trim()]);
  documento(
    "preguntas",
    `# Preguntas frecuentes sobre HyperEZ\n\n${PREGUNTAS.map(([g, l]) => `## ${g}\n\n${l.map(([q, a]) => `### ${q}\n\n${a}`).join("\n\n")}`).join("\n\n")}\n\n## ¿Falta la tuya?\n\n[Pregunta en GitHub](${S.REPO}/issues/new) y la añadiremos.\n`,
    "",
    { faq },
  );

  documento(
    "comparar",
    `# HyperEZ frente a Python, JavaScript, C y Rust

El mismo programa en cinco lenguajes y una tabla con las diferencias. Los cinco se han ejecutado y dan la misma salida.

${cercado("salida", SAL.primos)}

## El programa en HyperEZ

${hez("primos")}

## En Python

${cercado("python", comparar("primos.py"))}

## En JavaScript

${cercado("javascript", comparar("primos.js"))}

## En C

${cercado("c", comparar("primos.c"))}

## En Rust

${cercado("rust", comparar("primos.rs"))}

## Diferencias

| | HyperEZ | Python | JavaScript | C | Rust |
|---|---|---|---|---|---|
| Palabras clave | 6 idiomas | Inglés | Inglés | Inglés | Inglés |
| Errores traducidos | 6 idiomas | Inglés | Inglés | Según el compilador | Inglés |
| Tipos | Estáticos, deducidos | Dinámicos | Dinámicos | Estáticos, escritos | Estáticos, deducidos |
| Ejecución | Nativa, con LLVM | Intérprete | Motor con JIT | Nativa | Nativa, con LLVM |
| Memoria | Recuento de referencias | Recuento y recolector | Recolector | Manual | Propiedad y préstamos |
| Valor ausente | \`T?\` | \`None\` | \`null\` y \`undefined\` | \`NULL\` | \`Option\` |
| Errores | Valores \`T ! E\` | Excepciones | Excepciones | Códigos de retorno | Valores \`Result\` |
| Hilos | No | Sí | Workers | Sí | Sí |
| Paquetes de terceros | Casi ninguno | Muchísimos | Muchísimos | Muchos | Muchos |

## Cuándo elegir cada uno

- **HyperEZ**, si quieres programar en tu idioma, o en varios a la vez, con tipos estáticos y un ejecutable nativo.
- **Python o JavaScript**, si necesitas bibliotecas ya hechas, ciencia de datos o la web.
- **C**, si cada microsegundo cuenta o escribes para un sistema muy pequeño.
- **Rust**, si necesitas hilos, control fino de la memoria y un ecosistema maduro.

Las medidas de velocidad frente a C y Python están en [rendimiento](rendimiento/README.md).
`,
    "",
  );

  documento(
    "como-funciona",
    `# Cómo funciona el compilador

\`hez\` está escrito en Rust. Un archivo \`.hez\` pasa por cinco fases hasta convertirse en un ejecutable. Los idiomas solo importan en la primera parte: después, todos los programas son iguales.

## De las letras a las piezas

El [analizador léxico](compilador/lexico) parte el texto en piezas. Mira la primera línea (\`#es\`, \`#fr\`…), carga el [paquete de ese idioma](idiomas/) y convierte \`cada\`, \`chaque\` o \`für\` en la misma palabra clave interna.

## De las piezas al árbol

El [analizador sintáctico](compilador/sintaxis) construye el árbol del programa. Si falta una llave o un paréntesis, se recupera y sigue, para enseñarte más de un error a la vez.

## Nombres y tipos

El [análisis semántico](compilador/semantica) resuelve cada nombre, deduce los tipos, comprueba qué se puede modificar y verifica que \`según\` cubra todos los casos. Aquí nacen la mayoría de los errores del [catálogo](pagina:errores). El resultado es una representación intermedia con todos los tipos puestos.

## Código de LLVM

La [generación de código](compilador/generacion) traduce esa representación a LLVM IR, con el recuento de referencias, las comprobaciones de límites y la información de depuración. Con \`--emit-ir\` puedes guardarlo y leerlo.

## El ejecutable

El [controlador](compilador/controlador) llama a clang, que optimiza el código y lo enlaza con un [pequeño entorno en C](biblioteca/entorno): memoria, textos, archivos, lienzos y ventanas. Con \`--times\` ves cuánto tarda cada fase.

## Las demás piezas

| Pieza | Qué hace |
|---|---|
| [Formateador](compilador/formato) | Trabaja sobre las piezas, así que nunca cambia el significado |
| [Servidor de lenguaje](herramientas/servidor) | Errores al escribir, autocompletado e ir a la definición en tu editor |
| [Biblioteca estándar](biblioteca/std) | Once módulos escritos en HyperEZ |
| [Pruebas](pruebas/ejecucion) | Programas con su salida esperada |

Si quieres cambiar algo, la [guía para contribuir](CONTRIBUTING.md) explica cómo compilarlo y probarlo.
`,
    "",
  );

  documento(
    "proyectos",
    `# Hecho con HyperEZ

Programas de verdad escritos en HyperEZ y todo lo que los rodea.

## Limitador

Una aplicación 3D con siete escenas, sin motor gráfico ni librerías: calcula cada píxel. [Cómo está hecha](limitador/README.md).

![Terreno de Limitador](limitador/capturas/terreno.png)

## Los azulejos de esta web

Un programa de unas 200 líneas, en español, que dibuja los seis motivos. [Código](proyectos/externos-relacion/web/azulejos).

## Atrapa estrellas y otros ejemplos

Un juego con ventana, una calculadora, un inventario y una lista de tareas. [Ver los ejemplos](pagina:ejemplos).

## Bot de Discord

Compila y ejecuta HyperEZ dentro del chat, traduce entre los seis idiomas y corrige retos. Está escrito en JavaScript y usa el modo aislado del compilador. [Código](proyectos/externos-relacion/bot-discord).

## Editores

| Editor | Qué incluye |
|---|---|
| [Visual Studio Code](editores/vscode) | Resaltado, errores, autocompletado, formato, ejecución y depuración |
| [Vim y Neovim](editores/vim) | Resaltado, sangría y detección de archivos |
| [Sublime Text](editores/sublime) | Resaltado |
| [Notepad++](editores/notepad++) | Resaltado |

## Añade el tuyo

Si publicas algo en HyperEZ, [cuéntalo en una incidencia](${S.REPO}/issues/new) y aparecerá aquí. Cada repositorio público con archivos \`.hez\` ayuda además a que [GitHub reconozca el lenguaje](docs/reconocimiento.md).
`,
    "",
  );

  documento(
    "mapa",
    `# Mapa de la web

Todas las páginas, en un vistazo.

## HyperEZ en tu idioma

${S.IDIOMAS.map((i) => `- [${i.nombre}: ${i.titular}](pagina:../${i.c === "es" ? "" : `${i.c}/`}index)`).join("\n")}

${S.ARBOL.map(([g, l]) => `## ${g}\n\n${l.filter(([c]) => c !== "mapa").map(([c, n]) => `- [${n}](pagina:${c})`).join("\n")}`).join("\n\n")}

## Más

- [Adrián Cueva Caravaca, autor](pagina:../autor)
- [Repositorio en GitHub](${S.REPO})
- [Versiones publicadas](${S.REPO}/releases)
- [Incidencias](${S.REPO}/issues)
`,
    "",
  );
}
