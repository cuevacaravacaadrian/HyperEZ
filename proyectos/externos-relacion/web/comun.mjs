import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { Marked } from "marked";
import { guardarDatos } from "./idiomas.mjs";
import * as S from "./sitio.mjs";

export const AQUI = path.dirname(fileURLToPath(import.meta.url));
export const RAIZ = path.resolve(AQUI, "../../..");
export const SALIDA = path.join(AQUI, "publico");
const T = createRequire(import.meta.url)("./estaticos/traductor.cjs");
export const IDIOMAS = guardarDatos();
const PREP = T.preparar(JSON.parse(fs.readFileSync(path.join(AQUI, "datos/idiomas.json"), "utf8")));
export const SAL = JSON.parse(fs.readFileSync(path.join(AQUI, "datos/salidas.json"), "utf8"));
export const leer = (r) => fs.readFileSync(path.join(RAIZ, r), "utf8").replace(/\r/g, "");
export const fragmento = (n) => fs.readFileSync(path.join(AQUI, "fragmentos", `${n}.hez`), "utf8").replace(/\r/g, "").trimEnd();
export const esc = T.escapar;
export const hayVideos = fs.existsSync(path.join(AQUI, "recursos/videos"));
export const INDICE = [];

const ICONOS = {
  buscar: '<circle cx="10.5" cy="10.5" r="6.5"/><path d="M15.5 15.5 21 21"/>',
  copiar: '<rect x="8" y="8" width="12" height="12" rx="1.5"/><path d="M16 8V4H4v12h4"/>',
  flecha: '<path d="M4 12h15M13 6l6 6-6 6"/>',
  fuera: '<path d="M7 17 17 7M9 7h8v8"/>',
  pausa: '<path d="M8 5v14M16 5v14"/>',
  correr: '<path d="M7 4.5v15l12-7.5z"/>',
  menu: '<path d="M4 7h16M4 12h16M4 17h16"/>',
  cerrar: '<path d="M6 6l12 12M18 6 6 18"/>',
  bajar: '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>',
};
export const icono = (n) => `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true">${ICONOS[n]}</svg>`;

export const slug = (t) =>
  t.toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, "").trim().replace(/\s+/g, "-");

function resaltar(codigo) {
  const d = /^\s*#([a-z]{2})\b/.exec(codigo)?.[1] ?? "en";
  return T.pintar(T.fichas(codigo), PREP, PREP[d] ? d : "en");
}

function resaltarOtro(codigo, lengua) {
  if (!["sh", "powershell", "toml"].includes(lengua)) return esc(codigo);
  return esc(codigo)
    .split("\n")
    .map((l) => {
      const m = /^(.*?)(^|\s)(#.*)$/.exec(l);
      return m ? `${m[1]}${m[2]}<i class="com">${m[3]}</i>` : l.replace(/^(\[[^\]]+\])$/, '<i class="pal">$1</i>');
    })
    .join("\n");
}

export const copiar = `<button class="copiar" type="button" aria-label="Copiar el código">${icono("copiar")}</button>`;

export function bloque(codigo, { lengua = "hez", herramientas = true } = {}) {
  const esHez = lengua === "hez";
  const traducible = esHez && herramientas && codigo.split("\n").length > 2;
  const cabeza = traducible
    ? `<figcaption><label>Ver en <select class="cambia"><option value="">el idioma original</option>${S.IDIOMAS.map((i) => `<option value="${i.c}">${i.nombre}</option>`).join("")}</select></label></figcaption>`
    : "";
  const cuerpo = esHez ? resaltar(codigo) : resaltarOtro(codigo, lengua);
  return `<figure class="codigo${esHez ? " hez" : ""}">${cabeza}<div class="marco"><pre tabindex="0"><code>${cuerpo}</code></pre>${copiar}</div></figure>`;
}

export const salida = (t) => `<div class="salida"><span>Salida</span><pre tabindex="0">${esc(t)}</pre></div>`;

const ENLACES_DOC = {
  "docs/empezar.md": "empezar",
  "docs/lenguaje.md": "lenguaje",
  "docs/idiomas.md": "idiomas",
  "docs/herramientas.md": "herramientas",
  "docs/estado.md": "estado",
  "docs/reconocimiento.md": "reconocimiento",
  "docs/biblioteca/README.md": "biblioteca",
  "CHANGELOG.md": "novedades",
  "CONTRIBUTING.md": "contribuir",
  rendimiento: "rendimiento",
  "rendimiento/README.md": "rendimiento",
  limitador: "limitador",
};

