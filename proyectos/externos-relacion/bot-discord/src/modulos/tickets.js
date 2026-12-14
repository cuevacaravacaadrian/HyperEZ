import { AttachmentBuilder, ChannelType, OverwriteType, PermissionFlagsBits as P } from "discord.js";
import { MARCA } from "../config.js";
import { ahora, canal, ejecutar, rol, todos, uno } from "../db.js";
import {
  EFIMERO,
  Estilo,
  boton,
  campoTexto,
  esCore,
  esStaff,
  fallo,
  fila,
  formulario,
  marcaTiempo,
  menu,
  partes,
  recortar,
  responder,
  tarjeta,
  valorTexto,
} from "../util.js";
import { registrar } from "./registro.js";

export const TIPOS = [
  { valor: "ayuda", etiqueta: "Ayuda con mi código", emoji: "🧑‍💻", descripcion: "Una duda que prefieres tratar en privado" },
  { valor: "bug", etiqueta: "Reportar un error grave", emoji: "🐛", descripcion: "Fallos del compilador o del instalador" },
  { valor: "seguridad", etiqueta: "Vulnerabilidad de seguridad", emoji: "🔐", descripcion: "Solo la ve el Core Team" },
  { valor: "colaboracion", etiqueta: "Colaboración o prensa", emoji: "🤝", descripcion: "Proyectos, empresas, medios, educación" },
  { valor: "moderacion", etiqueta: "Reportar a un usuario", emoji: "🚨", descripcion: "Comportamiento que rompe las normas" },
  { valor: "otro", etiqueta: "Otra cosa", emoji: "💬", descripcion: "Cualquier otra consulta" },
];

export function panelTickets() {
  return {
    embeds: [
      tarjeta({
        titulo: "🎫 Hablar con el equipo de HyperEZ",
        texto: [
          "Abre un **ticket privado**: se creará un canal que solo veréis tú y el equipo.",
          "",
          ...TIPOS.map((t) => `${t.emoji} **${t.etiqueta}**: ${t.descripcion}`),
          "",
          "Para dudas normales usa mejor el foro de ayuda: así la respuesta sirve a más gente.",
        ].join("\n"),
        color: MARCA.azul,
      }),
    ],
    components: [fila(menu("tk:tipo", "¿Sobre qué quieres hablar?", TIPOS))],
  };
}

function nombreCanal(id, usuario) {
  const limpio = usuario.toLowerCase().replace(/[^a-z0-9]+/g, "").slice(0, 16) || "usuario";
  return `🎫・${String(id).padStart(4, "0")}-${limpio}`;
}

export async function abrirTicket(interaccion, tipo, asunto, detalle) {
  const guild = interaccion.guild;
  const usuario = interaccion.user;
  const abiertos = uno("SELECT COUNT(*) AS n FROM tickets WHERE usuario = ? AND estado = 'abierto'", usuario.id).n;
  if (abiertos >= 2) return { error: "Ya tienes 2 tickets abiertos. Ciérralos antes de abrir otro." };
  const info = TIPOS.find((t) => t.valor === tipo) ?? TIPOS.at(-1);
  const r = ejecutar("INSERT INTO tickets (usuario, tipo, asunto, abierto) VALUES (?, ?, ?, ?)", usuario.id, tipo, asunto, ahora());
  const id = Number(r.lastInsertRowid);
  const equipo = tipo === "seguridad" ? ["creador", "admin", "core"] : ["creador", "admin", "moderador"];
  const permisos = [
    { id: guild.roles.everyone.id, deny: [P.ViewChannel], type: OverwriteType.Role },
    { id: usuario.id, allow: [P.ViewChannel, P.SendMessages, P.ReadMessageHistory, P.AttachFiles, P.EmbedLinks], type: OverwriteType.Member },
    { id: guild.members.me.id, allow: [P.ViewChannel, P.SendMessages, P.ReadMessageHistory, P.ManageChannels, P.ManageMessages, P.EmbedLinks, P.AttachFiles], type: OverwriteType.Member },
    ...equipo.map((c) => rol(c)).filter(Boolean).map((rid) => ({ id: rid, allow: [P.ViewChannel, P.SendMessages, P.ReadMessageHistory, P.AttachFiles, P.EmbedLinks, P.ManageMessages], type: OverwriteType.Role })),
  ];
  const nuevo = await guild.channels.create({
    name: nombreCanal(id, usuario.username),
    type: ChannelType.GuildText,
    parent: canal("cat_tickets") ?? undefined,
    topic: `Ticket #${id} · ${info.etiqueta} · ${usuario.tag}`,
    permissionOverwrites: permisos,
    reason: `Ticket #${id}`,
  });
  ejecutar("UPDATE tickets SET canal = ? WHERE id = ?", nuevo.id, id);
  const menciones = equipo.filter((c) => c !== "creador" || tipo === "seguridad").map((c) => rol(c)).filter(Boolean);
  await nuevo.send({
    content: `<@${usuario.id}> ${menciones.map((m) => `<@&${m}>`).join(" ")}`,
    embeds: [
      tarjeta({
        titulo: `${info.emoji} Ticket #${id} · ${info.etiqueta}`,
        texto: `**${recortar(asunto, 200)}**\n\n${recortar(detalle, 3500) || "—"}`,
        color: tipo === "seguridad" ? MARCA.rojo : MARCA.azul,
        campos: [
          { nombre: "Abierto por", valor: `<@${usuario.id}>`, enLinea: true },
          { nombre: "Abierto", valor: marcaTiempo(Date.now()), enLinea: true },
        ],
        pie: "El equipo te responderá aquí. Pulsa 🔒 cuando esté resuelto.",
      }),
    ],
    components: [
      fila(
        boton(`tk:reclamar:${id}`, "Me encargo", Estilo.Primary, "🙋"),
        boton(`tk:cerrar:${id}`, "Cerrar", Estilo.Danger, "🔒"),
        boton(`tk:anadir:${id}`, "Añadir a alguien", Estilo.Secondary, "➕"),
      ),
    ],
    allowedMentions: { users: [usuario.id], roles: menciones },
  });
  await registrar(guild, { titulo: "🎫 Ticket abierto", texto: `#${id} · ${info.etiqueta} · <@${usuario.id}> · <#${nuevo.id}>`, color: MARCA.azul, clave: "registro_tickets" });
  return { canal: nuevo, id };
}

