import { MARCA } from "../config.js";
import { ahora, canal, ejecutar, rol, todos, uno } from "../db.js";
import { EFIMERO, Estilo, boton, campoMenu, campoTexto, esAdmin, esPropietario, fallo, fila, formulario, marcaTiempo, partes, recortar, responder, tarjeta, valorTexto, valoresMenu } from "../util.js";
import { abrirTicket } from "./tickets.js";
import { registrar } from "./registro.js";

export const AREAS = [
  { valor: "compilador", etiqueta: "Compilador (Rust, LLVM)", emoji: "🧠" },
  { valor: "biblioteca", etiqueta: "Biblioteca estándar en HyperEZ", emoji: "📦" },
  { valor: "entorno", etiqueta: "Runtime en C", emoji: "⚙️" },
  { valor: "editores", etiqueta: "Editores, LSP y herramientas", emoji: "🖥️" },
  { valor: "idiomas", etiqueta: "Traducciones e idiomas", emoji: "🌍" },
  { valor: "docs", etiqueta: "Documentación y tutoriales", emoji: "📚" },
  { valor: "comunidad", etiqueta: "Comunidad y moderación", emoji: "🤝" },
  { valor: "diseno", etiqueta: "Diseño, vídeos y difusión", emoji: "🎨" },
];

const ESPERA_RECHAZO = 14 * 86400000;

export function panelSolicitudes() {
  return {
    embeds: [
      tarjeta({
        titulo: "🤝 Desarrolla HyperEZ con nosotros",
        texto: [
          "HyperEZ es código abierto y buscamos gente con ganas de construir un lenguaje de programación **de verdad**.",
          "",
          ...AREAS.map((a) => `${a.emoji} ${a.etiqueta}`),
          "",
          "**Cómo funciona:**",
          "1. Rellena la solicitud (2 minutos).",
          "2. El equipo la revisa y puede abrirte un ticket para hablar.",
          "3. Si encaja, recibes el rol 💻 **Colaborador** y acceso a los canales de desarrollo.",
          "",
          "No hace falta ser experto: valoramos más las ganas y la constancia.",
        ].join("\n"),
        color: MARCA.morado,
      }),
    ],
    components: [fila(boton("sol:abrir", "Enviar mi solicitud", Estilo.Success, "📝"), boton("sol:estado", "Ver mi solicitud", Estilo.Secondary, "🔎"))],
  };
}

function vistaSolicitud(s, miembro) {
  const d = JSON.parse(s.datos);
  const colores = { pendiente: MARCA.amarillo, aceptada: MARCA.verde, core: MARCA.morado, rechazada: MARCA.rojo, entrevista: MARCA.azul };
  return tarjeta({
    titulo: `📝 Solicitud #${s.id} · ${s.estado}`,
    color: colores[s.estado] ?? MARCA.gris,
    miniatura: miembro?.displayAvatarURL?.(),
    campos: [
      { nombre: "Persona", valor: `<@${s.usuario}>`, enLinea: true },
      { nombre: "Enviada", valor: marcaTiempo(s.creado), enLinea: true },
      { nombre: "Áreas", valor: d.areas.map((a) => AREAS.find((x) => x.valor === a)).filter(Boolean).map((a) => `${a.emoji} ${a.etiqueta}`).join("\n") || "—" },
      { nombre: "Experiencia", valor: recortar(d.experiencia, 1024) },
      { nombre: "¿Por qué HyperEZ?", valor: recortar(d.motivo, 1024) },
      { nombre: "GitHub / portafolio", valor: recortar(d.enlaces || "—", 1024), enLinea: true },
      { nombre: "Disponibilidad", valor: recortar(d.tiempo || "—", 1024), enLinea: true },
      ...(s.revisor ? [{ nombre: "Revisada por", valor: `<@${s.revisor}>`, enLinea: true }] : []),
    ],
  });
}

function botonesRevision(id) {
  return [
    fila(
      boton(`sol:aceptar:${id}`, "Aceptar como colaborador", Estilo.Success, "💻"),
      boton(`sol:core:${id}`, "Aceptar en el Core Team", Estilo.Primary, "🧠"),
      boton(`sol:entrevista:${id}`, "Entrevista por ticket", Estilo.Secondary, "💬"),
      boton(`sol:rechazar:${id}`, "Rechazar", Estilo.Danger, "✖️"),
    ),
  ];
}

async function avisar(cliente, usuario, embed) {
  const u = await cliente.users.fetch(usuario).catch(() => null);
  await u?.send({ embeds: [embed] }).catch(() => {});
}

