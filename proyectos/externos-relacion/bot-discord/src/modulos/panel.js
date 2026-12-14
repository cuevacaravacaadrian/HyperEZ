import { MARCA } from "../config.js";
import { canal, uno } from "../db.js";
import { enCola, version } from "../playground/ejecutor.js";
import { configurarServidor, estadoConfiguracion } from "../servidor/configurar.js";
import { PANELES, publicarPaneles } from "../servidor/mensajes.js";
import { plantillaResumen } from "../servidor/plantilla.js";
import {
  EFIMERO,
  Estilo,
  boton,
  campoTexto,
  duracion,
  esAdmin,
  esPropietario,
  esStaff,
  fallo,
  fila,
  filas,
  formulario,
  marcaTiempo,
  menu,
  partes,
  responder,
  tarjeta,
  valorTexto,
} from "../util.js";
import { menuPublicar } from "./comunidad.js";
import { panelDiversion, panelRetos } from "./diversion.js";
import { panelModeracion } from "./moderacion.js";
import { tarjetaNivel, tarjetaRanking } from "./niveles.js";
import { panelPlayground } from "./playground.js";
import { pendientes } from "./solicitudes.js";
import { panelTickets, resumenTickets } from "./tickets.js";
import { panelAvisos } from "./verificacion.js";

const CONFIRMACION = "CONFIGURAR HYPEREZ";

function secciones(miembro) {
  const lista = [
    { valor: "playground", etiqueta: "Playground y proyectos", emoji: "▶️", descripcion: "Escribe, ejecuta y guarda HyperEZ" },
    { valor: "retos", etiqueta: "Retos", emoji: "🧩", descripcion: "Resuelve retos y gana XP" },
    { valor: "diversion", etiqueta: "Diversión", emoji: "🎲", descripcion: "Quiz, adivina la salida y más" },
    { valor: "nivel", etiqueta: "Mi nivel y ranking", emoji: "🏆" },
    { valor: "perfil", etiqueta: "Mis avisos e intereses", emoji: "🎭" },
    { valor: "soporte", etiqueta: "Ayuda, bugs y sugerencias", emoji: "🎫" },
    { valor: "equipo", etiqueta: "Únete al equipo de desarrollo", emoji: "🤝" },
  ];
  if (esStaff(miembro)) {
    lista.push(
      { valor: "moderacion", etiqueta: "Moderación", emoji: "🛡️", descripcion: "Staff" },
      { valor: "tickets", etiqueta: "Tickets abiertos", emoji: "📂", descripcion: "Staff" },
      { valor: "encuestas", etiqueta: "Encuestas", emoji: "📊", descripcion: "Staff" },
    );
  }
  if (esAdmin(miembro)) {
    lista.push(
      { valor: "publicar", etiqueta: "Publicar anuncios", emoji: "📢", descripcion: "Administración" },
      { valor: "solicitudes", etiqueta: "Solicitudes de desarrollo", emoji: "📥", descripcion: "Administración" },
      { valor: "servidor", etiqueta: "Servidor y bot", emoji: "🏗️", descripcion: "Administración" },
    );
  }
  return lista;
}

function selector(miembro, actual) {
  return fila(menu("pan:seccion", "Elige una sección…", secciones(miembro).map((s) => ({ ...s, defecto: s.valor === actual }))));
}

