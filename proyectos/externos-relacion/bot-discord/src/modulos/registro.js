import { MARCA } from "../config.js";
import { canal } from "../db.js";
import { recortar, tarjeta } from "../util.js";

export async function registrar(guild, { titulo, texto, color = MARCA.gris, campos = [], clave = "registro", archivos = [] }) {
  const destino = guild?.channels?.cache?.get(canal(clave));
  if (!destino) return null;
  return destino
    .send({ embeds: [tarjeta({ titulo, texto, color, campos, pie: new Date().toLocaleString("es-ES") })], files: archivos, allowedMentions: { parse: [] } })
    .catch(() => null);
}

export async function alEntrar(miembro) {
  const dias = Math.floor((Date.now() - miembro.user.createdTimestamp) / 86400000);
  await registrar(miembro.guild, {
    titulo: "📥 Entra un miembro",
    texto: `<@${miembro.id}> · ${miembro.user.tag}\nCuenta creada hace ${dias} días${dias < 3 ? " ⚠️" : ""}\nMiembros: ${miembro.guild.memberCount}`,
    color: MARCA.azul,
  });
}

export async function alSalir(miembro) {
  await registrar(miembro.guild, {
    titulo: "📤 Sale un miembro",
    texto: `${miembro.user?.tag ?? miembro.id} · <@${miembro.id}>\nMiembros: ${miembro.guild.memberCount}`,
    color: MARCA.gris,
  });
}

export async function alBorrar(mensaje) {
  if (!mensaje.guild || mensaje.author?.bot || !mensaje.content) return;
  if (mensaje.channelId === canal("registro")) return;
  await registrar(mensaje.guild, {
    titulo: "🗑️ Mensaje borrado",
    texto: `De <@${mensaje.author?.id}> en <#${mensaje.channelId}>\n\n${recortar(mensaje.content, 3500)}`,
    color: MARCA.rojo,
  });
}

export async function alEditar(antes, despues) {
  if (!despues.guild || despues.author?.bot || antes.content === despues.content || !antes.content) return;
  await registrar(despues.guild, {
    titulo: "✏️ Mensaje editado",
    texto: `De <@${despues.author?.id}> en <#${despues.channelId}> · [ir al mensaje](${despues.url})`,
    color: MARCA.amarillo,
    campos: [
      { nombre: "Antes", valor: recortar(antes.content, 1000) },
      { nombre: "Después", valor: recortar(despues.content, 1000) },
    ],
  });
}
