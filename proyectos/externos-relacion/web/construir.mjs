import fs from "node:fs";
import http from "node:http";
import path from "node:path";
import { AQUI, IDIOMAS, INDICE, RAIZ, SAL, SALIDA, documento, esc, fragmento, hayVideos, leer, pagina, slug } from "./comun.mjs";
import { paginasExtra } from "./paginas.mjs";
import { portada, tiraVideos } from "./portada.mjs";
import { SITIO, archivos } from "./seo.mjs";
import * as S from "./sitio.mjs";

const cenefa = '<div class="cenefa fina" aria-hidden="true"></div>';

function docs() {
  const paginas = [
    ["empezar", "docs/empezar.md"],
    ["idiomas", "docs/idiomas.md"],
    ["lenguaje", "docs/lenguaje.md"],
    ["herramientas", "docs/herramientas.md"],
    ["rendimiento", "rendimiento/README.md"],
    ["limitador", "limitador/README.md"],
    ["estado", "docs/estado.md"],
    ["novedades", "CHANGELOG.md"],
    ["reconocimiento", "docs/reconocimiento.md"],
    ["contribuir", "CONTRIBUTING.md"],
    ["seguridad", "SECURITY.md"],
  ];
  for (const [clave, ruta] of paginas) {
    const carpeta = path.posix.dirname(ruta);
    documento(clave, leer(ruta), carpeta === "." ? "" : carpeta, { fuentes: [ruta] });
  }
  const filas = S.MODULOS.map(([m, d]) => {
    const texto = leer(`docs/biblioteca/std.${m}.md`);
    documento(`biblioteca-${m}`, texto, "docs/biblioteca", { descripcion: `std.${m} de HyperEZ. ${d}. Referencia de todas sus funciones, con su firma.`, fuentes: [`docs/biblioteca/std.${m}.md`] });
    return `| [std.${m}](pagina:biblioteca-${m}) | ${d} | ${(texto.match(/^## /gm) ?? []).length} |`;
  });
  documento(
    "biblioteca",
    `# Biblioteca estándar

Once módulos que vienen con el compilador, escritos en HyperEZ. \`std.core\`, \`std.text\`, \`std.list\` y \`std.map\` están siempre disponibles; los demás se piden con \`use\` o \`usar\`.

| Módulo | Para qué | Elementos |
|---|---|---:|
${filas.join("\n")}

Estas páginas usan los nombres en inglés. El [diccionario](pagina:diccionario) tiene el nombre de cada función en los demás idiomas, y el menú de cada bloque de código lo traduce.

## Usar un módulo

\`\`\`hez
${fragmento("paseo6")}
\`\`\`

\`\`\`salida
${SAL.paseo6}
\`\`\`
`,
    "",
  );
}

function diccionario() {
  const orden = S.IDIOMAS.map((i) => i.c);
  const cab = `<thead><tr>${S.IDIOMAS.map((i) => `<th>${i.nombre}</th>`).join("")}</tr></thead>`;
  const codigo = (l) => l.map((p) => `<code>${esc(p)}</code>`).join(" ");
  const claves = Object.keys(IDIOMAS.en.palabras).map(
    (k) => `<tr>${orden.map((c) => `<td>${codigo(IDIOMAS[c].palabras[k] ?? [k])}</td>`).join("")}</tr>`,
  );
  const formas = (c, n) => Object.entries(IDIOMAS[c].nombres).filter(([, v]) => v === n).map(([a]) => a);
  const canon = [...new Set(orden.flatMap((c) => Object.values(IDIOMAS[c].nombres)))].sort((a, b) => a.localeCompare(b, "en"));
  const nombres = canon.map((n) => `<tr>${orden.map((c) => `<td>${codigo(c === "en" ? [n] : formas(c, n))}</td>`).join("")}</tr>`);
  const tabla = (f) => `<div class="tabla" tabindex="0"><table class="dicc">${cab}<tbody>${f.join("")}</tbody></table></div>`;
  documento(
    "diccionario",
    `# Diccionario de palabras\n\nTodas las palabras de HyperEZ en los seis idiomas: ${claves.length} palabras clave y ${canon.length} nombres de la biblioteca estándar. Sale directamente de los [paquetes de idioma](idiomas/) del compilador.\n`,
    "",
    {
      ancho: true,
      secciones: [{ id: "palabras-clave", plano: "Palabras clave", depth: 2 }, { id: "nombres", plano: "Nombres de la biblioteca", depth: 2 }],
      extra: `<label class="filtro">Filtrar las tablas<input type="search" data-filtra="tbody tr" placeholder="cada, each, chaque…"></label>
<h2 id="palabras-clave">Palabras clave</h2>${tabla(claves)}
<h2 id="nombres">Nombres de la biblioteca</h2><p>Una celda vacía significa que ese idioma todavía no tiene un nombre propio y usa el inglés.</p>${tabla(nombres)}`,
    },
  );
  for (const n of canon) {
    INDICE.push({ t: n, p: "Diccionario de palabras", u: "docs/diccionario.html#nombres", x: orden.flatMap((c) => formas(c, n)).join(" ") });
  }
}