export function inicio(miembro) {
  const staff = esStaff(miembro);
  return {
    embeds: [
      tarjeta({
        titulo: "🟢 Panel de HyperEZ",
        texto: [
          `Hola, **${miembro.displayName}**. Desde aquí puedes hacer de todo:`,
          "",
          "▶️ **Playground**: ejecuta HyperEZ y guarda proyectos",
          "🧩 **Retos** y 🎲 **diversión** para aprender jugando",
          "🏆 **Tu nivel** y el ranking",
          "🎭 **Tus avisos**: elige de qué te mencionamos",
          "🎫 **Soporte**: tickets, bugs y sugerencias",
          "🤝 **Únete al equipo** que desarrolla HyperEZ",
          ...(staff ? ["", "🛡️ Tienes además las herramientas del staff."] : []),
        ].join("\n"),
        miniatura: miembro.guild?.iconURL?.() ?? undefined,
      }),
    ],
    components: [
      selector(miembro),
      fila(
        boton("pg:nuevo", "Nuevo programa", Estilo.Success, "✏️"),
        boton("pg:proyectos", "Mis proyectos", Estilo.Primary, "📁"),
        boton("div:retos", "Retos", Estilo.Secondary, "🧩"),
        boton("div:quiz", "Quiz", Estilo.Secondary, "🧠"),
      ),
    ],
  };
}

async function estadoBot(interaccion) {
  const conf = estadoConfiguracion();
  const cola = enCola();
  const cuenta = (tabla, donde = "") => uno(`SELECT COUNT(*) AS n FROM ${tabla} ${donde}`).n;
  return tarjeta({
    titulo: "🏗️ Servidor y bot",
    color: MARCA.azul,
    campos: [
      { nombre: "Configuración", valor: conf.hecha ? `✅ hecha ${marcaTiempo(conf.fecha)}` : conf.enCurso ? "⏳ en curso" : "❌ sin hacer", enLinea: true },
      { nombre: "Activo desde hace", valor: duracion(interaccion.client.uptime ?? 0), enLinea: true },
      { nombre: "Latencia", valor: `${Math.round(interaccion.client.ws.ping)} ms`, enLinea: true },
      { nombre: "Compilador", valor: await version(), enLinea: true },
      { nombre: "Ejecuciones", valor: `${cola.activas} activas · ${cola.esperando} en cola`, enLinea: true },
      { nombre: "Miembros", valor: String(interaccion.guild.memberCount), enLinea: true },
      { nombre: "Proyectos", valor: String(cuenta("proyectos")), enLinea: true },
      { nombre: "Tickets abiertos", valor: String(cuenta("tickets", "WHERE estado = 'abierto'")), enLinea: true },
      { nombre: "Verificados", valor: String(cuenta("perfiles", "WHERE verificado = 1")), enLinea: true },
    ],
  });
}

