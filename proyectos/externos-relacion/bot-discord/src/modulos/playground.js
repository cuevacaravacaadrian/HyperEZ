import { AttachmentBuilder } from "discord.js";
import { IDIOMAS, MARCA } from "../config.js";
import { ahora, canal, ejecutar as sql, todos, uno } from "../db.js";
import { EJEMPLOS, ejemplo } from "../playground/ejemplos.js";
import { NOMBRE_VALIDO, ejecutar, esperaPendiente, formatear, idiomaDe } from "../playground/ejecutor.js";
import { traducir } from "../playground/traductor.js";
import {
  EFIMERO,
  Estilo,
  bloqueCodigo,
  boton,
  campoMenu,
  campoTexto,
  fallo,
  fila,
  filas,
  formulario,
  menu,
  partes,
  recortar,
  responder,
  tarjeta,
  valorTexto,
  valoresMenu,
} from "../util.js";
import { sumarXp } from "./niveles.js";

const MAX_PROYECTOS = 25;
const MAX_ARCHIVOS = 8;
const MAX_CODIGO = 4000;

export const PLANTILLAS = {
  es: '#es\n\nprincipal() {\n    escribir("¡Hola, HyperEZ!")\n}\n',
  en: '#en\n\nmain() {\n    print("Hello, HyperEZ!")\n}\n',
  fr: '#fr\n\nprincipal() {\n    afficher("Bonjour, HyperEZ !")\n}\n',
  pt: '#pt\n\nprincipal() {\n    escrever("Olá, HyperEZ!")\n}\n',
  it: '#it\n\nprincipale() {\n    stampa("Ciao, HyperEZ!")\n}\n',
  de: '#de\n\nhaupt() {\n    ausgeben("Hallo, HyperEZ!")\n}\n',
};

function opcionesIdioma(seleccionado) {
  return IDIOMAS.map((i) => ({ valor: i.codigo, etiqueta: i.nombre, emoji: i.bandera, defecto: i.codigo === seleccionado }));
}

function nuevaSesion(usuario, codigo, { entrada = "", proyecto = null, archivo = null } = {}) {
  const r = sql(
    "INSERT INTO sesiones (usuario, idioma, codigo, entrada, proyecto, archivo, creado) VALUES (?, ?, ?, ?, ?, ?, ?)",
    usuario,
    idiomaDe(codigo),
    codigo,
    entrada,
    proyecto,
    archivo,
    ahora(),
  );
  return Number(r.lastInsertRowid);
}

function sesion(id) {
  return uno("SELECT * FROM sesiones WHERE id = ?", Number(id));
}

function proyecto(id) {
  return uno("SELECT * FROM proyectos WHERE id = ?", Number(id));
}

function archivosDe(pid) {
  return todos("SELECT nombre, codigo FROM archivos WHERE proyecto = ? ORDER BY nombre = 'main' DESC, nombre", Number(pid));
}

export function limpiarSesiones() {
  sql("DELETE FROM sesiones WHERE creado < ?", ahora() - 14 * 86400000);
}

function esPublicoEn(interaccion) {
  return interaccion.channelId && interaccion.channelId === canal("playground");
}

export function editor(id, titulo, codigo, entrada = "") {
  return formulario(id, titulo, [
    campoTexto("codigo", "Código HyperEZ", { largo: true, valor: codigo, maximo: MAX_CODIGO, descripcion: "La primera línea (#es, #en…) elige el idioma." }),
    campoTexto("entrada", "Entrada del programa (opcional)", { largo: true, requerido: false, valor: entrada, maximo: 1000, descripcion: "Lo que leerá leer_linea(), una línea por dato." }),
  ]);
}

export function resumenResultado(r) {
  if (r.fase === "compilacion") {
    return { ok: false, titulo: "🧱 No compila", color: MARCA.amarillo, texto: r.diagnostico || "Error de compilación." };
  }
  if (r.tiempoAgotado) return { ok: false, titulo: "⏱️ Tiempo agotado", color: MARCA.rojo };
  if (r.cortado) return { ok: true, titulo: "✂️ Demasiada salida: se ha recortado", color: MARCA.amarillo };
  if (r.codigo === 0) return { ok: true, titulo: "✅ Ejecutado", color: MARCA.verde };
  if (r.codigo === 101) return { ok: false, titulo: "💥 El programa se detuvo", color: MARCA.rojo };
  return { ok: false, titulo: `⚠️ Terminó con código ${r.codigo}`, color: MARCA.rojo };
}