function errores() {
  const es = IDIOMAS.es.mensajes;
  const grupos = [
    ["E01", "Letras y textos", "El compilador no reconoce lo que hay escrito."],
    ["E02", "Estructura", "Falta o sobra algo en la forma del programa."],
    ["E03", "Nombres", "Se usa algo que no existe, no se ve desde aquí o no está permitido."],
    ["E04", "Tipos", "Los valores no encajan entre sí."],
    ["E05", "Cambios y control", "Se intenta cambiar algo fijo o usar una instrucción fuera de su sitio."],
    ["W", "Avisos", "El programa compila, pero conviene revisarlo."],
  ];
  const marcar = (t) => esc(t).replace(/\{\d\}/g, "…").replace(/`([^`]+)`/g, "<code>$1</code>");
  const otros = S.IDIOMAS.filter((i) => i.c !== "es");
  const codigos = Object.keys(es).filter((k) => /^[EW]\d/.test(k));
  const extra = grupos
    .map(([p, t, d]) => {
      const suyos = codigos.filter((k) => k.startsWith(p));
      for (const k of suyos) INDICE.push({ t: k, p: "Catálogo de errores", u: `docs/errores.html#${k.toLowerCase()}`, x: es[k].replace(/\{\d\}/g, "…") });
      const fichas = suyos.map(
        (k) => `<details id="${k.toLowerCase()}"><summary><b>${k}</b><span>${marcar(es[k])}</span></summary><dl>${otros.map((i) => `<div><dt>${i.nombre}</dt><dd lang="${i.c}">${marcar(IDIOMAS[i.c].mensajes[k] ?? "")}</dd></div>`).join("")}</dl></details>`,
      );
      return `<h2 id="${slug(t)}">${t}</h2><p>${d}</p><div class="catalogo">${fichas.join("")}</div>`;
    })
    .join("");
  documento(
    "errores",
    `# Catálogo de errores

Los ${codigos.filter((k) => k[0] === "E").length} errores que puede dar el compilador, más los avisos, con su mensaje en los seis idiomas. Los puntos suspensivos son los nombres y tipos de tu programa.

## Cómo se lee un error

Primero van el código y el mensaje. Después, el archivo con la línea y la columna. Debajo, tu código con el punto exacto subrayado.

\`\`\`texto
${SAL.incompleto.es}
\`\`\`
`,
    "",
    {
      secciones: grupos.map(([, t]) => ({ id: slug(t), plano: t, depth: 2 })),
      extra: `<label class="filtro">Filtrar por código o palabra<input type="search" data-filtra=".catalogo details" placeholder="E0401, tipo, variante…"></label>${extra}`,
    },
  );
}

