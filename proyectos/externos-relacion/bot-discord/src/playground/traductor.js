import fs from "node:fs";
import path from "node:path";
import { config } from "../config.js";

let cache = null;

function valorToml(texto) {
  const t = texto.trim();
  if (t.startsWith("[")) {
    return [...t.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => m[1]);
  }
  const m = /^"((?:[^"\\]|\\.)*)"/.exec(t);
  return m ? m[1] : null;
}

export function leerToml(texto) {
  const resultado = {};
  let seccion = resultado;
  for (const cruda of texto.split(/\r?\n/)) {
    const linea = cruda.trim();
    if (!linea || linea.startsWith("#")) continue;
    const s = /^\[([^\]]+)\]$/.exec(linea);
    if (s) {
      seccion = resultado[s[1]] ??= {};
      continue;
    }
    const m = /^("(?:[^"\\]|\\.)*"|[^=\s]+)\s*=\s*(.+)$/.exec(linea);
    if (!m) continue;
    const clave = m[1].startsWith('"') ? m[1].slice(1, -1) : m[1];
    const valor = valorToml(m[2]);
    if (valor !== null) seccion[clave] = valor;
  }
  return resultado;
}

export function cargarIdiomas(carpeta = config.idiomas) {
  if (cache && cache.carpeta === carpeta) return cache.idiomas;
  const idiomas = {};
  for (const archivo of fs.readdirSync(carpeta).filter((f) => f.endsWith(".toml"))) {
    const datos = leerToml(fs.readFileSync(path.join(carpeta, archivo), "utf8"));
    const codigo = datos.language?.code ?? path.basename(archivo, ".toml");
    const palabras = new Map();
    const escritura = new Map();
    for (const [clave, valor] of Object.entries(datos.keywords ?? {})) {
      const lista = Array.isArray(valor) ? valor : [valor];
      escritura.set(clave, lista[0]);
      for (const v of lista) palabras.set(v, clave);
    }
    const canonico = new Map();
    const alias = new Map();
    for (const [a, c] of Object.entries(datos.names ?? {})) {
      canonico.set(a, c);
      if (!alias.has(c)) alias.set(c, a);
    }
    idiomas[codigo] = { codigo, nombre: datos.language?.name ?? codigo, palabras, escritura, canonico, alias };
  }
  cache = { carpeta, idiomas };
  return idiomas;
}

const LETRA = /[\p{L}_]/u;
const LETRA_O_DIGITO = /[\p{L}\p{N}_]/u;

function traducirNombre(nombre, origen, destino) {
  const clave = origen.palabras.get(nombre);
  if (clave) return destino.escritura.get(clave) ?? nombre;
  const canonico = origen.canonico.get(nombre) ?? nombre;
  if (destino.alias.has(canonico)) return destino.alias.get(canonico);
  return canonico;
}

function codigoHasta(texto, i, origen, destino, cierre) {
  let salida = "";
  let profundidad = 0;
  while (i < texto.length) {
    const c = texto[i];
    if (cierre && c === "}" && profundidad === 0) return { salida, i };
    if (c === "{") profundidad++;
    if (c === "}") profundidad--;
    if (c === "-" && texto[i + 1] === "-" && !cierre) {
      const fin = texto.indexOf("\n", i);
      const hasta = fin === -1 ? texto.length : fin;
      salida += texto.slice(i, hasta);
      i = hasta;
      continue;
    }
    if (c === '"') {
      const triple = texto.startsWith('"""', i);
      const r = cadena(texto, i + (triple ? 3 : 1), origen, destino, triple);
      salida += (triple ? '"""' : '"') + r.salida;
      i = r.i;
      continue;
    }
    if (c === "'") {
      const m = /^'(?:[^'\\]|\\.)+'/u.exec(texto.slice(i));
      if (m) {
        salida += m[0];
        i += m[0].length;
        continue;
      }
    }
    if (/\d/.test(c)) {
      const m = /^\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d+)?/.exec(texto.slice(i));
      salida += m[0];
      i += m[0].length;
      continue;
    }
    if (LETRA.test(c)) {
      let j = i + 1;
      while (j < texto.length && LETRA_O_DIGITO.test(texto[j])) j++;
      salida += traducirNombre(texto.slice(i, j), origen, destino);
      i = j;
      continue;
    }
    salida += c;
    i++;
  }
  return { salida, i };
}

function cadena(texto, i, origen, destino, triple) {
  let salida = "";
  while (i < texto.length) {
    if (triple ? texto.startsWith('"""', i) : texto[i] === '"') {
      return { salida: salida + (triple ? '"""' : '"'), i: i + (triple ? 3 : 1) };
    }
    const c = texto[i];
    if (c === "\\") {
      salida += texto.slice(i, i + 2);
      i += 2;
      continue;
    }
    if (c === "{" && texto[i + 1] === "{") {
      salida += "{{";
      i += 2;
      continue;
    }
    if (c === "{") {
      const r = codigoHasta(texto, i + 1, origen, destino, true);
      salida += `{${r.salida}}`;
      i = r.i + 1;
      continue;
    }
    salida += c;
    i++;
  }
  return { salida, i };
}

export function traducir(codigo, a, de) {
  const idiomas = cargarIdiomas();
  const directiva = /^\s*#([a-z]{2})[ \t]*\r?\n?/.exec(codigo);
  const desde = de ?? directiva?.[1] ?? "en";
  const origen = idiomas[desde];
  const destino = idiomas[a];
  if (!origen) throw new Error(`idioma de origen desconocido: ${desde}`);
  if (!destino) throw new Error(`idioma de destino desconocido: ${a}`);
  const cuerpo = directiva ? codigo.slice(directiva[0].length) : codigo;
  const { salida } = codigoHasta(cuerpo, 0, origen, destino, false);
  return `#${a}\n${salida}`;
}

export function detectarIdioma(codigo, defecto = "es") {
  const directiva = /^\s*#([a-z]{2})\b/.exec(codigo);
  if (directiva) return directiva[1];
  let idiomas;
  try {
    idiomas = cargarIdiomas();
  } catch {
    return defecto;
  }
  const canonicos = new Set();
  for (const i of Object.values(idiomas)) for (const c of i.canonico.values()) canonicos.add(c);
  const tokens = codigo.replace(/"(?:[^"\\]|\\.)*"/g, " ").replace(/--.*$/gm, " ").match(/[\p{L}_][\p{L}\p{N}_]*/gu) ?? [];
  let mejor = defecto;
  let maximo = 0;
  for (const [codigoIdioma, i] of Object.entries(idiomas)) {
    let puntos = 0;
    for (const t of tokens) {
      if (i.palabras.has(t)) puntos += 2;
      else if (codigoIdioma === "en" ? canonicos.has(t) : i.canonico.has(t)) puntos += 1;
    }
    if (puntos > maximo || (puntos === maximo && codigoIdioma === defecto)) {
      maximo = puntos;
      mejor = codigoIdioma;
    }
  }
  return mejor;
}