export function mensajeResultado({ r, codigo, autor, sid, titulo, extraBotones = [], mostrarCodigo = true }) {
  const res = resumenResultado(r);
  const campos = [];
  if (mostrarCodigo) campos.push({ nombre: `📝 ${titulo ?? "main.hez"}`, valor: bloqueCodigo(codigo, "rust", 1024) });
  const adjuntos = [];
  if (r.fase === "compilacion") {
    campos.push({ nombre: "🧱 Diagnóstico", valor: bloqueCodigo(res.texto, "", 1024) });
  } else {
    const salida = r.salida ?? "";
    campos.push({ nombre: "📤 Salida", valor: salida.trim() ? bloqueCodigo(salida, "", 1024) : "*(sin salida)*" });
    if (r.errores) campos.push({ nombre: "🧯 Errores", valor: bloqueCodigo(r.errores, "", 1024) });
    if (salida.length > 950 || r.cortado) adjuntos.push(new AttachmentBuilder(Buffer.from(salida, "utf8"), { name: "salida.txt" }));
    for (const img of r.imagenes ?? []) adjuntos.push(new AttachmentBuilder(img.datos, { name: img.nombre }));
  }
  const tiempos = [`compilación ${Math.round(r.msCompilacion ?? 0)} ms`];
  if (r.msEjecucion !== undefined) tiempos.push(`ejecución ${Math.round(r.msEjecucion)} ms`);
  const e = tarjeta({
    titulo: res.titulo,
    color: res.color,
    campos,
    pie: `${autor ? `${autor} · ` : ""}${tiempos.join(" · ")} · modo aislado`,
    imagen: r.imagenes?.[0] ? `attachment://${r.imagenes[0].nombre}` : undefined,
  });
  const botones = sid
    ? [
        boton(`pg:editar:${sid}`, "Editar", Estilo.Primary, "✏️"),
        boton(`pg:repetir:${sid}`, "Ejecutar", Estilo.Success, "▶️"),
        boton(`pg:guardar:${sid}`, "Guardar", Estilo.Secondary, "💾"),
        boton(`pg:formatear:${sid}`, "Formatear", Estilo.Secondary, "🧹"),
        boton(`pg:traducir:${sid}`, "Traducir", Estilo.Secondary, "🌍"),
        boton(`pg:copiar:${sid}`, "Copiar a mi editor", Estilo.Secondary, "📋"),
        boton(`pg:compartir:${sid}`, "Compartir", Estilo.Secondary, "📤"),
        ...extraBotones,
      ]
    : extraBotones;
  return { embeds: [e], files: adjuntos, components: botones.length ? filas(botones) : [] };
}

async function correr(interaccion, { archivos, entrada, sid, titulo, codigoVisible, extraBotones, publico }) {
  const espera = esperaPendiente(interaccion.user.id);
  if (espera > 0) {
    return responder(interaccion, { embeds: [fallo(`Espera ${Math.ceil(espera / 1000)} s antes de ejecutar otra vez.`, "Un momento")] });
  }
  const visible = publico ?? esPublicoEn(interaccion);
  if (!interaccion.deferred && !interaccion.replied) {
    await interaccion.deferReply(visible ? {} : { flags: EFIMERO });
  }
  let r;
  try {
    r = await ejecutar({ archivos, entrada, usuario: interaccion.user.id });
  } catch (e) {
    return interaccion.editReply({ embeds: [fallo(String(e?.message ?? e))] });
  }
  if (r.fase === "ejecucion" && r.codigo === 0) sumarXp(interaccion.member, 3).catch(() => {});
  const mensaje = mensajeResultado({
    r,
    codigo: codigoVisible ?? archivos[0].codigo,
    autor: interaccion.user.username,
    sid,
    titulo,
    extraBotones,
  });
  return interaccion.editReply(mensaje);
}

export async function ejecutarMensaje(mensaje) {
  const { extraerBloques } = await import("../playground/ejecutor.js");
  const bloques = extraerBloques(mensaje.content);
  if (!bloques.length) return false;
  const codigo = bloques[0].slice(0, MAX_CODIGO);
  if (esperaPendiente(mensaje.author.id) > 0) {
    await mensaje.react("⏳").catch(() => {});
    return true;
  }
  await mensaje.channel.sendTyping().catch(() => {});
  const sid = nuevaSesion(mensaje.author.id, codigo);
  let r;
  try {
    r = await ejecutar({ archivos: [{ nombre: "main", codigo }], usuario: mensaje.author.id });
  } catch (e) {
    await mensaje.reply({ embeds: [fallo(String(e?.message ?? e))] });
    return true;
  }
  const respuesta = mensajeResultado({ r, codigo, autor: mensaje.author.username, sid, mostrarCodigo: false });
  await mensaje.reply({ ...respuesta, allowedMentions: { repliedUser: false } });
  return true;
}

