import { ChannelType, ThreadAutoArchiveDuration } from "discord.js";
import { IDIOMAS, MARCA } from "../config.js";
import { ahora, canal, ejecutar, rol, uno } from "../db.js";
import {
  EFIMERO,
  Estilo,
  barra,
  boton,
  campoMenu,
  campoTexto,
  esAdmin,
  esStaff,
  fallo,
  fila,
  filas,
  formulario,
  partes,
  recortar,
  responder,
  tarjeta,
  valorTexto,
  valoresMenu,
} from "../util.js";

export const PUBLICACIONES = {
  anuncio: { etiqueta: "Anuncio oficial", emoji: "📢", canal: "anuncios", ping: null, color: MARCA.verde },
  version: { etiqueta: "Nueva versión", emoji: "🚀", canal: "versiones", ping: "ping_versiones", color: MARCA.verde },
  noticia: { etiqueta: "Noticia", emoji: "📰", canal: "noticias", ping: "ping_noticias", color: MARCA.azul },
  evento: { etiqueta: "Evento", emoji: "📅", canal: "eventos", ping: "ping_eventos", color: MARCA.morado },
  reto: { etiqueta: "Reto nuevo", emoji: "🧩", canal: "retos", ping: "ping_retos", color: MARCA.amarillo },
  beta: { etiqueta: "Beta para probar", emoji: "🧪", canal: "noticias", ping: "ping_betas", color: MARCA.morado },
  hoja: { etiqueta: "Hoja de ruta", emoji: "🗺️", canal: "hoja_de_ruta", ping: null, color: MARCA.azul },
};

const MENCIONES = [
  { valor: "tema", etiqueta: "Solo a quien quiera avisos de este tema", emoji: "🔔", descripcion: "Recomendado" },
  { valor: "todos", etiqueta: "@everyone", emoji: "📣", descripcion: "Solo para lo realmente importante" },
  { valor: "nadie", etiqueta: "Sin mencionar a nadie", emoji: "🔕" },
];

export function formularioPublicar(tipo) {
  const info = PUBLICACIONES[tipo];
  const campos = [
    campoTexto("titulo", "Título", { maximo: 200, marcador: tipo === "version" ? "HyperEZ 2.2.0" : "" }),
    campoTexto("texto", "Contenido", { largo: true, maximo: 4000, marcador: "Admite **markdown**" }),
    campoMenu("menciones", "¿A quién avisamos?", MENCIONES.map((m, i) => ({ ...m, defecto: i === 0 }))),
    campoMenu("idiomas", "Avisar además a quien programa en…", IDIOMAS.map((i) => ({ valor: i.codigo, etiqueta: i.nombre, emoji: i.bandera })), { minimo: 0, maximo: IDIOMAS.length, requerido: false }),
    campoTexto("enlace", "Enlace o imagen (opcional)", { requerido: false, maximo: 300, marcador: "https://github.com/…" }),
  ];
  return formulario(`com:publicar:${tipo}`, `${info.emoji} ${info.etiqueta}`, campos);
}

async function publicar(interaccion, tipo) {
  const info = PUBLICACIONES[tipo];
  const destino = interaccion.guild.channels.cache.get(canal(info.canal));
  if (!destino) return fallo("No encuentro el canal de destino. ¿Está configurado el servidor?");
  const menciones = valoresMenu(interaccion, "menciones")[0] ?? "tema";
  const idiomas = valoresMenu(interaccion, "idiomas");
  const enlace = valorTexto(interaccion, "enlace");
  const roles = [];
  if (menciones === "tema" && info.ping && rol(info.ping)) roles.push(rol(info.ping));
  for (const i of idiomas) if (rol(`lang_${i}`)) roles.push(rol(`lang_${i}`));
  const contenido = [menciones === "todos" ? "@everyone" : "", ...roles.map((r) => `<@&${r}>`)].filter(Boolean).join(" ");
  const esImagen = /^https?:\/\/\S+\.(png|jpe?g|gif|webp)(\?\S*)?$/i.test(enlace);
  const embed = tarjeta({
    titulo: `${info.emoji} ${valorTexto(interaccion, "titulo")}`,
    texto: `${valorTexto(interaccion, "texto")}${enlace && !esImagen ? `\n\n🔗 ${enlace}` : ""}`,
    color: info.color,
    imagen: esImagen ? enlace : undefined,
    pie: `${info.etiqueta} · publicado por ${interaccion.user.username}`,
  });
  const m = await destino.send({
    content: contenido || undefined,
    embeds: [embed],
    allowedMentions: { parse: menciones === "todos" ? ["everyone"] : [], roles },
  });
  if (destino.type === ChannelType.GuildAnnouncement) await m.crosspost().catch(() => {});
  return tarjeta({ titulo: "✅ Publicado", texto: `En <#${destino.id}>${contenido ? ` · avisando a ${contenido}` : ""}.\n[Ver mensaje](${m.url})` });
}

