import { IDIOMAS, MARCA } from "../config.js";
import { ahora, canal, ejecutar, rol, uno } from "../db.js";
import { AVISOS, BUSCA, EXPERIENCIA } from "../servidor/plantilla.js";
import { EFIMERO, Estilo, boton, campoTexto, fallo, fila, formulario, menu, partes, responder, tarjeta, tieneRol, valorTexto } from "../util.js";
import { registrar } from "./registro.js";

const estados = new Map();
const captchas = new Map();
const PASOS = 5;

const IDIOMA_OPCIONES = IDIOMAS.map((i) => ({ valor: `lang_${i.codigo}`, etiqueta: i.nombre, emoji: i.bandera }));
const GRUPOS = {
  busca: BUSCA.map((b) => b.valor),
  experiencia: EXPERIENCIA.map((e) => e.valor),
  idiomas: IDIOMA_OPCIONES.map((i) => i.valor),
  avisos: AVISOS.map((a) => a.valor),
};

function estado(usuario) {
  if (!estados.has(usuario)) {
    const perfil = uno("SELECT * FROM perfiles WHERE usuario = ?", usuario);
    estados.set(usuario, {
      busca: perfil ? JSON.parse(perfil.busca || "[]") : [],
      experiencia: perfil?.experiencia ? [perfil.experiencia] : [],
      idiomas: perfil ? JSON.parse(perfil.idiomas || "[]") : [],
      avisos: perfil ? JSON.parse(perfil.avisos || "[]") : [],
      creado: Date.now(),
    });
  }
  return estados.get(usuario);
}

function cabecera(paso, titulo, texto) {
  return tarjeta({ titulo: `Paso ${paso} de ${PASOS} · ${titulo}`, texto, color: MARCA.verde, pie: `${"🟩".repeat(paso)}${"⬜".repeat(PASOS - paso)}` });
}

function marcar(opciones, elegidos) {
  return opciones.map((o) => ({ ...o, defecto: elegidos.includes(o.valor) }));
}

function paso(n, usuario) {
  const e = estado(usuario);
  switch (n) {
    case 1:
      return {
        embeds: [cabecera(1, "¿Qué te trae por aquí?", "Elige todo lo que encaje contigo. Así te enseñaremos lo que te interesa.")],
        components: [fila(menu("ver:busca", "Lo que busco en HyperEZ…", marcar(BUSCA, e.busca), { minimo: 1, maximo: BUSCA.length }))],
      };
    case 2:
      return {
        embeds: [cabecera(2, "¿Cuánta experiencia tienes programando?", "No hay respuestas malas: nos ayuda a darte la ayuda adecuada.")],
        components: [
          fila(menu("ver:experiencia", "Mi experiencia…", marcar(EXPERIENCIA, e.experiencia))),
          fila(boton("ver:paso:1", "Atrás", Estilo.Secondary, "⬅️")),
        ],
      };
    case 3:
      return {
        embeds: [cabecera(3, "¿En qué idioma quieres programar?", "HyperEZ se escribe en seis idiomas. Puedes elegir varios.")],
        components: [
          fila(menu("ver:idiomas", "Mis idiomas…", marcar(IDIOMA_OPCIONES, e.idiomas), { minimo: 1, maximo: IDIOMA_OPCIONES.length })),
          fila(boton("ver:paso:2", "Atrás", Estilo.Secondary, "⬅️")),
        ],
      };
    case 4:
      return {
        embeds: [
          cabecera(
            4,
            "¿De qué quieres que te avisemos?",
            "Solo te mencionaremos para lo que elijas. Puedes cambiarlo cuando quieras en el canal de avisos.",
          ),
        ],
        components: [
          fila(menu("ver:avisos", "Avísame de…", marcar(AVISOS, e.avisos), { minimo: 0, maximo: AVISOS.length })),
          fila(boton("ver:paso:3", "Atrás", Estilo.Secondary, "⬅️"), boton("ver:sinavisos", "No quiero avisos", Estilo.Secondary, "🔕"), boton("ver:paso:5", "Siguiente", Estilo.Primary, "➡️")),
        ],
      };
    default: {
      const nombres = (lista, opciones) => lista.map((v) => opciones.find((o) => o.valor === v)).filter(Boolean).map((o) => `${o.emoji} ${o.etiqueta}`).join("\n") || "—";
      return {
        embeds: [
          tarjeta({
            titulo: `Paso 5 de 5 · Todo listo`,
            color: MARCA.verde,
            texto: "Revisa tus respuestas y pulsa **Verificar** para entrar en la comunidad.",
            campos: [
              { nombre: "Busco", valor: nombres(e.busca, BUSCA), enLinea: true },
              { nombre: "Experiencia", valor: nombres(e.experiencia, EXPERIENCIA), enLinea: true },
              { nombre: "Idiomas", valor: nombres(e.idiomas, IDIOMA_OPCIONES), enLinea: true },
              { nombre: "Avisos", valor: nombres(e.avisos, AVISOS) },
            ],
            pie: "🟩🟩🟩🟩🟩",
          }),
        ],
        components: [fila(boton("ver:paso:1", "Cambiar", Estilo.Secondary, "✏️"), boton("ver:verificar", "Verificar y entrar", Estilo.Success, "✅"))],
      };
    }
  }
}