export function panelPlayground() {
  return {
    embeds: [
      tarjeta({
        titulo: "▶️ Playground de HyperEZ",
        texto: [
          "Escribe, ejecuta y guarda programas de HyperEZ **sin instalar nada**.",
          "",
          "**✏️ Nuevo programa** abre el editor en tu idioma.",
          "**📁 Mis proyectos** guarda programas con varios archivos.",
          "**📚 Ejemplos** para aprender en segundos.",
          "**🌐 Galería** con los proyectos públicos de la comunidad.",
          "",
          "También puedes escribir aquí un bloque de código:",
          "\\`\\`\\`hez\n#es\nprincipal() {\n    escribir(\"hola\")\n}\n\\`\\`\\`",
          "",
          "🔒 Los programas se compilan en **modo aislado**: sin archivos, procesos ni red, con límite de memoria y tiempo.",
        ].join("\n"),
      }),
    ],
    components: filas([
      boton("pg:nuevo", "Nuevo programa", Estilo.Success, "✏️"),
      boton("pg:proyectos", "Mis proyectos", Estilo.Primary, "📁"),
      boton("pg:ejemplos", "Ejemplos", Estilo.Secondary, "📚"),
      boton("pg:galeria", "Galería", Estilo.Secondary, "🌐"),
      boton("pg:ayuda", "Cómo funciona", Estilo.Secondary, "❓"),
    ]),
  };
}

function vistaProyecto(p, usuarioId) {
  const archivos = archivosDe(p.id);
  const propio = p.usuario === usuarioId;
  const lista = archivos.map((a) => `\`${a.nombre}.hez\` · ${a.codigo.split("\n").length} líneas`).join("\n") || "—";
  const e = tarjeta({
    titulo: `📁 ${p.nombre}`,
    texto: archivos[0] ? bloqueCodigo(archivos[0].codigo, "rust", 1500) : "Proyecto vacío.",
    campos: [
      { nombre: "Archivos", valor: lista, enLinea: true },
      { nombre: "Idioma", valor: IDIOMAS.find((i) => i.codigo === p.idioma)?.nombre ?? p.idioma, enLinea: true },
      { nombre: "Visibilidad", valor: p.publico ? "🌐 Público" : "🔒 Privado", enLinea: true },
      { nombre: "Ejecuciones", valor: String(p.ejecuciones), enLinea: true },
    ],
    pie: `Proyecto #${p.id}`,
  });
  const botones = [boton(`pg:pejecutar:${p.id}`, "Ejecutar", Estilo.Success, "▶️")];
  if (propio) {
    botones.push(
      boton(`pg:peditar:${p.id}`, "Editar archivo", Estilo.Primary, "✏️"),
      boton(`pg:parchivo:${p.id}`, "Nuevo archivo", Estilo.Secondary, "➕"),
      boton(`pg:pentrada:${p.id}`, "Ejecutar con entrada", Estilo.Secondary, "⌨️"),
      boton(`pg:prenombrar:${p.id}`, "Renombrar", Estilo.Secondary, "🏷️"),
      boton(`pg:ppublico:${p.id}`, p.publico ? "Hacer privado" : "Hacer público", Estilo.Secondary, p.publico ? "🔒" : "🌐"),
      boton(`pg:pdescargar:${p.id}`, "Descargar", Estilo.Secondary, "📥"),
      boton(`pg:pquitar:${p.id}`, "Borrar archivo", Estilo.Secondary, "✂️"),
      boton(`pg:pborrar:${p.id}`, "Eliminar proyecto", Estilo.Danger, "🗑️"),
    );
  } else {
    botones.push(boton(`pg:pclonar:${p.id}`, "Copiar a mis proyectos", Estilo.Primary, "📋"), boton(`pg:pdescargar:${p.id}`, "Descargar", Estilo.Secondary, "📥"));
  }
  return { embeds: [e], components: filas(botones) };
}

