export const REPO = "https://github.com/cuevacaravacaadrian/HyperEZ";
export const PERFIL = "https://github.com/cuevacaravacaadrian";
export const DISCORD = "";
export const SITIO = "";
export const VERIFICACION = { "google-site-verification": "", "msvalidate.01": "", "yandex-verification": "" };
export const VERSION = "2.1.0";

export const IDIOMAS = [
  { c: "es", nombre: "Español", titular: "Programa en tu idioma" },
  { c: "en", nombre: "English", titular: "Code in your language" },
  { c: "fr", nombre: "Français", titular: "Programme dans ta langue" },
  { c: "pt", nombre: "Português", titular: "Programa na tua língua" },
  { c: "it", nombre: "Italiano", titular: "Programma nella tua lingua" },
  { c: "de", nombre: "Deutsch", titular: "Programmiere in deiner Sprache" },
];

export const PASEO = [
  { id: "paseo1", doc: "lenguaje.html#valores-y-variables" },
  { id: "paseo2", doc: "lenguaje.html#registros" },
  { id: "paseo3", doc: "lenguaje.html#elecciones" },
  { id: "paseo4", doc: "lenguaje.html#opcionales-y-errores" },
  { id: "paseo5", doc: "lenguaje.html#genéricos-e-interfaces" },
  { id: "paseo6", doc: "biblioteca-canvas.html", imagen: true },
];

export const ESCENAS = [
  { c: "terreno", ms: "10,3" },
  { c: "galeria", ms: "5,8" },
  { c: "fractal", ms: "4,2" },
  { c: "particulas", ms: "0,9" },
  { c: "fisica", ms: "7,1" },
  { c: "vida", ms: "2,5" },
  { c: "laboratorio", ms: "9,0" },
];

export const MODULOS = [
  ["core", "Opcionales, resultados, comparaciones y utilidades que están siempre disponibles"],
  ["text", "Buscar, dividir, recortar, reemplazar y convertir textos"],
  ["list", "Mapear, filtrar, ordenar, combinar y sumar listas"],
  ["map", "Diccionarios que conservan el orden en que insertas"],
  ["math", "Trigonometría, potencias, redondeo y números enteros"],
  ["fs", "Leer, escribir, listar y borrar archivos"],
  ["os", "Variables de entorno, órdenes externas y esperas"],
  ["time", "La hora, cronómetros y medidas de tiempo"],
  ["random", "Números al azar que se pueden repetir con una semilla"],
  ["canvas", "Lienzos con figuras, texto, transparencia y archivos BMP"],
  ["window", "Ventanas con teclado y ratón en Windows y Linux"],
];

export const ORDENES = [
  { o: "hez nuevo saludo --lang es", clave: "new" },
  { o: "hez ejecutar", clave: "new_run" },
  { o: "hez probar prueba.hez", clave: "test" },
  { o: "hez formatear feo.hez", clave: "fmt" },
  { o: "hez run -O --profile primos.hez", clave: "profile" },
  { o: "hez idiomas", clave: "languages" },
];

export const VIDEOS = [
  ["01_que_es_hyperez", "Qué es HyperEZ", "63 s"],
  ["02_programa_en_tu_idioma", "El mismo programa en seis idiomas", "46 s"],
  ["03_hyperez_vs_c_vs_python", "HyperEZ, C y Python cara a cara", "54 s"],
  ["04_tutorial_60_segundos", "Tu primer programa en un minuto", "58 s"],
  ["05_app_3d_hecha_en_hyperez", "Una aplicación 3D hecha en HyperEZ", "55 s"],
  ["06_errores_que_ayudan", "Errores que se entienden", "39 s"],
  ["07_por_que_hyperez", "Cinco razones para probarlo", "56 s"],
];

