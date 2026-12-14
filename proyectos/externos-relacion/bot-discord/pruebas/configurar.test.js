import assert from "node:assert/strict";
import test from "node:test";
import { ChannelType, PermissionFlagsBits as P } from "discord.js";
import { abrir, ajuste } from "../src/db.js";
import { configurarServidor, estadoConfiguracion } from "../src/servidor/configurar.js";
import { CATEGORIAS, ROLES } from "../src/servidor/plantilla.js";

function servidorFalso() {
  let siguiente = 1000;
  const id = () => String(siguiente++);
  const registro = { borradosCanales: [], borradosRoles: [], rolesCreados: [], canalesCreados: [], ediciones: [], posiciones: null, reglas: [], dadosAlDueno: [] };
  const guild = { id: "g", ownerId: "dueno", features: [], name: "Prueba" };
  const everyone = { id: "g", name: "@everyone", position: 0, managed: false, permisos: null, setPermissions: async (p) => (everyone.permisos = p.bitfield) };
  const roles = new Map([["g", everyone]]);
  const nuevoRol = (nombre, posicion, managed = false) => {
    const r = { id: id(), name: nombre, position: posicion, managed, delete: async () => { registro.borradosRoles.push(nombre); roles.delete(r.id); } };
    roles.set(r.id, r);
    return r;
  };
  nuevoRol("Viejo", 3);
  nuevoRol("Rol del bot", 50, true);
  nuevoRol("Encima del bot", 60);
  const canales = new Map();
  const nuevoCanal = (opciones) => {
    const c = {
      id: id(),
      name: opciones.name,
      type: opciones.type,
      parentId: opciones.parent ?? null,
      opciones,
      delete: async () => { registro.borradosCanales.push(c.name); canales.delete(c.id); },
    };
    canales.set(c.id, c);
    return c;
  };
  nuevoCanal({ name: "general", type: ChannelType.GuildText });
  nuevoCanal({ name: "Canales de texto", type: ChannelType.GuildCategory });
  guild.roles = {
    everyone,
    fetch: async () => new Map(roles),
    create: async (o) => {
      registro.rolesCreados.push(o.name);
      const r = nuevoRol(o.name, 1);
      r.opciones = o;
      return r;
    },
  };
  guild.channels = {
    cache: canales,
    fetch: async () => new Map(canales),
    create: async (o) => {
      if ((o.type === ChannelType.GuildForum || o.type === ChannelType.GuildAnnouncement) && !guild.features.includes("COMMUNITY")) {
        throw new Error("hace falta el modo Comunidad");
      }
      registro.canalesCreados.push(o.name);
      return nuevoCanal(o);
    },
    setPositions: async (p) => (registro.posiciones = p),
  };
  const dueno = { id: "dueno", roles: { add: async (r) => registro.dadosAlDueno.push(...r) } };
  guild.members = {
    me: { id: "bot", permissions: { has: (p) => p === P.Administrator }, roles: { highest: { position: 50 } } },
    fetch: async (i) => (i === "dueno" ? dueno : null),
  };
  guild.edit = async (o) => {
    registro.ediciones.push(o);
    if (o.features?.includes("COMMUNITY")) {
      assert.ok(o.rulesChannel, "Comunidad sin canal de normas");
      assert.ok(o.publicUpdatesChannel, "Comunidad sin canal de avisos");
      guild.features = o.features;
    }
    return guild;
  };
  guild.autoModerationRules = { fetch: async () => new Map(), create: async (r) => { registro.reglas.push(r); return r; } };
  return { guild, registro, canales, roles };
}

