/** Todo lo que leen los buscadores: etiquetas de cabecera, datos estructurados, mapa del sitio, canal de novedades y archivos para asistentes. */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import * as S from "./sitio.mjs";

export const SITIO = (process.env.SITIO ?? S.SITIO).replace(/\/+$/, "");
export const CLAVE = createHash("sha256").update(`hyperez ${SITIO}`).digest("hex").slice(0, 32);
export const PAGINAS = [];
const RAIZ = path.resolve(import.meta.dirname, "../../..");
const atributo = (t) => t.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const sinHtml = (t) => t.replace(/<[^>]+>/g, "");
export const url = (archivo) => `${SITIO}/${archivo.replace(/(^|\/)index\.html$/, "$1")}`;

const fechas = new Map();
function fecha(rutas) {
  const clave = rutas.join("\n");
  if (!fechas.has(clave)) {
    let f = "";
    try {
      f = execFileSync("git", ["log", "-1", "--format=%cI", "--", ...rutas], { cwd: RAIZ, encoding: "utf8" }).trim();
    } catch {}
    fechas.set(clave, f || new Date().toISOString());
  }
  return fechas.get(clave);
}

const AUTOR = () => ({ "@type": "Person", "@id": `${SITIO}/autor.html#autor`, name: "Adrián Cueva Caravaca", url: url("autor.html"), sameAs: [S.PERFIL] });
const VIDEO_SUBIDO = "2026-12-14T12:00:00+01:00";

function datos(p) {
  const { archivo, titulo, descripcion, idioma, portada, faq, clave, migas = [] } = p;
  const nodos = [];
  const pregunta = ([q, a]) => ({ "@type": "Question", name: sinHtml(q), acceptedAnswer: { "@type": "Answer", text: a } });
  if (portada) {
    nodos.push(
      { "@type": "WebSite", "@id": `${SITIO}/#web`, name: "HyperEZ", alternateName: ["Hyper EZ", "hez"], url: `${SITIO}/`, inLanguage: S.IDIOMAS.map((i) => i.c), publisher: { "@id": `${SITIO}/autor.html#autor` } },
      {
        "@type": "SoftwareApplication",
        "@id": `${SITIO}/#hyperez`,
        name: "HyperEZ",
        description: descripcion,
        url: url(archivo),
        image: `${SITIO}/recursos/compartir.png`,
        applicationCategory: "DeveloperApplication",
        operatingSystem: "Windows, Linux",
        softwareVersion: S.VERSION,
        license: "https://opensource.org/license/mit",
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "EUR" },
        author: AUTOR(),
        sameAs: [S.REPO],
      },
      { "@type": "ComputerLanguage", name: "HyperEZ", alternateName: "hez", url: `${SITIO}/`, sameAs: [S.REPO] },
      { "@type": "SoftwareSourceCode", name: "HyperEZ", codeRepository: S.REPO, programmingLanguage: ["Rust", "C", "HyperEZ"], license: "https://opensource.org/license/mit", author: { "@id": `${SITIO}/autor.html#autor` } },
    );
  } else if (archivo === "autor.html") {
    nodos.push({ "@type": "ProfilePage", url: url(archivo), name: titulo, mainEntity: AUTOR() });
  } else if (clave) {
    nodos.push({
      "@type": "TechArticle",
      headline: titulo,
      description: descripcion,
      url: url(archivo),
      inLanguage: idioma,
      image: `${SITIO}/recursos/compartir.png`,
      dateModified: fecha(p.fuentes),
      author: AUTOR(),
      about: { "@id": `${SITIO}/#hyperez` },
      isPartOf: { "@id": `${SITIO}/#web` },
    });
  }
  if (migas.length) {
    nodos.push({
      "@type": "BreadcrumbList",
      itemListElement: migas.map(([nombre, u], i) => ({ "@type": "ListItem", position: i + 1, name: nombre, item: url(u) })),
    });
  }
  if (faq) nodos.push({ "@type": "FAQPage", inLanguage: idioma, mainEntity: faq.map(pregunta) });
  for (const [a, t, d] of p.videos ?? []) {
    nodos.push({
      "@type": "VideoObject",
      name: t,
      description: `${t}. Vídeo corto sobre el lenguaje de programación HyperEZ.`,
      thumbnailUrl: `${SITIO}/recursos/videos/${a}.webp`,
      contentUrl: `${SITIO}/recursos/videos/${a}.mp4`,
      uploadDate: VIDEO_SUBIDO,
      duration: `PT${parseInt(d, 10)}S`,
      inLanguage: "es",
    });
  }
  return nodos;
}