function listaProyectos(usuarioId) {
  const lista = todos("SELECT * FROM proyectos WHERE usuario = ? ORDER BY actualizado DESC LIMIT 25", usuarioId);
  const e = tarjeta({
    titulo: "📁 Mis proyectos",
    texto: lista.length
      ? lista.map((p) => `${p.publico ? "🌐" : "🔒"} **${p.nombre}** · ${IDIOMAS.find((i) => i.codigo === p.idioma)?.bandera ?? ""} · ${p.ejecuciones} ejecuciones`).join("\n")
      : "Aún no tienes proyectos. Crea uno o guarda un programa del editor con 💾.",
    pie: `${lista.length}/${MAX_PROYECTOS} proyectos`,
  });
  const componentes = [];
  if (lista.length) {
    componentes.push(fila(menu("pg:abrir", "Abrir un proyecto…", lista.map((p) => ({ valor: String(p.id), etiqueta: p.nombre, emoji: p.publico ? "🌐" : "🔒" })))));
  }
  componentes.push(fila(boton("pg:nuevoproyecto", "Nuevo proyecto", Estilo.Success, "➕"), boton("pg:nuevo", "Programa rápido", Estilo.Secondary, "✏️")));
  return { embeds: [e], components: componentes };
}

function crearProyecto(usuario, nombre, codigo) {
  const cuenta = uno("SELECT COUNT(*) AS n FROM proyectos WHERE usuario = ?", usuario).n;
  if (cuenta >= MAX_PROYECTOS) throw new Error(`Tienes el máximo de ${MAX_PROYECTOS} proyectos. Borra alguno antes.`);
  const t = ahora();
  const r = sql(
    "INSERT INTO proyectos (usuario, nombre, idioma, publico, ejecuciones, creado, actualizado) VALUES (?, ?, ?, 0, 0, ?, ?)",
    usuario,
    recortar(nombre, 60),
    idiomaDe(codigo),
    t,
    t,
  );
  const id = Number(r.lastInsertRowid);
  sql("INSERT INTO archivos (proyecto, nombre, codigo) VALUES (?, 'main', ?)", id, codigo);
  return id;
}

function propioOError(interaccion, p) {
  if (!p) {
    responder(interaccion, { embeds: [fallo("Ese proyecto ya no existe.")] });
    return false;
  }
  if (p.usuario !== interaccion.user.id) {
    responder(interaccion, { embeds: [fallo("Solo su autor puede cambiar este proyecto.")] });
    return false;
  }
  return true;
}

function sesionPropiaOError(interaccion, s) {
  if (!s) {
    responder(interaccion, { embeds: [fallo("Esta sesión ha caducado. Abre el editor otra vez.")] });
    return false;
  }
  if (s.usuario !== interaccion.user.id) {
    responder(interaccion, { embeds: [fallo("Este código es de otra persona. Usa 📋 «Copiar a mi editor» para tener tu propia copia.")] });
    return false;
  }
  return true;
}