function vistaEncuesta(e) {
  const opciones = JSON.parse(e.opciones);
  const votos = JSON.parse(e.votos);
  const cuenta = opciones.map((_, i) => Object.values(votos).filter((v) => v === i).length);
  const total = cuenta.reduce((a, b) => a + b, 0);
  const letras = ["🇦", "🇧", "🇨", "🇩", "🇪"];
  return {
    embeds: [
      tarjeta({
        titulo: `📊 ${e.pregunta}`,
        color: MARCA.azul,
        texto: opciones
          .map((o, i) => `${letras[i]} **${o}**\n${barra(cuenta[i], total)} ${cuenta[i]} (${total ? Math.round((cuenta[i] / total) * 100) : 0} %)`)
          .join("\n\n"),
        pie: `${total} votos · ${e.abierta ? "abierta: pulsa para votar o cambiar tu voto" : "cerrada"}`,
      }),
    ],
    components: e.abierta
      ? filas([...opciones.map((o, i) => boton(`com:votar:${e.id}:${i}`, recortar(o, 70), Estilo.Secondary, letras[i])), boton(`com:cerrarencuesta:${e.id}`, "Cerrar", Estilo.Danger, "🔒")])
      : [],
  };
}

function vistaSugerencia(s) {
  const votos = JSON.parse(s.votos);
  const si = Object.values(votos).filter((v) => v === 1).length;
  const no = Object.values(votos).filter((v) => v === -1).length;
  const estados = { abierta: ["🗳️ En votación", MARCA.azul], aprobada: ["✅ Aprobada", MARCA.verde], descartada: ["❌ Descartada", MARCA.rojo], hecha: ["🚀 Implementada", MARCA.morado] };
  const [estado, color] = estados[s.estado] ?? estados.abierta;
  return {
    embeds: [
      tarjeta({
        titulo: `💡 ${s.titulo}`,
        texto: s.texto,
        color,
        campos: [
          { nombre: "Estado", valor: estado, enLinea: true },
          { nombre: "Votos", valor: `👍 ${si} · 👎 ${no}`, enLinea: true },
          { nombre: "Propuesta por", valor: `<@${s.usuario}>`, enLinea: true },
        ],
        pie: `Sugerencia #${s.id}`,
      }),
    ],
    components: [
      fila(
        boton(`com:sug:${s.id}:1`, "A favor", Estilo.Success, "👍"),
        boton(`com:sug:${s.id}:-1`, "En contra", Estilo.Danger, "👎"),
        boton(`com:sugestado:${s.id}:aprobada`, "Aprobar", Estilo.Secondary, "✅"),
        boton(`com:sugestado:${s.id}:descartada`, "Descartar", Estilo.Secondary, "❌"),
        boton(`com:sugestado:${s.id}:hecha`, "Implementada", Estilo.Secondary, "🚀"),
      ),
    ],
  };
}

export function panelSugerencias() {
  return {
    embeds: [
      tarjeta({
        titulo: "💡 Sugerencias para HyperEZ",
        texto: "¿Una idea para el lenguaje, la documentación, el servidor o el bot? Propónla y la comunidad votará.\n\nPara propuestas de sintaxis muy concretas usa también el foro de ideas del lenguaje.",
        color: MARCA.amarillo,
      }),
    ],
    components: [fila(boton("com:sugerir", "Nueva sugerencia", Estilo.Success, "💡"))],
  };
}