async function aplicarRoles(miembro, e) {
  const elegidas = new Set([...e.busca, ...e.experiencia, ...e.idiomas, ...e.avisos, "verificado"]);
  const todas = [...GRUPOS.busca, ...GRUPOS.experiencia, ...GRUPOS.idiomas, ...GRUPOS.avisos, "verificado"];
  const poner = [];
  const quitar = [];
  for (const clave of todas) {
    const id = rol(clave);
    if (!id) continue;
    const tiene = miembro.roles.cache.has(id);
    if (elegidas.has(clave) && !tiene) poner.push(id);
    if (!elegidas.has(clave) && tiene) quitar.push(id);
  }
  if (quitar.length) await miembro.roles.remove(quitar, "Respuestas de bienvenida");
  if (poner.length) await miembro.roles.add(poner, "Respuestas de bienvenida");
}

function guardarPerfil(usuario, e) {
  ejecutar(
    `INSERT INTO perfiles (usuario, busca, experiencia, idiomas, avisos, verificado, fecha) VALUES (?, ?, ?, ?, ?, 1, ?)
     ON CONFLICT(usuario) DO UPDATE SET busca = excluded.busca, experiencia = excluded.experiencia, idiomas = excluded.idiomas,
     avisos = excluded.avisos, verificado = 1, fecha = excluded.fecha`,
    usuario,
    JSON.stringify(e.busca),
    e.experiencia[0] ?? null,
    JSON.stringify(e.idiomas),
    JSON.stringify(e.avisos),
    ahora(),
  );
}

function bienvenidaFinal(miembro, nuevo) {
  const c = (clave) => (canal(clave) ? `<#${canal(clave)}>` : `#${clave}`);
  const consejos = [];
  const e = estado(miembro.id);
  if (e.busca.includes("aprender") || e.experiencia.includes("exp_nuevo")) consejos.push(`🎯 Empieza por ${c("playground")}: pulsa **📚 Ejemplos** y ejecuta tu primer programa.`);
  if (e.busca.includes("proyectos")) consejos.push(`🏗️ Guarda tus programas en **📁 Mis proyectos** y enséñalos en ${c("escaparate")}.`);
  if (e.busca.includes("contribuir")) consejos.push(`🛠️ Mira ${c("hoja_de_ruta")} y envía tu solicitud en ${c("colabora")}.`);
  if (e.busca.includes("docente")) consejos.push(`👩‍🏫 Los ${c("retos")} y el playground sirven para clase sin instalar nada.`);
  consejos.push(`❓ ¿Dudas? Abre una publicación en ${c("ayuda")}. ¿Un fallo? ${c("bugs")}.`);
  return tarjeta({
    titulo: nuevo ? `🎉 ¡Bienvenido a HyperEZ, ${miembro.displayName}!` : "✅ Preferencias actualizadas",
    texto: `${nuevo ? "Ya tienes acceso a toda la comunidad.\n\n" : ""}${consejos.join("\n")}\n\nUsa **/panel** en ${c("comandos")} para todo lo demás.`,
    color: MARCA.verde,
  });
}