async function seccion(interaccion, clave) {
  const m = interaccion.member;
  const base = (datos) => ({ ...datos, components: [selector(m, clave), ...(datos.components ?? [])].slice(0, 5) });
  switch (clave) {
    case "playground":
      return base(panelPlayground());
    case "retos":
      return base(panelRetos());
    case "diversion":
      return base(panelDiversion());
    case "nivel":
      return base({ embeds: [tarjetaNivel(m.id, m.displayName, m.displayAvatarURL()), tarjetaRanking()] });
    case "perfil":
      return base(panelAvisos());
    case "soporte":
      return base({
        embeds: [panelTickets().embeds[0]],
        components: [
          panelTickets().components[0],
          fila(boton("com:bug", "Reportar un bug", Estilo.Danger, "🐛"), boton("com:sugerir", "Nueva sugerencia", Estilo.Success, "💡")),
        ],
      });
    case "equipo": {
      const { panelSolicitudes } = await import("./solicitudes.js");
      return base(panelSolicitudes());
    }
    case "moderacion":
      if (!esStaff(m)) break;
      return base(panelModeracion());
    case "tickets":
      if (!esStaff(m)) break;
      return base({ embeds: [resumenTickets()] });
    case "encuestas":
      if (!esStaff(m)) break;
      return base({ embeds: [tarjeta({ titulo: "📊 Encuestas", texto: `Se publican en ${canal("encuestas") ? `<#${canal("encuestas")}>` : "el canal de encuestas"} y avisan a quien eligió 📊.` })], components: [fila(boton("com:encuesta", "Nueva encuesta", Estilo.Success, "📊"))] });
    case "publicar":
      if (!esAdmin(m)) break;
      return base({
        embeds: [
          tarjeta({
            titulo: "📢 Publicar",
            texto: "Cada tipo va a su canal y menciona **solo a quien eligió ese aviso** (puedes avisar además por idioma o a @everyone si es muy importante).",
          }),
        ],
        components: filas(menuPublicar()),
      });
    case "solicitudes":
      if (!esAdmin(m)) break;
      return base({ embeds: [pendientes()] });
    case "servidor": {
      if (!esAdmin(m)) break;
      const conf = estadoConfiguracion();
      const resumen = plantillaResumen();
      const botones = [
        boton(
          "pan:configurar",
          conf.hecha ? "Servidor ya configurado" : conf.enCurso ? "Configurando…" : "Configurar servidor (una sola vez)",
          Estilo.Danger,
          "🏗️",
        ).setDisabled(conf.hecha || conf.enCurso || !esPropietario(m)),
        boton("pan:estado", "Actualizar estado", Estilo.Secondary, "🔄"),
      ];
      const componentes = [fila(...botones)];
      if (conf.hecha) componentes.push(fila(menu("pan:reenviar", "Volver a publicar paneles…", PANELES.map((p) => ({ valor: p.clave, etiqueta: p.clave, emoji: "📌" })), { minimo: 1, maximo: PANELES.length })));
      return base({
        embeds: [
          await estadoBot(interaccion),
          tarjeta({
            titulo: "🏗️ Configurar servidor",
            color: conf.hecha ? MARCA.gris : MARCA.rojo,
            texto: conf.hecha
              ? "El servidor ya se configuró. Esta acción solo se puede usar una vez."
              : [
                  "**⚠️ Borra TODOS los canales, categorías y roles actuales** y crea el servidor de HyperEZ desde cero:",
                  `• ${resumen.roles} roles (equipo, niveles, intereses, idiomas y avisos)`,
                  `• ${resumen.categorias} categorías y ${resumen.canales} canales temáticos con sus permisos`,
                  "• Todo privado hasta verificarse; anuncios y GitHub solo para el equipo",
                  "• Sin imágenes, enlaces raros ni apps externas para los miembros",
                  "• Modo Comunidad, foros, AutoMod y todos los paneles del bot",
                  "",
                  "Solo la puede usar el propietario del servidor y **solo una vez**.",
                ].join("\n"),
          }),
        ],
        components: componentes,
      });
    }
    default:
      break;
  }
  return { embeds: [fallo("No tienes acceso a esa sección.")], components: [selector(m)] };
}

export async function comandoPanel(interaccion) {
  return responder(interaccion, inicio(interaccion.member));
}

export async function menus(interaccion) {
  const [, accion] = partes(interaccion.customId);
  if (accion === "seccion") return interaccion.update(await seccion(interaccion, interaccion.values[0]));
  if (accion === "reenviar") {
    if (!esAdmin(interaccion.member)) return responder(interaccion, { embeds: [fallo("Sin permiso.")] });
    await interaccion.deferReply({ flags: EFIMERO });
    const r = await publicarPaneles(interaccion.guild, { solo: interaccion.values });
    return interaccion.editReply({ embeds: [tarjeta({ titulo: "📌 Paneles", texto: r.join("\n") })] });
  }
  return responder(interaccion, { embeds: [fallo("Opción desconocida.")] });
}

export async function botones(interaccion) {
  const [, accion] = partes(interaccion.customId);
  if (accion === "estado") return interaccion.update(await seccion(interaccion, "servidor"));
  if (accion === "configurar") {
    if (!esPropietario(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el propietario del servidor puede configurarlo.")] });
    const conf = estadoConfiguracion();
    if (conf.hecha || conf.enCurso) return responder(interaccion, { embeds: [fallo("El servidor ya se configuró (o se está configurando).")] });
    return interaccion.showModal(
      formulario("pan:confirmar", "Configurar el servidor", [
        campoTexto("confirmacion", `Escribe: ${CONFIRMACION}`, {
          maximo: 40,
          marcador: CONFIRMACION,
          descripcion: "Se borrarán todos los canales y roles actuales.",
        }),
      ]),
    );
  }
  return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
}

export async function modales(interaccion) {
  if (!esPropietario(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el propietario del servidor puede configurarlo.")] });
  if (valorTexto(interaccion, "confirmacion").toUpperCase() !== CONFIRMACION) {
    return responder(interaccion, { embeds: [fallo(`Para confirmar hay que escribir exactamente **${CONFIRMACION}**.`, "No confirmado")] });
  }
  const conf = estadoConfiguracion();
  if (conf.hecha || conf.enCurso) return responder(interaccion, { embeds: [fallo("El servidor ya se configuró.")] });
  await responder(interaccion, { embeds: [tarjeta({ titulo: "🏗️ Configurando…", texto: "Este canal va a desaparecer. Te iré contando el progreso por mensaje privado.", color: MARCA.amarillo })] });
  const guild = interaccion.guild;
  const dm = await interaccion.user.createDM().catch(() => null);
  const progreso = await dm?.send({ embeds: [tarjeta({ titulo: "🏗️ Configurando el servidor de HyperEZ", texto: "Empezando…" })] }).catch(() => null);
  const pasos = [];
  const avisar = async (texto) => {
    pasos.push(texto);
    await progreso?.edit({ embeds: [tarjeta({ titulo: "🏗️ Configurando el servidor de HyperEZ", texto: pasos.join("\n") })] }).catch(() => {});
  };
  let registro;
  try {
    registro = await configurarServidor(guild, { avisar, propietarioId: interaccion.user.id });
    await avisar("📌 Publicando paneles…");
    await guild.channels.fetch();
    registro.paneles = await publicarPaneles(guild);
  } catch (e) {
    const { guardarAjuste } = await import("../db.js");
    guardarAjuste("configuracion", { hecha: false, enCurso: false, error: e.message });
    await dm?.send({ embeds: [fallo(`La configuración se detuvo: ${e.message}\n\nPuedes volver a intentarlo desde /panel.`)] }).catch(() => {});
    return;
  }
  const resumen = tarjeta({
    titulo: "✅ Servidor de HyperEZ listo",
    color: MARCA.verde,
    campos: [
      { nombre: "Borrado", valor: `${registro.borrados.canales} canales · ${registro.borrados.roles} roles`, enLinea: true },
      { nombre: "Creado", valor: `${registro.roles} roles · ${registro.canales} canales`, enLinea: true },
      { nombre: "Modo Comunidad", valor: registro.comunidad ? "✅ activado" : "⚠️ no se pudo (foros como texto)", enLinea: true },
      { nombre: "AutoMod", valor: `${registro.automod} reglas`, enLinea: true },
      { nombre: "Paneles", valor: registro.paneles.join("\n").slice(0, 1024) || "—" },
      ...(registro.rolesIntocables.length ? [{ nombre: "Roles que no pude borrar (están por encima del bot)", valor: registro.rolesIntocables.join(", ").slice(0, 1024) }] : []),
      ...(registro.errores.length ? [{ nombre: `Avisos (${registro.errores.length})`, valor: registro.errores.slice(0, 8).join("\n").slice(0, 1024) }] : []),
    ],
    pie: "Siguiente paso: da el rol 🛡️ Administración y 🔨 Moderación a tu equipo.",
  });
  await dm?.send({ embeds: [resumen] }).catch(() => {});
  const panelBot = guild.channels.cache.get(canal("panel_bot"));
  await panelBot?.send({ content: `<@${interaccion.user.id}>`, embeds: [resumen] }).catch(() => {});
  console.log(`[configuración] terminada en ${guild.name} con ${registro.errores.length} avisos`);
}