export const ARBOL = [
  ["Empezar", [["instalar", "Instalar"], ["empezar", "Primeros pasos"], ["idiomas", "Programar en varios idiomas"], ["chuleta", "Chuleta"], ["recetas", "Recetas"], ["ejemplos", "Ejemplos"], ["preguntas", "Preguntas frecuentes"]]],
  ["Lenguaje", [["lenguaje", "El lenguaje"], ["diccionario", "Diccionario de palabras"], ["errores", "Catálogo de errores"], ["comparar", "Frente a otros lenguajes"]]],
  ["Biblioteca", [["biblioteca", "Todos los módulos"], ...MODULOS.map(([m]) => [`biblioteca-${m}`, `std.${m}`])]],
  ["Herramientas", [["herramientas", "La orden hez y los editores"], ["como-funciona", "Cómo funciona el compilador"]]],
  ["Proyecto", [["proyectos", "Hecho con HyperEZ"], ["rendimiento", "Rendimiento"], ["limitador", "Limitador, la app 3D"], ["estado", "Estado y limitaciones"], ["novedades", "Novedades"], ["reconocimiento", "Reconocimiento en GitHub"], ["contribuir", "Contribuir"], ["seguridad", "Seguridad"], ["mapa", "Mapa de la web"]]],
];

export const ENLACES = [
  ["Aprender", [["Instalar", "docs/instalar.html"], ["Primeros pasos", "docs/empezar.html"], ["Chuleta", "docs/chuleta.html"], ["Recetas", "docs/recetas.html"], ["El lenguaje", "docs/lenguaje.html"], ["Diccionario en seis idiomas", "docs/diccionario.html"], ["Ejemplos", "docs/ejemplos.html"], ["Vídeos", "videos.html"]]],
  ["Consultar", [["Biblioteca estándar", "docs/biblioteca.html"], ["Catálogo de errores", "docs/errores.html"], ["Herramientas", "docs/herramientas.html"], ["Cómo funciona", "docs/como-funciona.html"], ["Frente a otros lenguajes", "docs/comparar.html"], ["Preguntas frecuentes", "docs/preguntas.html"], ["Rendimiento", "docs/rendimiento.html"], ["Estado y limitaciones", "docs/estado.html"]]],
  ["Código", [["Repositorio", REPO], ["Compilador", `${REPO}/tree/main/compilador`], ["Biblioteca en HyperEZ", `${REPO}/tree/main/biblioteca/std`], ["Limitador, la app 3D", `${REPO}/tree/main/limitador`], ["Extensión de VS Code", `${REPO}/tree/main/editores/vscode`], ["Vim, Sublime y Notepad++", `${REPO}/tree/main/editores`]]],
  ["Participar", [["Abrir una incidencia", `${REPO}/issues/new`], ["Guía para contribuir", "docs/contribuir.html"], ["Versiones publicadas", `${REPO}/releases`], ["Avisar de un fallo de seguridad", `${REPO}/security/advisories/new`], ["Bot de Discord", `${REPO}/tree/main/proyectos/externos-relacion/bot-discord`], ...(DISCORD ? [["Servidor de Discord", DISCORD]] : [])]],
  ["Proyecto", [["Quién lo hace", "autor.html"], ["Hecho con HyperEZ", "docs/proyectos.html"], ["Novedades", "docs/novedades.html"], ["Mapa de la web", "docs/mapa.html"], ["Licencia MIT", `${REPO}/blob/main/LICENSE-MIT`], ["Licencia Apache 2.0", `${REPO}/blob/main/LICENSE-APACHE`], ["Perfil en GitHub", PERFIL]]],
];

