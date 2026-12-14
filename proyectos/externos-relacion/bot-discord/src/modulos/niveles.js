import { MARCA } from "../config.js";
import { canal, ejecutar, rol, todos, uno } from "../db.js";
import { NIVELES_ROL } from "../servidor/plantilla.js";
import { barra, responder, tarjeta } from "../util.js";

const ESPERA_MS = 60000;

export function xpParaNivel(n) {
  return 5 * n * n + 50 * n + 100;
}

export function nivelDesdeXp(xp) {
  let nivel = 0;
  let resto = xp;
  while (resto >= xpParaNivel(nivel)) {
    resto -= xpParaNivel(nivel);
    nivel++;
  }
  return { nivel, resto, necesario: xpParaNivel(nivel) };
}

async function actualizarRoles(miembro, nivel) {
  if (!miembro?.roles) return;
  const ganados = NIVELES_ROL.filter((r) => nivel >= r.nivel).map((r) => rol(r.clave)).filter(Boolean);
  const faltan = ganados.filter((id) => !miembro.roles.cache.has(id));
  if (faltan.length) await miembro.roles.add(faltan, `Nivel ${nivel}`).catch(() => {});
}

export async function sumarXp(miembro, cantidad, { porMensaje = false } = {}) {
  if (!miembro?.id || miembro.user?.bot) return null;
  const ahora = Date.now();
  const fila = uno("SELECT * FROM niveles WHERE usuario = ?", miembro.id) ?? { xp: 0, nivel: 0, mensajes: 0, ultimo: 0 };
  if (porMensaje && ahora - fila.ultimo < ESPERA_MS) {
    ejecutar("INSERT INTO niveles (usuario, mensajes) VALUES (?, 1) ON CONFLICT(usuario) DO UPDATE SET mensajes = mensajes + 1", miembro.id);
    return null;
  }
  const xp = fila.xp + cantidad;
  const { nivel } = nivelDesdeXp(xp);
  ejecutar(
    `INSERT INTO niveles (usuario, xp, nivel, mensajes, ultimo) VALUES (?, ?, ?, ?, ?)
     ON CONFLICT(usuario) DO UPDATE SET xp = excluded.xp, nivel = excluded.nivel, mensajes = excluded.mensajes, ultimo = excluded.ultimo`,
    miembro.id,
    xp,
    nivel,
    fila.mensajes + (porMensaje ? 1 : 0),
    porMensaje ? ahora : fila.ultimo,
  );
  if (nivel > fila.nivel) {
    await actualizarRoles(miembro, nivel);
    const destino = miembro.guild?.channels?.cache?.get(canal("niveles"));
    if (destino) {
      const premio = NIVELES_ROL.find((r) => r.nivel === nivel);
      await destino
        .send({
          content: `<@${miembro.id}>`,
          embeds: [
            tarjeta({
              titulo: `⬆️ ¡Nivel ${nivel}!`,
              texto: `**${miembro.displayName}** ha subido al nivel **${nivel}**.${premio && rol(premio.clave) ? `\nNuevo rol: <@&${rol(premio.clave)}>` : ""}`,
              color: MARCA.amarillo,
              miniatura: miembro.displayAvatarURL?.(),
            }),
          ],
          allowedMentions: { users: [miembro.id] },
        })
        .catch(() => {});
    }
  }
  return { xp, nivel, subio: nivel > fila.nivel };
}

export function tarjetaNivel(usuario, nombre, avatar) {
  const fila = uno("SELECT * FROM niveles WHERE usuario = ?", usuario) ?? { xp: 0, mensajes: 0 };
  const { nivel, resto, necesario } = nivelDesdeXp(fila.xp);
  const puesto = uno("SELECT COUNT(*) + 1 AS p FROM niveles WHERE xp > ?", fila.xp).p;
  const retos = uno("SELECT COUNT(*) AS n FROM retos WHERE usuario = ?", usuario).n;
  const proyectos = uno("SELECT COUNT(*) AS n FROM proyectos WHERE usuario = ?", usuario).n;
  const siguiente = NIVELES_ROL.find((r) => r.nivel > nivel);
  return tarjeta({
    titulo: `🏆 ${nombre}`,
    miniatura: avatar,
    color: MARCA.amarillo,
    campos: [
      { nombre: "Nivel", valor: `**${nivel}**`, enLinea: true },
      { nombre: "Puesto", valor: `#${puesto}`, enLinea: true },
      { nombre: "XP total", valor: String(fila.xp), enLinea: true },
      { nombre: `Progreso al nivel ${nivel + 1}`, valor: `${barra(resto, necesario)} ${resto}/${necesario}` },
      { nombre: "Retos resueltos", valor: String(retos), enLinea: true },
      { nombre: "Proyectos", valor: String(proyectos), enLinea: true },
      { nombre: "Mensajes", valor: String(fila.mensajes), enLinea: true },
      { nombre: "Próximo rol", valor: siguiente ? `nivel ${siguiente.nivel}` : "¡Todos conseguidos!", enLinea: true },
    ],
  });
}

export function tarjetaRanking() {
  const lista = todos("SELECT usuario, xp, nivel FROM niveles ORDER BY xp DESC LIMIT 15");
  const medallas = ["🥇", "🥈", "🥉"];
  return tarjeta({
    titulo: "🏆 Ranking de la comunidad",
    color: MARCA.amarillo,
    texto: lista.length
      ? lista.map((f, i) => `${medallas[i] ?? `**${i + 1}.**`} <@${f.usuario}> · nivel ${f.nivel} · ${f.xp} XP`).join("\n")
      : "Todavía no hay nadie en el ranking. ¡Habla, resuelve retos y ejecuta código para ganar XP!",
  });
}

export async function comandoNivel(interaccion) {
  const usuario = interaccion.options.getUser("usuario") ?? interaccion.user;
  return responder(interaccion, { embeds: [tarjetaNivel(usuario.id, usuario.username, usuario.displayAvatarURL())] });
}

export async function comandoTop(interaccion) {
  return responder(interaccion, { embeds: [tarjetaRanking()], allowedMentions: { parse: [] } });
}