export async function botones(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  switch (accion) {
    case "nuevo":
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "✏️ Nuevo programa", texto: "¿En qué idioma quieres programar? Se abrirá el editor con una plantilla." })],
        components: [fila(menu("pg:plantilla", "Elige el idioma…", opcionesIdioma("es")))],
      });
    case "ayuda":
      return responder(interaccion, {
        embeds: [
          tarjeta({
            titulo: "❓ Cómo funciona el playground",
            texto: [
              "1. Tu código se compila con el compilador real de HyperEZ (`hez build --aislado`).",
              "2. Se ejecuta en una carpeta temporal con **límite de memoria, CPU y tiempo**.",
              "3. El modo aislado bloquea `std.fs`, `std.os`, `std.window`, `extern` y `unsafe`.",
              "4. Si dibujas con `std.canvas` y guardas un `.bmp`, el bot te devuelve la imagen.",
              "5. Usa el campo **Entrada** para lo que lea `leer_linea()`.",
              "",
              "Los proyectos guardan hasta 8 archivos: `main.hez` y módulos que importas con `usar nombre`.",
            ].join("\n"),
          }),
        ],
      });
    case "proyectos":
      return responder(interaccion, listaProyectos(usuario));
    case "nuevoproyecto":
      return interaccion.showModal(
        formulario("pg:crearproyecto", "Nuevo proyecto", [
          campoTexto("nombre", "Nombre del proyecto", { maximo: 60, marcador: "Mi juego en HyperEZ" }),
          campoMenu("idioma", "Idioma del proyecto", opcionesIdioma("es")),
        ]),
      );
    case "ejemplos":
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "📚 Ejemplos", texto: EJEMPLOS.map((e) => `${e.emoji} **${e.titulo}**: ${e.descripcion}`).join("\n") })],
        components: [fila(menu("pg:ejemplo", "Elige un ejemplo para ejecutarlo…", EJEMPLOS.map((e) => ({ valor: e.clave, etiqueta: e.titulo, emoji: e.emoji, descripcion: e.descripcion }))))],
      });
    case "galeria": {
      const lista = todos("SELECT * FROM proyectos WHERE publico = 1 ORDER BY ejecuciones DESC, actualizado DESC LIMIT 25");
      if (!lista.length) return responder(interaccion, { embeds: [tarjeta({ titulo: "🌐 Galería", texto: "Todavía no hay proyectos públicos. ¡Sé el primero!" })] });
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "🌐 Galería de la comunidad", texto: lista.map((p, i) => `**${i + 1}.** ${p.nombre} · <@${p.usuario}> · ▶️ ${p.ejecuciones}`).join("\n") })],
        components: [fila(menu("pg:abrir", "Ver un proyecto…", lista.map((p) => ({ valor: String(p.id), etiqueta: p.nombre, descripcion: `${p.ejecuciones} ejecuciones` }))))],
      });
    }
    case "editar": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      return interaccion.showModal(editor(`pg:enviar:${s.id}`, "Editar programa", s.codigo, s.entrada));
    }
    case "repetir": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      return correr(interaccion, { archivos: [{ nombre: "main", codigo: s.codigo }], entrada: s.entrada, sid: s.id });
    }
    case "copiar": {
      const s = sesion(arg);
      if (!s) return responder(interaccion, { embeds: [fallo("Esta sesión ha caducado.")] });
      const nueva = nuevaSesion(usuario, s.codigo, { entrada: s.entrada });
      return interaccion.showModal(editor(`pg:enviar:${nueva}`, "Tu copia", s.codigo, s.entrada));
    }
    case "guardar": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      if (s.proyecto && proyecto(s.proyecto)?.usuario === usuario) {
        sql("INSERT INTO archivos (proyecto, nombre, codigo) VALUES (?, ?, ?) ON CONFLICT(proyecto, nombre) DO UPDATE SET codigo = excluded.codigo", s.proyecto, s.archivo ?? "main", s.codigo);
        sql("UPDATE proyectos SET actualizado = ? WHERE id = ?", ahora(), s.proyecto);
        return responder(interaccion, { embeds: [tarjeta({ titulo: "💾 Guardado", texto: `\`${s.archivo ?? "main"}.hez\` actualizado en tu proyecto.` })] });
      }
      return interaccion.showModal(formulario(`pg:guardarcomo:${s.id}`, "Guardar como proyecto", [campoTexto("nombre", "Nombre del proyecto", { maximo: 60 })]));
    }
    case "formatear": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      await interaccion.deferReply({ flags: EFIMERO });
      const f = await formatear(s.codigo);
      if (!f.ok) return interaccion.editReply({ embeds: [fallo(bloqueCodigo(f.mensaje, "", 3500), "No se puede formatear")] });
      sql("UPDATE sesiones SET codigo = ? WHERE id = ?", f.codigo, s.id);
      return interaccion.editReply({
        embeds: [tarjeta({ titulo: "🧹 Formateado con hez fmt", texto: bloqueCodigo(f.codigo, "rust", 3900) })],
        components: [fila(boton(`pg:editar:${s.id}`, "Editar", Estilo.Primary, "✏️"), boton(`pg:repetir:${s.id}`, "Ejecutar", Estilo.Success, "▶️"))],
      });
    }
    case "traducir": {
      const s = sesion(arg);
      if (!s) return responder(interaccion, { embeds: [fallo("Esta sesión ha caducado.")] });
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "🌍 Traducir a otro idioma", texto: "Las palabras clave y los nombres de la biblioteca cambian; tu lógica sigue igual." })],
        components: [fila(menu(`pg:traducira:${s.id}`, "¿A qué idioma?", opcionesIdioma(idiomaDe(s.codigo))))],
      });
    }
    case "compartir": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      const destino = interaccion.guild?.channels?.cache?.get(canal("codigo"));
      if (!destino) return responder(interaccion, { embeds: [fallo("No encuentro el canal para compartir código.")] });
      await destino.send({
        embeds: [tarjeta({ titulo: `📝 Código de ${interaccion.user.username}`, texto: bloqueCodigo(s.codigo, "rust", 3900), color: MARCA.azul })],
        components: [fila(boton(`pg:copiar:${s.id}`, "Copiar a mi editor", Estilo.Primary, "📋"), boton(`pg:repetirpublico:${s.id}`, "Ejecutar", Estilo.Success, "▶️"))],
        allowedMentions: { parse: [] },
      });
      return responder(interaccion, { embeds: [tarjeta({ titulo: "📤 Compartido", texto: `Publicado en <#${destino.id}>.` })] });
    }
    case "repetirpublico": {
      const s = sesion(arg);
      if (!s) return responder(interaccion, { embeds: [fallo("Este código ya no está disponible.")] });
      const propia = nuevaSesion(usuario, s.codigo, { entrada: s.entrada });
      return correr(interaccion, { archivos: [{ nombre: "main", codigo: s.codigo }], entrada: s.entrada, sid: propia, publico: false });
    }
    case "pejecutar":
    case "pentrada": {
      const p = proyecto(arg);
      if (!p || (!p.publico && p.usuario !== usuario)) return responder(interaccion, { embeds: [fallo("No puedes ver ese proyecto.")] });
      if (accion === "pentrada") {
        return interaccion.showModal(formulario(`pg:pconentrada:${p.id}`, "Ejecutar con entrada", [campoTexto("entrada", "Entrada del programa", { largo: true, maximo: 1000 })]));
      }
      sql("UPDATE proyectos SET ejecuciones = ejecuciones + 1 WHERE id = ?", p.id);
      const archivos = archivosDe(p.id);
      return correr(interaccion, { archivos, sid: null, titulo: `${p.nombre} · main.hez`, codigoVisible: archivos[0]?.codigo ?? "", extraBotones: [boton(`pg:pejecutar:${p.id}`, "Otra vez", Estilo.Success, "▶️")] });
    }
    case "peditar":
    case "pquitar": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      const archivos = archivosDe(p.id).filter((a) => accion === "peditar" || a.nombre !== "main");
      if (!archivos.length) return responder(interaccion, { embeds: [fallo("No hay archivos que borrar: `main.hez` es obligatorio.")] });
      return responder(interaccion, {
        components: [fila(menu(`pg:${accion === "peditar" ? "elegirarchivo" : "quitararchivo"}:${p.id}`, accion === "peditar" ? "¿Qué archivo editas?" : "¿Qué archivo borras?", archivos.map((a) => ({ valor: a.nombre, etiqueta: `${a.nombre}.hez` }))))],
      });
    }
    case "parchivo": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      if (archivosDe(p.id).length >= MAX_ARCHIVOS) return responder(interaccion, { embeds: [fallo(`Máximo ${MAX_ARCHIVOS} archivos por proyecto.`)] });
      return interaccion.showModal(
        formulario(`pg:crearchivo:${p.id}`, "Nuevo archivo", [
          campoTexto("nombre", "Nombre (sin .hez)", { maximo: 32, marcador: "utilidades", descripcion: "Minúsculas, números y _. Se importa con «usar nombre»." }),
          campoTexto("codigo", "Código", { largo: true, maximo: MAX_CODIGO, valor: `#${p.idioma}\n\npub doble(x: ${p.idioma === "es" ? "Entero" : "Int"}) -> ${p.idioma === "es" ? "Entero" : "Int"} = x * 2\n` }),
        ]),
      );
    }
    case "prenombrar": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      return interaccion.showModal(formulario(`pg:renombrar:${p.id}`, "Renombrar proyecto", [campoTexto("nombre", "Nuevo nombre", { maximo: 60, valor: p.nombre })]));
    }
    case "ppublico": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      sql("UPDATE proyectos SET publico = ? WHERE id = ?", p.publico ? 0 : 1, p.id);
      return interaccion.update(vistaProyecto(proyecto(p.id), usuario));
    }
    case "pdescargar": {
      const p = proyecto(arg);
      if (!p || (!p.publico && p.usuario !== usuario)) return responder(interaccion, { embeds: [fallo("No puedes ver ese proyecto.")] });
      const archivos = archivosDe(p.id);
      const toml = `[package]\nname = "${p.nombre.toLowerCase().replace(/[^a-z0-9_]+/g, "_").replace(/^_+|_+$/g, "") || "proyecto"}"\nversion = "0.1.0"\nlanguage = "${p.idioma}"\n`;
      return responder(interaccion, {
        content: "Guarda `hez.toml` en una carpeta y los `.hez` en `src/`. Luego: `hez run`.",
        files: [new AttachmentBuilder(Buffer.from(toml), { name: "hez.toml" }), ...archivos.map((a) => new AttachmentBuilder(Buffer.from(a.codigo), { name: `${a.nombre}.hez` }))],
      });
    }
    case "pborrar": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      return responder(interaccion, {
        embeds: [fallo(`¿Seguro que quieres eliminar **${p.nombre}** y todos sus archivos? No se puede deshacer.`, "Eliminar proyecto")],
        components: [fila(boton(`pg:pborrarsi:${p.id}`, "Sí, eliminar", Estilo.Danger, "🗑️"))],
      });
    }
    case "pborrarsi": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      sql("DELETE FROM archivos WHERE proyecto = ?", p.id);
      sql("DELETE FROM proyectos WHERE id = ?", p.id);
      return interaccion.update({ embeds: [tarjeta({ titulo: "🗑️ Eliminado", texto: `El proyecto **${p.nombre}** se ha eliminado.` })], components: [] });
    }
    case "pclonar": {
      const p = proyecto(arg);
      if (!p || !p.publico) return responder(interaccion, { embeds: [fallo("Ese proyecto no es público.")] });
      try {
        const archivos = archivosDe(p.id);
        const id = crearProyecto(usuario, `${p.nombre} (copia)`, archivos[0]?.codigo ?? PLANTILLAS[p.idioma]);
        for (const a of archivos.slice(1)) sql("INSERT INTO archivos (proyecto, nombre, codigo) VALUES (?, ?, ?)", id, a.nombre, a.codigo);
        return responder(interaccion, vistaProyecto(proyecto(id), usuario));
      } catch (e) {
        return responder(interaccion, { embeds: [fallo(e.message)] });
      }
    }
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function menus(interaccion) {
  const [, accion, arg] = partes(interaccion.customId);
  const valor = interaccion.values[0];
  const usuario = interaccion.user.id;
  switch (accion) {
    case "plantilla": {
      const sid = nuevaSesion(usuario, PLANTILLAS[valor] ?? PLANTILLAS.es);
      return interaccion.showModal(editor(`pg:enviar:${sid}`, "Nuevo programa", PLANTILLAS[valor] ?? PLANTILLAS.es));
    }
    case "ejemplo": {
      const e = ejemplo(valor);
      if (!e) return responder(interaccion, { embeds: [fallo("Ejemplo no encontrado.")] });
      const sid = nuevaSesion(usuario, e.codigo, { entrada: e.entrada ?? "" });
      return correr(interaccion, { archivos: [{ nombre: "main", codigo: e.codigo }], entrada: e.entrada ?? "", sid, titulo: `${e.titulo} · main.hez`, publico: false });
    }
    case "abrir": {
      const p = proyecto(valor);
      if (!p || (!p.publico && p.usuario !== usuario)) return responder(interaccion, { embeds: [fallo("No puedes ver ese proyecto.")] });
      return responder(interaccion, vistaProyecto(p, usuario));
    }
    case "elegirarchivo": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      const a = uno("SELECT * FROM archivos WHERE proyecto = ? AND nombre = ?", p.id, valor);
      if (!a) return responder(interaccion, { embeds: [fallo("Ese archivo ya no existe.")] });
      return interaccion.showModal(
        formulario(`pg:guardararchivo:${p.id}:${a.nombre}`, `${a.nombre}.hez`, [campoTexto("codigo", "Código", { largo: true, valor: a.codigo, maximo: MAX_CODIGO })]),
      );
    }
    case "quitararchivo": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p) || valor === "main") return;
      sql("DELETE FROM archivos WHERE proyecto = ? AND nombre = ?", p.id, valor);
      return interaccion.update({ embeds: [tarjeta({ titulo: "✂️ Archivo borrado", texto: `\`${valor}.hez\` ya no está en **${p.nombre}**.` })], components: [] });
    }
    case "traducira": {
      const s = sesion(arg);
      if (!s) return responder(interaccion, { embeds: [fallo("Esta sesión ha caducado.")] });
      let codigo;
      try {
        codigo = traducir(s.codigo, valor);
      } catch (e) {
        return responder(interaccion, { embeds: [fallo(e.message)] });
      }
      const nueva = nuevaSesion(usuario, codigo, { entrada: s.entrada });
      const destino = IDIOMAS.find((i) => i.codigo === valor);
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: `🌍 En ${destino?.nombre ?? valor} ${destino?.bandera ?? ""}`, texto: bloqueCodigo(codigo, "rust", 3900) })],
        components: [fila(boton(`pg:repetir:${nueva}`, "Ejecutar", Estilo.Success, "▶️"), boton(`pg:editar:${nueva}`, "Editar", Estilo.Primary, "✏️"), boton(`pg:guardar:${nueva}`, "Guardar", Estilo.Secondary, "💾"))],
      });
    }
    default:
      return responder(interaccion, { embeds: [fallo("Opción desconocida.")] });
  }
}