/** Título y descripción de cada página para los buscadores. */
export const BUSCADORES = {
  instalar: ["Instalar HyperEZ en Windows, Linux y macOS", "Cómo instalar HyperEZ y clang paso a paso en Windows, Ubuntu, Debian, Fedora y macOS, y qué hacer si algo falla."],
  empezar: ["Primeros pasos con HyperEZ: tu primer programa", "Aprende a instalar HyperEZ, escribir tu primer programa, crear un paquete y configurar Visual Studio Code."],
  idiomas: ["Programar en español y en otros cinco idiomas", "Cómo elegir el idioma de un archivo HyperEZ, combinar varios en un proyecto y añadir uno nuevo. Tabla de palabras clave en seis idiomas."],
  chuleta: ["Chuleta de HyperEZ: sintaxis, tipos y órdenes en una página", "Resumen rápido de HyperEZ en español: variables, funciones, registros, elecciones, errores, símbolos, tipos y órdenes de hez."],
  recetas: ["Recetas de HyperEZ: archivos, listas, textos, azar e imágenes", "Programas cortos y completos en HyperEZ para leer archivos, contar palabras, ordenar, validar números, medir el tiempo y dibujar."],
  ejemplos: ["Ejemplos de código HyperEZ en español y en seis idiomas", "Hola mundo, calculadora, inventario, contador de palabras y juegos escritos en HyperEZ, con su salida y traducibles a seis idiomas."],
  preguntas: ["Preguntas frecuentes sobre HyperEZ", "Qué es HyperEZ, si se puede programar en español, si es gratis, en qué sistemas funciona, cómo de rápido es y qué le falta."],
  lenguaje: ["El lenguaje HyperEZ: referencia completa con ejemplos", "Variables, funciones, registros, elecciones, opcionales, errores, genéricos, interfaces, módulos y pruebas de HyperEZ, con ejemplos ejecutables."],
  diccionario: ["Palabras clave de programación en español y cinco idiomas más", "Diccionario de HyperEZ: todas las palabras clave y funciones de la biblioteca en español, inglés, francés, portugués, italiano y alemán."],
  errores: ["Errores de compilación de HyperEZ explicados en seis idiomas", "Catálogo de todos los errores y avisos del compilador de HyperEZ, con su código y su mensaje en seis idiomas."],
  comparar: ["HyperEZ frente a Python, JavaScript, C y Rust", "El mismo programa en cinco lenguajes y una tabla con las diferencias en tipos, memoria, errores, velocidad y ecosistema."],
  biblioteca: ["Biblioteca estándar de HyperEZ: los once módulos", "Textos, listas, diccionarios, matemáticas, archivos, sistema, tiempo, azar, lienzos y ventanas incluidos en HyperEZ."],
  herramientas: ["La orden hez: compilar, probar, formatear y depurar HyperEZ", "Todas las órdenes y opciones de hez, el servidor de lenguaje, el depurador, el perfilador y el modo aislado."],
  "como-funciona": ["Cómo funciona el compilador de HyperEZ", "Las fases del compilador de HyperEZ, de las palabras en seis idiomas al ejecutable nativo: léxico, sintaxis, tipos, LLVM IR y clang."],
  proyectos: ["Proyectos hechos con HyperEZ", "Una aplicación 3D, juegos, azulejos, un bot de Discord y extensiones para editores creados con HyperEZ."],
  rendimiento: ["Rendimiento de HyperEZ frente a C y Python", "Seis programas medidos en HyperEZ, C y Python, con el método, los resultados y cómo repetir las pruebas."],
  limitador: ["Limitador: una aplicación 3D escrita en HyperEZ", "Terreno, partículas, física y fractales calculados píxel a píxel en HyperEZ, sin motor gráfico ni librerías."],
  estado: ["Estado y limitaciones de HyperEZ", "Qué funciona en HyperEZ, qué está probado en cada sistema y qué no existe todavía."],
  novedades: ["Novedades de HyperEZ", "Qué ha cambiado en cada versión de HyperEZ: idiomas, lenguaje, herramientas y correcciones."],
  reconocimiento: ["HyperEZ en GitHub Linguist: qué falta", "Qué necesita HyperEZ para que GitHub lo reconozca como lenguaje y cómo puedes ayudar."],
  contribuir: ["Contribuir a HyperEZ", "Cómo está organizado el proyecto HyperEZ, cómo compilarlo y qué se espera de un cambio."],
  seguridad: ["Seguridad de HyperEZ", "Cómo avisar en privado de un fallo de seguridad en HyperEZ."],
  mapa: ["Mapa de la web de HyperEZ", "Todas las páginas de la web oficial de HyperEZ: portadas en seis idiomas, guías, referencia y proyecto."],
};
