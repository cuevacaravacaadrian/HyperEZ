import fs from "node:fs";
import path from "node:path";
import { DatabaseSync } from "node:sqlite";
import { config } from "./config.js";

let base;

const ESQUEMA = `
CREATE TABLE IF NOT EXISTS ajustes (clave TEXT PRIMARY KEY, valor TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS perfiles (
  usuario TEXT PRIMARY KEY, busca TEXT, experiencia TEXT, idiomas TEXT, avisos TEXT, verificado INTEGER DEFAULT 0, fecha INTEGER
);
CREATE TABLE IF NOT EXISTS proyectos (
  id INTEGER PRIMARY KEY AUTOINCREMENT, usuario TEXT NOT NULL, nombre TEXT NOT NULL, idioma TEXT NOT NULL,
  publico INTEGER DEFAULT 0, ejecuciones INTEGER DEFAULT 0, creado INTEGER, actualizado INTEGER
);
CREATE TABLE IF NOT EXISTS archivos (
  proyecto INTEGER NOT NULL, nombre TEXT NOT NULL, codigo TEXT NOT NULL, PRIMARY KEY (proyecto, nombre)
);
CREATE TABLE IF NOT EXISTS sesiones (
  id INTEGER PRIMARY KEY AUTOINCREMENT, usuario TEXT NOT NULL, idioma TEXT NOT NULL, codigo TEXT NOT NULL,
  entrada TEXT DEFAULT '', proyecto INTEGER, archivo TEXT, creado INTEGER
);
CREATE TABLE IF NOT EXISTS tickets (
  id INTEGER PRIMARY KEY AUTOINCREMENT, canal TEXT, usuario TEXT NOT NULL, tipo TEXT NOT NULL, asunto TEXT,
  estado TEXT DEFAULT 'abierto', reclamado TEXT, abierto INTEGER, cerrado INTEGER
);
CREATE TABLE IF NOT EXISTS solicitudes (
  id INTEGER PRIMARY KEY AUTOINCREMENT, usuario TEXT NOT NULL, datos TEXT NOT NULL, estado TEXT DEFAULT 'pendiente',
  mensaje TEXT, revisor TEXT, creado INTEGER, resuelto INTEGER
);
CREATE TABLE IF NOT EXISTS avisos (
  id INTEGER PRIMARY KEY AUTOINCREMENT, usuario TEXT NOT NULL, moderador TEXT NOT NULL, motivo TEXT, fecha INTEGER
);
CREATE TABLE IF NOT EXISTS niveles (
  usuario TEXT PRIMARY KEY, xp INTEGER DEFAULT 0, nivel INTEGER DEFAULT 0, mensajes INTEGER DEFAULT 0, ultimo INTEGER DEFAULT 0
);
CREATE TABLE IF NOT EXISTS retos (usuario TEXT NOT NULL, reto TEXT NOT NULL, fecha INTEGER, PRIMARY KEY (usuario, reto));
CREATE TABLE IF NOT EXISTS encuestas (
  id INTEGER PRIMARY KEY AUTOINCREMENT, canal TEXT, mensaje TEXT, autor TEXT, pregunta TEXT NOT NULL, opciones TEXT NOT NULL,
  votos TEXT DEFAULT '{}', abierta INTEGER DEFAULT 1, creado INTEGER
);
CREATE TABLE IF NOT EXISTS sugerencias (
  id INTEGER PRIMARY KEY AUTOINCREMENT, mensaje TEXT, usuario TEXT NOT NULL, titulo TEXT, texto TEXT NOT NULL,
  votos TEXT DEFAULT '{}', estado TEXT DEFAULT 'abierta', creado INTEGER
);
CREATE INDEX IF NOT EXISTS proyectos_usuario ON proyectos (usuario);
CREATE INDEX IF NOT EXISTS tickets_usuario ON tickets (usuario, estado);
`;

export function abrir(ruta = path.join(config.datos, "bot.db")) {
  if (ruta !== ":memory:") fs.mkdirSync(path.dirname(ruta), { recursive: true });
  base = new DatabaseSync(ruta);
  base.exec("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;");
  base.exec(ESQUEMA);
  return base;
}

export function db() {
  if (!base) abrir();
  return base;
}

export function uno(sql, ...p) {
  return db().prepare(sql).get(...p);
}

export function todos(sql, ...p) {
  return db().prepare(sql).all(...p);
}

export function ejecutar(sql, ...p) {
  return db().prepare(sql).run(...p);
}

export function ajuste(clave, defecto = null) {
  const fila = uno("SELECT valor FROM ajustes WHERE clave = ?", clave);
  if (!fila) return defecto;
  try {
    return JSON.parse(fila.valor);
  } catch {
    return defecto;
  }
}

export function guardarAjuste(clave, valor) {
  ejecutar(
    "INSERT INTO ajustes (clave, valor) VALUES (?, ?) ON CONFLICT(clave) DO UPDATE SET valor = excluded.valor",
    clave,
    JSON.stringify(valor),
  );
}

export function canal(clave) {
  return ajuste("canales", {})[clave] ?? null;
}

export function rol(clave) {
  return ajuste("roles", {})[clave] ?? null;
}

export function ahora() {
  return Date.now();
}
