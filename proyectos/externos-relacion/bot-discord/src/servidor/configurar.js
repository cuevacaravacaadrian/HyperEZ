import {
  AutoModerationActionType,
  AutoModerationRuleEventType,
  AutoModerationRuleKeywordPresetType,
  AutoModerationRuleTriggerType,
  ChannelType,
  GuildDefaultMessageNotifications,
  GuildExplicitContentFilter,
  GuildVerificationLevel,
  OverwriteType,
  PermissionFlagsBits as P,
  PermissionsBitField,
} from "discord.js";
import { ajuste, guardarAjuste } from "../db.js";
import { CATEGORIAS, PERFILES, PERMISOS_BASE, ROLES } from "./plantilla.js";

const ESPECIALES = new Set([ChannelType.GuildForum, ChannelType.GuildAnnouncement]);

export function estadoConfiguracion() {
  return ajuste("configuracion", { hecha: false, enCurso: false });
}

export function sobrescrituras(perfilClave, guild, roles, botId) {
  const perfil = PERFILES[perfilClave];
  if (!perfil) throw new Error(`perfil desconocido: ${perfilClave}`);
  const lista = new Map();
  const poner = (id, permitir = [], denegar = [], tipo = OverwriteType.Role) => {
    if (!id) return;
    const previo = lista.get(id) ?? { id, type: tipo, allow: 0n, deny: 0n };
    for (const p of permitir) {
      previo.allow |= p;
      previo.deny &= ~p;
    }
    for (const p of denegar) {
      previo.deny |= p;
      previo.allow &= ~p;
    }
    lista.set(id, previo);
  };
  poner(guild.roles.everyone.id, perfil.todos?.permitir, perfil.todos?.denegar);
  if (perfil.verificado) poner(roles.verificado, perfil.verificado.permitir, perfil.verificado.denegar);
  for (const extra of perfil.extra ?? []) {
    for (const clave of extra.roles) poner(roles[clave], extra.permitir, extra.denegar);
  }
  if (perfil.staff) {
    for (const clave of ["creador", "admin", "moderador"]) poner(roles[clave], perfil.staff.permitir, perfil.staff.denegar);
    if (perfil.moderadorSoloLee) poner(roles.moderador, [], [P.SendMessages, P.CreatePublicThreads]);
  }
  for (const grupo of perfil.roles ?? []) {
    for (const clave of grupo.roles) poner(roles[clave], grupo.permitir, grupo.denegar);
  }
  if (botId) {
    poner(
      botId,
      [P.ViewChannel, P.SendMessages, P.ReadMessageHistory, P.EmbedLinks, P.AttachFiles, P.ManageMessages, P.ManageChannels, P.ManageThreads, P.Connect],
      [],
      OverwriteType.Member,
    );
  }
  return [...lista.values()].map((o) => ({
    id: o.id,
    type: o.type,
    allow: new PermissionsBitField(o.allow),
    deny: new PermissionsBitField(o.deny),
  }));
}

async function intentar(registro, descripcion, accion) {
  try {
    return await accion();
  } catch (e) {
    registro.errores.push(`${descripcion}: ${e?.message ?? e}`);
    return null;
  }
}

async function vaciar(guild, registro, avisar) {
  const canales = await guild.channels.fetch();
  await avisar(`🧹 Borrando ${canales.size} canales…`);
  const ordenados = [...canales.values()].filter(Boolean).sort((a, b) => (a.type === ChannelType.GuildCategory) - (b.type === ChannelType.GuildCategory));
  for (const c of ordenados) {
    const hecho = await intentar(registro, `borrar canal ${c.name}`, () => c.delete("Configuración inicial de HyperEZ"));
    if (hecho !== null) registro.borrados.canales++;
  }
  const roles = await guild.roles.fetch();
  const yo = guild.members.me;
  const tope = yo?.roles?.highest?.position ?? 0;
  const borrables = [...roles.values()].filter((r) => r.id !== guild.roles.everyone.id && !r.managed && r.position < tope);
  await avisar(`🧹 Borrando ${borrables.length} roles…`);
  for (const r of borrables) {
    const hecho = await intentar(registro, `borrar rol ${r.name}`, () => r.delete("Configuración inicial de HyperEZ"));
    if (hecho !== null) registro.borrados.roles++;
  }
  registro.rolesIntocables = [...roles.values()]
    .filter((r) => r.id !== guild.roles.everyone.id && !r.managed && r.position >= tope)
    .map((r) => r.name);
}