function enlace(href, carpeta) {
  if (/^(https?:|#|mailto:)/.test(href)) return href;
  if (href.startsWith("pagina:")) return `${href.slice(7)}.html`;
  const [ruta, ancla] = href.split("#");
  const abs = path.posix.normalize(path.posix.join(carpeta, ruta)).replace(/\/$/, "");
  const cola = ancla ? `#${ancla}` : "";
  const mod = /^docs\/biblioteca\/std\.(\w+)\.md$/.exec(abs);
  const clave = mod ? `biblioteca-${mod[1]}` : ENLACES_DOC[abs];
  if (clave) return `${clave}.html${cola}`;
  const local = path.join(RAIZ, abs);
  if (!fs.existsSync(local)) throw new Error(`enlace roto: ${href} (desde ${carpeta || "la raíz"})`);
  return `${S.REPO}/${fs.statSync(local).isDirectory() ? "tree" : "blob"}/main/${abs}${cola}`;
}

const sinHtml = (h) =>
  h.replace(/<[^>]+>/g, "").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&amp;/g, "&");

export function markdown(texto, carpeta) {
  const titulos = [];
  const trozos = [];
  const usados = new Map();
  const m = new Marked({ gfm: true });
  let seccion = null;
  m.use({
    renderer: {
      heading({ tokens, depth }) {
        const html = this.parser.parseInline(tokens);
        const plano = sinHtml(html);
        let id = slug(plano);
        const n = usados.get(id) ?? 0;
        usados.set(id, n + 1);
        if (n) id += `-${n}`;
        titulos.push({ id, depth, plano });
        seccion = { id, titulo: plano, texto: "" };
        trozos.push(seccion);
        if (depth === 1) return `<h1 id="${id}">${html}</h1>\n`;
        return `<h${depth} id="${id}"><a class="ancla" href="#${id}">${html}</a></h${depth}>\n`;
      },
      code({ text, lang }) {
        if (lang === "salida") return salida(text);
        if (seccion) seccion.texto += ` ${text}`;
        return bloque(text, { lengua: lang || "texto" });
      },
      link({ href, tokens }) {
        const destino = enlace(href, carpeta);
        const clave = /^([\w-]+)\.html/.exec(destino)?.[1];
        const propio = /\.md$/.test(sinHtml(this.parser.parseInline(tokens))) && LISTA.find(([c]) => c === clave)?.[1];
        return `<a href="${destino}"${/^https?:/.test(destino) ? ' rel="noopener"' : ""}>${propio || this.parser.parseInline(tokens)}</a>`;
      },
      image({ href, text }) {
        const base = path.basename(href).replace(/\.\w+$/, "");
        return `<img src="../recursos/clips/${base}.webp" alt="${esc(text)}" width="1024" height="640" loading="lazy">`;
      },
      table(t) {
        const celda = (c, e) => `<${e}${c.align ? ` style="text-align:${c.align}"` : ""}>${this.parser.parseInline(c.tokens)}</${e}>`;
        const cab = t.header.every((c) => !c.text) ? "" : `<thead><tr>${t.header.map((c) => celda(c, "th")).join("")}</tr></thead>`;
        return `<div class="tabla" tabindex="0"><table>${cab}<tbody>${t.rows.map((r) => `<tr>${r.map((c) => celda(c, "td")).join("")}</tr>`).join("")}</tbody></table></div>\n`;
      },
      paragraph({ tokens }) {
        const html = this.parser.parseInline(tokens);
        if (seccion) seccion.texto += ` ${sinHtml(html)}`;
        return `<p>${html}</p>\n`;
      },
    },
  });
  const html = m.parse(texto.replace(/\| ✅ \|/g, "| Sí |").replace(/\| ❌ \|/g, "| No |"));
  return { html, titulos, trozos };
}

function cabecera(r, activa) {
  const enlaces = [
    ["docs/empezar.html", "Aprender", "empezar"],
    ["docs/lenguaje.html", "Lenguaje", "lenguaje"],
    ["docs/biblioteca.html", "Biblioteca", "biblioteca"],
    ["docs/ejemplos.html", "Ejemplos", "ejemplos"],
    ...(hayVideos ? [["videos.html", "Vídeos", "videos"]] : []),
    ["autor.html", "Autor", "autor"],
  ];
  return `<header class="barra"><a class="marca" href="${r}index.html"><img src="${r}recursos/icono.png" alt="" width="36" height="36"><b>HyperEZ</b></a>
<nav id="menu" aria-label="Principal">${enlaces.map(([h, t, c]) => `<a href="${r}${h}"${activa === c ? ' aria-current="page"' : ""}>${t}</a>`).join("")}<a href="${S.REPO}" rel="noopener">GitHub</a></nav>
<button class="abre-busca" type="button" aria-haspopup="dialog" aria-label="Buscar">${icono("buscar")}<span>Buscar</span><kbd>Ctrl K</kbd></button>
<button class="abre-menu" type="button" aria-expanded="false" aria-controls="menu" aria-label="Menú">${icono("menu")}</button></header>`;
}

function pie(r) {
  const punto = ([n, h]) => {
    if (h === "videos.html" && !hayVideos) return "";
    const fuera = h.startsWith("http");
    return `<li><a href="${fuera ? h : r + h}"${fuera ? ' rel="noopener"' : ""}>${n}</a></li>`;
  };
  return `<footer class="pie"><div class="cenefa" aria-hidden="true"></div><div class="pie-dentro">
<div class="pie-marca"><p class="grande">HyperEZ</p><p>Versión ${S.VERSION}. Creado por <a href="${r}autor.html">Adrián Cueva Caravaca</a>. Licencia MIT o Apache 2.0, la que prefieras.</p></div>
<div class="pie-enlaces">${S.ENLACES.map(([t, l]) => `<section><h2>${t}</h2><ul>${l.map(punto).join("")}</ul></section>`).join("")}</div>
</div></footer>`;
}

export function pagina({ archivo, titulo, descripcion, cuerpo, clase = "", activa = "", guiones = [] }) {
  const r = "../".repeat(archivo.split("/").length - 1);
  const html = `<!doctype html>
<html lang="es" data-idioma="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(titulo)}</title>
<meta name="description" content="${esc(descripcion).replace(/"/g, "&quot;")}">
<meta name="theme-color" content="#f5f5f2">
<meta property="og:title" content="${esc(titulo)}">
<meta property="og:description" content="${esc(descripcion).replace(/"/g, "&quot;")}">
<meta property="og:type" content="website">
${S.SITIO ? `<meta property="og:image" content="${S.SITIO}/recursos/compartir.png">\n<meta property="og:url" content="${S.SITIO}/${archivo}">\n<meta name="twitter:card" content="summary_large_image">\n` : ""}<link rel="icon" href="${r}recursos/icono.png">
<link rel="stylesheet" href="${r}sitio.css">
<script>(function(h){h.classList.add("js");var m=null;try{h.dataset.idioma=localStorage.getItem("hez-idioma")||"es";m=localStorage.getItem("hez-movimiento")}catch(e){}if(m==="no"||(m!=="si"&&matchMedia("(prefers-reduced-motion:reduce)").matches))h.classList.add("quieto")})(document.documentElement)</script>
</head>
<body class="${clase}" data-raiz="${r}">
<a class="salta" href="#contenido">Ir al contenido</a>
${cabecera(r, activa)}
<main id="contenido">${cuerpo}</main>
${pie(r)}
<dialog class="buscador" aria-label="Buscar en la web"><form method="dialog"><label>${icono("buscar")}<input type="search" placeholder="Una función, un error, una palabra…" autocomplete="off" aria-label="Buscar"></label><button aria-label="Cerrar">${icono("cerrar")}</button></form><ol></ol></dialog>
${["idiomas.js", "traductor.js", ...guiones, "sitio.js"].map((g) => `<script src="${r}${g}" defer></script>`).join("")}
</body>
</html>
`;
  const destino = path.join(SALIDA, archivo);
  fs.mkdirSync(path.dirname(destino), { recursive: true });
  fs.writeFileSync(destino, html);
}

const LISTA = S.ARBOL.flatMap(([, l]) => l);

export function documento(clave, texto, carpeta, { descripcion, extra = "", ancho = false, secciones = [] } = {}) {
  const { html, titulos, trozos } = markdown(texto, carpeta);
  const titulo = titulos[0].plano;
  for (const t of trozos) {
    const u = `docs/${clave}.html${t === trozos[0] ? "" : `#${t.id}`}`;
    INDICE.push({ t: t.titulo, p: titulo, u, x: t.texto.replace(/\s+/g, " ").trim().slice(0, 240) });
  }
  const i = LISTA.findIndex(([c]) => c === clave);
  const [antes, despues] = [LISTA[i - 1], LISTA[i + 1]];
  const lateral = S.ARBOL.map(([g, l]) => `<section><h2>${g}</h2><ul>${l.map(([c, n]) => `<li><a href="${c}.html"${c === clave ? ' aria-current="page"' : ""}>${n}</a></li>`).join("")}</ul></section>`).join("");
  const dentro = [...titulos.filter((t) => t.depth === 2 || (t.depth === 3 && titulos.length < 40)), ...secciones];
  const toc = dentro.length > 1 ? `<aside class="indice" aria-label="En esta página"><h2>En esta página</h2><ul>${dentro.map((t) => `<li class="n${t.depth}"><a href="#${t.id}">${esc(t.plano)}</a></li>`).join("")}</ul></aside>` : "";
  const cuerpo = `<div class="cenefa fina" aria-hidden="true"></div><div class="docs${ancho ? " ancho" : ""}">
<nav class="lateral" aria-label="Documentación"><details open><summary>Índice de la documentación</summary>${lateral}</details></nav>
<article class="prosa">${html}${extra}
<nav class="vecinos" aria-label="Más páginas">${antes ? `<a href="${antes[0]}.html"><small>Anterior</small>${antes[1]}</a>` : "<span></span>"}${despues ? `<a class="sig" href="${despues[0]}.html"><small>Siguiente</small>${despues[1]}</a>` : ""}</nav></article>${toc}</div>`;
  pagina({
    archivo: `docs/${clave}.html`,
    titulo: `${titulo} · HyperEZ`,
    descripcion: descripcion ?? (trozos.map((t) => t.texto.trim()).find(Boolean) ?? titulo).slice(0, 155),
    cuerpo,
    clase: "de-docs",
    activa: clave.startsWith("biblioteca") ? "biblioteca" : clave,
  });
}
