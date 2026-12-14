import {
  ActionRowBuilder,
  ButtonBuilder,
  ButtonStyle,
  EmbedBuilder,
  LabelBuilder,
  MessageFlags,
  ModalBuilder,
  PermissionFlagsBits,
  StringSelectMenuBuilder,
  TextInputBuilder,
  TextInputStyle,
} from "discord.js";
import { MARCA, config } from "./config.js";
import { rol } from "./db.js";

export const EFIMERO = MessageFlags.Ephemeral;

export function tarjeta({ titulo, texto, color = MARCA.verde, campos = [], pie, imagen, miniatura } = {}) {
  const e = new EmbedBuilder().setColor(color);
  if (titulo) e.setTitle(recortar(titulo, 256));
  if (texto) e.setDescription(recortar(texto, 4096));
  for (const c of campos.slice(0, 25)) {
    e.addFields({ name: recortar(c.nombre, 256), value: recortar(c.valor || "—", 1024), inline: Boolean(c.enLinea) });
  }
  e.setFooter({ text: pie ?? `${MARCA.nombre} · el lenguaje que habla tu idioma` });
  if (imagen) e.setImage(imagen);
  if (miniatura) e.setThumbnail(miniatura);
  return e;
}

export function exito(texto, titulo = "Hecho") {
  return tarjeta({ titulo: `✅ ${titulo}`, texto, color: MARCA.verde });
}

export function fallo(texto, titulo = "No se pudo") {
  return tarjeta({ titulo: `⛔ ${titulo}`, texto, color: MARCA.rojo });
}

export function recortar(texto, maximo) {
  const t = String(texto ?? "");
  return t.length <= maximo ? t : `${t.slice(0, maximo - 1)}…`;
}

export function bloqueCodigo(texto, lenguaje = "", maximo = 1000) {
  const limpio = String(texto ?? "").replaceAll("```", "`​``");
  const espacio = maximo - lenguaje.length - 8;
  const cuerpo = limpio.length > espacio ? `${limpio.slice(0, espacio - 2)}\n…` : limpio;
  return `\`\`\`${lenguaje}\n${cuerpo || " "}\n\`\`\``;
}

export function boton(id, etiqueta, estilo = ButtonStyle.Secondary, emoji) {
  const b = new ButtonBuilder().setCustomId(id).setLabel(etiqueta).setStyle(estilo);
  if (emoji) b.setEmoji(emoji);
  return b;
}

export function enlace(url, etiqueta, emoji) {
  const b = new ButtonBuilder().setURL(url).setLabel(etiqueta).setStyle(ButtonStyle.Link);
  if (emoji) b.setEmoji(emoji);
  return b;
}

export function filas(componentes, porFila = 5) {
  const resultado = [];
  for (let i = 0; i < componentes.length; i += porFila) {
    resultado.push(new ActionRowBuilder().addComponents(...componentes.slice(i, i + porFila)));
  }
  return resultado.slice(0, 5);
}

export function fila(...componentes) {
  return new ActionRowBuilder().addComponents(...componentes);
}

export function menu(id, marcador, opciones, { minimo = 1, maximo = 1 } = {}) {
  const m = new StringSelectMenuBuilder()
    .setCustomId(id)
    .setPlaceholder(marcador)
    .setMinValues(minimo)
    .setMaxValues(Math.min(maximo, opciones.length));
  m.addOptions(
    opciones.slice(0, 25).map((o) => {
      const opcion = { label: recortar(o.etiqueta, 100), value: o.valor };
      if (o.descripcion) opcion.description = recortar(o.descripcion, 100);
      if (o.emoji) opcion.emoji = o.emoji;
      if (o.defecto) opcion.default = true;
      return opcion;
    }),
  );
  return m;
}