async function actualizarMensaje(interaccion, s) {
  const destino = interaccion.guild.channels.cache.get(canal("solicitudes"));
  const m = s.mensaje ? await destino?.messages.fetch(s.mensaje).catch(() => null) : null;
  const miembro = await interaccion.guild.members.fetch(s.usuario).catch(() => null);
  await m?.edit({ embeds: [vistaSolicitud(s, miembro)], components: s.estado === "pendiente" || s.estado === "entrevista" ? botonesRevision(s.id) : [] }).catch(() => {});
}

export async function botones(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  if (accion === "abrir") {
    const ultima = uno("SELECT * FROM solicitudes WHERE usuario = ? ORDER BY creado DESC LIMIT 1", usuario);
    if (ultima && ["pendiente", "entrevista"].includes(ultima.estado)) return responder(interaccion, { embeds: [fallo("Ya tienes una solicitud en revisión. ¡Paciencia!")] });
    if (ultima?.estado === "rechazada" && ahora() - (ultima.resuelto ?? 0) < ESPERA_RECHAZO) {
      return responder(interaccion, { embeds: [fallo(`Podrás volver a solicitarlo ${marcaTiempo((ultima.resuelto ?? 0) + ESPERA_RECHAZO)}.`)] });
    }
    if (ultima && ["aceptada", "core"].includes(ultima.estado)) return responder(interaccion, { embeds: [tarjeta({ titulo: "💻 Ya formas parte del equipo", texto: "¡Gracias por construir HyperEZ!" })] });
    return interaccion.showModal(
      formulario("sol:enviar", "Únete al equipo de HyperEZ", [
        campoMenu("areas", "¿En qué quieres ayudar?", AREAS, { minimo: 1, maximo: 3 }),
        campoTexto("experiencia", "Tu experiencia", { largo: true, maximo: 1000, marcador: "Lenguajes, proyectos, lo que hayas hecho…" }),
        campoTexto("motivo", "¿Por qué HyperEZ?", { largo: true, maximo: 1000 }),
        campoTexto("enlaces", "GitHub o portafolio", { requerido: false, maximo: 200, marcador: "https://github.com/…" }),
        campoTexto("tiempo", "¿Cuántas horas a la semana?", { maximo: 100, marcador: "Por ejemplo: 3-5 horas" }),
      ]),
    );
  }
  if (accion === "estado") {
    const s = uno("SELECT * FROM solicitudes WHERE usuario = ? ORDER BY creado DESC LIMIT 1", usuario);
    if (!s) return responder(interaccion, { embeds: [tarjeta({ titulo: "🔎 Sin solicitudes", texto: "Todavía no has enviado ninguna." })] });
    return responder(interaccion, { embeds: [vistaSolicitud(s, interaccion.member)] });
  }
  if (!esAdmin(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo la administración revisa solicitudes.")] });
  const s = uno("SELECT * FROM solicitudes WHERE id = ?", Number(arg));
  if (!s) return responder(interaccion, { embeds: [fallo("Solicitud no encontrada.")] });
  const miembro = await interaccion.guild.members.fetch(s.usuario).catch(() => null);
  switch (accion) {
    case "aceptar":
    case "core": {
      if (accion === "core" && !esPropietario(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el creador de HyperEZ puede añadir gente al Core Team.")] });
      if (!miembro) return responder(interaccion, { embeds: [fallo("Esa persona ya no está en el servidor.")] });
      const roles = [rol("colaborador"), accion === "core" ? rol("core") : null].filter(Boolean);
      await miembro.roles.add(roles, `Solicitud #${s.id} aceptada`).catch(() => {});
      ejecutar("UPDATE solicitudes SET estado = ?, revisor = ?, resuelto = ? WHERE id = ?", accion === "core" ? "core" : "aceptada", interaccion.user.id, ahora(), s.id);
      await avisar(
        interaccion.client,
        s.usuario,
        tarjeta({
          titulo: "🎉 ¡Bienvenido al equipo de HyperEZ!",
          texto: accion === "core" ? "Formas parte del **Core Team**. Tienes acceso a los canales de desarrollo." : "Tu solicitud ha sido **aceptada**: ya eres 💻 Colaborador. Pásate por los canales del lenguaje y mira la hoja de ruta.",
          color: MARCA.verde,
        }),
      );
      await actualizarMensaje(interaccion, uno("SELECT * FROM solicitudes WHERE id = ?", s.id));
      await registrar(interaccion.guild, { titulo: "💻 Solicitud aceptada", texto: `#${s.id} · <@${s.usuario}> · por <@${interaccion.user.id}>${accion === "core" ? " · Core Team" : ""}`, color: MARCA.verde });
      return responder(interaccion, { embeds: [tarjeta({ titulo: "✅ Aceptada", texto: `<@${s.usuario}> ya tiene sus roles.` })] });
    }
    case "rechazar":
      return interaccion.showModal(formulario(`sol:motivo:${s.id}`, `Rechazar solicitud #${s.id}`, [campoTexto("motivo", "Mensaje para la persona", { largo: true, maximo: 800, marcador: "Gracias por tu interés; ahora mismo…" })]));
    case "entrevista": {
      ejecutar("UPDATE solicitudes SET estado = 'entrevista', revisor = ? WHERE id = ?", interaccion.user.id, s.id);
      if (!miembro) return responder(interaccion, { embeds: [fallo("Esa persona ya no está en el servidor.")] });
      await interaccion.deferReply({ flags: EFIMERO });
      const falsa = { guild: interaccion.guild, user: miembro.user, client: interaccion.client };
      const r = await abrirTicket(falsa, "colaboracion", `Entrevista · solicitud #${s.id}`, `Hola <@${s.usuario}>, queremos conocerte mejor antes de decidir. ¡Cuéntanos!`).catch((e) => ({ error: e.message }));
      await actualizarMensaje(interaccion, uno("SELECT * FROM solicitudes WHERE id = ?", s.id));
      return interaccion.editReply({ embeds: [r.error ? fallo(r.error) : tarjeta({ titulo: "💬 Entrevista", texto: `Ticket abierto: <#${r.canal.id}>` })] });
    }
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function modales(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  if (accion === "enviar") {
    const datos = {
      areas: valoresMenu(interaccion, "areas"),
      experiencia: valorTexto(interaccion, "experiencia"),
      motivo: valorTexto(interaccion, "motivo"),
      enlaces: valorTexto(interaccion, "enlaces"),
      tiempo: valorTexto(interaccion, "tiempo"),
    };
    const r = ejecutar("INSERT INTO solicitudes (usuario, datos, creado) VALUES (?, ?, ?)", interaccion.user.id, JSON.stringify(datos), ahora());
    const s = uno("SELECT * FROM solicitudes WHERE id = ?", Number(r.lastInsertRowid));
    const destino = interaccion.guild.channels.cache.get(canal("solicitudes"));
    const m = await destino?.send({ embeds: [vistaSolicitud(s, interaccion.member)], components: botonesRevision(s.id), allowedMentions: { parse: [] } }).catch(() => null);
    if (m) ejecutar("UPDATE solicitudes SET mensaje = ? WHERE id = ?", m.id, s.id);
    return responder(interaccion, { embeds: [tarjeta({ titulo: "📨 Solicitud enviada", texto: "¡Gracias! El equipo la revisará y te escribiremos por mensaje privado. Asegúrate de tenerlos abiertos." })] });
  }
  if (accion === "motivo") {
    if (!esAdmin(interaccion.member)) return responder(interaccion, { embeds: [fallo("Sin permiso.")] });
    const s = uno("SELECT * FROM solicitudes WHERE id = ?", Number(arg));
    if (!s) return responder(interaccion, { embeds: [fallo("Solicitud no encontrada.")] });
    ejecutar("UPDATE solicitudes SET estado = 'rechazada', revisor = ?, resuelto = ? WHERE id = ?", interaccion.user.id, ahora(), s.id);
    await avisar(interaccion.client, s.usuario, tarjeta({ titulo: "Sobre tu solicitud a HyperEZ", texto: `${valorTexto(interaccion, "motivo")}\n\nPodrás volver a intentarlo dentro de 14 días. ¡Gracias por tu interés!`, color: MARCA.amarillo }));
    await actualizarMensaje(interaccion, uno("SELECT * FROM solicitudes WHERE id = ?", s.id));
    return responder(interaccion, { embeds: [tarjeta({ titulo: "Solicitud rechazada", texto: "Se ha avisado a la persona." })] });
  }
  return responder(interaccion, { embeds: [fallo("Formulario desconocido.")] });
}

export function pendientes() {
  const lista = todos("SELECT * FROM solicitudes WHERE estado IN ('pendiente', 'entrevista') ORDER BY creado");
  return tarjeta({
    titulo: "📥 Solicitudes pendientes",
    texto: lista.length ? lista.map((s) => `**#${s.id}** · <@${s.usuario}> · ${s.estado} · ${marcaTiempo(s.creado)}`).join("\n") : "No hay solicitudes pendientes.",
  });
}
