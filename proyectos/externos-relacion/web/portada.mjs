import fs from "node:fs";
import path from "node:path";
import { AQUI, IDIOMAS, INDICE, SAL, bloque, copiar, esc, fragmento, hayVideos, icono, leer, pagina, salida } from "./comun.mjs";
import * as S from "./sitio.mjs";

const CARRERA = { fibonacci: "Fibonacci", nbody: "N cuerpos", ordenar: "Ordenar", criba: "Criba", diccionario: "Diccionario", textos: "Textos" };
const coma = (n, d = 3) => n.toFixed(d).replace(".", ",");
const mas = (texto, destino, ico = "flecha") => `<a class="mas" href="${destino}"${destino.startsWith("http") ? ' rel="noopener"' : ""}>${texto}${icono(ico)}</a>`;

function tabla(texto, desde) {
  const filas = [];
  for (const l of texto.slice(texto.indexOf(desde)).split("\n")) {
    if (!/^\| \w+ \| \d/.test(l)) continue;
    const c = l.split("|").map((x) => x.trim()).filter(Boolean);
    if (filas.some((f) => f[0] === c[0])) break;
    filas.push(c);
  }
  return filas;
}

const pestanas = (etiqueta, dato, lista) =>
  `<div class="pestanas" role="group" aria-label="${etiqueta}">${lista.map(([v, t], i) => `<button type="button" data-${dato}="${v}" aria-pressed="${i === 0}">${t}</button>`).join("")}</div>`;

const selector = () =>
  `<div class="idiomas" role="group" aria-label="Idioma">${S.IDIOMAS.map((i) => `<button type="button" data-pon="${i.c}" aria-pressed="${i.c === "es"}"><img src="recursos/azulejos/${i.c}.png" alt="" width="56" height="56"><span>${i.nombre}</span></button>`).join("")}</div>`;

export const tiraVideos = () =>
  `<div class="videos" tabindex="0" aria-label="Vídeos">${S.VIDEOS.map(([a, t, d]) => `<figure><video controls preload="none" playsinline poster="recursos/videos/${a}.webp" width="720" height="1280"><source src="recursos/videos/${a}.mp4" type="video/mp4"></video><figcaption><b>${t}</b> ${d}</figcaption></figure>`).join("")}</div>`;

function carrera() {
  const rend = leer("rendimiento/README.md");
  const c = tabla(rend, "## Resultados");
  const py = tabla(rend, "Con Python 3.15.2");
  const datos = Object.keys(CARRERA).map((p) => {
    const f = c.find((x) => x[0] === p);
    return { p, hez: +f[1], c: +f[2], rel: f[3], py: +py.find((x) => x[0] === p)[2] };
  });
  const filas = datos.map((f) => `<tr><th scope="row">${CARRERA[f.p]}</th><td>${coma(f.hez)}</td><td>${coma(f.c)}</td><td>${coma(f.py, 2)}</td><td>${f.rel.replace(".", ",")}</td><td>${Math.round(f.py / f.hez)}×</td></tr>`).join("");
  return `<section class="carrera" id="rendimiento">
  <h2>Una carrera a tiempo real</h2>
  <p class="guia">Cada fila tarda en llenarse lo mismo que tardó el programa de verdad. Python te va a hacer esperar.</p>
  ${pestanas("Programa de la carrera", "carrera", Object.entries(CARRERA))}
  <div class="pistas">${[["hez", "HyperEZ"], ["c", "C"], ["py", "Python"]].map(([k, n]) => `<div class="pista" data-k="${k}"><b>${n}</b><div class="carril"><i></i></div><output>en la salida</output></div>`).join("")}</div>
  <p class="acciones"><button class="boton correr" type="button">${icono("correr")}<span>Dar la salida</span></button><button class="boton hueco saltar" type="button" hidden>Saltar al final</button></p>
  <div class="tabla" tabindex="0"><table><caption>Segundos que tarda cada programa. En las dos últimas columnas, el tiempo de HyperEZ dividido entre el de C y las veces que es más rápido que Python.</caption><thead><tr><th>Programa</th><th>HyperEZ</th><th>C</th><th>Python</th><th>HyperEZ / C</th><th>Frente a Python</th></tr></thead><tbody>${filas}</tbody></table></div>
  <p class="letra">Medido el 13 de diciembre de 2026 en Windows 11 con un Intel Core de 11.ª generación. HyperEZ y C usan el mismo clang con -O2, mediana de 9 ejecuciones; Python 3.15.2, una ejecución. C gana en cinco de los seis: HyperEZ comprueba los límites de las listas y cuenta referencias, y C no. <a href="docs/rendimiento.html">Cómo se ha medido</a>.</p>
  <script type="application/json" id="datos-carrera">${JSON.stringify(datos)}</script>
</section>`;
}

