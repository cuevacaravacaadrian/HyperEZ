import { PermissionFlagsBits as P } from "discord.js";
import { MARCA } from "../config.js";
import { ahora, ajuste, ejecutar, guardarAjuste, rol, todos } from "../db.js";
import {
  EFIMERO,
  Estilo,
  boton,
  campoMenu,
  campoTexto,
  esStaff,
  fallo,
  fila,
  formulario,
  marcaTiempo,
  partes,
  recortar,
  responder,
  tarjeta,
  valorTexto,
  valoresMenu,
} from "../util.js";
import { registrar } from "./registro.js";

export const DOMINIOS_POR_DEFECTO = [
  "github.com",
  "githubusercontent.com",
  "github.io",
  "gist.github.com",
  "discord.com",
  "llvm.org",
  "rust-lang.org",
  "docs.rs",
  "crates.io",
  "wikipedia.org",
  "stackoverflow.com",
  "developer.mozilla.org",
  "youtube.com",
  "youtu.be",
  "marketplace.visualstudio.com",
  "open-vsx.org",
];

const URL = /\bhttps?:\/\/([^\s/$.?#][^\s/]*)/gi;
const SIN_PROTOCOLO = /\b((?:[a-z0-9-]+\.)+(?:com|net|org|gg|xyz|ru|ly|link|site|online|click|tk|ml|ga|cf|gq|shop|store|live|biz))\b/gi;
const INVITACION = /(discord\.gg|discord(?:app)?\.com\/invite|dsc\.gg)\/[a-z0-9-]+/i;
const rafagas = new Map();

export function ajustesFiltro() {
  return ajuste("filtro", { enlaces: true, dominios: DOMINIOS_POR_DEFECTO, rafaga: true });
}

export function dominioPermitido(host, dominios) {
  const h = host.toLowerCase().replace(/^www\./, "").split(":")[0];
  return dominios.some((d) => h === d || h.endsWith(`.${d}`));
}

export function enlacesProhibidos(textoOriginal, dominios) {
  const texto = textoOriginal.replace(/```[\s\S]*?```/g, " ").replace(/`[^`\n]*`/g, " ");
  const malos = [];
  for (const m of texto.matchAll(URL)) if (!dominioPermitido(m[1], dominios)) malos.push(m[1]);
  for (const m of texto.matchAll(SIN_PROTOCOLO)) if (!dominioPermitido(m[1], dominios)) malos.push(m[1]);
  return [...new Set(malos)];
}

async function castigar(mensaje, motivo, { silencio = 0 } = {}) {
  await mensaje.delete().catch(() => {});
  if (silencio && mensaje.member?.moderatable) await mensaje.member.timeout(silencio, motivo).catch(() => {});
  const aviso = await mensaje.channel
    .send({ content: `<@${mensaje.author.id}>`, embeds: [tarjeta({ texto: `🛡️ ${motivo}`, color: MARCA.rojo })], allowedMentions: { users: [mensaje.author.id] } })
    .catch(() => null);
  if (aviso) setTimeout(() => aviso.delete().catch(() => {}), 8000);
  await registrar(mensaje.guild, {
    titulo: "🛡️ Filtro automático",
    texto: `<@${mensaje.author.id}> en <#${mensaje.channelId}>\n**${motivo}**${silencio ? `\nSilenciado ${Math.round(silencio / 60000)} min` : ""}\n\n${recortar(mensaje.content, 1500)}`,
    color: MARCA.rojo,
    clave: "moderacion",
  });
}

