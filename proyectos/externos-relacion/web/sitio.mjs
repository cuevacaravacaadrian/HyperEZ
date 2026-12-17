export const REPO = "https://github.com/cuevacaravacaadrian/HyperEZ";
export const PERFIL = "https://github.com/cuevacaravacaadrian";
export const DISCORD = "";
export const SITIO = "";
export const VERSION = "2.1.0";

export const IDIOMAS = [
  { c: "es", nombre: "Español", titular: "Programa en tu idioma", azulejo: "Lacería de Sevilla", nota: "Estrellas de ocho puntas separadas por una línea oscura, como en la cuerda seca." },
  { c: "en", nombre: "English", titular: "Code in your language", azulejo: "Encáustica de Stoke", nota: "Rombos y cruces en granate y ante, al estilo de los suelos victorianos." },
  { c: "fr", nombre: "Français", titular: "Programme dans ta langue", azulejo: "Baldosa de Provenza", nota: "Pétalos de barro que solo se completan al juntar cuatro baldosas." },
  { c: "pt", nombre: "Português", titular: "Programa na tua língua", azulejo: "Azul de Lisboa", nota: "Cobalto sobre blanco, con hojas que se cierran en las esquinas." },
  { c: "it", nombre: "Italiano", titular: "Programma nella tua lingua", azulejo: "Mayólica de Vietri", nota: "Un sol de dieciséis rayos sobre turquesa." },
  { c: "de", nombre: "Deutsch", titular: "Programmiere in deiner Sprache", azulejo: "Gres de Mettlach", nota: "Arcos geométricos que cambian de dibujo según cómo se gire la pieza." },
];

export const PASEO = [
  { id: "paseo1", titulo: "Los tipos se deducen solos", texto: "Asignas un valor y el nombre ya existe. El compilador sabe que <code>visitas</code> es un entero sin que lo escribas, y te avisa si luego intentas usarlo como texto. Solo cambia lo que marcas con <code>var</code>.", doc: "lenguaje.html#valores-y-variables" },
  { id: "paseo2", titulo: "Una copia es una copia", texto: "Asignar un registro no crea un alias: cada variable tiene su propio valor. Por dentro solo se duplica la memoria si alguien la modifica. Los métodos que cambian el valor llevan <code>!</code>, así que el cambio se ve en cada llamada.", doc: "lenguaje.html#registros" },
  { id: "paseo3", titulo: "Ningún caso se queda sin cubrir", texto: "Una elección es un tipo con varias formas, y cada forma lleva sus datos. <code>según</code> las recorre. Si añades una forma nueva y olvidas tratarla, el programa no compila.", doc: "lenguaje.html#elecciones" },
  { id: "paseo4", titulo: "Los errores son valores", texto: "No hay <code>null</code> ni excepciones. Una función que puede fallar lo dice en su tipo: <code>Entero ! Texto</code>. Con <code>?</code> pasas el error a quien te llamó y con <code>sino</code> das una alternativa.", doc: "lenguaje.html#opcionales-y-errores" },
  { id: "paseo5", titulo: "Genéricos que se leen", texto: "Escribes <code>Pila[T]</code> una vez y sirve para cualquier tipo. Las interfaces se cumplen solas: basta con tener los métodos que piden, sin declararlo en ningún sitio.", doc: "lenguaje.html#genéricos-e-interfaces" },
  { id: "paseo6", titulo: "Dibujar viene incluido", texto: "<code>std.lienzo</code> pinta figuras, texto y transparencias en memoria, y <code>std.ventana</code> lo muestra con teclado y ratón en Windows y Linux. Esta es la imagen que genera el programa.", doc: "biblioteca-canvas.html", imagen: true },
];