async function crearRoles(guild, registro, avisar) {
  await avisar(`🎭 Creando ${ROLES.length} roles…`);
  const ids = {};
  for (const definicion of [...ROLES].reverse()) {
    const r = await intentar(registro, `crear rol ${definicion.nombre}`, () =>
      guild.roles.create({
        name: definicion.nombre,
        colors: { primaryColor: definicion.color || 0 },
        hoist: Boolean(definicion.separado),
        mentionable: definicion.clave.startsWith("ping_"),
        permissions: new PermissionsBitField(definicion.permisos.reduce((a, b) => a | b, 0n)),
        reason: "Configuración inicial de HyperEZ",
      }),
    );
    if (r) ids[definicion.clave] = r.id;
  }
  return ids;
}

async function crearCanal(guild, registro, definicion, categoria, perfil, roles, botId) {
  const datos = {
    name: definicion.nombre,
    type: definicion.tipo,
    parent: categoria?.id,
    permissionOverwrites: sobrescrituras(definicion.perfil ?? perfil, guild, roles, botId),
    reason: "Configuración inicial de HyperEZ",
  };
  if (definicion.tema && definicion.tipo !== ChannelType.GuildVoice) datos.topic = definicion.tema;
  if (definicion.lento) datos.rateLimitPerUser = definicion.lento;
  if (definicion.tipo === ChannelType.GuildForum && definicion.etiquetas) {
    datos.availableTags = definicion.etiquetas.slice(0, 20).map((name) => ({ name, moderated: ["Resuelto", "Confirmado", "Arreglado", "Aceptada", "En estudio", "Descartada", "Crítico"].includes(name) }));
  }
  const creado = await intentar(registro, `crear canal ${definicion.nombre}`, () => guild.channels.create(datos));
  if (creado) return creado;
  if (ESPECIALES.has(definicion.tipo)) {
    const alternativo = { ...datos, type: ChannelType.GuildText };
    delete alternativo.availableTags;
    return intentar(registro, `crear canal ${definicion.nombre} como texto`, () => guild.channels.create(alternativo));
  }
  return null;
}

async function activarComunidad(guild, canales, registro) {
  if (guild.features?.includes("COMMUNITY")) return true;
  const hecho = await intentar(registro, "activar el modo Comunidad", () =>
    guild.edit({
      features: [...(guild.features ?? []), "COMMUNITY"],
      rulesChannel: canales.normas,
      publicUpdatesChannel: canales.moderacion,
      verificationLevel: GuildVerificationLevel.High,
      explicitContentFilter: GuildExplicitContentFilter.AllMembers,
      reason: "Configuración inicial de HyperEZ",
    }),
  );
  return hecho !== null;
}

async function autoModeracion(guild, roles, canales, registro) {
  const exentos = ["creador", "admin", "moderador"].map((c) => roles[c]).filter(Boolean);
  const alerta = canales.moderacion
    ? [{ type: AutoModerationActionType.SendAlertMessage, metadata: { channel: canales.moderacion } }]
    : [];
  const reglas = [
    {
      name: "HyperEZ · invitaciones a otros servidores",
      eventType: AutoModerationRuleEventType.MessageSend,
      triggerType: AutoModerationRuleTriggerType.Keyword,
      triggerMetadata: { regexPatterns: ["(discord\\.gg|discord(app)?\\.com/invite|dsc\\.gg)/[a-z0-9-]+"] },
      actions: [{ type: AutoModerationActionType.BlockMessage, metadata: { customMessage: "En el servidor de HyperEZ no se permiten invitaciones a otros servidores." } }, ...alerta],
    },
    {
      name: "HyperEZ · menciones masivas",
      eventType: AutoModerationRuleEventType.MessageSend,
      triggerType: AutoModerationRuleTriggerType.MentionSpam,
      triggerMetadata: { mentionTotalLimit: 5, mentionRaidProtectionEnabled: true },
      actions: [{ type: AutoModerationActionType.BlockMessage }, { type: AutoModerationActionType.Timeout, metadata: { durationSeconds: 600 } }, ...alerta],
    },
    {
      name: "HyperEZ · spam",
      eventType: AutoModerationRuleEventType.MessageSend,
      triggerType: AutoModerationRuleTriggerType.Spam,
      actions: [{ type: AutoModerationActionType.BlockMessage }, ...alerta],
    },
    {
      name: "HyperEZ · contenido no permitido",
      eventType: AutoModerationRuleEventType.MessageSend,
      triggerType: AutoModerationRuleTriggerType.KeywordPreset,
      triggerMetadata: { presets: [AutoModerationRuleKeywordPresetType.SexualContent, AutoModerationRuleKeywordPresetType.Slurs] },
      actions: [{ type: AutoModerationActionType.BlockMessage }, ...alerta],
    },
  ];
  const existentes = await intentar(registro, "leer reglas de AutoMod", () => guild.autoModerationRules.fetch());
  for (const r of existentes?.values?.() ?? []) {
    await intentar(registro, `borrar regla ${r.name}`, () => r.delete());
  }
  let creadas = 0;
  for (const regla of reglas) {
    const hecha = await intentar(registro, `regla ${regla.name}`, () =>
      guild.autoModerationRules.create({ ...regla, enabled: true, exemptRoles: exentos, reason: "Configuración inicial de HyperEZ" }),
    );
    if (hecha) creadas++;
  }
  return creadas;
}