export async function filtrar(mensaje) {
  if (!mensaje.guild || mensaje.author.bot || !mensaje.member) return false;
  if (esStaff(mensaje.member)) return false;
  const f = ajustesFiltro();
  if (INVITACION.test(mensaje.content)) {
    await castigar(mensaje, "No se permiten invitaciones a otros servidores.");
    return true;
  }
  if (f.enlaces) {
    const malos = enlacesProhibidos(mensaje.content, f.dominios);
    if (malos.length) {
      await castigar(mensaje, `Ese enlace no está permitido (${malos.slice(0, 3).join(", ")}). Si es útil, pide al staff que lo añada.`);
      return true;
    }
  }
  if (mensaje.mentions.users.size + mensaje.mentions.roles.size > 5) {
    await castigar(mensaje, "Demasiadas menciones en un mensaje.", { silencio: 10 * 60000 });
    return true;
  }
  if (f.rafaga) {
    const ahoraMs = Date.now();
    const lista = (rafagas.get(mensaje.author.id) ?? []).filter((t) => ahoraMs - t < 8000);
    lista.push(ahoraMs);
    rafagas.set(mensaje.author.id, lista);
    if (lista.length > 6) {
      rafagas.delete(mensaje.author.id);
      await castigar(mensaje, "Vas demasiado rápido: tómate un respiro.", { silencio: 5 * 60000 });
      return true;
    }
  }
  return false;
}

export function limpiarRafagas() {
  const limite = Date.now() - 60000;
  for (const [u, l] of rafagas) if (!l.some((t) => t > limite)) rafagas.delete(u);
}

const DURACIONES = [
  { valor: "600000", etiqueta: "10 minutos", emoji: "⏱️" },
  { valor: "3600000", etiqueta: "1 hora", emoji: "🕐" },
  { valor: "21600000", etiqueta: "6 horas", emoji: "🕕" },
  { valor: "86400000", etiqueta: "1 día", emoji: "📅" },
  { valor: "604800000", etiqueta: "1 semana", emoji: "🗓️" },
];

export function panelModeracion() {
  const f = ajustesFiltro();
  return {
    embeds: [
      tarjeta({
        titulo: "🛡️ Moderación",
        texto: [
          "**Acciones sobre un usuario**: avisar, silenciar, expulsar, banear o ver su historial.",
          "**Canal actual**: limpiar mensajes, bloquear o modo lento.",
          "",
          `Filtro de enlaces: ${f.enlaces ? "🟢 activo" : "🔴 apagado"} · ${f.dominios.length} dominios permitidos`,
          `Anti-ráfagas: ${f.rafaga ? "🟢 activo" : "🔴 apagado"}`,
        ].join("\n"),
        color: MARCA.rojo,
      }),
    ],
    components: [
      fila(
        boton("mod:accion:aviso", "Avisar", Estilo.Secondary, "⚠️"),
        boton("mod:accion:silencio", "Silenciar", Estilo.Secondary, "🔇"),
        boton("mod:accion:expulsar", "Expulsar", Estilo.Danger, "👢"),
        boton("mod:accion:banear", "Banear", Estilo.Danger, "🔨"),
        boton("mod:accion:historial", "Historial", Estilo.Secondary, "📋"),
      ),
      fila(
        boton("mod:limpiar", "Limpiar mensajes", Estilo.Secondary, "🧹"),
        boton("mod:bloquear", "Bloquear/desbloquear canal", Estilo.Secondary, "🔒"),
        boton("mod:lento", "Modo lento", Estilo.Secondary, "🐢"),
      ),
      fila(
        boton("mod:filtro", f.enlaces ? "Apagar filtro de enlaces" : "Encender filtro de enlaces", Estilo.Secondary, "🔗"),
        boton("mod:dominios", "Dominios permitidos", Estilo.Secondary, "🌐"),
        boton("mod:rafaga", f.rafaga ? "Apagar anti-ráfagas" : "Encender anti-ráfagas", Estilo.Secondary, "🌪️"),
      ),
    ],
  };
}

function idDe(texto) {
  return String(texto ?? "").replace(/[^0-9]/g, "");
}

