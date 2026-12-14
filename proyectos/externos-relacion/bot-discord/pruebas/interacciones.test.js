import assert from "node:assert/strict";
import test from "node:test";
import { ChannelType, PermissionFlagsBits as P } from "discord.js";
import { abrir, ajuste, guardarAjuste, uno } from "../src/db.js";
import * as comunidad from "../src/modulos/comunidad.js";
import * as diversion from "../src/modulos/diversion.js";
import * as moderacion from "../src/modulos/moderacion.js";
import * as panel from "../src/modulos/panel.js";
import * as playground from "../src/modulos/playground.js";
import * as solicitudes from "../src/modulos/solicitudes.js";
import * as tickets from "../src/modulos/tickets.js";
import * as verificacion from "../src/modulos/verificacion.js";
import { PANELES, publicarPaneles } from "../src/servidor/mensajes.js";
import { ROLES, CATEGORIAS } from "../src/servidor/plantilla.js";

const MODULOS = { pan: panel, pg: playground, ver: verificacion, tk: tickets, sol: solicitudes, mod: moderacion, com: comunidad, div: diversion };

function validar(datos) {
  if (!datos || typeof datos !== "object") return;
  if (typeof datos.toJSON === "function") {
    datos.toJSON();
    return;
  }
  for (const e of datos.embeds ?? []) {
    const j = e.toJSON ? e.toJSON() : e;
    assert.ok(!j.description || j.description.length <= 4096, "descripción demasiado larga");
    assert.ok((j.fields ?? []).length <= 25);
    for (const f of j.fields ?? []) assert.ok(f.value.length <= 1024 && f.value.length > 0, `campo ${f.name} con ${f.value.length} caracteres`);
  }
  assert.ok((datos.components ?? []).length <= 5, "más de 5 filas");
  for (const c of datos.components ?? []) {
    const j = c.toJSON ? c.toJSON() : c;
    assert.ok(j.components.length <= 5, "más de 5 componentes en una fila");
    for (const x of j.components) {
      if (x.custom_id) {
        assert.ok(x.custom_id.length <= 100);
        assert.ok(MODULOS[x.custom_id.split(":")[0]], `custom_id sin módulo: ${x.custom_id}`);
      }
    }
  }
}

function crearServidor() {
  let n = 5000;
  const id = () => String(n++);
  const canales = new Map();
  const enviados = [];
  const crearCanal = (nombre, tipo = ChannelType.GuildText) => {
    const c = {
      id: id(),
      name: nombre,
      type: tipo,
      enviados: [],
      messages: { fetch: async () => null },
      permissionOverwrites: { cache: new Map(), edit: async () => {} },
      async send(d) {
        validar(d);
        c.enviados.push(d);
        enviados.push({ canal: nombre, d });
        const m = { id: id(), url: "https://discord.com/x", pin: async () => {}, startThread: async () => ({ id: id() }), crosspost: async () => {}, edit: async () => {} };
        return m;
      },
      threads: {
        create: async (o) => {
          validar(o.message);
          enviados.push({ canal: nombre, d: o.message });
          return { id: id(), pin: async () => {}, setLocked: async () => {} };
        },
      },
      availableTags: [],
      setRateLimitPerUser: async () => {},
      bulkDelete: async (k) => new Map(Array.from({ length: k }, (_, i) => [i, i])),
      delete: async () => {},
    };
    canales.set(c.id, c);
    return c;
  };
  const roles = {};
  for (const r of ROLES) roles[r.clave] = id();
  const mapa = {};
  for (const cat of CATEGORIAS) {
    mapa[cat.clave] = crearCanal(cat.nombre, ChannelType.GuildCategory).id;
    for (const c of cat.canales) mapa[c.clave] = crearCanal(c.nombre, c.tipo).id;
  }
  guardarAjuste("roles", roles);
  guardarAjuste("canales", mapa);
  const guild = {
    id: "g",
    name: "HyperEZ",
    ownerId: "dueno",
    memberCount: 42,
    iconURL: () => null,
    roles: { everyone: { id: "g" } },
    channels: {
      cache: canales,
      fetch: async (i) => (i ? canales.get(i) ?? null : canales),
      create: async (o) => crearCanal(o.name, o.type),
    },
  };
  const miembros = new Map();
  guild.members = {
    me: { id: "bot" },
    fetch: async (i) => miembros.get(i) ?? null,
    ban: async () => {},
  };
  const crearMiembro = (idMiembro, { admin = false, rolesIniciales = [] } = {}) => {
    const cache = new Map(rolesIniciales.map((r) => [roles[r], { id: roles[r] }]));
    const m = {
      id: idMiembro,
      displayName: `persona${idMiembro}`,
      guild,
      user: { id: idMiembro, username: `persona${idMiembro}`, tag: `persona${idMiembro}#0001`, createdTimestamp: Date.now() - 86400000 * 365, bot: false, displayAvatarURL: () => "https://cdn.discordapp.com/embed/avatars/0.png" },
      roles: {
        cache,
        highest: { position: admin ? 100 : 1 },
        add: async (lista) => (Array.isArray(lista) ? lista : [lista]).forEach((r) => cache.set(r, { id: r })),
        remove: async (lista) => (Array.isArray(lista) ? lista : [lista]).forEach((r) => cache.delete(r)),
      },
      permissions: { has: (p) => admin && p === P.Administrator },
      displayAvatarURL: () => "https://cdn.discordapp.com/embed/avatars/0.png",
      moderatable: true,
      kickable: true,
      timeout: async () => {},
      kick: async () => {},
      send: async () => {},
    };
    miembros.set(idMiembro, m);
    return m;
  };
  return { guild, roles, mapa, canales, crearMiembro, enviados };
}

