import { spawn } from "node:child_process";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";

const RAIZ = path.resolve(import.meta.dirname, "../..");
const CHROME = process.env.CHROME ?? "C:/Program Files/Google/Chrome/Application/chrome.exe";
const TIPOS = { ".html": "text/html", ".mjs": "text/javascript", ".js": "text/javascript", ".json": "application/json", ".css": "text/css", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg", ".woff2": "font/woff2", ".wasm": "application/wasm" };

export function servidor() {
  return new Promise((listo) => {
    const s = http.createServer((q, r) => {
      const f = path.join(RAIZ, decodeURIComponent(new URL(q.url, "http://x").pathname));
      if (!f.startsWith(RAIZ) || path.basename(f).startsWith(".") || !fs.existsSync(f) || fs.statSync(f).isDirectory()) return r.writeHead(404).end();
      r.writeHead(200, { "content-type": TIPOS[path.extname(f)] ?? "application/octet-stream" });
      fs.createReadStream(f).pipe(r);
    });
    s.listen(0, "127.0.0.1", () => listo({ url: `http://127.0.0.1:${s.address().port}`, cerrar: () => s.close() }));
  });
}

export async function navegador(ancho, alto, escala = 1) {
  const perfil = fs.mkdtempSync(path.join(os.tmpdir(), "hez-video-"));
  const p = spawn(CHROME, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${perfil}`, "--no-first-run", "--hide-scrollbars", "--force-color-profile=srgb", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
  const acabado = new Promise((r) => p.once("exit", r));
  const ws = await new Promise((r) => {
    let t = "";
    p.stderr.on("data", (d) => {
      const m = /ws:\/\/\S+/.exec((t += d));
      if (m) r(m[0]);
    });
  });
  const paginas = await (await fetch(`http://127.0.0.1:${new URL(ws).port}/json`)).json();
  const c = new WebSocket(paginas.find((x) => x.type === "page").webSocketDebuggerUrl);
  await new Promise((r) => (c.onopen = r));
  let n = 0;
  const espera = new Map();
  c.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) espera.get(m.id)(m);
  };
  const cmd = (method, params = {}) => new Promise((r) => {
    espera.set(++n, r);
    c.send(JSON.stringify({ id: n, method, params }));
  });
  await cmd("Page.enable");
  await cmd("Emulation.setDeviceMetricsOverride", { width: ancho, height: alto, deviceScaleFactor: escala, mobile: false });
  const js = async (expression) => {
    const r = await cmd("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true, userGesture: true });
    if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description ?? "Error en la página");
    return r.result.result.value;
  };
  const hasta = async (x, ms = 20_000) => {
    for (const t = Date.now(); Date.now() - t < ms; await new Promise((r) => setTimeout(r, 80))) if (await js(x).catch(() => false)) return;
    throw new Error(`No llega: ${x}`);
  };
  const ir = async (u) => {
    await cmd("Page.navigate", { url: u });
    await new Promise((r) => setTimeout(r, 250));
    await hasta("document.readyState==='complete'");
    await js("document.fonts.ready.then(()=>1)");
  };
  const foto = async (f, clip) => {
    const r = await cmd("Page.captureScreenshot", { format: "jpeg", quality: 95, captureBeyondViewport: Boolean(clip), ...(clip && { clip: { ...clip, scale: 1 } }) });
    fs.writeFileSync(f, Buffer.from(r.result.data, "base64"));
  };
  const fin = async () => {
    cmd("Browser.close");
    await acabado;
    fs.rmSync(perfil, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  };
  return { cmd, js, hasta, ir, foto, fin };
}