export async function botones(interaccion) {
  const [, accion, a, b] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  switch (accion) {
    case "publicar":
      if (!esAdmin(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo la administración publica anuncios.")] });
      return interaccion.showModal(formularioPublicar(a));
    case "encuesta":
      if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el staff crea encuestas.")] });
      return interaccion.showModal(
        formulario("com:crearencuesta", "Nueva encuesta", [
          campoTexto("pregunta", "Pregunta", { maximo: 200 }),
          campoTexto("opciones", "Opciones (una por línea, de 2 a 5)", { largo: true, maximo: 400, marcador: "Sí\nNo\nMe da igual" }),
          campoMenu("menciones", "¿Avisar a quien quiere encuestas?", [
            { valor: "si", etiqueta: "Sí, mencionar 📊 Avisos: encuestas", defecto: true },
            { valor: "no", etiqueta: "No mencionar" },
          ]),
        ]),
      );
    case "votar": {
      const e = uno("SELECT * FROM encuestas WHERE id = ?", Number(a));
      if (!e?.abierta) return responder(interaccion, { embeds: [fallo("Esta encuesta está cerrada.")] });
      const votos = JSON.parse(e.votos);
      votos[usuario] = Number(b);
      ejecutar("UPDATE encuestas SET votos = ? WHERE id = ?", JSON.stringify(votos), e.id);
      return interaccion.update(vistaEncuesta({ ...e, votos: JSON.stringify(votos) }));
    }
    case "cerrarencuesta": {
      if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el staff cierra encuestas.")] });
      ejecutar("UPDATE encuestas SET abierta = 0 WHERE id = ?", Number(a));
      return interaccion.update(vistaEncuesta(uno("SELECT * FROM encuestas WHERE id = ?", Number(a))));
    }
    case "sugerir":
      return interaccion.showModal(
        formulario("com:crearsugerencia", "Nueva sugerencia", [
          campoTexto("titulo", "Resumen", { maximo: 120 }),
          campoTexto("texto", "Explícala", { largo: true, maximo: 2000, marcador: "Qué propones, por qué y un ejemplo si es de código" }),
        ]),
      );
    case "sug": {
      const s = uno("SELECT * FROM sugerencias WHERE id = ?", Number(a));
      if (!s) return responder(interaccion, { embeds: [fallo("Sugerencia no encontrada.")] });
      if (s.estado !== "abierta") return responder(interaccion, { embeds: [fallo("Esta sugerencia ya no está en votación.")] });
      const votos = JSON.parse(s.votos);
      votos[usuario] = votos[usuario] === Number(b) ? 0 : Number(b);
      ejecutar("UPDATE sugerencias SET votos = ? WHERE id = ?", JSON.stringify(votos), s.id);
      return interaccion.update(vistaSugerencia({ ...s, votos: JSON.stringify(votos) }));
    }
    case "sugestado": {
      if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Solo el staff decide el estado.")] });
      ejecutar("UPDATE sugerencias SET estado = ? WHERE id = ?", b, Number(a));
      const s = uno("SELECT * FROM sugerencias WHERE id = ?", Number(a));
      const autor = await interaccion.client.users.fetch(s.usuario).catch(() => null);
      autor?.send({ embeds: [tarjeta({ titulo: "💡 Tu sugerencia en HyperEZ", texto: `**${s.titulo}** ahora está: **${b}**.` })] }).catch(() => {});
      return interaccion.update(vistaSugerencia(s));
    }
    case "bug":
      return interaccion.showModal(
        formulario("com:crearbug", "Reportar un bug de HyperEZ", [
          campoTexto("titulo", "Resumen del fallo", { maximo: 100 }),
          campoTexto("version", "Versión y sistema", { maximo: 100, marcador: "hez 2.1.0 · Windows 11" }),
          campoTexto("codigo", "Código mínimo que lo provoca", { largo: true, maximo: 1800 }),
          campoTexto("esperado", "¿Qué esperabas y qué pasó?", { largo: true, maximo: 1000 }),
          campoMenu("area", "Área", [
            { valor: "Compilador", etiqueta: "Compilador", emoji: "🧠" },
            { valor: "Biblioteca", etiqueta: "Biblioteca estándar", emoji: "📦" },
            { valor: "Editores", etiqueta: "Editores y LSP", emoji: "🖥️" },
            { valor: "Instalador", etiqueta: "Instalación", emoji: "💿" },
          ]),
        ]),
      );
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function modales(interaccion) {
  const [, accion, a] = partes(interaccion.customId);
  switch (accion) {
    case "publicar": {
      if (!esAdmin(interaccion.member)) return responder(interaccion, { embeds: [fallo("Sin permiso.")] });
      await interaccion.deferReply({ flags: EFIMERO });
      const r = await publicar(interaccion, a).catch((e) => fallo(e.message));
      return interaccion.editReply({ embeds: [r] });
    }
    case "crearencuesta": {
      if (!esStaff(interaccion.member)) return responder(interaccion, { embeds: [fallo("Sin permiso.")] });
      const opciones = valorTexto(interaccion, "opciones").split("\n").map((o) => o.trim()).filter(Boolean).slice(0, 5);
      if (opciones.length < 2) return responder(interaccion, { embeds: [fallo("Escribe al menos dos opciones, una por línea.")] });
      const destino = interaccion.guild.channels.cache.get(canal("encuestas"));
      if (!destino) return responder(interaccion, { embeds: [fallo("No encuentro el canal de encuestas.")] });
      const r = ejecutar("INSERT INTO encuestas (canal, autor, pregunta, opciones, creado) VALUES (?, ?, ?, ?, ?)", destino.id, interaccion.user.id, valorTexto(interaccion, "pregunta"), JSON.stringify(opciones), ahora());
      const e = uno("SELECT * FROM encuestas WHERE id = ?", Number(r.lastInsertRowid));
      const ping = valoresMenu(interaccion, "menciones")[0] === "si" && rol("ping_encuestas");
      const m = await destino.send({ content: ping ? `<@&${rol("ping_encuestas")}>` : undefined, ...vistaEncuesta(e), allowedMentions: { roles: ping ? [rol("ping_encuestas")] : [] } });
      ejecutar("UPDATE encuestas SET mensaje = ? WHERE id = ?", m.id, e.id);
      return responder(interaccion, { embeds: [tarjeta({ titulo: "📊 Encuesta publicada", texto: `[Ver](${m.url})` })] });
    }
    case "crearsugerencia": {
      const destino = interaccion.guild.channels.cache.get(canal("sugerencias"));
      if (!destino) return responder(interaccion, { embeds: [fallo("No encuentro el canal de sugerencias.")] });
      const r = ejecutar("INSERT INTO sugerencias (usuario, titulo, texto, creado) VALUES (?, ?, ?, ?)", interaccion.user.id, valorTexto(interaccion, "titulo"), valorTexto(interaccion, "texto"), ahora());
      const s = uno("SELECT * FROM sugerencias WHERE id = ?", Number(r.lastInsertRowid));
      const m = await destino.send({ ...vistaSugerencia(s), allowedMentions: { parse: [] } });
      ejecutar("UPDATE sugerencias SET mensaje = ? WHERE id = ?", m.id, s.id);
      await m.startThread({ name: recortar(`💬 ${s.titulo}`, 90), autoArchiveDuration: ThreadAutoArchiveDuration.OneWeek }).catch(() => {});
      return responder(interaccion, { embeds: [tarjeta({ titulo: "💡 ¡Gracias!", texto: `Tu sugerencia está en <#${destino.id}>. [Ver](${m.url})` })] });
    }
    case "crearbug": {
      const foro = interaccion.guild.channels.cache.get(canal("bugs"));
      if (!foro) return responder(interaccion, { embeds: [fallo("No encuentro el foro de bugs.")] });
      const area = valoresMenu(interaccion, "area")[0];
      const cuerpo = [
        `**Versión y sistema:** ${valorTexto(interaccion, "version")}`,
        "",
        "**Código:**",
        "```rust",
        valorTexto(interaccion, "codigo").replaceAll("```", "`​``"),
        "```",
        "**Qué esperaba y qué pasó:**",
        valorTexto(interaccion, "esperado"),
        "",
        `Reportado por <@${interaccion.user.id}>`,
      ].join("\n");
      try {
        let hilo;
        if (foro.type === ChannelType.GuildForum) {
          const etiqueta = foro.availableTags?.find((t) => t.name === area);
          hilo = await foro.threads.create({ name: recortar(valorTexto(interaccion, "titulo"), 100), message: { content: recortar(cuerpo, 2000), allowedMentions: { parse: [] } }, appliedTags: etiqueta ? [etiqueta.id] : [] });
        } else {
          const m = await foro.send({ content: recortar(cuerpo, 2000), allowedMentions: { parse: [] } });
          hilo = await m.startThread({ name: recortar(valorTexto(interaccion, "titulo"), 100) });
        }
        return responder(interaccion, { embeds: [tarjeta({ titulo: "🐛 Bug reportado", texto: `¡Gracias! Lo seguimos en <#${hilo.id}>.` })] });
      } catch (e) {
        return responder(interaccion, { embeds: [fallo(`No he podido crear el reporte: ${e.message}`)] });
      }
    }
    default:
      return responder(interaccion, { embeds: [fallo("Formulario desconocido.")] });
  }
}

export function menuPublicar() {
  return Object.entries(PUBLICACIONES).map(([clave, p]) => boton(`com:publicar:${clave}`, p.etiqueta, Estilo.Secondary, p.emoji));
}