function interaccion(servidor, miembro, { tipo, customId, values = [], campos = {}, menusModal = {}, canalId, opciones = {} }) {
  const registro = { respuestas: [], modal: null, actualizado: null };
  const guardar = (clase) => async (d) => {
    const datos = typeof d === "string" ? { content: d } : d;
    validar(datos);
    registro.respuestas.push({ clase, datos });
    if (clase === "reply" || clase === "deferReply") i.replied = clase === "reply" || i.replied;
    if (clase === "deferReply") i.deferred = true;
    return { id: "m" };
  };
  const i = {
    customId,
    values,
    guild: servidor.guild,
    member: miembro,
    user: miembro.user,
    channelId: canalId ?? servidor.mapa.comandos,
    channel: servidor.canales.get(canalId ?? servidor.mapa.comandos),
    deferred: false,
    replied: false,
    client: { users: { fetch: async () => ({ send: async () => {} }) }, uptime: 1000, ws: { ping: 30 } },
    options: { getUser: (k) => opciones[k] ?? null },
    fields: {
      getTextInputValue: (k) => {
        if (!(k in campos)) throw new Error(`sin campo ${k}`);
        return campos[k];
      },
      getStringSelectValues: (k) => menusModal[k] ?? [],
    },
    isRepliable: () => true,
    isChatInputCommand: () => tipo === "comando",
    isButton: () => tipo === "boton",
    isStringSelectMenu: () => tipo === "menu",
    isModalSubmit: () => tipo === "modal",
    reply: guardar("reply"),
    deferReply: guardar("deferReply"),
    editReply: guardar("editReply"),
    followUp: guardar("followUp"),
    update: async (d) => {
      validar(d);
      registro.actualizado = d;
      registro.respuestas.push({ clase: "update", datos: d });
    },
    showModal: async (m) => {
      const j = m.toJSON();
      assert.ok(j.custom_id && MODULOS[j.custom_id.split(":")[0]], `modal sin módulo: ${j.custom_id}`);
      assert.ok(j.title.length <= 45);
      registro.modal = j;
    },
  };
  return { i, registro };
}

async function pulsar(servidor, miembro, customId, extra = {}) {
  const tipo = extra.tipo ?? "boton";
  const { i, registro } = interaccion(servidor, miembro, { tipo, customId, ...extra });
  const modulo = MODULOS[customId.split(":")[0]];
  const f = tipo === "boton" ? modulo.botones : tipo === "menu" ? modulo.menus : modulo.modales;
  await f(i);
  return registro;
}

function ultimoTexto(registro) {
  const r = registro.respuestas.at(-1)?.datos;
  return JSON.stringify(r?.embeds?.map((e) => (e.toJSON ? e.toJSON() : e)) ?? r);
}