async function accion(interaccion, tipo, usuarioId, motivo, duracion) {
  const guild = interaccion.guild;
  const miembro = await guild.members.fetch(usuarioId).catch(() => null);
  if (tipo !== "banear" && !miembro) return fallo("No encuentro a ese usuario en el servidor.");
  if (miembro && miembro.roles.highest.position >= interaccion.member.roles.highest.position && guild.ownerId !== interaccion.user.id) {
    return fallo("No puedes moderar a alguien con un rol igual o superior al tuyo.");
  }
  const texto = motivo || "Sin motivo";
  const avisarDm = (titulo) =>
    miembro?.send({ embeds: [tarjeta({ titulo, texto: `Servidor de HyperEZ\nMotivo: ${texto}`, color: MARCA.rojo })] }).catch(() => {});
  switch (tipo) {
    case "aviso": {
      ejecutar("INSERT INTO avisos (usuario, moderador, motivo, fecha) VALUES (?, ?, ?, ?)", usuarioId, interaccion.user.id, texto, ahora());
      const total = todos("SELECT id FROM avisos WHERE usuario = ?", usuarioId).length;
      await avisarDm(`⚠️ Has recibido un aviso (${total})`);
      if (total >= 3 && miembro?.moderatable) await miembro.timeout(86400000, "3 avisos").catch(() => {});
      break;
    }
    case "silencio":
      if (!miembro.moderatable) return fallo("No puedo silenciar a ese usuario.");
      await miembro.timeout(Number(duracion), texto);
      await avisarDm("🔇 Te han silenciado");
      break;
    case "expulsar":
      if (!miembro.kickable) return fallo("No puedo expulsar a ese usuario.");
      await avisarDm("👢 Te han expulsado");
      await miembro.kick(texto);
      break;
    case "banear":
      await avisarDm("🔨 Te han baneado");
      await guild.members.ban(usuarioId, { reason: texto, deleteMessageSeconds: 86400 });
      break;
    default:
      return fallo("Acción desconocida.");
  }
  const nombres = { aviso: "⚠️ Aviso", silencio: "🔇 Silencio", expulsar: "👢 Expulsión", banear: "🔨 Baneo" };
  await registrar(guild, {
    titulo: nombres[tipo],
    texto: `<@${usuarioId}> · por <@${interaccion.user.id}>\nMotivo: ${texto}${duracion ? `\nDuración: ${DURACIONES.find((d) => d.valor === duracion)?.etiqueta}` : ""}`,
    color: MARCA.rojo,
    clave: "moderacion",
  });
  return tarjeta({ titulo: `${nombres[tipo]} aplicado`, texto: `<@${usuarioId}> · ${texto}`, color: MARCA.verde });
}

function historial(usuarioId) {
  const lista = todos("SELECT * FROM avisos WHERE usuario = ? ORDER BY fecha DESC LIMIT 15", usuarioId);
  return tarjeta({
    titulo: "📋 Historial",
    texto: lista.length ? lista.map((a) => `**#${a.id}** · ${marcaTiempo(a.fecha)} · por <@${a.moderador}>\n${recortar(a.motivo, 200)}`).join("\n\n") : `<@${usuarioId}> no tiene avisos.`,
  });
}

