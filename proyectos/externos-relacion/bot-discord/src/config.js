import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const REPOSITORIO_LOCAL = path.resolve(RAIZ, "..", "..", "..");

if (fs.existsSync(path.join(RAIZ, ".env"))) {
  process.loadEnvFile(path.join(RAIZ, ".env"));
}

function hezPorDefecto() {
  const nombre = process.platform === "win32" ? "hez.exe" : "hez";
  const local = path.join(REPOSITORIO_LOCAL, "target", "release", nombre);
  return fs.existsSync(local) ? local : "hez";
}

function idiomasPorDefecto() {
  const local = path.join(REPOSITORIO_LOCAL, "idiomas");
  return fs.existsSync(local) ? local : path.join(RAIZ, "idiomas");
}

function numero(valor, defecto) {
  const n = Number.parseInt(valor ?? "", 10);
  return Number.isFinite(n) && n > 0 ? n : defecto;
}

export const config = {
  token: process.env.DISCORD_TOKEN ?? "",
  servidor: process.env.GUILD_ID ?? "",
  propietario: process.env.OWNER_ID ?? "",
  hez: process.env.HEZ_BIN || hezPorDefecto(),
  idiomas: process.env.HEZ_IDIOMAS || idiomasPorDefecto(),
  datos: process.env.BOT_DATOS || path.join(RAIZ, "datos"),
  github: process.env.GITHUB_REPO || "cuevacaravacaadrian/HyperEZ",
  githubToken: process.env.GITHUB_TOKEN ?? "",
  ejecucion: {
    simultaneas: numero(process.env.EJECUCIONES_SIMULTANEAS, 2),
    memoriaMb: numero(process.env.LIMITE_MEMORIA_MB, 128),
    cpuSegundos: numero(process.env.LIMITE_CPU_SEGUNDOS, 5),
    tiempoMs: numero(process.env.LIMITE_TIEMPO_MS, 8000),
    compilacionMs: numero(process.env.LIMITE_COMPILACION_MS, 60000),
    esperaUsuarioMs: numero(process.env.ESPERA_USUARIO_MS, 4000),
  },
};

export const MARCA = {
  nombre: "HyperEZ",
  verde: 0x62d962,
  verdeOscuro: 0x2e7d32,
  azul: 0x58a6ff,
  amarillo: 0xf0b429,
  rojo: 0xf85149,
  morado: 0xd2a8ff,
  gris: 0x8b949e,
  repositorio: `https://github.com/${config.github}`,
};

export const IDIOMAS = [
  { codigo: "es", nombre: "Español", bandera: "🇪🇸" },
  { codigo: "en", nombre: "English", bandera: "🇬🇧" },
  { codigo: "fr", nombre: "Français", bandera: "🇫🇷" },
  { codigo: "pt", nombre: "Português", bandera: "🇵🇹" },
  { codigo: "it", nombre: "Italiano", bandera: "🇮🇹" },
  { codigo: "de", nombre: "Deutsch", bandera: "🇩🇪" },
];
