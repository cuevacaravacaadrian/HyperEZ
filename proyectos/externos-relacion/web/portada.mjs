import fs from "node:fs";
import path from "node:path";
import { AQUI, IDIOMAS, INDICE, PREP, SAL, bloque, copiar, esc, fragmento, hayVideos, icono, leer, pagina, ponerIdioma, salida, traducido } from "./comun.mjs";
import * as S from "./sitio.mjs";
import { TEXTOS } from "./textos.mjs";

const CARRERA = ["fibonacci", "nbody", "ordenar", "criba", "diccionario", "textos"];
const CLAVES = ["if", "else", "each", "while", "when", "return", "true", "self"];
const NOMBRES = ["print", "Text", "Int", "sort"];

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

export const tiraVideos = (r = "") =>
  `<div class="videos" tabindex="0" aria-label="Vídeos">${S.VIDEOS.map(([a, t, d]) => `<figure><video controls preload="none" playsinline poster="${r}recursos/videos/${a}.webp" width="720" height="1280"><source src="${r}recursos/videos/${a}.mp4" type="video/mp4"></video><figcaption><b>${t}</b> ${d}</figcaption></figure>`).join("")}</div>`;

export function portada(L) {
  const X = TEXTOS[L];
  ponerIdioma(L);
  const r = L === "es" ? "" : "../";
  const coma = (n, d = 3) => n.toFixed(d).replace(".", X.js.coma);
  const doc = (u) => `${r}docs/${u}`;
  const mas = (texto, destino, ico = "flecha") => `<a class="mas" href="${destino}"${destino.startsWith("http") ? ' rel="noopener"' : ""}>${texto}${icono(ico)}</a>`;
  const codigo = (n) => traducido(fragmento(n), L);
  const selector = () =>
    `<div class="idiomas" role="group" aria-label="${X.ui.idioma}">${S.IDIOMAS.map((i) => `<button type="button" data-pon="${i.c}" aria-pressed="${i.c === L}"><img src="${r}recursos/azulejos/${i.c}.png" alt="" width="56" height="56"><span lang="${i.c}">${i.nombre}</span></button>`).join("")}</div>`;

  const errores = Object.keys(IDIOMAS.es.mensajes).filter((k) => /^E\d/.test(k)).length;
  const palabras = Object.keys(IDIOMAS.en.palabras).length + new Set(S.IDIOMAS.flatMap((i) => Object.values(IDIOMAS[i.c].nombres))).size;
  const motivos = fs.readFileSync(path.join(AQUI, "azulejos/src/motivos.hez"), "utf8").replace(/\r/g, "");
  const sevilla = `#es\n\n${/--- Lacería[\s\S]*?\n}\n/.exec(motivos)[0].trimEnd()}`;

  const rend = leer("rendimiento/README.md");
  const [c, py] = [tabla(rend, "## Resultados"), tabla(rend, "Con Python 3.15.2")];
  const datosCarrera = CARRERA.map((p) => {
    const f = c.find((x) => x[0] === p);
    return { p, hez: +f[1], c: +f[2], rel: f[3], py: +py.find((x) => x[0] === p)[2] };
  });
  const filas = datosCarrera
    .map((f, i) => `<tr><th scope="row">${X.pruebas[i]}</th><td>${coma(f.hez)}</td><td>${coma(f.c)}</td><td>${coma(f.py, 2)}</td><td>${f.rel.replace(".", X.js.coma)}</td><td>${Math.round(f.py / f.hez)}×</td></tr>`)
    .join("");

  const palabra = (i, k) => (IDIOMAS[i].palabras[k] ? IDIOMAS[i].palabras[k][0] : PREP[i].alias.get(k) ?? k);
  const columnas = S.IDIOMAS.map(
    (i) => `<div class="voz" data-idioma="${i.c}" lang="${i.c}"><h3>${i.nombre}</h3><ul>${[...CLAVES, ...NOMBRES].map((k) => `<li data-k="${k}">${palabra(i.c, k)}</li>`).join("")}</ul></div>`,
  ).join("");

  const pieza = (archivo, idioma) =>
    `<div class="modulo" data-idioma="${idioma}"><p class="rotulo"><span>${archivo}</span></p>${bloque(fs.readFileSync(path.join(AQUI, "fragmentos/mezcla/src", archivo), "utf8").replace(/\r/g, "").trimEnd(), { herramientas: false })}</div>`;

  const datos = {
    prog: Object.fromEntries(["planetas", "primos", "notas"].map((p) => [p, { c: fragmento(p), s: SAL[p] }])),
    muro: { c: fragmento("muro"), s: SAL.muro },
    fallo: SAL.fallo,
    incompleto: SAL.incompleto,
    ordenes: S.ORDENES.map((o) => ({ o: o.o, s: o.clave === "fmt" ? `${X.antes}:\n\n${SAL.fmt_antes}\n${X.despues}:\n\n${SAL.fmt_despues}` : o.clave === "new" ? `${SAL.new}\n\nsrc/principal.hez:\n\n${SAL.new_archivo}` : SAL[o.clave] })),
    titulares: Object.fromEntries(S.IDIOMAS.map((i) => [i.c, i.titular])),
    leer: Object.fromEntries(S.IDIOMAS.map((i) => [i.c, [TEXTOS[i.c].leer, i.c === "es" ? "index.html" : `${i.c}/index.html`]])),
  };
  const sistemas = [
    ["win", "Windows", ["winget install MSYS2.MSYS2\npacman -S mingw-w64-ucrt-x86_64-clang", "powershell"]],
    ["deb", "Ubuntu, Debian", ["sudo apt install clang libx11-dev", "sh"]],
    ["fed", "Fedora", ["sudo dnf install clang libX11-devel", "sh"]],
    ["mac", "macOS", ["xcode-select --install", "sh"]],
  ];
  const propio = S.IDIOMAS.find((i) => i.c === L);
  const nuevo = L === "en" ? "hez new saludo\ncd saludo\nhez run" : `hez new saludo --lang ${L}\ncd saludo\nhez run`;

  const cuerpo = `
<section class="entrada">
  <canvas class="muro" aria-hidden="true"></canvas>
  <div class="entrada-texto">
    <h1><span class="titular">${propio.titular}</span></h1>
    <p class="guia">${X.guia}</p>
    <p class="acciones"><a class="boton" href="#instalar">${X.instalar}</a><a class="boton hueco" href="${doc("empezar.html")}">${X.leerdocs}</a></p>
    ${selector()}
    <p class="movimiento"><a class="leer" hidden></a><button class="pausa" type="button">${icono("pausa")}<span>${X.parar}</span></button><button class="mueve" type="button"><span>${X.js.activar}</span></button></p>
    <div class="oculto"><p>${X.muro}</p><pre>${esc(codigo("muro"))}</pre><pre>${esc(SAL.muro)}</pre></div>
  </div>
</section>

<section class="mismo" id="idiomas">
  <div class="mismo-texto">
    <h2>${X.mismo[0]}</h2>
    <p>${X.mismo[1]}</p>
    <p>${X.mismo[2]}</p>
    ${pestanas(X.mismo[0], "prog", [["planetas", X.progs[0]], ["primos", X.progs[1]], ["notas", X.progs[2]]])}
    ${selector()}
  </div>
  <div class="taller">
    <div class="marco editor"><pre aria-hidden="true"><code>${esc(codigo("planetas"))}</code></pre><textarea spellcheck="false" autocapitalize="off" autocomplete="off" aria-label="HyperEZ"></textarea>${copiar()}</div>
    <div class="salida viva"><span>${X.ui.salida}</span><pre>${esc(SAL.planetas)}</pre><button class="baja" type="button" hidden>${icono("bajar")}${X.mismo[3]}</button></div>
  </div>
</section>

<section class="voces">
  <div class="voces-cab"><h2>${X.palabras[0]}</h2><div><p>${X.palabras[1]}</p><p>${mas(X.palabras[2].replace("{n}", palabras), doc("diccionario.html"))}</p></div></div>
  <div class="coro" tabindex="0">${columnas}</div>
</section>

<section class="mezcla">
  <div class="mezcla-cab"><h2>${X.mezcla[0]}</h2><div><p>${X.mezcla[1]}</p><p>${mas(X.mezcla[2], doc("idiomas.html#cómo-se-combinan"))}</p></div></div>
  <div class="mezcla-piezas"><div>${pieza("principal.hez", "es")}${salida(SAL.mezcla)}</div><div>${pieza("flaeche.hez", "de")}${pieza("report.hez", "en")}</div></div>
</section>

<section class="paseo">
  <h2>${X.paseo}</h2>
  ${S.PASEO.map((p, i) => `<article class="paso"><div class="paso-texto"><h3>${X.pasos[i][0]}</h3><p>${X.pasos[i][1]}</p><p>${mas(X.mas, doc(p.doc))}</p></div><div class="paso-codigo">${bloque(codigo(p.id), { herramientas: false })}${salida(SAL[p.id])}${p.imagen ? `<img class="pixel" src="${r}recursos/discos.png" alt="${X.discos}" width="96" height="48" loading="lazy">` : ""}</div></article>`).join("\n")}
</section>

<section class="fallos">
  <div class="fallos-texto"><h2>${X.fallos[0]}</h2>
  <p>${X.fallos[1].replace("{n}", errores)}</p>
  ${pestanas(X.fallos[0], "fallo", [["fallo", X.fallos[2]], ["incompleto", X.fallos[3]]])}
  <p>${mas(X.fallos[4], doc("errores.html"))}</p></div>
  <pre class="error" tabindex="0">${esc(SAL.fallo[L])}</pre>
</section>

<section class="carrera" id="rendimiento">
  <h2>${X.carrera[0]}</h2>
  <p class="guia">${X.carrera[1]}</p>
  ${pestanas(X.carrera[0], "carrera", CARRERA.map((p, i) => [p, X.pruebas[i]]))}
  <div class="pistas">${[["hez", "HyperEZ"], ["c", "C"], ["py", "Python"]].map(([k, n]) => `<div class="pista" data-k="${k}"><b>${n}</b><div class="carril"><i></i></div><output>${X.carrera[4]}</output></div>`).join("")}</div>
  <p class="acciones"><button class="boton correr" type="button">${icono("correr")}<span>${X.carrera[2]}</span></button><button class="boton hueco saltar" type="button" hidden>${X.carrera[3]}</button></p>
  <div class="tabla" tabindex="0"><table><caption>${X.carrera[5]}</caption><thead><tr><th>${X.carrera[6]}</th><th>HyperEZ</th><th>C</th><th>Python</th><th>HyperEZ / C</th><th>${X.carrera[7]}</th></tr></thead><tbody>${filas}</tbody></table></div>
  <p class="letra">${X.carrera[8]} <a href="${doc("rendimiento.html")}">${X.carrera[9]}</a>.</p>
  <script type="application/json" id="datos-carrera">${JSON.stringify(datosCarrera)}</script>
</section>

<section class="app">
  <video muted loop playsinline preload="none" poster="${r}recursos/clips/terreno.webp" width="1024" height="640" aria-label="Limitador"><source src="${r}recursos/clips/terreno.mp4" type="video/mp4"></video>
  <div class="app-texto"><h2>${X.app[0]}</h2>
  <p>${X.app[1]}</p>
  <div class="escenas" role="group" aria-label="Limitador">${S.ESCENAS.map((e, i) => `<button type="button" data-escena="${e.c}" data-texto="${esc(X.escenas[i][1])}" data-ms="${e.ms.replace(",", X.js.coma)}" aria-pressed="${i === 0}">${X.escenas[i][0]}</button>`).join("")}</div>
  <p class="escena-texto"><span>${X.escenas[0][1]}</span> <b>${S.ESCENAS[0].ms.replace(",", X.js.coma)} ${X.js.ms}</b></p>
  <p>${mas(X.app[2], doc("limitador.html"))}</p></div>
</section>

<section class="biblio">
  <div class="biblio-cab"><h2>${X.biblio[0]}</h2><p>${X.biblio[1]}</p></div>
  <ul>${S.MODULOS.map(([m], i) => `<li><a href="${doc(`biblioteca-${m}.html`)}"><b>${m}</b><span>${X.modulos[i]}</span>${icono("flecha")}</a></li>`).join("")}</ul>
</section>

<section class="orden">
  <div class="orden-lista"><h2>${X.orden[0]}</h2><p>${X.orden[1]}</p>
  <div class="ordenes" role="group" aria-label="hez">${S.ORDENES.map((o, i) => `<button type="button" data-orden="${i}" aria-pressed="${i === 0}"><b>${X.ordenes[i][0]}</b><span>${X.ordenes[i][1]}</span></button>`).join("")}</div>
  <p>${mas(X.orden[2], doc("herramientas.html"))}</p></div>
  <div class="consola"><pre tabindex="0">$ ${esc(S.ORDENES[0].o)}\n\n${esc(SAL.new)}</pre></div>
</section>

<section class="azulejeria">
  <div class="azulejeria-cab"><h2>${X.azulejos[0]}</h2><p>${X.azulejos[1]}</p></div>
  <div class="tiras">${S.IDIOMAS.map((i, n) => `<button type="button" data-pon="${i.c}" aria-pressed="${i.c === L}" style="background-image:url(${r}recursos/azulejos/${i.c}.png)"><span><b>${X.motivos[n][0]}</b><em>${X.motivos[n][1]}</em></span></button>`).join("")}</div>
  <div class="receta"><div><h3>${X.azulejos[2]}</h3><p>${X.azulejos[3]}</p><p>${mas(X.azulejos[4], `${S.REPO}/tree/main/proyectos/externos-relacion/web/azulejos`, "fuera")}</p></div>${bloque(L === "es" ? sevilla : traducido(sevilla, L), { herramientas: false })}</div>
</section>

<section class="instalar" id="instalar">
  <h2>${X.inst[0]}</h2>
  <div class="instalar-pasos">
    <div><h3>${X.inst[1]}</h3><p>${X.inst[2]}</p>
      ${pestanas("clang", "so", sistemas.map(([s, n]) => [s, n]))}
      ${sistemas.map(([s, , [cod, l]], i) => `<div data-de="${s}"${i ? " hidden" : ""}>${bloque(cod, { lengua: l })}<p class="letra">${X.sistemas[i]}</p></div>`).join("")}
    </div>
    <div><h3>${X.inst[3]}</h3><p>${X.inst[4].replace("{rust}", '<a href="https://rustup.rs" rel="noopener">Rust</a>')}</p>${bloque("cargo install --locked hez \\\n  --git https://github.com/cuevacaravacaadrian/HyperEZ", { lengua: "sh" })}
      <p class="letra">${X.inst[5].replace("{gh}", `<a href="${S.REPO}/releases" rel="noopener">GitHub Releases</a>`)}</p></div>
    <div><h3>${X.inst[6]}</h3><p>${X.inst[7]}</p>${bloque(nuevo, { lengua: "sh" })}</div>
  </div>
  <p class="acciones"><a class="boton" href="${doc("empezar.html")}">${X.inst[8]}</a></p>
</section>

<section class="dudas" id="preguntas">
  <div><h2>${X.preguntas[0]}</h2><p>${mas(X.preguntas[1], doc("preguntas.html"))}</p></div>
  <div class="dudas-lista">${X.faq.map(([p, a], i) => `<details${i ? "" : " open"}><summary><h3>${p}</h3></summary><p>${a}</p></details>`).join("")}</div>
</section>

${hayVideos && L === "es" ? `<section class="cine"><div class="cine-cab"><h2>${X.cine[0]}</h2>${mas(X.cine[1], "videos.html")}</div>${tiraVideos()}</section>` : ""}

<section class="quien"><h2>${X.quien[0]}</h2><p class="guia">${X.quien[1]}</p><p class="acciones"><a class="boton" href="${r}autor.html">${X.quien[2]}</a><a class="boton hueco" href="${S.REPO}" rel="noopener">${X.quien[3]}</a></p></section>
<script type="application/json" id="datos-portada">${JSON.stringify(datos).replace(/</g, "\\u003c")}</script>`;

  pagina({
    archivo: L === "es" ? "index.html" : `${L}/index.html`,
    titulo: X.titulo,
    descripcion: X.descripcion,
    cuerpo,
    clase: "de-portada",
    guiones: ["atlas.js", "muro.js"],
    idioma: L,
    portada: true,
    faq: X.faq,
    fuentes: ["proyectos/externos-relacion/web/textos.mjs", "proyectos/externos-relacion/web/portada.mjs"],
  });
  ponerIdioma("es");
  if (L === "es") INDICE.unshift({ t: "Instalar HyperEZ", p: "Portada", u: "index.html#instalar", x: "clang, cargo install, Windows, Linux y macOS" });
}
