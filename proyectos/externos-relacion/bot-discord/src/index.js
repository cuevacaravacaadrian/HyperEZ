import { Client, Events, GatewayIntentBits, Partials } from "discord.js";
import { COMANDOS } from "./comandos.js";
import { config } from "./config.js";
import { abrir, canal } from "./db.js";
import * as comunidad from "./modulos/comunidad.js";
import * as diversion from "./modulos/diversion.js";
import * as github from "./modulos/github.js";
import * as moderacion from "./modulos/moderacion.js";
import * as niveles from "./modulos/niveles.js";
import * as panel from "./modulos/panel.js";
import * as playground from "./modulos/playground.js";
import * as registro from "./modulos/registro.js";
import * as solicitudes from "./modulos/solicitudes.js";
import * as tickets from "./modulos/tickets.js";
import * as verificacion from "./modulos/verificacion.js";
import { version } from "./playground/ejecutor.js";
import { fallo, responder } from "./util.js";

const MODULOS = {
  pan: panel,
  pg: playground,
  ver: verificacion,
  tk: tickets,
  sol: solicitudes,
  mod: moderacion,
  com: comunidad,
  div: diversion,
};

const COMANDO = {
  panel: panel.comandoPanel,
  ejecutar: playground.comandoEjecutar,
  proyectos: playground.comandoProyectos,
  reto: diversion.comandoReto,
  quiz: diversion.comandoQuiz,
  nivel: niveles.comandoNivel,
  top: niveles.comandoTop,
};

if (!config.token) {
  console.error("Falta DISCORD_TOKEN. Copia .env.ejemplo a .env y rellénalo.");
  process.exit(1);
}

abrir();

const cliente = new Client({
  intents: [
    GatewayIntentBits.Guilds,
    GatewayIntentBits.GuildMembers,
    GatewayIntentBits.GuildMessages,
    GatewayIntentBits.MessageContent,
    GatewayIntentBits.GuildModeration,
  ],
  partials: [Partials.Message, Partials.GuildMember],
  allowedMentions: { parse: [], repliedUser: false },
});

function servidorValido(guild) {
  return guild && (!config.servidor || guild.id === config.servidor);
}

async function manejar(interaccion) {
  if (!servidorValido(interaccion.guild)) return;
  if (interaccion.isChatInputCommand()) {
    const f = COMANDO[interaccion.commandName];
    if (f) await f(interaccion);
    return;
  }
  const prefijo = interaccion.customId?.split(":")[0];
  const modulo = MODULOS[prefijo];
  if (!modulo) return;
  if (interaccion.isButton() && modulo.botones) return modulo.botones(interaccion);
  if (interaccion.isStringSelectMenu() && modulo.menus) return modulo.menus(interaccion);
  if (interaccion.isModalSubmit() && modulo.modales) return modulo.modales(interaccion);
}

cliente.on(Events.InteractionCreate, async (interaccion) => {
  try {
    await manejar(interaccion);
  } catch (e) {
    console.error(`[interacción ${interaccion.customId ?? interaccion.commandName}]`, e);
    if (interaccion.isRepliable()) {
      const datos = { embeds: [fallo("Algo ha fallado. El equipo ya tiene el error en el registro.")] };
      if (interaccion.deferred && !interaccion.replied) await interaccion.editReply(datos).catch(() => {});
      else await responder(interaccion, datos).catch(() => {});
    }
  }
});

cliente.on(Events.MessageCreate, async (mensaje) => {
  try {
    if (!servidorValido(mensaje.guild) || mensaje.author.bot || mensaje.system) return;
    if (await moderacion.filtrar(mensaje)) return;
    await niveles.sumarXp(mensaje.member, 10 + Math.floor(Math.random() * 11), { porMensaje: true });
    if (mensaje.channelId === canal("playground")) await playground.ejecutarMensaje(mensaje);
  } catch (e) {
    console.error("[mensaje]", e);
  }
});

cliente.on(Events.MessageUpdate, async (antes, despues) => {
  try {
    if (!servidorValido(despues.guild)) return;
    if (despues.partial) await despues.fetch().catch(() => {});
    if (despues.author && !despues.author.bot && despues.member) await moderacion.filtrar(despues);
    await registro.alEditar(antes, despues);
  } catch (e) {
    console.error("[edición]", e);
  }
});

cliente.on(Events.MessageDelete, (mensaje) => {
  if (servidorValido(mensaje.guild)) registro.alBorrar(mensaje).catch(() => {});
});

cliente.on(Events.GuildMemberAdd, (miembro) => {
  if (servidorValido(miembro.guild)) registro.alEntrar(miembro).catch(() => {});
});

cliente.on(Events.GuildMemberRemove, (miembro) => {
  if (servidorValido(miembro.guild)) registro.alSalir(miembro).catch(() => {});
});

cliente.once(Events.ClientReady, async (c) => {
  console.log(`Conectado como ${c.user.tag} · compilador: ${await version()}`);
  const servidores = config.servidor ? [c.guilds.cache.get(config.servidor)].filter(Boolean) : [...c.guilds.cache.values()];
  if (!servidores.length) console.warn("El bot no está en el servidor indicado en GUILD_ID. Invítalo con el enlace del README.");
  for (const g of servidores) {
    await g.commands.set(COMANDOS).then(() => console.log(`Comandos registrados en ${g.name}`)).catch((e) => console.error(`No pude registrar comandos en ${g.name}: ${e.message}`));
  }
  const tarea = async () => {
    for (const g of servidores) await github.ciclo(g).catch((e) => console.error("[github]", e.message));
  };
  setTimeout(tarea, 15000);
  setInterval(tarea, 10 * 60000);
  setInterval(() => {
    verificacion.limpiar();
    moderacion.limpiarRafagas();
    playground.limpiarSesiones();
  }, 15 * 60000);
});

process.on("unhandledRejection", (e) => console.error("[promesa]", e));

cliente.login(config.token);
