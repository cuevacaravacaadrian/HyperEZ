/** Avisa a los buscadores que usan IndexNow (Bing, Yandex, Seznam, Naver) de las páginas de la web ya publicada. */
import { CLAVE, SITIO } from "./seo.mjs";

if (!SITIO) {
  console.error("Falta la dirección de la web: rellena SITIO en sitio.mjs.");
  process.exit(1);
}
const mapa = await fetch(`${SITIO}/sitemap.xml`);
const clave = await fetch(`${SITIO}/${CLAVE}.txt`);
if (!mapa.ok || !clave.ok) {
  console.error(`${SITIO} todavía no sirve sitemap.xml y ${CLAVE}.txt. Publica la web antes de avisar.`);
  process.exit(1);
}
const direcciones = [...(await mapa.text()).matchAll(/<loc>([^<]+)<\/loc>/g)].map((m) => m[1]);
const r = await fetch("https://api.indexnow.org/indexnow", {
  method: "POST",
  headers: { "content-type": "application/json; charset=utf-8" },
  body: JSON.stringify({ host: new URL(SITIO).host, key: CLAVE, keyLocation: `${SITIO}/${CLAVE}.txt`, urlList: direcciones }),
});
console.log(`${direcciones.length} direcciones enviadas: ${r.status} ${r.statusText}`);
process.exitCode = r.ok ? 0 : 1;