async function ordenar(guild, categoriasCreadas, registro) {
  const posiciones = [];
  let posicionCategoria = 0;
  for (const { categoria, canales } of categoriasCreadas) {
    if (categoria) posiciones.push({ channel: categoria.id, position: posicionCategoria++ });
    canales.forEach((c, i) => {
      if (c) posiciones.push({ channel: c.id, position: i, parent: categoria?.id ?? null });
    });
  }
  await intentar(registro, "ordenar canales", () => guild.channels.setPositions(posiciones));
}

export async function configurarServidor(guild, { avisar = async () => {}, propietarioId } = {}) {
  const registro = { errores: [], borrados: { canales: 0, roles: 0 }, rolesIntocables: [], comunidad: false, automod: 0 };
  guardarAjuste("configuracion", { hecha: false, enCurso: true, inicio: Date.now() });
  const botId = guild.members.me?.id;
  if (!guild.members.me?.permissions?.has(P.Administrator)) {
    guardarAjuste("configuracion", { hecha: false, enCurso: false });
    throw new Error("El bot necesita el permiso de Administrador para configurar el servidor.");
  }
  await vaciar(guild, registro, avisar);
  await avisar("⚙️ Ajustando el servidor…");
  await intentar(registro, "ajustes del servidor", () =>
    guild.edit({
      verificationLevel: GuildVerificationLevel.High,
      explicitContentFilter: GuildExplicitContentFilter.AllMembers,
      defaultMessageNotifications: GuildDefaultMessageNotifications.OnlyMentions,
      systemChannel: null,
      preferredLocale: "es-ES",
      reason: "Configuración inicial de HyperEZ",
    }),
  );
  await intentar(registro, "permisos de @everyone", () =>
    guild.roles.everyone.setPermissions(new PermissionsBitField(PERMISOS_BASE.reduce((a, b) => a | b, 0n)), "Configuración inicial de HyperEZ"),
  );
  const roles = await crearRoles(guild, registro, avisar);
  guardarAjuste("roles", roles);
  await avisar("📁 Creando categorías y canales…");
  const canales = {};
  const categoriasCreadas = [];
  const pendientes = [];
  for (const cat of CATEGORIAS) {
    const categoria = await intentar(registro, `crear categoría ${cat.nombre}`, () =>
      guild.channels.create({
        name: cat.nombre,
        type: ChannelType.GuildCategory,
        permissionOverwrites: sobrescrituras(cat.perfil, guild, roles, botId),
        reason: "Configuración inicial de HyperEZ",
      }),
    );
    if (categoria) canales[cat.clave] = categoria.id;
    const lista = [];
    for (const def of cat.canales) {
      if (ESPECIALES.has(def.tipo)) {
        lista.push(null);
        pendientes.push({ def, categoria, perfil: cat.perfil, lista, indice: lista.length - 1 });
        continue;
      }
      const creado = await crearCanal(guild, registro, def, categoria, cat.perfil, roles, botId);
      if (creado) canales[def.clave] = creado.id;
      lista.push(creado);
    }
    categoriasCreadas.push({ categoria, canales: lista });
  }
  await avisar("🏘️ Activando el modo Comunidad (foros y canales de anuncios)…");
  registro.comunidad = await activarComunidad(guild, canales, registro);
  for (const p of pendientes) {
    const creado = await crearCanal(guild, registro, p.def, p.categoria, p.perfil, roles, botId);
    if (creado) canales[p.def.clave] = creado.id;
    p.lista[p.indice] = creado;
  }
  await ordenar(guild, categoriasCreadas, registro);
  guardarAjuste("canales", canales);
  await avisar("🛡️ Creando las reglas de AutoMod…");
  registro.automod = await autoModeracion(guild, roles, canales, registro);
  const propietario = propietarioId ?? guild.ownerId;
  const miembro = await intentar(registro, "buscar al propietario", () => guild.members.fetch(propietario));
  if (miembro) {
    await intentar(registro, "dar roles al propietario", () =>
      miembro.roles.add([roles.creador, roles.verificado].filter(Boolean), "Creador de HyperEZ"),
    );
  }
  guardarAjuste("configuracion", { hecha: true, enCurso: false, fecha: Date.now(), por: propietario });
  registro.roles = Object.keys(roles).length;
  registro.canales = Object.keys(canales).length;
  return registro;
}