export const ESCENAS = [
  { c: "terreno", nombre: "Terreno", texto: "Ruido fractal y mallas de hasta 160 × 160 vértices, con agua animada.", ms: "10,3" },
  { c: "galeria", nombre: "Galería 3D", texto: "Rasterizador por software con búfer de profundidad, luz y niebla.", ms: "5,8" },
  { c: "fractal", nombre: "Fractal", texto: "Mandelbrot suavizado, calculado por filas y con zoom.", ms: "4,2" },
  { c: "particulas", nombre: "Partículas", texto: "Hasta 100 000 partículas con mezcla aditiva y estelas.", ms: "0,9" },
  { c: "fisica", nombre: "Física", texto: "Hasta 3000 bolas con choques elásticos y rejilla espacial.", ms: "7,1" },
  { c: "vida", nombre: "Vida", texto: "El juego de Conway a 600 generaciones por segundo.", ms: "2,5" },
  { c: "laboratorio", nombre: "Laboratorio", texto: "Doce pruebas de rendimiento dentro de la propia aplicación.", ms: "9,0" },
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
  { o: "hez nuevo saludo --lang es", nombre: "Crear", texto: "Un paquete con su <code>hez.toml</code>, un programa de ejemplo y una prueba.", clave: "new" },
  { o: "hez ejecutar", nombre: "Ejecutar", texto: "Compila y ejecuta. Un archivo suelto también vale: <code>hez run hola.hez</code>.", clave: "new_run" },
  { o: "hez probar prueba.hez", nombre: "Probar", texto: "Ejecuta los bloques <code>prueba</code> que escribes junto al código.", clave: "test" },
  { o: "hez formatear feo.hez", nombre: "Formatear", texto: "Un estilo único para todo el mundo. Nunca cambia lo que hace el programa.", clave: "fmt" },
  { o: "hez run -O --profile primos.hez", nombre: "Medir", texto: "Cuenta las llamadas y el tiempo de cada función.", clave: "profile" },
  { o: "hez idiomas", nombre: "Idiomas", texto: "Los seis idiomas vienen dentro del compilador.", clave: "languages" },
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
  ["Empezar", [["empezar", "Primeros pasos"], ["idiomas", "Programar en varios idiomas"], ["ejemplos", "Ejemplos"]]],
  ["Lenguaje", [["lenguaje", "El lenguaje"], ["diccionario", "Diccionario de palabras"], ["errores", "Catálogo de errores"]]],
  ["Biblioteca", [["biblioteca", "Todos los módulos"], ...MODULOS.map(([m]) => [`biblioteca-${m}`, `std.${m}`])]],
  ["Herramientas", [["herramientas", "La orden hez y los editores"]]],
  ["Proyecto", [["rendimiento", "Rendimiento"], ["limitador", "Limitador, la app 3D"], ["estado", "Estado y limitaciones"], ["novedades", "Novedades"], ["reconocimiento", "Reconocimiento en GitHub"], ["contribuir", "Contribuir"], ["seguridad", "Seguridad"]]],
];

export const ENLACES = [
  ["Aprender", [["Primeros pasos", "docs/empezar.html"], ["El lenguaje", "docs/lenguaje.html"], ["Diccionario en seis idiomas", "docs/diccionario.html"], ["Ejemplos", "docs/ejemplos.html"], ["Vídeos", "videos.html"]]],
  ["Consultar", [["Biblioteca estándar", "docs/biblioteca.html"], ["Catálogo de errores", "docs/errores.html"], ["Herramientas", "docs/herramientas.html"], ["Rendimiento", "docs/rendimiento.html"], ["Estado y limitaciones", "docs/estado.html"]]],
  ["Código", [["Repositorio", REPO], ["Compilador", `${REPO}/tree/main/compilador`], ["Biblioteca en HyperEZ", `${REPO}/tree/main/biblioteca/std`], ["Limitador, la app 3D", `${REPO}/tree/main/limitador`], ["Extensión de VS Code", `${REPO}/tree/main/editores/vscode`], ["Vim, Sublime y Notepad++", `${REPO}/tree/main/editores`]]],
  ["Participar", [["Abrir una incidencia", `${REPO}/issues/new`], ["Guía para contribuir", "docs/contribuir.html"], ["Versiones publicadas", `${REPO}/releases`], ["Avisar de un fallo de seguridad", `${REPO}/security/advisories/new`], ["Bot de Discord", `${REPO}/tree/main/proyectos/externos-relacion/bot-discord`], ...(DISCORD ? [["Servidor de Discord", DISCORD]] : [])]],
  ["Proyecto", [["Quién lo hace", "autor.html"], ["Novedades", "docs/novedades.html"], ["Licencia MIT", `${REPO}/blob/main/LICENSE-MIT`], ["Licencia Apache 2.0", `${REPO}/blob/main/LICENSE-APACHE`], ["Perfil en GitHub", PERFIL]]],
];
