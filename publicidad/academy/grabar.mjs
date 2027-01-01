import fs from "node:fs";
import path from "node:path";
import { navegador, servidor } from "./navegador.mjs";

const TMP = path.join(import.meta.dirname, "../tmp/academy");
const [total, ...sueltos] = process.argv.slice(2).map(Number);
const CARPETA = path.join(TMP, sueltos.length ? "muestras" : "fotogramas");
fs.rmSync(CARPETA, { recursive: true, force: true });
fs.mkdirSync(CARPETA, { recursive: true });
const cola = sueltos.length ? sueltos : Array.from({ length: total }, (_, i) => i);
const web = await servidor();

async function obrero() {
  const c = await navegador(1080, 1920);
  await c.ir(`${web.url}/publicidad/academy/video.html`);
  await c.hasta("window.lista===true");
  for (let i; (i = cola.shift()) !== undefined; ) {
    await c.js(`dibuja(${i / 30})`);
    await c.foto(path.join(CARPETA, `${String(i).padStart(5, "0")}.jpg`));
  }
  await c.fin();
}

await Promise.all(Array.from({ length: Math.min(6, cola.length) }, obrero));
web.cerrar();