export function portada() {
  const errores = Object.keys(IDIOMAS.es.mensajes).filter((k) => /^E\d/.test(k)).length;
  const motivos = fs.readFileSync(path.join(AQUI, "azulejos/src/motivos.hez"), "utf8").replace(/\r/g, "");
  const sevilla = `#es\n\n${/--- Lacería[\s\S]*?\n}\n/.exec(motivos)[0].trimEnd()}`;
  const datos = {
    prog: Object.fromEntries(["planetas", "primos", "notas"].map((p) => [p, { c: fragmento(p), s: SAL[p] }])),
    fallo: SAL.fallo,
    incompleto: SAL.incompleto,
    ordenes: S.ORDENES.map((o) => ({ o: o.o, s: o.clave === "fmt" ? `Antes:\n\n${SAL.fmt_antes}\nDespués:\n\n${SAL.fmt_despues}` : o.clave === "new" ? `${SAL.new}\n\nsrc/principal.hez:\n\n${SAL.new_archivo}` : SAL[o.clave] })),
    titulares: Object.fromEntries(S.IDIOMAS.map((i) => [i.c, i.titular])),
  };
  const sistemas = [
    ["win", "Windows", ["winget install MSYS2.MSYS2\npacman -S mingw-w64-ucrt-x86_64-clang", "powershell"], "La segunda línea se escribe en la terminal de MSYS2."],
    ["deb", "Ubuntu o Debian", ["sudo apt install clang libx11-dev", "sh"], "El paquete libx11-dev solo hace falta para abrir ventanas."],
    ["fed", "Fedora", ["sudo dnf install clang libX11-devel", "sh"], "Todavía no se ha probado en Fedora."],
    ["mac", "macOS", ["xcode-select --install", "sh"], "Todavía no se ha probado en un Mac, y las ventanas no funcionan ahí."],
  ];

  const cuerpo = `
<section class="entrada">
  <canvas class="muro" aria-hidden="true"></canvas>
  <div class="entrada-texto">
    <h1><span class="titular">Programa en tu idioma</span></h1>
    <p class="guia">HyperEZ es un lenguaje compilado. Lo escribes en español, inglés, francés, portugués, italiano o alemán y te da un ejecutable nativo.</p>
    <p class="acciones"><a class="boton" href="#instalar">Instalar HyperEZ</a><a class="boton hueco" href="docs/empezar.html">Leer la documentación</a></p>
    ${selector()}
    <p class="movimiento"><button class="pausa" type="button">${icono("pausa")}<span>Parar el cambio de idioma</span></button><button class="mueve" type="button"><span>Activar las animaciones</span></button></p>
  </div>
</section>

<section class="mismo" id="idiomas">
  <div class="mismo-texto">
    <h2>El mismo programa, seis veces</h2>
    <p>Elige un idioma y mira cómo cambian solo las palabras del lenguaje. Los nombres que pones tú se quedan como los escribiste y el resultado es idéntico.</p>
    <p>Puedes editar el código y traducir lo que escribas.</p>
    ${pestanas("Programa de ejemplo", "prog", [["planetas", "Planetas"], ["primos", "Primos"], ["notas", "Notas"]])}
    ${selector()}
  </div>
  <div class="taller">
    <div class="marco editor"><pre aria-hidden="true"><code></code></pre><textarea spellcheck="false" autocapitalize="off" autocomplete="off" aria-label="Código HyperEZ editable"></textarea>${copiar}</div>
    <div class="salida viva"><span>Salida</span><pre></pre><button class="baja" type="button" hidden>${icono("bajar")}Descargar el archivo</button></div>
  </div>
</section>

<section class="paseo">
  <h2>Breve, estricto y fácil de leer</h2>
  ${S.PASEO.map((p) => `<article class="paso"><div class="paso-texto"><h3>${p.titulo}</h3><p>${p.texto}</p><p>${mas("Leer más", `docs/${p.doc}`)}</p></div><div class="paso-codigo">${bloque(fragmento(p.id), { herramientas: false })}${salida(SAL[p.id])}${p.imagen ? '<img class="pixel" src="recursos/discos.png" alt="Seis discos en fila que encogen y pasan del azul al amarillo, dibujados por el programa" width="96" height="48">' : ""}</div></article>`).join("\n")}
</section>

<section class="fallos">
  <div class="fallos-texto"><h2>El compilador también habla tu idioma</h2>
  <p>Cada error señala el punto exacto y dice qué esperaba. Los ${errores} errores del compilador están traducidos a los seis idiomas.</p>
  ${pestanas("Error de ejemplo", "fallo", [["fallo", "Tipos que no encajan"], ["incompleto", "Un caso olvidado"]])}
  <p>${mas("Ver el catálogo de errores", "docs/errores.html")}</p></div>
  <pre class="error" tabindex="0">${esc(SAL.fallo.es)}</pre>
</section>

${carrera()}

<section class="app">
  <video muted loop playsinline preload="none" poster="recursos/clips/terreno.webp" width="1024" height="640" aria-label="Grabación de la aplicación Limitador"><source src="recursos/clips/terreno.mp4" type="video/mp4"></video>
  <div class="app-texto"><h2>Todo esto está escrito en HyperEZ</h2>
  <p>Limitador es una aplicación 3D completa, sin motor gráfico ni librerías externas: unas 2700 líneas en 17 módulos que calculan cada píxel.</p>
  ${`<div class="escenas" role="group" aria-label="Escena">${S.ESCENAS.map((e, i) => `<button type="button" data-escena="${e.c}" data-texto="${esc(e.texto)}" data-ms="${e.ms}" aria-pressed="${i === 0}">${e.nombre}</button>`).join("")}</div>`}
  <p class="escena-texto"><span>${S.ESCENAS[0].texto}</span> <b>${S.ESCENAS[0].ms} ms por fotograma a máxima carga.</b></p>
  <p>${mas("Cómo está hecha", "docs/limitador.html")}</p></div>
</section>

<section class="biblio">
  <div class="biblio-cab"><h2>Once módulos que ya vienen puestos</h2><p>No hay que instalar nada más para leer archivos, dibujar o abrir una ventana.</p></div>
  <ul>${S.MODULOS.map(([m, d]) => `<li><a href="docs/biblioteca-${m}.html"><b>${m}</b><span>${d}</span>${icono("flecha")}</a></li>`).join("")}</ul>
</section>

<section class="orden">
  <div class="orden-lista"><h2>Una sola orden para todo</h2><p>Compilador, pruebas, formateador, documentación, perfilador y servidor para tu editor están dentro de <code>hez</code>. Cada orden tiene nombre en español y en inglés.</p>
  <div class="ordenes" role="group" aria-label="Órdenes">${S.ORDENES.map((o, i) => `<button type="button" data-orden="${i}" aria-pressed="${i === 0}"><b>${o.nombre}</b><span>${o.texto}</span></button>`).join("")}</div>
  <p>${mas("Todas las órdenes y opciones", "docs/herramientas.html")}</p></div>
  <div class="consola"><pre tabindex="0"></pre></div>
</section>

<section class="azulejeria">
  <div class="azulejeria-cab"><h2>Los azulejos también son HyperEZ</h2><p>Un programa de unas 200 líneas calcula el color de cada píxel de estos seis motivos, uno por idioma.</p></div>
  <div class="tiras">${S.IDIOMAS.map((i) => `<button type="button" data-pon="${i.c}" aria-pressed="${i.c === "es"}" style="background-image:url(recursos/azulejos/${i.c}.png)"><span><b>${i.azulejo}</b><em>${i.nota}</em></span></button>`).join("")}</div>
  <div class="receta"><div><h3>Así se dibuja una estrella sevillana</h3><p>La función recibe un punto del azulejo y devuelve su color. Dos cuadrados girados forman la estrella, y la distancia al centro decide dónde acaba cada esmalte.</p><p>${mas("Ver el programa entero", `${S.REPO}/tree/main/proyectos/externos-relacion/web/azulejos`, "fuera")}</p></div>${bloque(sevilla, { herramientas: false })}</div>
</section>

<section class="instalar" id="instalar">
  <h2>Instálalo</h2>
  <div class="instalar-pasos">
    <div><h3>Primero, clang</h3><p>HyperEZ lo usa para generar el ejecutable.</p>
      ${pestanas("Sistema", "so", sistemas.map(([c, n]) => [c, n]))}
      ${sistemas.map(([c, , [cod, l], nota], i) => `<div data-de="${c}"${i ? " hidden" : ""}>${bloque(cod, { lengua: l })}<p class="letra">${nota}</p></div>`).join("")}
    </div>
    <div><h3>Después, hez</h3><p>Con <a href="https://rustup.rs" rel="noopener">Rust</a>, en cualquier sistema:</p>${bloque("cargo install --locked hez \\\n  --git https://github.com/cuevacaravacaadrian/HyperEZ", { lengua: "sh" })}
      <p class="letra">Los binarios ya compilados llegarán con la primera versión publicada en <a href="${S.REPO}/releases" rel="noopener">GitHub Releases</a>.</p></div>
    <div><h3>Y a programar</h3><p>Crea un paquete y ejecútalo.</p>${bloque("hez nuevo saludo --lang es\ncd saludo\nhez ejecutar", { lengua: "sh" })}${salida(SAL.new_run)}</div>
  </div>
  <p class="acciones"><a class="boton" href="docs/empezar.html">Seguir con los primeros pasos</a></p>
</section>

${hayVideos ? `<section class="cine"><div class="cine-cab"><h2>Míralo en un minuto</h2>${mas("Los siete vídeos", "videos.html")}</div>${tiraVideos()}</section>` : ""}

<section class="quien"><h2>Lo hace Adrián Cueva Caravaca</h2><p class="guia">HyperEZ es un proyecto personal y abierto. El compilador, la biblioteca, las herramientas, la aplicación 3D y esta web están en el mismo repositorio: puedes leerlo todo, usarlo y mejorarlo.</p><p class="acciones"><a class="boton" href="autor.html">Conocer al autor</a><a class="boton hueco" href="${S.REPO}" rel="noopener">Abrir el repositorio</a></p></section>
<script type="application/json" id="datos-portada">${JSON.stringify(datos).replace(/</g, "\\u003c")}</script>`;

  pagina({
    archivo: "index.html",
    titulo: "HyperEZ: programa en tu idioma, compila a código nativo",
    descripcion: "Lenguaje de programación compilado que se escribe en español, inglés, francés, portugués, italiano o alemán y genera ejecutables nativos con LLVM.",
    cuerpo,
    clase: "de-portada",
    guiones: ["atlas.js", "muro.js"],
  });
  INDICE.unshift({ t: "Instalar HyperEZ", p: "Portada", u: "index.html#instalar", x: "clang, cargo install, Windows, Linux y macOS" });
}
