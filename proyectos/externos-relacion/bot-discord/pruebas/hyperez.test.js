import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { config } from "../src/config.js";
import { ejecutar, formatear } from "../src/playground/ejecutor.js";
import { EJEMPLOS } from "../src/playground/ejemplos.js";
import { RETOS, comprobar } from "../src/playground/retos.js";
import { traducir } from "../src/playground/traductor.js";

const PROGRAMAS = path.resolve(config.idiomas, "..", "pruebas", "ejecucion");
const disponible = fs.existsSync(config.hez) || config.hez === "hez";
const correr = (codigo, entrada = "") => ejecutar({ archivos: [{ nombre: "main", codigo }], entrada });

test("los ejemplos del playground compilan y se ejecutan", { skip: !disponible }, async () => {
  for (const e of EJEMPLOS) {
    const r = await correr(e.codigo, e.entrada ?? "");
    assert.equal(r.fase, "ejecucion", `${e.clave}: ${r.diagnostico}`);
    assert.equal(r.codigo, 0, `${e.clave}: ${r.errores}`);
    assert.ok(r.salida.trim().length > 0, e.clave);
    if (e.clave === "dibujo") assert.equal(r.imagenes.length, 1);
  }
});

test("cada reto tiene una solución que pasa", { skip: !disponible }, async () => {
  for (const reto of RETOS) {
    const r = await correr(reto.solucion, reto.entrada ?? "");
    assert.ok(r.fase === "ejecucion" && comprobar(reto, r.salida), `${reto.id}: ${r.salida ?? r.diagnostico}`);
  }
});

test("el traductor conserva el comportamiento en los seis idiomas", { skip: !disponible || !fs.existsSync(PROGRAMAS) }, async () => {
  for (const nombre of ["espanol", "frances", "aleman", "ingles_completo", "portugues", "italiano"]) {
    const fuente = fs.readFileSync(path.join(PROGRAMAS, `${nombre}.hez`), "utf8");
    const esperado = fs.readFileSync(path.join(PROGRAMAS, `${nombre}.salida`), "utf8").replace(/\r/g, "");
    for (const idioma of ["es", "en", "fr", "pt", "it", "de"]) {
      const traducido = traducir(fuente, idioma);
      assert.ok(traducido.startsWith(`#${idioma}\n`));
      const r = await correr(traducido);
      assert.equal(r.fase, "ejecucion", `${nombre} → ${idioma}: ${r.diagnostico}`);
      assert.equal(r.salida, esperado, `${nombre} → ${idioma}`);
    }
  }
});

test("el modo aislado bloquea el sistema y limita recursos", { skip: !disponible }, async () => {
  let r = await correr("#es\n\nusar std.os\n\nprincipal() {\n    os.run(\"echo hola\")\n}\n");
  assert.equal(r.fase, "compilacion");
  assert.match(r.diagnostico, /E0312/);
  r = await correr('use std.fs\n\nmain() {\n    print(fs.read_text("hez.toml"))\n}\n');
  assert.match(r.diagnostico, /E0312/);
  r = await correr('extern "c" {\n    system(c: Ptr[U8]) -> I32\n}\n\nmain() {\n    print(1)\n}\n');
  assert.match(r.diagnostico, /E0313/);
  r = await correr("main() {\n    var n = 0\n    loop { n += 1 }\n}\n");
  assert.equal(r.fase, "ejecucion");
  assert.notEqual(r.codigo, 0);
  r = await correr("main() {\n    var xs: [Int] = []\n    loop { xs.push!(1) }\n}\n");
  assert.notEqual(r.codigo, 0);
  r = await correr('use std.canvas\n\nmain() {\n    var c = canvas.canvas(4, 4)\n    print(c.save_bmp("../fuera.bmp").is_ok())\n}\n');
  assert.equal(r.salida.trim(), "false");
  r = await correr("main() {\n    each i in 1..100000 { print(\"línea {i} con bastante texto para llenar\") }\n}\n");
  assert.ok(r.salida.length <= 300 * 1024);
});

test("la entrada estándar llega al programa", { skip: !disponible }, async () => {
  const r = await correr("#es\n\nprincipal() {\n    escribir(leer_linea() sino \"nada\")\n}\n", "hola\n");
  assert.equal(r.salida.trim(), "hola");
});

test("formatear usa hez fmt", { skip: !disponible }, async () => {
  const f = await formatear("main() {\nprint(1)\n}\n");
  assert.ok(f.ok);
  assert.equal(f.codigo, "main() {\n    print(1)\n}\n");
});