function ejemplos() {
  const lista = [
    ["hola", "Hola, mundo", "El programa más pequeño posible."],
    ["hola_es", "Hola, mundo en español", "El mismo, con `#es` en la primera línea."],
    ["calculadora", "Calculadora", "Lee expresiones como `(1 + 2) * 3`: las separa en piezas, construye un árbol y lo evalúa. Los errores se propagan con `?`."],
    ["inventario", "Inventario", "Guarda productos en un archivo CSV y los vuelve a leer. Usa diccionarios, resultados y archivos."],
    ["contar_palabras", "Contador de palabras", "Muestra las palabras más repetidas de un archivo: `hez run contar_palabras.hez texto.txt`. La salida es la de un archivo con el texto «el mar y el sol y el viento y la sal»."],
    ["adivina", "Adivina el número", "Un juego de consola con números al azar y lectura del teclado."],
    ["atrapa", "Atrapa estrellas", "Un juego con ventana: flechas para moverte, R para reiniciar y Esc para salir. Con `--demo` juega solo."],
  ];
  const partes = lista.map(([a, t, d]) => {
    const sale = SAL[`ejemplo_${a}`];
    return `## ${t}\n\n${d}\n\n\`\`\`hez\n${leer(`ejemplos/${a}.hez`).trimEnd()}\n\`\`\`\n${sale ? `\n\`\`\`salida\n${sale}\n\`\`\`\n` : ""}`;
  });
  const azulejos = fs.readFileSync(path.join(AQUI, "azulejos/src/principal.hez"), "utf8").replace(/\r/g, "").trimEnd();
  documento(
    "ejemplos",
    `# Ejemplos

Programas completos que puedes copiar y ejecutar. Están en la carpeta [ejemplos](ejemplos/) del repositorio, y el menú de cada bloque los traduce a cualquiera de los seis idiomas.

${partes.join("\n")}
## Un paquete entero

[ejemplos/tareas](ejemplos/tareas) es una lista de tareas para la consola, con varios módulos y los datos guardados en un archivo.

## Los azulejos de esta web

Este programa dibuja los seis motivos que ves en la página, píxel a píxel. El módulo \`motivos\` tiene una función por azulejo y está en el [repositorio](${S.REPO}/tree/main/proyectos/externos-relacion/web/azulejos).

\`\`\`hez
${azulejos}
\`\`\`
`,
    "",
  );
}

function videos() {
  pagina({
    archivo: "videos.html",
    titulo: "Vídeos de HyperEZ: el lenguaje en un minuto",
    descripcion: "Siete vídeos cortos sobre HyperEZ: qué es, cómo se programa en tu idioma, un tutorial de 60 segundos y la comparación con C y Python.",
    videos: S.VIDEOS,
    migas: [["HyperEZ", "index.html"], ["Vídeos", "videos.html"]],
    activa: "videos",
    clase: "de-videos",
    cuerpo: `${cenefa}<section class="sala"><h1>Vídeos</h1><p class="guia">Siete vídeos verticales de alrededor de un minuto. El código que aparece en pantalla se ejecutó de verdad al generarlos.</p>${tiraVideos()}</section>`,
  });
}