export function panelBienvenida() {
  return {
    embeds: [
      tarjeta({
        titulo: "👋 Bienvenido al servidor oficial de HyperEZ",
        texto: [
          "**HyperEZ** es un lenguaje de programación compilado, rápido y que **habla tu idioma**: se escribe en español, inglés, francés, portugués, italiano o alemán.",
          "",
          "Para entrar, responde a **4 preguntas rápidas** (30 segundos). Con tus respuestas:",
          "• te damos los roles que encajan contigo,",
          "• solo te avisamos de lo que te interesa,",
          "• y te enseñamos por dónde empezar.",
          "",
          "Después pulsa **✅ Verificar** y se abrirá todo el servidor.",
        ].join("\n"),
        color: MARCA.verde,
      }),
    ],
    components: [fila(boton("ver:empezar", "Empezar", Estilo.Success, "🚀"), boton("ver:normas", "Leer las normas", Estilo.Secondary, "📜"))],
  };
}

export function panelAvisos() {
  return {
    embeds: [
      tarjeta({
        titulo: "🎭 Tus avisos e intereses",
        texto: "Cambia cuando quieras de qué te avisamos o vuelve a responder las preguntas de bienvenida.\n\n" + AVISOS.map((a) => `${a.emoji} **${a.etiqueta}**: ${a.descripcion}`).join("\n"),
      }),
    ],
    components: [fila(boton("ver:soloavisos", "Cambiar mis avisos", Estilo.Primary, "🔔"), boton("ver:empezar", "Repetir las preguntas", Estilo.Secondary, "🔁"))],
  };
}

export const NORMAS = [
  ["🤝 Respeto ante todo", "Nada de insultos, acoso, discriminación ni ataques personales. Aquí se aprende."],
  ["💬 Usa el canal adecuado", "Dudas en ❓ayuda, fallos en 🐛bugs, ideas en ✨ideas. El off-topic, en su canal."],
  ["🧑‍💻 Comparte código como texto", "Usa bloques ```hez``` en lugar de capturas: así se puede copiar y ejecutar."],
  ["🔗 Sin enlaces sospechosos", "Solo se permiten enlaces de sitios de confianza (GitHub, documentación…). Nada de invitaciones a otros servidores."],
  ["📢 Sin spam ni publicidad", "Ni menciones masivas, ni autopromoción fuera de 🎨hecho-con-hyperez."],
  ["🔒 Privacidad y seguridad", "No compartas datos personales. Las vulnerabilidades se reportan por ticket de seguridad, nunca en público."],
  ["🌍 Idiomas", "El servidor es en español; el resto de idiomas tiene su sitio en 🌍international."],
  ["⚖️ Decisiones del staff", "El equipo puede avisar, silenciar o expulsar. Si no estás de acuerdo, abre un ticket con calma."],
];

export function panelNormas() {
  return {
    embeds: [
      tarjeta({
        titulo: "📜 Normas de la comunidad de HyperEZ",
        texto: NORMAS.map(([t, d], i) => `**${i + 1}. ${t}**\n${d}`).join("\n\n"),
        color: MARCA.azul,
        pie: "Al verificarte aceptas estas normas y las de Discord (discord.com/terms).",
      }),
    ],
  };
}