export async function botones(interaccion) {
  if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el staff puede moderar.")] });
  const [, accionBoton, arg] = partes(interaccion.customId);
  switch (accionBoton) {
    case "accion": {
      const campos = [campoTexto("usuario", "ID o @mención del usuario", { maximo: 40 })];
      if (arg === "silencio") campos.push(campoMenu("duracion", "Duración", DURACIONES));
      if (arg !== "historial") campos.push(campoTexto("motivo", "Motivo", { largo: true, requerido: arg !== "aviso", maximo: 500 }));
      const titulos = { aviso: "Avisar", silencio: "Silenciar", expulsar: "Expulsar", banear: "Banear", historial: "Ver historial" };
      return interaccion.showModal(formulario(`mod:hacer:${arg}`, titulos[arg] ?? "Moderar", campos));
    }
    case "limpiar":
      return interaccion.showModal(formulario("mod:limpiarn", "Limpiar mensajes del canal", [campoTexto("cantidad", "¿Cuántos mensajes? (1-100)", { maximo: 3 })]));
    case "bloquear": {
      const c = interaccion.channel;
      const verificado = rol("verificado");
      if (!verificado || !c?.permissionOverwrites) return responder(interaccion, { embeds: [fallo("No puedo bloquear este canal.")] });
      const bloqueado = c.permissionOverwrites.cache.get(verificado)?.deny?.has(P.SendMessages);
      await c.permissionOverwrites.edit(verificado, { SendMessages: bloqueado ? null : false });
      await c.send({ embeds: [tarjeta({ texto: bloqueado ? "🔓 Canal abierto de nuevo." : "🔒 Canal bloqueado temporalmente por el staff.", color: MARCA.amarillo })] }).catch(() => {});
      return responder(interaccion, { embeds: [tarjeta({ texto: bloqueado ? "Canal desbloqueado." : "Canal bloqueado." })] });
    }
    case "lento":
      return interaccion.showModal(
        formulario("mod:lentos", "Modo lento del canal", [
          campoMenu("segundos", "Espera entre mensajes", [
            { valor: "0", etiqueta: "Sin modo lento" },
            { valor: "5", etiqueta: "5 segundos" },
            { valor: "15", etiqueta: "15 segundos" },
            { valor: "60", etiqueta: "1 minuto" },
            { valor: "300", etiqueta: "5 minutos" },
          ]),
        ]),
      );
    case "filtro": {
      const f = ajustesFiltro();
      guardarAjuste("filtro", { ...f, enlaces: !f.enlaces });
      return interaccion.update(panelModeracion());
    }
    case "rafaga": {
      const f = ajustesFiltro();
      guardarAjuste("filtro", { ...f, rafaga: !f.rafaga });
      return interaccion.update(panelModeracion());
    }
    case "dominios":
      return interaccion.showModal(
        formulario("mod:dominiosguardar", "Dominios permitidos", [
          campoTexto("dominios", "Uno por línea", { largo: true, valor: ajustesFiltro().dominios.join("\n"), maximo: 3000 }),
        ]),
      );
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function modales(interaccion) {
  if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Sin permiso.")] });
  const [, accionModal, arg] = partes(interaccion.customId);
  switch (accionModal) {
    case "hacer": {
      const id = idDe(valorTexto(interaccion, "usuario"));
      if (!id) return responder(interaccion, { embeds: [fallo("Escribe un ID o una mención válida.")] });
      if (arg === "historial") return responder(interaccion, { embeds: [historial(id)] });
      await interaccion.deferReply({ flags: EFIMERO });
      const r = await accion(interaccion, arg, id, valorTexto(interaccion, "motivo"), valoresMenu(interaccion, "duracion")[0]).catch((e) => fallo(e.message));
      return interaccion.editReply({ embeds: [r] });
    }
    case "limpiarn": {
      const n = Math.min(100, Math.max(1, Number.parseInt(valorTexto(interaccion, "cantidad"), 10) || 0));
      await interaccion.deferReply({ flags: EFIMERO });
      const borrados = await interaccion.channel.bulkDelete(n, true).catch(() => null);
      await registrar(interaccion.guild, { titulo: "🧹 Limpieza", texto: `${borrados?.size ?? 0} mensajes en <#${interaccion.channelId}> · por <@${interaccion.user.id}>`, clave: "moderacion" });
      return interaccion.editReply({ embeds: [tarjeta({ texto: `🧹 ${borrados?.size ?? 0} mensajes borrados (los de más de 14 días no se pueden borrar en bloque).` })] });
    }
    case "lentos": {
      const s = Number(valoresMenu(interaccion, "segundos")[0] ?? 0);
      await interaccion.channel.setRateLimitPerUser(s).catch(() => {});
      return responder(interaccion, { embeds: [tarjeta({ texto: s ? `🐢 Modo lento: ${s} s.` : "Modo lento desactivado." })] });
    }
    case "dominiosguardar": {
      const dominios = valorTexto(interaccion, "dominios")
        .split(/\s+/)
        .map((d) => d.toLowerCase().replace(/^https?:\/\//, "").replace(/\/.*$/, "").replace(/^www\./, ""))
        .filter((d) => /^[a-z0-9.-]+\.[a-z]{2,}$/.test(d));
      guardarAjuste("filtro", { ...ajustesFiltro(), dominios: [...new Set(dominios)] });
      return responder(interaccion, { embeds: [tarjeta({ titulo: "🌐 Dominios guardados", texto: dominios.join(", ") || "Ninguno" })] });
    }
    default:
      return responder(interaccion, { embeds: [fallo("Formulario desconocido.")] });
  }
}
