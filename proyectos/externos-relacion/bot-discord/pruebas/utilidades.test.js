import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { RAIZ } from "../src/config.js";
import { DOMINIOS_POR_DEFECTO, dominioPermitido, enlacesProhibidos } from "../src/modulos/moderacion.js";
import { nivelDesdeXp, xpParaNivel } from "../src/modulos/niveles.js";
import { bmpAPng, escribirPng, leerBmp } from "../src/playground/png.js";
import { comprobar, normalizar, retoDelDia, RETOS } from "../src/playground/retos.js";
import { extraerBloques, idiomaDe } from "../src/playground/ejecutor.js";
import { CATEGORIAS, PERFILES, ROLES } from "../src/servidor/plantilla.js";

function bmp(ancho, alto, pixel) {
  const fila = Math.ceil((ancho * 3) / 4) * 4;
  const b = Buffer.alloc(54 + fila * alto);
  b.write("BM", 0, "ascii");
  b.writeUInt32LE(b.length, 2);
  b.writeUInt32LE(54, 10);
  b.writeUInt32LE(40, 14);
  b.writeInt32LE(ancho, 18);
  b.writeInt32LE(alto, 22);
  b.writeUInt16LE(1, 26);
  b.writeUInt16LE(24, 28);
  for (let y = 0; y < alto; y++) {
    for (let x = 0; x < ancho; x++) {
      const [r, g, bl] = pixel(x, alto - 1 - y);
      const o = 54 + y * fila + x * 3;
      b[o] = bl;
      b[o + 1] = g;
      b[o + 2] = r;
    }
  }
  return b;
}

test("BMP a PNG conserva tamaño y colores", () => {
  const datos = bmp(3, 2, (x, y) => [x * 100, y * 100, 7]);
  const img = leerBmp(datos);
  assert.equal(img.ancho, 3);
  assert.equal(img.alto, 2);
  assert.deepEqual([...img.rgb.subarray(0, 3)], [0, 0, 7]);
  assert.deepEqual([...img.rgb.subarray((1 * 3 + 2) * 3, (1 * 3 + 2) * 3 + 3)], [200, 100, 7]);
  const png = bmpAPng(datos);
  assert.deepEqual([...png.subarray(0, 8)], [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
  assert.equal(png.readUInt32BE(16), 3);
  assert.equal(png.readUInt32BE(20), 2);
  assert.ok(escribirPng(img).length > 40);
  assert.throws(() => leerBmp(Buffer.from("hola")));
});

test("el filtro de enlaces permite los de confianza y bloquea el resto", () => {
  assert.ok(dominioPermitido("github.com", DOMINIOS_POR_DEFECTO));
  assert.ok(dominioPermitido("www.github.com", DOMINIOS_POR_DEFECTO));
  assert.ok(dominioPermitido("raw.githubusercontent.com", DOMINIOS_POR_DEFECTO));
  assert.ok(!dominioPermitido("github.com.estafa.ru", DOMINIOS_POR_DEFECTO));
  assert.deepEqual(enlacesProhibidos("mira https://github.com/cuevacaravacaadrian/HyperEZ", DOMINIOS_POR_DEFECTO), []);
  assert.deepEqual(enlacesProhibidos("gratis en https://nitro-gratis.xyz/regalo", DOMINIOS_POR_DEFECTO), ["nitro-gratis.xyz"]);
  assert.deepEqual(enlacesProhibidos("entra en premios-steam.com ya", DOMINIOS_POR_DEFECTO), ["premios-steam.com"]);
  assert.deepEqual(enlacesProhibidos("usar std.lienzo y `algo.com` en ```hez\nx = web.com\n```", DOMINIOS_POR_DEFECTO), []);
});

test("niveles", () => {
  assert.equal(xpParaNivel(0), 100);
  assert.deepEqual(nivelDesdeXp(0), { nivel: 0, resto: 0, necesario: 100 });
  assert.equal(nivelDesdeXp(100).nivel, 1);
  assert.equal(nivelDesdeXp(99).nivel, 0);
  let xp = 0;
  for (let n = 0; n < 10; n++) xp += xpParaNivel(n);
  assert.equal(nivelDesdeXp(xp).nivel, 10);
});

test("retos: comparación tolerante a espacios finales y retornos de carro", () => {
  assert.equal(normalizar("a  \r\nb\n\n"), "a\nb");
  assert.ok(comprobar({ esperado: "1\n2" }, "1\r\n2\n"));
  assert.ok(!comprobar({ esperado: "1\n2" }, "1\n3"));
  assert.ok(RETOS.includes(retoDelDia(new Date("2026-12-14T10:00:00Z"))));
  assert.equal(new Set(RETOS.map((r) => r.id)).size, RETOS.length);
});

test("bloques de código y directiva de idioma", () => {
  assert.deepEqual(extraerBloques("hola\n```hez\nprincipal() {}\n```\n```js\nno\n```"), ["principal() {}\n"]);
  assert.equal(idiomaDe("#fr\n\nprincipal() {}"), "fr");
  assert.equal(idiomaDe("main() {}", "en"), "en");
});

test("la plantilla del servidor es coherente", () => {
  const claves = new Set();
  for (const r of ROLES) {
    assert.ok(!claves.has(r.clave), `rol repetido ${r.clave}`);
    claves.add(r.clave);
    assert.ok(r.nombre.length <= 100);
  }
  const canales = new Set();
  for (const cat of CATEGORIAS) {
    assert.ok(PERFILES[cat.perfil], `perfil ${cat.perfil}`);
    for (const c of cat.canales) {
      assert.ok(!canales.has(c.clave), `canal repetido ${c.clave}`);
      canales.add(c.clave);
      assert.ok(!c.perfil || PERFILES[c.perfil], `perfil ${c.perfil}`);
      assert.ok(c.nombre.length <= 100);
      assert.ok(!c.tema || c.tema.length <= 1024);
    }
  }
  for (const perfil of Object.values(PERFILES)) {
    for (const grupo of [...(perfil.extra ?? []), ...(perfil.roles ?? [])]) {
      for (const r of grupo.roles) assert.ok(claves.has(r), `rol desconocido ${r}`);
    }
  }
  const fuentes = [];
  const recorrer = (d) => {
    for (const f of fs.readdirSync(d, { withFileTypes: true })) {
      const p = path.join(d, f.name);
      if (f.isDirectory()) recorrer(p);
      else if (f.name.endsWith(".js")) fuentes.push(fs.readFileSync(p, "utf8"));
    }
  };
  recorrer(path.join(RAIZ, "src"));
  const codigo = fuentes.join("\n");
  for (const m of codigo.matchAll(/\bcanal\("([a-z_]+)"\)/g)) assert.ok(canales.has(m[1]) || m[1].startsWith("cat_"), `canal("${m[1]}") no existe en la plantilla`);
  for (const m of codigo.matchAll(/\brol\("([a-z_]+)"\)/g)) assert.ok(claves.has(m[1]), `rol("${m[1]}") no existe en la plantilla`);
  for (const m of codigo.matchAll(/clave: "registro_tickets"|clave: "moderacion"/g)) assert.ok(canales.has(m[0].split('"')[1]));
});