test("configurar el servidor borra lo viejo y crea HyperEZ completo", async () => {
  abrir(":memory:");
  const { guild, registro, canales } = servidorFalso();
  const pasos = [];
  const r = await configurarServidor(guild, { avisar: async (t) => pasos.push(t) });
  assert.deepEqual(r.errores, []);
  assert.deepEqual(registro.borradosCanales.sort(), ["Canales de texto", "general"]);
  assert.deepEqual(registro.borradosRoles, ["Viejo"]);
  assert.deepEqual(r.rolesIntocables, ["Encima del bot"]);
  assert.equal(registro.rolesCreados.length, ROLES.length);
  assert.equal(registro.rolesCreados[0], ROLES.at(-1).nombre);
  assert.equal(registro.rolesCreados.at(-1), ROLES[0].nombre);
  assert.ok(guild.features.includes("COMMUNITY"));
  const total = CATEGORIAS.reduce((n, c) => n + 1 + c.canales.length, 0);
  assert.equal(registro.canalesCreados.length, total);
  const guardados = ajuste("canales");
  for (const cat of CATEGORIAS) {
    assert.ok(guardados[cat.clave], cat.clave);
    for (const c of cat.canales) assert.ok(guardados[c.clave], c.clave);
  }
  const roles = ajuste("roles");
  assert.equal(Object.keys(roles).length, ROLES.length);
  const sobrescritura = (claveCanal, idRol) => canales.get(guardados[claveCanal]).opciones.permissionOverwrites.find((o) => o.id === idRol);
  assert.ok(sobrescritura("cat_bienvenida", "g").allow.has(P.ViewChannel));
  assert.ok(sobrescritura("cat_comunidad", "g").deny.has(P.ViewChannel));
  assert.ok(sobrescritura("cat_comunidad", "g").deny.has(P.AttachFiles));
  assert.ok(sobrescritura("general", roles.verificado).allow.has(P.SendMessages));
  assert.ok(sobrescritura("anuncios", roles.verificado).deny.has(P.SendMessages));
  assert.ok(sobrescritura("anuncios", roles.moderador).deny.has(P.SendMessages));
  assert.ok(sobrescritura("anuncios", roles.admin).allow.has(P.SendMessages));
  assert.ok(sobrescritura("github", roles.verificado).deny.has(P.SendMessages));
  assert.ok(sobrescritura("playground", roles.verificado).allow.has(P.UseApplicationCommands));
  assert.ok(sobrescritura("general", "g").deny.has(P.UseExternalApps));
  assert.ok(sobrescritura("staff", "g").deny.has(P.ViewChannel));
  assert.ok(!sobrescritura("staff", roles.verificado));
  assert.ok(sobrescritura("core_general", roles.core).allow.has(P.ViewChannel));
  assert.ok(!sobrescritura("core_general", roles.moderador));
  assert.ok(sobrescritura("escaparate", roles.programador).allow.has(P.AttachFiles));
  assert.equal(canales.get(guardados.bugs).type, ChannelType.GuildForum);
  assert.equal(canales.get(guardados.anuncios).type, ChannelType.GuildAnnouncement);
  assert.ok(canales.get(guardados.bugs).opciones.availableTags.length > 0);
  assert.equal(canales.get(guardados.general).opciones.rateLimitPerUser, 3);
  assert.equal(registro.reglas.length, 4);
  assert.ok(registro.reglas.every((x) => x.exemptRoles.includes(roles.admin)));
  assert.deepEqual(registro.dadosAlDueno.sort(), [roles.creador, roles.verificado].sort());
  assert.ok(guild.roles.everyone.permisos & P.ViewChannel);
  assert.ok(!(guild.roles.everyone.permisos & P.AttachFiles));
  assert.ok(!(guild.roles.everyone.permisos & P.UseApplicationCommands));
  assert.ok(registro.posiciones.length >= total);
  assert.equal(estadoConfiguracion().hecha, true);
  assert.ok(pasos.length >= 4);
});

test("sin permiso de Administrador no toca nada", async () => {
  abrir(":memory:");
  const { guild, registro } = servidorFalso();
  guild.members.me.permissions.has = () => false;
  await assert.rejects(() => configurarServidor(guild), /Administrador/);
  assert.equal(registro.borradosCanales.length, 0);
  assert.equal(estadoConfiguracion().enCurso, false);
});

test("sin modo Comunidad los foros se crean como texto", async () => {
  abrir(":memory:");
  const { guild, canales } = servidorFalso();
  const editar = guild.edit;
  guild.edit = async (o) => {
    if (o.features) throw new Error("no permitido");
    return editar(o);
  };
  const r = await configurarServidor(guild);
  assert.equal(r.comunidad, false);
  const guardados = ajuste("canales");
  assert.equal(canales.get(guardados.bugs).type, ChannelType.GuildText);
  assert.equal(canales.get(guardados.anuncios).type, ChannelType.GuildText);
});