export async function modales(interaccion) {
  const [, accion, arg, extra] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  switch (accion) {
    case "enviar": {
      const codigo = valorTexto(interaccion, "codigo");
      const entrada = valorTexto(interaccion, "entrada");
      let s = sesion(arg);
      if (!s || s.usuario !== usuario) {
        s = sesion(nuevaSesion(usuario, codigo, { entrada }));
      } else {
        sql("UPDATE sesiones SET codigo = ?, entrada = ?, idioma = ? WHERE id = ?", codigo, entrada, idiomaDe(codigo), s.id);
      }
      return correr(interaccion, { archivos: [{ nombre: "main", codigo }], entrada, sid: s.id });
    }
    case "guardarcomo": {
      const s = sesion(arg);
      if (!sesionPropiaOError(interaccion, s)) return;
      try {
        const id = crearProyecto(usuario, valorTexto(interaccion, "nombre"), s.codigo);
        sql("UPDATE sesiones SET proyecto = ?, archivo = 'main' WHERE id = ?", id, s.id);
        return responder(interaccion, vistaProyecto(proyecto(id), usuario));
      } catch (e) {
        return responder(interaccion, { embeds: [fallo(e.message)] });
      }
    }
    case "crearproyecto": {
      const idioma = valoresMenu(interaccion, "idioma")[0] ?? "es";
      try {
        const id = crearProyecto(usuario, valorTexto(interaccion, "nombre"), PLANTILLAS[idioma] ?? PLANTILLAS.es);
        return responder(interaccion, vistaProyecto(proyecto(id), usuario));
      } catch (e) {
        return responder(interaccion, { embeds: [fallo(e.message)] });
      }
    }
    case "guardararchivo": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      const codigo = valorTexto(interaccion, "codigo");
      sql("UPDATE archivos SET codigo = ? WHERE proyecto = ? AND nombre = ?", codigo, p.id, extra);
      sql("UPDATE proyectos SET actualizado = ?, idioma = ? WHERE id = ?", ahora(), extra === "main" ? idiomaDe(codigo, p.idioma) : p.idioma, p.id);
      return responder(interaccion, vistaProyecto(proyecto(p.id), usuario));
    }
    case "crearchivo": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      const nombre = valorTexto(interaccion, "nombre").toLowerCase();
      if (!NOMBRE_VALIDO.test(nombre) || nombre === "main") {
        return responder(interaccion, { embeds: [fallo("El nombre debe empezar por una letra y usar solo minúsculas, números y `_` (y no puede ser `main`).")] });
      }
      if (archivosDe(p.id).length >= MAX_ARCHIVOS) return responder(interaccion, { embeds: [fallo(`Máximo ${MAX_ARCHIVOS} archivos por proyecto.`)] });
      sql("INSERT INTO archivos (proyecto, nombre, codigo) VALUES (?, ?, ?) ON CONFLICT(proyecto, nombre) DO UPDATE SET codigo = excluded.codigo", p.id, nombre, valorTexto(interaccion, "codigo"));
      sql("UPDATE proyectos SET actualizado = ? WHERE id = ?", ahora(), p.id);
      return responder(interaccion, vistaProyecto(proyecto(p.id), usuario));
    }
    case "renombrar": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      sql("UPDATE proyectos SET nombre = ?, actualizado = ? WHERE id = ?", recortar(valorTexto(interaccion, "nombre"), 60), ahora(), p.id);
      return responder(interaccion, vistaProyecto(proyecto(p.id), usuario));
    }
    case "pconentrada": {
      const p = proyecto(arg);
      if (!propioOError(interaccion, p)) return;
      sql("UPDATE proyectos SET ejecuciones = ejecuciones + 1 WHERE id = ?", p.id);
      const archivos = archivosDe(p.id);
      return correr(interaccion, { archivos, entrada: valorTexto(interaccion, "entrada"), sid: null, titulo: `${p.nombre} · main.hez`, codigoVisible: archivos[0]?.codigo ?? "" });
    }
    default:
      return responder(interaccion, { embeds: [fallo("Formulario desconocido.")] });
  }
}

export async function comandoEjecutar(interaccion) {
  const sid = nuevaSesion(interaccion.user.id, PLANTILLAS.es);
  return interaccion.showModal(editor(`pg:enviar:${sid}`, "Editor de HyperEZ", PLANTILLAS.es));
}

export async function comandoProyectos(interaccion) {
  return responder(interaccion, listaProyectos(interaccion.user.id));
}