export async function botones(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  switch (accion) {
    case "empezar":
      estados.delete(usuario);
      return responder(interaccion, paso(1, usuario));
    case "normas":
      return responder(interaccion, panelNormas());
    case "paso":
      return interaccion.update(paso(Number(arg), usuario));
    case "sinavisos":
      estado(usuario).avisos = [];
      return interaccion.update(paso(5, usuario));
    case "soloavisos": {
      if (!tieneRol(interaccion.member, "verificado")) return responder(interaccion, { embeds: [fallo("Primero verifícate con el botón 🚀 Empezar.")] });
      const e = estado(usuario);
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "🔔 Mis avisos", texto: "Elige de qué quieres que te mencionemos." })],
        components: [fila(menu("ver:soloavisosmenu", "Avísame de…", marcar(AVISOS, e.avisos), { minimo: 0, maximo: AVISOS.length }))],
      });
    }
    case "verificar": {
      const a = 2 + Math.floor(Math.random() * 8);
      const b = 2 + Math.floor(Math.random() * 8);
      captchas.set(usuario, { resultado: a + b, hasta: Date.now() + 5 * 60000 });
      return interaccion.showModal(
        formulario("ver:captcha", "Última comprobación", [
          campoTexto("respuesta", `¿Cuánto es ${a} + ${b}?`, { maximo: 3, marcador: "Escribe el número", descripcion: "Para comprobar que no eres un bot." }),
        ]),
      );
    }
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function menus(interaccion) {
  const [, accion] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  const e = estado(usuario);
  switch (accion) {
    case "busca":
      e.busca = interaccion.values;
      return interaccion.update(paso(2, usuario));
    case "experiencia":
      e.experiencia = interaccion.values;
      return interaccion.update(paso(3, usuario));
    case "idiomas":
      e.idiomas = interaccion.values;
      return interaccion.update(paso(4, usuario));
    case "avisos":
      e.avisos = interaccion.values;
      return interaccion.update(paso(5, usuario));
    case "soloavisosmenu": {
      e.avisos = interaccion.values;
      await aplicarRoles(interaccion.member, e).catch(() => {});
      guardarPerfil(usuario, e);
      return interaccion.update({ embeds: [tarjeta({ titulo: "🔔 Avisos actualizados", texto: e.avisos.length ? `Te avisaremos de ${e.avisos.length} cosas.` : "No te mencionaremos para nada." })], components: [] });
    }
    default:
      return responder(interaccion, { embeds: [fallo("Opción desconocida.")] });
  }
}

export async function modales(interaccion) {
  const usuario = interaccion.user.id;
  const c = captchas.get(usuario);
  const respuesta = Number.parseInt(valorTexto(interaccion, "respuesta"), 10);
  if (!c || c.hasta < Date.now() || respuesta !== c.resultado) {
    captchas.delete(usuario);
    return responder(interaccion, { embeds: [fallo("Respuesta incorrecta. Pulsa **Verificar** otra vez.", "Casi")] });
  }
  captchas.delete(usuario);
  const e = estado(usuario);
  if (!e.idiomas.length || !e.experiencia.length || !e.busca.length) {
    return responder(interaccion, paso(1, usuario));
  }
  await interaccion.deferReply({ flags: EFIMERO });
  const nuevo = !tieneRol(interaccion.member, "verificado");
  try {
    await aplicarRoles(interaccion.member, e);
  } catch (err) {
    return interaccion.editReply({ embeds: [fallo(`No he podido darte los roles: ${err.message}. Avisa al staff con un ticket.`)] });
  }
  guardarPerfil(usuario, e);
  estados.delete(usuario);
  if (nuevo) {
    const edad = Date.now() - interaccion.user.createdTimestamp;
    registrar(interaccion.guild, {
      titulo: "✅ Miembro verificado",
      texto: `<@${usuario}> (${interaccion.user.tag})${edad < 3 * 86400000 ? "\n⚠️ Cuenta creada hace menos de 3 días." : ""}`,
      color: MARCA.verde,
    });
    const general = interaccion.guild.channels.cache.get(canal("general"));
    general
      ?.send({ embeds: [tarjeta({ texto: `👋 ¡Damos la bienvenida a <@${usuario}>! Ya somos **${interaccion.guild.memberCount}** en la comunidad de HyperEZ.`, color: MARCA.verde })], allowedMentions: { parse: [] } })
      .catch(() => {});
  }
  return interaccion.editReply({ embeds: [bienvenidaFinal(interaccion.member, nuevo)] });
}

export function limpiar() {
  const limite = Date.now() - 3600000;
  for (const [u, e] of estados) if (e.creado < limite) estados.delete(u);
  for (const [u, c] of captchas) if (c.hasta < Date.now()) captchas.delete(u);
}
