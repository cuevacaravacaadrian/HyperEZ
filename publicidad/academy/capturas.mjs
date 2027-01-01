import fs from "node:fs";
import path from "node:path";
import { navegador } from "./navegador.mjs";

const WEB = process.env.WEB ?? "https://cuevacaravacaadrian.github.io/HyperEZ_WEB";
const SALIDA = path.join(import.meta.dirname, "../tmp/academy");
const CODIGO = '#es\n\nprincipal() {\n    cada i en 1..3 {\n        escribir("¡Hola, mundo! {i}")\n    }\n}\n';
const [ancho, alto] = [390, 800];
fs.mkdirSync(SALIDA, { recursive: true });
const ruta = (n) => path.join(SALIDA, `${n}.jpg`);

async function temario() {
  const c = await navegador(ancho, alto, 2);
  await c.ir(`${WEB}/academia/index.html`);
  await c.js("document.querySelectorAll('dialog[open]').forEach(d=>d.close())");
  const h = await c.js("document.documentElement.scrollHeight");
  await c.foto(ruta("temario"), { x: 0, y: 0, width: ancho, height: Math.min(h, 4200) });
  await c.fin();
}

async function editor() {
  const c = await navegador(ancho, alto, 2);
  await c.ir(`${WEB}/academia/editor.html`);
  await c.hasta("document.querySelector('.ed textarea')");
  await c.js("document.querySelectorAll('dialog[open]').forEach(d=>d.close());document.querySelector('.ed').scrollIntoView({block:'start',behavior:'instant'});scrollBy({top:-90,behavior:'instant'})");
  const poner = (t) => c.js(`(()=>{const t=document.querySelector('.ed textarea');t.focus({preventScroll:true});t.select();document.execCommand('insertText',false,${JSON.stringify(t)});return 1})()`);
  const pasos = 36;
  for (let i = 0; i <= pasos; i++) {
    await poner(CODIGO.slice(0, Math.max(3, Math.round((CODIGO.length * i) / pasos))));
    await new Promise((r) => setTimeout(r, 40));
    await c.foto(ruta(`editor-${String(i).padStart(2, "0")}`));
  }
  await c.js("[...document.querySelectorAll('.ed button')].find(b=>/Ejecutar/.test(b.textContent)).click()");
  await c.hasta("/¡Hola, mundo! 3/.test([...document.querySelectorAll('.ed pre,.ed output,.ed [role=status],.ed [role=log]')].filter(x=>!x.closest('.ed-codigo')).map(x=>x.textContent).join())", 40_000).catch(() => {});
  await new Promise((r) => setTimeout(r, 300));
  await c.foto(ruta("editor-fin"));
  await c.fin();
}

async function examen() {
  const c = await navegador(ancho, alto, 2);
  const u = `${WEB}/academia/examen-fundamentos.html`;
  await c.ir(u);
  await c.js(`(async () => {
    const m = await import("./progreso.mjs");
    m.cambiar((p) => {
      p.nombre = "Tu Nombre";
      p.apellidos = "Aquí";
      for (const i of document.querySelector("[data-examen]").dataset.ejercicios.split(" ")) p.ejercicios[i] = { codigo: "x", resuelto: true, intentos: 1 };
    });
  })()`);
  await c.ir(u);
  await c.js("document.querySelector('[data-abrir]').click()");
  await new Promise((r) => setTimeout(r, 300));
  await c.foto(ruta("examen-normas"));
  await c.js("document.querySelector('[data-empezar]').click()");
  await c.hasta("document.querySelector('.examen-hoja fieldset')");
  await c.js("document.head.insertAdjacentHTML('beforeend','<style>.examen-hoja fieldset>:not(legend){filter:blur(7px)}</style>')");
  await new Promise((r) => setTimeout(r, 1200));
  await c.foto(ruta("examen-hoja"));
  await c.js("Object.defineProperty(document,'hidden',{get:()=>true,configurable:true});document.dispatchEvent(new Event('visibilitychange'))");
  await new Promise((r) => setTimeout(r, 300));
  await c.foto(ruta("examen-anulada"));
  await c.fin();
}

const partes = { temario, editor, examen };
await Promise.all((process.argv[2] ? [process.argv[2]] : Object.keys(partes)).map((n) => partes[n]()));
console.log("capturas listas");