function autor() {
  const web = `${S.REPO}/tree/main/proyectos/externos-relacion`;
  const obra = [
    ["El compilador", `${S.REPO}/tree/main/compilador`, "Escrito en Rust. Analiza el programa, comprueba los tipos y genera LLVM IR."],
    ["La biblioteca estándar", "docs/biblioteca.html", "Once módulos escritos en el propio HyperEZ sobre un pequeño entorno en C."],
    ["Las herramientas", "docs/herramientas.html", "Pruebas, formateador, documentación, perfilador, servidor de lenguaje y extensión de VS Code."],
    ["Limitador", "docs/limitador.html", "Una aplicación 3D de unas 2700 líneas que pone a prueba el lenguaje."],
    ["El bot de Discord", `${web}/bot-discord`, "Compila y ejecuta HyperEZ dentro del chat, en modo aislado."],
    ["Esta web", `${web}/web`, "Sale de la documentación del repositorio, con azulejos dibujados en HyperEZ."],
  ];
  const hitos = [
    ["2026-12-12", "12 de diciembre de 2026", "HyperEZ 2 empieza de cero, con sintaxis y compilador nuevos."],
    ["2026-12-13", "13 de diciembre de 2026", "Versión 2.0.0, en español y en inglés, con paquetes, herramientas y editores."],
    ["2026-12-14", "14 de diciembre de 2026", "Versión 2.1.0, con francés, portugués, italiano y alemán, y un modo aislado para ejecutar código ajeno."],
  ];
  pagina({
    archivo: "autor.html",
    titulo: "Adrián Cueva Caravaca, autor de HyperEZ",
    descripcion: "Adrián Cueva Caravaca es el autor de HyperEZ, el lenguaje de programación que se escribe en seis idiomas. Por qué existe y qué ha construido.",
    migas: [["HyperEZ", "index.html"], ["Autor", "autor.html"]],
    clase: "de-autor",
    activa: "autor",
    guiones: ["atlas.js", "muro.js"],
    cuerpo: `<section class="entrada corta"><canvas class="muro" aria-hidden="true"></canvas><div class="entrada-texto"><h1>Adrián Cueva Caravaca</h1><p class="guia">Autor de HyperEZ. Diseña el lenguaje, escribe el compilador y mantiene todo lo que hay a su alrededor.</p><p class="acciones"><a class="boton" href="${S.PERFIL}" rel="noopener">Perfil en GitHub</a><a class="boton hueco" href="${S.REPO}" rel="noopener">Repositorio de HyperEZ</a></p></div></section>
<div class="prosa autor">
<h2>Por qué existe HyperEZ</h2>
<p>En casi todos los lenguajes, las palabras clave, la biblioteca y los errores están en inglés. HyperEZ parte de otra idea: que cada persona programe en su idioma sin renunciar a los tipos estáticos ni a un ejecutable nativo, y que un módulo escrito en español funcione junto a otro escrito en alemán.</p>
<p>El vocabulario, la biblioteca y los mensajes del compilador cambian de idioma. Por debajo hay un solo lenguaje, un solo compilador y el mismo código máquina.</p>
<h2>Qué ha construido</h2>
<dl class="obra">${obra.map(([t, h, d]) => `<div><dt><a href="${h}"${h.startsWith("http") ? ' rel="noopener"' : ""}>${t}</a></dt><dd>${d}</dd></div>`).join("")}</dl>
<h2>El camino de HyperEZ 2</h2>
<ol class="hitos">${hitos.map(([i, f, t]) => `<li><time datetime="${i}">${f}</time><p>${t}</p></li>`).join("")}</ol>
<p>El detalle de cada versión está en <a href="docs/novedades.html">Novedades</a>, y lo que todavía falta, en <a href="docs/estado.html">Estado y limitaciones</a>.</p>
<h2>Cómo participar</h2>
<p>Si encuentras un fallo o tienes una idea, <a href="${S.REPO}/issues/new" rel="noopener">abre una incidencia</a>. Los problemas de seguridad van por el <a href="${S.REPO}/security/advisories/new" rel="noopener">aviso privado de GitHub</a>. Para colaborar con código, empieza por la <a href="docs/contribuir.html">guía para contribuir</a>.</p>
</div>`,
  });
  INDICE.push({ t: "Adrián Cueva Caravaca", p: "Autor", u: "autor.html", x: "Quién hace HyperEZ y por qué existe" });
}

function copiarRecursos() {
  const de = (...p) => path.join(AQUI, ...p);
  const a = (...p) => path.join(SALIDA, ...p);
  fs.cpSync(de("recursos"), a("recursos"), { recursive: true, filter: (f) => !f.endsWith("atlas.js") });
  fs.copyFileSync(de("recursos/atlas.js"), a("atlas.js"));
  fs.copyFileSync(path.join(RAIZ, "recursos/icono/hyperez-128.png"), a("recursos/icono.png"));
  for (const n of [32, 128, 256]) fs.copyFileSync(path.join(RAIZ, `recursos/icono/hyperez-${n}.png`), a(`recursos/icono-${n}.png`));
  fs.copyFileSync(path.join(RAIZ, "recursos/icono/hyperez.ico"), a("favicon.ico"));
  for (const f of ["sitio.css", "sitio.js", "muro.js"]) fs.copyFileSync(de("estaticos", f), a(f));
  fs.copyFileSync(de("estaticos/traductor.cjs"), a("traductor.js"));
  fs.writeFileSync(a("idiomas.js"), `window.IDIOMAS=${fs.readFileSync(de("datos/idiomas.json"), "utf8")};\n`);
  fs.writeFileSync(a("indice.js"), `window.INDICE=${JSON.stringify(INDICE)};\n`);
}