export function cabeza(p) {
  const { archivo, titulo, descripcion, idioma, portada, oculta, clave, r } = p;
  const meta = (n, v) => `<meta ${/^(og|article|profile):/.test(n) ? "property" : "name"}="${n}" content="${atributo(v)}">`;
  const lineas = [meta("description", descripcion), meta("author", "Adrián Cueva Caravaca"), meta("application-name", "HyperEZ")];
  lineas.push(meta("robots", oculta ? "noindex" : "index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1"));
  for (const [n, v] of Object.entries(S.VERIFICACION)) if (v) lineas.push(meta(n, v));
  const local = { es: "es_ES", en: "en_US", fr: "fr_FR", pt: "pt_PT", it: "it_IT", de: "de_DE" };
  lineas.push(meta("og:site_name", "HyperEZ"), meta("og:title", titulo), meta("og:description", descripcion), meta("og:type", clave ? "article" : "website"), meta("og:locale", local[idioma]));
  if (SITIO) lineas.push(`<link rel="manifest" href="${r}manifiesto.webmanifest">`, `<link rel="search" type="application/opensearchdescription+xml" title="HyperEZ" href="${r}buscador.xml">`);
  if (oculta) return lineas.join("\n");
  const orden = S.IDIOMAS.map((i) => i.c);
  PAGINAS.push({ ...p, u: archivo });
  if (!SITIO) return lineas.join("\n");
  const imagen = `${SITIO}/recursos/compartir${portada && idioma !== "es" ? `-${idioma}` : ""}.png`;
  lineas.push(`<link rel="canonical" href="${url(archivo)}">`);
  if (portada) {
    for (const c of orden) lineas.push(`<link rel="alternate" hreflang="${c}" href="${url(c === "es" ? "index.html" : `${c}/index.html`)}">`);
    lineas.push(`<link rel="alternate" hreflang="x-default" href="${url("en/index.html")}">`);
    for (const c of orden) if (c !== idioma) lineas.push(meta("og:locale:alternate", local[c]));
  }
  lineas.push(
    `<link rel="alternate" type="application/atom+xml" title="Novedades de HyperEZ" href="${SITIO}/novedades.xml">`,
    meta("og:url", url(archivo)),
    meta("og:image", imagen),
    meta("og:image:width", "1200"),
    meta("og:image:height", "630"),
    meta("og:image:alt", "HyperEZ"),
    meta("twitter:card", "summary_large_image"),
    meta("twitter:title", titulo),
    meta("twitter:description", descripcion),
    meta("twitter:image", imagen),
    `<script type="application/ld+json">${JSON.stringify({ "@context": "https://schema.org", "@graph": datos(p) }).replace(/</g, "\\u003c")}</script>`,
  );
  return lineas.join("\n");
}