export function campoTexto(id, etiqueta, { largo = false, requerido = true, valor, marcador, minimo, maximo, descripcion } = {}) {
  const entrada = new TextInputBuilder()
    .setCustomId(id)
    .setStyle(largo ? TextInputStyle.Paragraph : TextInputStyle.Short)
    .setRequired(requerido);
  if (valor) entrada.setValue(recortar(valor, maximo ?? 4000));
  if (marcador) entrada.setPlaceholder(recortar(marcador, 100));
  if (minimo) entrada.setMinLength(minimo);
  if (maximo) entrada.setMaxLength(maximo);
  const etiquetaCampo = new LabelBuilder().setLabel(recortar(etiqueta, 45)).setTextInputComponent(entrada);
  if (descripcion) etiquetaCampo.setDescription(recortar(descripcion, 100));
  return etiquetaCampo;
}

export function campoMenu(id, etiqueta, opciones, { minimo = 1, maximo = 1, descripcion, requerido = true } = {}) {
  const m = menu(id, etiqueta, opciones, { minimo, maximo });
  m.setRequired(requerido);
  const etiquetaCampo = new LabelBuilder().setLabel(recortar(etiqueta, 45)).setStringSelectMenuComponent(m);
  if (descripcion) etiquetaCampo.setDescription(recortar(descripcion, 100));
  return etiquetaCampo;
}

export function formulario(id, titulo, campos) {
  return new ModalBuilder()
    .setCustomId(id)
    .setTitle(recortar(titulo, 45))
    .addLabelComponents(...campos.slice(0, 5));
}

export function valorTexto(interaccion, id) {
  try {
    return interaccion.fields.getTextInputValue(id)?.trim() ?? "";
  } catch {
    return "";
  }
}

export function valoresMenu(interaccion, id) {
  try {
    return [...interaccion.fields.getStringSelectValues(id)];
  } catch {
    return [];
  }
}

export function esPropietario(miembro) {
  if (!miembro) return false;
  if (config.propietario && miembro.id === config.propietario) return true;
  return miembro.guild?.ownerId === miembro.id;
}

export function esAdmin(miembro) {
  if (!miembro) return false;
  if (esPropietario(miembro)) return true;
  if (miembro.permissions?.has(PermissionFlagsBits.Administrator)) return true;
  return tieneRol(miembro, "admin");
}

export function esStaff(miembro) {
  if (!miembro) return false;
  return esAdmin(miembro) || tieneRol(miembro, "moderador") || miembro.permissions?.has(PermissionFlagsBits.ManageMessages);
}

export function esCore(miembro) {
  return esAdmin(miembro) || tieneRol(miembro, "core");
}

export function tieneRol(miembro, clave) {
  const id = rol(clave);
  return Boolean(id && miembro?.roles?.cache?.has(id));
}

export function partes(customId) {
  return customId.split(":");
}

export async function responder(interaccion, contenido) {
  const datos = typeof contenido === "string" ? { content: contenido } : contenido;
  if (datos.flags === undefined && datos.efimero !== false) datos.flags = EFIMERO;
  delete datos.efimero;
  if (interaccion.deferred || interaccion.replied) {
    return interaccion.followUp(datos);
  }
  return interaccion.reply(datos);
}

export async function negar(interaccion, texto) {
  return responder(interaccion, { embeds: [fallo(texto, "Sin permiso")] });
}

export function marcaTiempo(ms, estilo = "R") {
  return `<t:${Math.floor(ms / 1000)}:${estilo}>`;
}

export function barra(valor, total, ancho = 12) {
  const llenos = total > 0 ? Math.round((valor / total) * ancho) : 0;
  return "▰".repeat(llenos) + "▱".repeat(ancho - llenos);
}

export function duracion(ms) {
  const s = Math.floor(ms / 1000);
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  return [d && `${d} d`, h && `${h} h`, `${m} min`].filter(Boolean).join(" ");
}

export function pausa(ms) {
  return new Promise((r) => setTimeout(r, ms));
}

export const Estilo = ButtonStyle;