test("el panel se abre y todas sus secciones se dibujan para miembros, staff y propietario", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const miembro = s.crearMiembro("1", { rolesIniciales: ["verificado"] });
  const moderador = s.crearMiembro("2", { rolesIniciales: ["verificado", "moderador"] });
  const dueno = s.crearMiembro("dueno", { admin: true });
  for (const m of [miembro, moderador, dueno]) {
    const { i, registro } = interaccion(s, m, { tipo: "comando" });
    await panel.comandoPanel(i);
    const json = registro.respuestas[0].datos.components[0].toJSON();
    const secciones = json.components[0].options.map((o) => o.value);
    if (m === miembro) assert.ok(!secciones.includes("moderacion") && !secciones.includes("servidor"));
    if (m === moderador) assert.ok(secciones.includes("moderacion") && !secciones.includes("servidor"));
    if (m === dueno) assert.ok(secciones.includes("servidor") && secciones.includes("publicar"));
    for (const sec of secciones) {
      const r = await pulsar(s, m, "pan:seccion", { tipo: "menu", values: [sec] });
      assert.ok(r.actualizado, `sección ${sec}`);
    }
  }
  const r = await pulsar(s, dueno, "pan:seccion", { tipo: "menu", values: ["servidor"] });
  const boton = r.actualizado.components[1].toJSON().components[0];
  assert.equal(boton.disabled, false);
  guardarAjuste("configuracion", { hecha: true, fecha: Date.now() });
  const r2 = await pulsar(s, dueno, "pan:seccion", { tipo: "menu", values: ["servidor"] });
  assert.equal(r2.actualizado.components[1].toJSON().components[0].disabled, true);
  const r3 = await pulsar(s, dueno, "pan:configurar");
  assert.equal(r3.modal, null);
  assert.match(ultimoTexto(r3), /ya se configur/);
});

test("un miembro no puede configurar el servidor ni con la confirmación", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const miembro = s.crearMiembro("1", { rolesIniciales: ["verificado"] });
  const r = await pulsar(s, miembro, "pan:confirmar", { tipo: "modal", campos: { confirmacion: "CONFIGURAR HYPEREZ" } });
  assert.match(ultimoTexto(r), /propietario/);
  assert.equal(ajuste("configuracion", {}).enCurso, undefined);
});

test("bienvenida completa: preguntas, captcha y roles personalizados", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const nuevo = s.crearMiembro("7");
  await pulsar(s, nuevo, "ver:empezar");
  await pulsar(s, nuevo, "ver:busca", { tipo: "menu", values: ["aprender", "contribuir"] });
  await pulsar(s, nuevo, "ver:experiencia", { tipo: "menu", values: ["exp_principiante"] });
  await pulsar(s, nuevo, "ver:idiomas", { tipo: "menu", values: ["lang_es", "lang_en"] });
  const paso5 = await pulsar(s, nuevo, "ver:avisos", { tipo: "menu", values: ["ping_versiones", "ping_retos"] });
  assert.match(JSON.stringify(paso5.actualizado.embeds[0].toJSON()), /Paso 5/);
  const mal = await pulsar(s, nuevo, "ver:verificar");
  await pulsar(s, nuevo, "ver:captcha", { tipo: "modal", campos: { respuesta: "999" } });
  assert.ok(!nuevo.roles.cache.has(s.roles.verificado));
  assert.ok(mal.modal);
  const v = await pulsar(s, nuevo, "ver:verificar");
  const [a, b] = v.modal.components[0].label.match(/\d+/g).map(Number);
  const r = await pulsar(s, nuevo, "ver:captcha", { tipo: "modal", campos: { respuesta: String(a + b) } });
  for (const clave of ["verificado", "aprender", "contribuir", "exp_principiante", "lang_es", "lang_en", "ping_versiones", "ping_retos"]) {
    assert.ok(nuevo.roles.cache.has(s.roles[clave]), clave);
  }
  assert.ok(!nuevo.roles.cache.has(s.roles.ping_github));
  assert.match(ultimoTexto(r), /Bienvenido/);
  assert.equal(uno("SELECT verificado FROM perfiles WHERE usuario = '7'").verificado, 1);
  await pulsar(s, nuevo, "ver:soloavisos");
  await pulsar(s, nuevo, "ver:soloavisosmenu", { tipo: "menu", values: ["ping_github"] });
  assert.ok(nuevo.roles.cache.has(s.roles.ping_github));
  assert.ok(!nuevo.roles.cache.has(s.roles.ping_versiones));
  assert.ok(nuevo.roles.cache.has(s.roles.verificado));
});