export function archivos(salida, { leer, textoPlano, videos }) {
  const escribir = (n, t) => {
    fs.mkdirSync(path.dirname(path.join(salida, n)), { recursive: true });
    fs.writeFileSync(path.join(salida, n), t);
  };
  const base = SITIO || ".";
  const enlace = (u) => (SITIO ? url(u) : u);
  escribir(
    "manifiesto.webmanifest",
    JSON.stringify({ name: "HyperEZ", short_name: "HyperEZ", description: "El lenguaje de programación que habla tu idioma", lang: "es", start_url: "./index.html", scope: "./", display: "minimal-ui", background_color: "#fbfcfe", theme_color: "#1c7048", icons: [128, 256].map((n) => ({ src: `recursos/icono-${n}.png`, sizes: `${n}x${n}`, type: "image/png" })) }, null, 1),
  );
  escribir(
    "buscador.xml",
    `<?xml version="1.0" encoding="UTF-8"?>\n<OpenSearchDescription xmlns="http://a9.com/-/spec/opensearch/1.1/"><ShortName>HyperEZ</ShortName><Description>Buscar en la documentación de HyperEZ</Description><InputEncoding>UTF-8</InputEncoding><Image width="32" height="32" type="image/png">${base}/recursos/icono-32.png</Image><Url type="text/html" template="${base}/index.html?buscar={searchTerms}"/></OpenSearchDescription>\n`,
  );
  escribir("robots.txt", `User-agent: *\nAllow: /\n${SITIO ? `\nSitemap: ${SITIO}/sitemap.xml\n` : ""}`);
  escribir(".nojekyll", "");
  escribir("_headers", "/*\n  X-Content-Type-Options: nosniff\n  Referrer-Policy: strict-origin-when-cross-origin\n/recursos/fuentes/*\n  Cache-Control: public, max-age=31536000, immutable\n/recursos/*\n  Cache-Control: public, max-age=86400\n");

  const docs = PAGINAS.filter((p) => p.clave);
  const punto = (p) => `- [${p.titulo.replace(/ [·|] HyperEZ$/, "")}](${enlace(p.u)}): ${p.descripcion}`;
  escribir(
    "llms.txt",
    `# HyperEZ\n\n> Lenguaje de programación compilado, con tipos estáticos inferidos, que se escribe en español, inglés, francés, portugués, italiano o alemán. Genera ejecutables nativos con LLVM. Versión ${S.VERSION}, licencia MIT o Apache 2.0. Creado por Adrián Cueva Caravaca.\n\nLos archivos usan la extensión .hez y la orden del compilador es hez. La primera línea (#es, #en, #fr, #pt, #it, #de) indica el idioma del archivo. Código fuente: ${S.REPO}\n\n## Portadas\n\n${PAGINAS.filter((p) => p.portada).map(punto).join("\n")}\n\n## Documentación\n\n${docs.map(punto).join("\n")}\n\n## Texto completo\n\n- [llms-full.txt](${enlace("llms-full.txt")}): la guía, la referencia del lenguaje y la de la biblioteca en un solo archivo\n`,
  );
  escribir("llms-full.txt", textoPlano());

  const versiones = [...leer("CHANGELOG.md").matchAll(/^## (\S+) \((\d{4}-\d\d-\d\d)\)\n([\s\S]*?)(?=^## |$(?![\s\S]))/gm)];
  if (!SITIO) {
    console.log("SITIO está vacío: no se generan sitemap.xml, novedades.xml ni las direcciones canónicas.");
    return;
  }
  escribir(
    "novedades.xml",
    `<?xml version="1.0" encoding="UTF-8"?>\n<feed xmlns="http://www.w3.org/2005/Atom" xml:lang="es"><title>Novedades de HyperEZ</title><id>${SITIO}/</id><link href="${SITIO}/docs/novedades.html"/><link rel="self" href="${SITIO}/novedades.xml"/><updated>${versiones[0][2]}T12:00:00Z</updated><author><name>Adrián Cueva Caravaca</name></author>${versiones.map(([, v, f, t]) => `<entry><title>HyperEZ ${v}</title><id>${SITIO}/docs/novedades.html?version=${v}</id><link href="${SITIO}/docs/novedades.html"/><updated>${f}T12:00:00Z</updated><summary>${atributo(t.replace(/[#*`]/g, "").replace(/\[([^\]]+)\]\([^)]*\)/g, "$1").replace(/\s+/g, " ").trim().slice(0, 600))}</summary></entry>`).join("")}</feed>\n`,
  );
  const orden = S.IDIOMAS.map((i) => i.c);
  const alternas = [...orden.map((c) => [c, c === "es" ? "index.html" : `${c}/index.html`]), ["x-default", "en/index.html"]];
  const entradas = PAGINAS.map((p) => {
    const extra = p.portada ? alternas.map(([c, u]) => `<xhtml:link rel="alternate" hreflang="${c}" href="${url(u)}"/>`).join("") : "";
    const vs = p.videos
      ? videos.map(([a, t, d]) => `<video:video><video:thumbnail_loc>${SITIO}/recursos/videos/${a}.webp</video:thumbnail_loc><video:title>${atributo(t)}</video:title><video:description>${atributo(t)}. Vídeo corto sobre HyperEZ.</video:description><video:content_loc>${SITIO}/recursos/videos/${a}.mp4</video:content_loc><video:duration>${parseInt(d, 10)}</video:duration></video:video>`).join("")
      : "";
    return `<url><loc>${url(p.u)}</loc><lastmod>${fecha(p.fuentes)}</lastmod>${extra}${vs}</url>`;
  });
  escribir(
    "sitemap.xml",
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:video="http://www.google.com/schemas/sitemap-video/1.1">\n${entradas.join("\n")}\n</urlset>\n`,
  );
  escribir(`${CLAVE}.txt`, CLAVE);
  const caduca = new Date(Date.now() + 330 * 86400e3).toISOString().slice(0, 10);
  escribir(".well-known/security.txt", `Contact: ${S.REPO}/security/advisories/new\nExpires: ${caduca}T00:00:00Z\nPreferred-Languages: es, en\nCanonical: ${SITIO}/.well-known/security.txt\n`);
}
