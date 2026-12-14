import { spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { config } from "../config.js";
import { bmpAPng } from "./png.js";
import { detectarIdioma } from "./traductor.js";

const MAX_SALIDA = 256 * 1024;
const MAX_IMAGENES = 4;
const cola = [];
let activas = 0;
const ultimaPorUsuario = new Map();

export const NOMBRE_VALIDO = /^[a-z_][a-z0-9_]{0,31}$/;

function lanzar(programa, argumentos, { cwd, env, entrada = "", tiempo }) {
  return new Promise((resolver) => {
    const inicio = process.hrtime.bigint();
    let stdout = "";
    let stderr = "";
    let cortado = false;
    let terminado = false;
    let hijo;
    try {
      hijo = spawn(programa, argumentos, { cwd, env, windowsHide: true, stdio: ["pipe", "pipe", "pipe"] });
    } catch (e) {
      resolver({ codigo: -1, stdout: "", stderr: String(e?.message ?? e), ms: 0, tiempoAgotado: false, cortado: false });
      return;
    }
    const temporizador = setTimeout(() => {
      terminado = true;
      hijo.kill("SIGKILL");
    }, tiempo);
    const acumular = (cual) => (trozo) => {
      if (cortado) return;
      const texto = trozo.toString("utf8");
      if (cual === "out") stdout += texto;
      else stderr += texto;
      if (stdout.length > MAX_SALIDA || stderr.length > MAX_SALIDA) {
        cortado = true;
        stdout = stdout.slice(0, MAX_SALIDA);
        stderr = stderr.slice(0, MAX_SALIDA);
        hijo.kill("SIGKILL");
      }
    };
    hijo.stdout.on("data", acumular("out"));
    hijo.stderr.on("data", acumular("err"));
    hijo.on("error", (e) => {
      stderr += String(e?.message ?? e);
    });
    hijo.on("close", (codigo, senal) => {
      clearTimeout(temporizador);
      const ms = Number(process.hrtime.bigint() - inicio) / 1e6;
      resolver({ codigo: cortado ? 0 : (codigo ?? (senal ? 137 : -1)), stdout, stderr, ms, tiempoAgotado: terminado, cortado });
    });
    hijo.stdin.on("error", () => {});
    hijo.stdin.end(entrada.slice(0, 64 * 1024));
  });
}

function entornoSeguro(extra = {}) {
  const base = { NO_COLOR: "1", LANG: "C.UTF-8" };
  for (const clave of ["PATH", "SystemRoot", "SYSTEMROOT", "TEMP", "TMP", "HOME", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "HEZ_CLANG", "PATHEXT", "ComSpec"]) {
    if (process.env[clave]) base[clave] = process.env[clave];
  }
  return { ...base, ...extra };
}

function limpiarRutas(texto, carpeta) {
  let t = texto;
  for (const variante of [carpeta, carpeta.replaceAll("\\", "/"), carpeta.replaceAll("/", "\\")]) {
    t = t.split(`${variante}${path.sep}src${path.sep}`).join("");
    t = t.split(`${variante}/src/`).join("").split(`${variante}\\src\\`).join("");
    t = t.split(variante).join(".");
  }
  return t.replace(/\r/g, "");
}

export function idiomaDe(codigo, defecto = "es") {
  return detectarIdioma(codigo, defecto);
}

async function prepararPaquete(carpeta, archivos, idioma) {
  await fs.mkdir(path.join(carpeta, "src"), { recursive: true });
  await fs.mkdir(path.join(carpeta, "trabajo"), { recursive: true });
  await fs.writeFile(
    path.join(carpeta, "hez.toml"),
    `[package]\nname = "programa"\nversion = "0.1.0"\nlanguage = "${idioma}"\n`,
    "utf8",
  );
  for (const a of archivos) {
    if (!NOMBRE_VALIDO.test(a.nombre)) throw new Error(`nombre de archivo no válido: ${a.nombre}`);
    await fs.writeFile(path.join(carpeta, "src", `${a.nombre}.hez`), a.codigo, "utf8");
  }
}

async function imagenes(carpeta) {
  const resultado = [];
  let nombres = [];
  try {
    nombres = await fs.readdir(carpeta);
  } catch {
    return resultado;
  }
  for (const nombre of nombres.filter((n) => n.toLowerCase().endsWith(".bmp")).sort().slice(0, MAX_IMAGENES)) {
    try {
      const datos = await fs.readFile(path.join(carpeta, nombre));
      resultado.push({ nombre: nombre.replace(/\.bmp$/i, ".png"), datos: bmpAPng(datos) });
    } catch {
      continue;
    }
  }
  return resultado;
}

async function trabajo({ archivos, idioma, entrada }) {
  const carpeta = path.join(os.tmpdir(), `hezbot-${crypto.randomUUID()}`);
  const ejecutable = path.join(carpeta, process.platform === "win32" ? "programa.exe" : "programa");
  try {
    await prepararPaquete(carpeta, archivos, idioma);
    const compilacion = await lanzar(config.hez, ["build", "--aislado", "-o", ejecutable, carpeta], {
      cwd: carpeta,
      env: entornoSeguro(),
      tiempo: config.ejecucion.compilacionMs,
    });
    const diagnostico = limpiarRutas(`${compilacion.stderr}${compilacion.stdout}`, carpeta)
      .split("\n")
      .filter((l) => !/^(built|construido|construit|construído|compilato|gebaut)\b/i.test(l.trim()))
      .join("\n")
      .trim();
    if (compilacion.codigo !== 0 || compilacion.tiempoAgotado) {
      return {
        fase: "compilacion",
        ok: false,
        diagnostico: compilacion.tiempoAgotado ? "La compilación tardó demasiado." : diagnostico,
        msCompilacion: compilacion.ms,
      };
    }
    const ejecucion = await lanzar(ejecutable, [], {
      cwd: path.join(carpeta, "trabajo"),
      env: entornoSeguro({
        HEZ_LIMITE_MEMORIA: String(config.ejecucion.memoriaMb),
        HEZ_LIMITE_CPU: String(config.ejecucion.cpuSegundos),
      }),
      entrada: entrada ?? "",
      tiempo: config.ejecucion.tiempoMs,
    });
    return {
      fase: "ejecucion",
      ok: ejecucion.codigo === 0 && !ejecucion.tiempoAgotado,
      codigo: ejecucion.codigo,
      salida: ejecucion.stdout.replace(/\r/g, ""),
      errores: limpiarRutas(ejecucion.stderr, carpeta).trim(),
      tiempoAgotado: ejecucion.tiempoAgotado,
      cortado: ejecucion.cortado,
      avisos: diagnostico,
      msCompilacion: compilacion.ms,
      msEjecucion: ejecucion.ms,
      imagenes: await imagenes(path.join(carpeta, "trabajo")),
    };
  } finally {
    await fs.rm(carpeta, { recursive: true, force: true }).catch(() => {});
  }
}

function siguiente() {
  while (activas < config.ejecucion.simultaneas && cola.length) {
    const { tarea, resolver, rechazar } = cola.shift();
    activas++;
    trabajo(tarea)
      .then(resolver, rechazar)
      .finally(() => {
        activas--;
        siguiente();
      });
  }
}

export function esperaPendiente(usuario) {
  if (!usuario) return 0;
  const ultima = ultimaPorUsuario.get(usuario) ?? 0;
  return Math.max(0, ultima + config.ejecucion.esperaUsuarioMs - Date.now());
}

export function enCola() {
  return { activas, esperando: cola.length };
}

export function ejecutar({ archivos, idioma, entrada = "", usuario }) {
  if (usuario) ultimaPorUsuario.set(usuario, Date.now());
  if (cola.length > 30) return Promise.reject(new Error("Hay demasiados programas esperando. Prueba en un momento."));
  const lista = Array.isArray(archivos) ? archivos : [{ nombre: "main", codigo: String(archivos) }];
  return new Promise((resolver, rechazar) => {
    cola.push({ tarea: { archivos: lista, idioma: idioma ?? idiomaDe(lista[0]?.codigo ?? ""), entrada }, resolver, rechazar });
    siguiente();
  });
}

export async function formatear(codigo) {
  const carpeta = path.join(os.tmpdir(), `hezbot-fmt-${crypto.randomUUID()}`);
  try {
    await fs.mkdir(carpeta, { recursive: true });
    const archivo = path.join(carpeta, "main.hez");
    await fs.writeFile(archivo, codigo, "utf8");
    const r = await lanzar(config.hez, ["fmt", archivo], { cwd: carpeta, env: entornoSeguro(), tiempo: 15000 });
    if (r.codigo !== 0) return { ok: false, mensaje: limpiarRutas(r.stderr || r.stdout, carpeta).trim() };
    return { ok: true, codigo: (await fs.readFile(archivo, "utf8")).replace(/\r/g, "") };
  } finally {
    await fs.rm(carpeta, { recursive: true, force: true }).catch(() => {});
  }
}

export async function version() {
  const r = await lanzar(config.hez, ["version"], { cwd: os.tmpdir(), env: entornoSeguro(), tiempo: 15000 });
  return r.codigo === 0 ? r.stdout.trim().split("\n")[0] : "no disponible";
}

export function extraerBloques(texto) {
  const bloques = [];
  const re = /```(?:hez|hyperez|hyper)\s*\n([\s\S]*?)```/gi;
  let m;
  while ((m = re.exec(texto))) bloques.push(m[1]);
  return bloques;
}