async function transcripcion(canalTicket) {
  const mensajes = [];
  let antes;
  for (let i = 0; i < 10; i++) {
    const lote = await canalTicket.messages.fetch({ limit: 100, before: antes }).catch(() => null);
    if (!lote?.size) break;
    mensajes.push(...lote.values());
    antes = lote.last().id;
  }
  return mensajes
    .reverse()
    .map((m) => {
      const extras = [...m.embeds.map((e) => `[embed] ${e.title ?? ""} ${e.description ?? ""}`), ...m.attachments.map((a) => `[archivo] ${a.url}`)];
      return `[${new Date(m.createdTimestamp).toLocaleString("es-ES")}] ${m.author.tag}: ${m.content}${extras.length ? `\n  ${extras.join("\n  ")}` : ""}`;
    })
    .join("\n");
}

async function cerrar(interaccion, ticket, motivo) {
  const canalTicket = interaccion.guild.channels.cache.get(ticket.canal);
  ejecutar("UPDATE tickets SET estado = 'cerrado', cerrado = ? WHERE id = ?", ahora(), ticket.id);
  const texto = canalTicket ? await transcripcion(canalTicket) : "";
  const archivo = new AttachmentBuilder(Buffer.from(texto || "(vacío)", "utf8"), { name: `ticket-${ticket.id}.txt` });
  await registrar(interaccion.guild, {
    titulo: `🔒 Ticket #${ticket.id} cerrado`,
    texto: `Abierto por <@${ticket.usuario}> · cerrado por <@${interaccion.user.id}>\nMotivo: ${motivo || "resuelto"}`,
    color: MARCA.gris,
    clave: "registro_tickets",
    archivos: [archivo],
  });
  const autor = await interaccion.client.users.fetch(ticket.usuario).catch(() => null);
  await autor
    ?.send({
      embeds: [tarjeta({ titulo: `🔒 Tu ticket #${ticket.id} en HyperEZ se ha cerrado`, texto: `Motivo: ${motivo || "resuelto"}\n\nTe dejamos la conversación por si la necesitas.` })],
      files: [new AttachmentBuilder(Buffer.from(texto || "(vacío)", "utf8"), { name: `ticket-${ticket.id}.txt` })],
    })
    .catch(() => {});
  if (canalTicket) {
    await canalTicket.send({ embeds: [tarjeta({ titulo: "🔒 Ticket cerrado", texto: "Este canal se borrará en 10 segundos.", color: MARCA.gris })] }).catch(() => {});
    setTimeout(() => canalTicket.delete(`Ticket #${ticket.id} cerrado`).catch(() => {}), 10000);
  }
}

function puedeGestionar(interaccion, ticket) {
  if (ticket.tipo === "seguridad") return esCore(interaccion.member);
  return esStaff(interaccion.member);
}