test("playground: editor, ejecución, guardar, proyectos, traducir y galería", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const m = s.crearMiembro("8", { rolesIniciales: ["verificado"] });
  await pulsar(s, m, "pg:nuevo");
  const editor = await pulsar(s, m, "pg:plantilla", { tipo: "menu", values: ["es"] });
  const sid = editor.modal.custom_id.split(":")[2];
  const codigo = '#es\n\nprincipal() {\n    escribir("hola desde el test")\n}\n';
  const r = await pulsar(s, m, `pg:enviar:${sid}`, { tipo: "modal", campos: { codigo, entrada: "" }, canalId: s.mapa.playground });
  assert.match(ultimoTexto(r), /hola desde el test/);
  assert.equal(r.respuestas[0].clase, "deferReply");
  assert.equal(r.respuestas[0].datos.flags, undefined);
  const guardar = await pulsar(s, m, `pg:guardar:${sid}`);
  assert.ok(guardar.modal);
  const p = await pulsar(s, m, `pg:guardarcomo:${sid}`, { tipo: "modal", campos: { nombre: "Mi primer proyecto" } });
  assert.match(ultimoTexto(p), /Mi primer proyecto/);
  const proyecto = uno("SELECT * FROM proyectos WHERE usuario = '8'");
  assert.ok(proyecto);
  await pulsar(s, m, `pg:parchivo:${proyecto.id}`);
  await pulsar(s, m, `pg:crearchivo:${proyecto.id}`, { tipo: "modal", campos: { nombre: "util", codigo: "#es\n\npub doble(x: Entero) -> Entero = x * 2\n" } });
  await pulsar(s, m, `pg:guardararchivo:${proyecto.id}:main`, { tipo: "modal", campos: { codigo: '#es\n\nusar util\n\nprincipal() {\n    escribir(util.doble(21))\n}\n' } });
  await new Promise((res) => setTimeout(res, 4100));
  const ejecucion = await pulsar(s, m, `pg:pejecutar:${proyecto.id}`);
  assert.match(ultimoTexto(ejecucion), /42/);
  const otro = s.crearMiembro("9", { rolesIniciales: ["verificado"] });
  const ajeno = await pulsar(s, otro, `pg:pejecutar:${proyecto.id}`);
  assert.match(ultimoTexto(ajeno), /No puedes/);
  await pulsar(s, m, `pg:ppublico:${proyecto.id}`);
  const galeria = await pulsar(s, otro, "pg:galeria");
  assert.match(ultimoTexto(galeria), /Mi primer proyecto/);
  const clon = await pulsar(s, otro, `pg:pclonar:${proyecto.id}`);
  assert.match(ultimoTexto(clon), /copia/);
  const trad = await pulsar(s, m, `pg:traducira:${sid}`, { tipo: "menu", values: ["de"] });
  assert.match(ultimoTexto(trad), /ausgeben/);
  const robo = await pulsar(s, otro, `pg:editar:${sid}`);
  assert.equal(robo.modal, null);
  const descarga = await pulsar(s, m, `pg:pdescargar:${proyecto.id}`);
  assert.equal(descarga.respuestas[0].datos.files.length, 3);
});

test("retos: una solución correcta suma XP una sola vez", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const m = s.crearMiembro("10", { rolesIniciales: ["verificado"] });
  const { RETOS } = await import("../src/playground/retos.js");
  const reto = RETOS.find((r) => r.id === "suma");
  const mal = await pulsar(s, m, "div:enviar:suma", { tipo: "modal", campos: { codigo: "#es\n\nprincipal() {\n    escribir(5000)\n}\n" } });
  assert.match(ultimoTexto(mal), /Casi/);
  await new Promise((res) => setTimeout(res, 4100));
  const bien = await pulsar(s, m, "div:enviar:suma", { tipo: "modal", campos: { codigo: reto.solucion } });
  assert.match(ultimoTexto(bien), /superado/);
  const xp = uno("SELECT xp FROM niveles WHERE usuario = '10'").xp;
  assert.ok(xp >= reto.xp);
  await new Promise((res) => setTimeout(res, 4100));
  await pulsar(s, m, "div:enviar:suma", { tipo: "modal", campos: { codigo: reto.solucion } });
  assert.equal(uno("SELECT xp FROM niveles WHERE usuario = '10'").xp, xp);
  for (const b of ["div:quiz", "div:adivina", "div:bola", "div:dado", "div:moneda", "div:dato", "div:mios", "div:retos"]) await pulsar(s, m, b);
  const q = await pulsar(s, m, "div:respuesta:0:0");
  assert.match(JSON.stringify(q.actualizado.embeds[0].toJSON()), /Correcto/);
});