function comprobar() {
  const paginas = fs.readdirSync(SALIDA, { recursive: true }).filter((f) => f.endsWith(".html")).map((f) => path.join(SALIDA, f));
  const html = new Map(paginas.map((p) => [p, fs.readFileSync(p, "utf8")]));
  const ids = new Map([...html].map(([p, h]) => [p, new Set([...h.matchAll(/\sid="([^"]+)"/g)].map((m) => m[1]))]));
  const rotos = new Set();
  for (const [p, h] of html) {
    for (const [, u] of h.matchAll(/(?:href|src|poster)="([^"]+)"/g)) {
      if (SITIO && u.startsWith(`${SITIO}/`)) {
        const local = path.join(SALIDA, u.slice(SITIO.length + 1).split("#")[0] || "index.html");
        if (!fs.existsSync(local)) rotos.add(`${path.relative(SALIDA, p)}: ${u}`);
        continue;
      }
      if (/^(https?:|data:)/.test(u)) continue;
      const [ruta, ancla] = u.split("#");
      const destino = ruta ? path.resolve(path.dirname(p), ruta) : p;
      if (!fs.existsSync(destino)) rotos.add(`${path.relative(SALIDA, p)}: ${u}`);
      else if (ancla && ids.has(destino) && !ids.get(destino).has(decodeURIComponent(ancla))) rotos.add(`${path.relative(SALIDA, p)}: ${u} (sin ancla)`);
    }
  }
  console.log(`${paginas.length} páginas, ${INDICE.length} entradas en el buscador, ${rotos.size} enlaces rotos`);
  if (rotos.size) {
    console.error([...rotos].join("\n"));
    process.exitCode = 1;
  }
}

function servir(puerto = 4173) {
  const tipos = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", ".png": "image/png", ".webp": "image/webp", ".mp4": "video/mp4", ".woff2": "font/woff2", ".xml": "application/xml", ".txt": "text/plain; charset=utf-8", ".ico": "image/x-icon", ".webmanifest": "application/manifest+json" };
  http
    .createServer((q, r) => {
      let f = path.join(SALIDA, path.normalize(decodeURIComponent(new URL(q.url, "http://x").pathname)));
      if (!f.startsWith(SALIDA)) f = SALIDA;
      if (fs.existsSync(f) && fs.statSync(f).isDirectory()) f = path.join(f, "index.html");
      const existe = fs.existsSync(f);
      if (!existe) f = path.join(SALIDA, "404.html");
      const total = fs.statSync(f).size;
      const rango = existe && /bytes=(\d+)-(\d*)/.exec(q.headers.range ?? "");
      const desde = rango ? Math.min(+rango[1], total - 1) : 0;
      const hasta = rango && rango[2] ? Math.min(+rango[2], total - 1) : total - 1;
      const cabeceras = { "content-type": tipos[path.extname(f)] ?? "application/octet-stream", "accept-ranges": "bytes", "content-length": hasta - desde + 1, "cache-control": "no-store" };
      if (rango) cabeceras["content-range"] = `bytes ${desde}-${hasta}/${total}`;
      r.writeHead(existe ? (rango ? 206 : 200) : 404, cabeceras);
      fs.createReadStream(f, { start: desde, end: hasta }).pipe(r);
    })
    .listen(puerto, "127.0.0.1", () => console.log(`http://127.0.0.1:${puerto}`));
}

fs.rmSync(SALIDA, { recursive: true, force: true });
fs.mkdirSync(SALIDA, { recursive: true });
docs();
diccionario();
errores();
ejemplos();
paginasExtra(documento);
for (const i of S.IDIOMAS) portada(i.c);
if (hayVideos) videos();
autor();
pagina({
  archivo: "404.html",
  titulo: "Página no encontrada · HyperEZ",
  descripcion: "Esta página no existe.",
  oculta: true,
  cuerpo: `${cenefa}<section class="sala perdida"><h1>Falta un azulejo</h1><p class="guia">La página que buscas no existe o ha cambiado de sitio.</p><p class="acciones"><a class="boton" href="index.html">Volver al inicio</a><a class="boton hueco" href="docs/empezar.html">Ir a la documentación</a></p></section>`,
});
for (const e of INDICE.filter((x) => x.p.startsWith("std.") && x.t !== x.p)) {
  const n = e.t.split(".").at(-1);
  const otros = S.IDIOMAS.flatMap((i) => Object.entries(IDIOMAS[i.c].nombres).filter(([, v]) => v === n).map(([a]) => a));
  if (otros.length) e.x = `${e.x} · ${[...new Set(otros)].join(", ")}`;
}
copiarRecursos();
archivos(SALIDA, {
  leer,
  videos: S.VIDEOS,
  textoPlano: () =>
    ["README.md", "docs/empezar.md", "docs/idiomas.md", "docs/lenguaje.md", "docs/herramientas.md", "docs/estado.md", ...S.MODULOS.map(([m]) => `docs/biblioteca/std.${m}.md`)].map((f) => leer(f).trim()).join("\n\n---\n\n"),
});
comprobar();
if (process.argv.includes("--servir")) servir();