export async function botones(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  const ticket = arg ? uno("SELECT * FROM tickets WHERE id = ?", Number(arg)) : null;
  if (arg && !ticket) return responder(interaccion, { embeds: [fallo("Ticket no encontrado.")] });
  switch (accion) {
    case "reclamar":
      if (!puedeGestionar(interaccion, ticket)) return responder(interaccion, { embeds: [fallo("Solo el equipo puede encargarse de tickets.")] });
      ejecutar("UPDATE tickets SET reclamado = ? WHERE id = ?", interaccion.user.id, ticket.id);
      return interaccion.reply({ embeds: [tarjeta({ texto: `🙋 <@${interaccion.user.id}> se encarga de este ticket.`, color: MARCA.azul })], allowedMentions: { parse: [] } });
    case "cerrar":
      if (ticket.estado !== "abierto") return responder(interaccion, { embeds: [fallo("Este ticket ya está cerrado.")] });
      if (ticket.usuario !== interaccion.user.id && !puedeGestionar(interaccion, ticket)) return responder(interaccion, { embeds: [fallo("No puedes cerrar este ticket.")] });
      return interaccion.showModal(formulario(`tk:cerrarmotivo:${ticket.id}`, `Cerrar ticket #${ticket.id}`, [campoTexto("motivo", "Motivo (opcional)", { requerido: false, maximo: 300, marcador: "Resuelto" })]));
    case "anadir":
      if (!puedeGestionar(interaccion, ticket)) return responder(interaccion, { embeds: [fallo("Solo el equipo puede añadir personas.")] });
      return interaccion.showModal(formulario(`tk:anadirid:${ticket.id}`, "Añadir al ticket", [campoTexto("usuario", "ID o @mención del usuario", { maximo: 40 })]));
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function menus(interaccion) {
  const tipo = interaccion.values[0];
  const info = TIPOS.find((t) => t.valor === tipo);
  return interaccion.showModal(
    formulario(`tk:abrir:${tipo}`, `${info?.etiqueta ?? "Ticket"}`, [
      campoTexto("asunto", "Asunto", { maximo: 100, marcador: "Resumen en una frase" }),
      campoTexto("detalle", "Cuéntanos más", {
        largo: true,
        maximo: 2000,
        marcador: tipo === "bug" ? "Versión (hez version), sistema, código y qué esperabas" : "Todo lo que nos ayude a entenderlo",
      }),
    ]),
  );
}

export async function modales(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  if (accion === "abrir") {
    await interaccion.deferReply({ flags: EFIMERO });
    try {
      const r = await abrirTicket(interaccion, arg, valorTexto(interaccion, "asunto"), valorTexto(interaccion, "detalle"));
      if (r.error) return interaccion.editReply({ embeds: [fallo(r.error)] });
      return interaccion.editReply({ embeds: [tarjeta({ titulo: "🎫 Ticket abierto", texto: `Te esperamos en <#${r.canal.id}>.` })] });
    } catch (e) {
      return interaccion.editReply({ embeds: [fallo(`No he podido abrir el ticket: ${e.message}`)] });
    }
  }
  const ticket = uno("SELECT * FROM tickets WHERE id = ?", Number(arg));
  if (!ticket) return responder(interaccion, { embeds: [fallo("Ticket no encontrado.")] });
  if (accion === "cerrarmotivo") {
    await interaccion.reply({ embeds: [tarjeta({ texto: "🔒 Cerrando el ticket…", color: MARCA.gris })] });
    return cerrar(interaccion, ticket, valorTexto(interaccion, "motivo"));
  }
  if (accion === "anadirid") {
    const id = valorTexto(interaccion, "usuario").replace(/[^0-9]/g, "");
    const miembro = await interaccion.guild.members.fetch(id).catch(() => null);
    if (!miembro) return responder(interaccion, { embeds: [fallo("No encuentro a ese usuario en el servidor.")] });
    const canalTicket = interaccion.guild.channels.cache.get(ticket.canal);
    await canalTicket?.permissionOverwrites.edit(miembro.id, { ViewChannel: true, SendMessages: true, ReadMessageHistory: true });
    return interaccion.reply({ embeds: [tarjeta({ texto: `➕ <@${miembro.id}> se une al ticket.`, color: MARCA.azul })] });
  }
  return responder(interaccion, { embeds: [fallo("Formulario desconocido.")] });
}

export function resumenTickets() {
  const abiertos = todos("SELECT * FROM tickets WHERE estado = 'abierto' ORDER BY abierto");
  const total = uno("SELECT COUNT(*) AS n FROM tickets").n;
  return tarjeta({
    titulo: "🎫 Tickets",
    texto: abiertos.length
      ? abiertos.map((t) => `**#${t.id}** · ${TIPOS.find((x) => x.valor === t.tipo)?.emoji ?? ""} ${recortar(t.asunto, 60)} · <@${t.usuario}> · ${t.canal ? `<#${t.canal}>` : "—"}${t.reclamado ? ` · 🙋 <@${t.reclamado}>` : ""}`).join("\n")
      : "No hay tickets abiertos. 🎉",
    pie: `${abiertos.length} abiertos · ${total} en total`,
  });
}
