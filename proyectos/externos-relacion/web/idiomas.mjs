import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const AQUI = path.dirname(fileURLToPath(import.meta.url));
const CARPETA = path.resolve(AQUI, "../../../idiomas");
export const ORDEN = ["es", "en", "fr", "pt", "it", "de"];

function valor(texto) {
  const t = texto.trim();
  const cadenas = [...t.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => JSON.parse(`"${m[1]}"`));
  return t.startsWith("[") ? cadenas : cadenas[0];
}

export function leerToml(texto) {
  const r = {};
  let seccion = r;
  for (const cruda of texto.split(/\r?\n/)) {
    const linea = cruda.trim();
    if (!linea || linea.startsWith("#")) continue;
    const s = /^\[([^\]]+)\]$/.exec(linea);
    if (s) {
      seccion = r[s[1]] ??= {};
      continue;
    }
    const m = /^("(?:[^"\\]|\\.)*"|[^=\s]+)\s*=\s*(.+)$/.exec(linea);
    if (m) seccion[m[1].replace(/^"|"$/g, "")] = valor(m[2]);
  }
  return r;
}

export function cargar() {
  const r = {};
  for (const c of ORDEN) {
    const t = leerToml(fs.readFileSync(path.join(CARPETA, `${c}.toml`), "utf8"));
    r[c] = {
      nombre: t.language.name,
      palabras: Object.fromEntries(Object.entries(t.keywords).map(([k, v]) => [k, [].concat(v)])),
      nombres: t.names ?? {},
      mensajes: t.messages,
    };
  }
  return r;
}

export function guardarDatos() {
  const todo = cargar();
  const ligero = Object.fromEntries(
    Object.entries(todo).map(([c, i]) => [c, { nombre: i.nombre, palabras: i.palabras, nombres: i.nombres }]),
  );
  fs.mkdirSync(path.join(AQUI, "datos"), { recursive: true });
  fs.writeFileSync(path.join(AQUI, "datos/idiomas.json"), JSON.stringify(ligero));
  return todo;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) guardarDatos();