test("tickets, solicitudes, sugerencias, encuestas, anuncios y moderación", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const m = s.crearMiembro("11", { rolesIniciales: ["verificado"] });
  const dueno = s.crearMiembro("dueno", { admin: true });
  const formulario = await pulsar(s, m, "tk:tipo", { tipo: "menu", values: ["bug"] });
  assert.ok(formulario.modal);
  const abierto = await pulsar(s, m, "tk:abrir:bug", { tipo: "modal", campos: { asunto: "Falla el compilador", detalle: "hez 2.1.0" } });
  assert.match(ultimoTexto(abierto), /Ticket abierto/);
  const t = uno("SELECT * FROM tickets WHERE usuario = '11'");
  assert.ok(t.canal);
  const reclamar = await pulsar(s, m, `tk:reclamar:${t.id}`);
  assert.match(ultimoTexto(reclamar), /equipo/);
  await pulsar(s, dueno, `tk:reclamar:${t.id}`);
  await pulsar(s, m, "sol:abrir");
  await pulsar(s, m, "sol:enviar", { tipo: "modal", campos: { experiencia: "Rust", motivo: "Me encanta", enlaces: "", tiempo: "5 h" }, menusModal: { areas: ["compilador"] } });
  const sol = uno("SELECT * FROM solicitudes WHERE usuario = '11'");
  assert.equal(sol.estado, "pendiente");
  const noAdmin = await pulsar(s, m, `sol:aceptar:${sol.id}`);
  assert.match(ultimoTexto(noAdmin), /administraci/);
  await pulsar(s, dueno, `sol:aceptar:${sol.id}`);
  assert.ok(m.roles.cache.has(s.roles.colaborador));
  await pulsar(s, m, "com:crearsugerencia", { tipo: "modal", campos: { titulo: "Rangos como valores", texto: "Que (1..10).filtrar funcione" } });
  const sug = uno("SELECT * FROM sugerencias");
  await pulsar(s, m, `com:sug:${sug.id}:1`);
  assert.equal(JSON.parse(uno("SELECT votos FROM sugerencias").votos)["11"], 1);
  const negado = await pulsar(s, m, "com:publicar:version");
  assert.equal(negado.modal, null);
  const form = await pulsar(s, dueno, "com:publicar:version");
  assert.ok(form.modal);
  await pulsar(s, dueno, "com:publicar:version", { tipo: "modal", campos: { titulo: "HyperEZ 2.2.0", texto: "Novedades", enlace: "" }, menusModal: { menciones: ["tema"], idiomas: ["es"] } });
  const anuncio = s.enviados.find((e) => e.canal === "🚀・versiones");
  assert.ok(anuncio.d.content.includes(`<@&${s.roles.ping_versiones}>`));
  assert.ok(anuncio.d.content.includes(`<@&${s.roles.lang_es}>`));
  assert.ok(!anuncio.d.content.includes("@everyone"));
  await pulsar(s, dueno, "com:crearencuesta", { tipo: "modal", campos: { pregunta: "¿Siguiente idioma?", opciones: "Catalán\nJaponés" }, menusModal: { menciones: ["si"] } });
  const enc = uno("SELECT * FROM encuestas");
  await pulsar(s, m, `com:votar:${enc.id}:1`);
  assert.equal(JSON.parse(uno("SELECT votos FROM encuestas").votos)["11"], 1);
  const modNo = await pulsar(s, m, "mod:accion:aviso");
  assert.equal(modNo.modal, null);
  await pulsar(s, dueno, "mod:accion:silencio");
  const aviso = await pulsar(s, dueno, "mod:hacer:aviso", { tipo: "modal", campos: { usuario: "<@11>", motivo: "spam" } });
  assert.match(ultimoTexto(aviso), /Aviso/);
  await pulsar(s, dueno, "mod:filtro");
  assert.equal(moderacion.ajustesFiltro().enlaces, false);
  await pulsar(s, dueno, "com:bug");
  await pulsar(s, m, "com:crearbug", { tipo: "modal", campos: { titulo: "Fallo", version: "2.1.0", codigo: "x", esperado: "y" }, menusModal: { area: ["Compilador"] } });
});

test("los paneles fijos se publican en sus canales", async () => {
  abrir(":memory:");
  const s = crearServidor();
  const r = await publicarPaneles(s.guild);
  assert.equal(r.filter((x) => x.startsWith("✅")).length, PANELES.length, r.join("\n"));
  const otra = await publicarPaneles(s.guild);
  assert.ok(!otra.some((x) => x.includes("anuncio")));
});
