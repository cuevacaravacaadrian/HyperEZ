import { ChannelType, PermissionFlagsBits as P } from "discord.js";

export const ROLES = [
  { clave: "creador", nombre: "👑 Creador de HyperEZ", color: 0xf0b429, separado: true, permisos: [P.Administrator] },
  { clave: "admin", nombre: "🛡️ Administración", color: 0xf85149, separado: true, permisos: [P.Administrator] },
  {
    clave: "moderador",
    nombre: "🔨 Moderación",
    color: 0xff7b72,
    separado: true,
    permisos: [
      P.ManageMessages, P.ManageThreads, P.ModerateMembers, P.KickMembers, P.ViewAuditLog, P.MuteMembers,
      P.MoveMembers, P.ManageNicknames, P.AttachFiles, P.EmbedLinks, P.MentionEveryone, P.UseApplicationCommands,
    ],
  },
  { clave: "core", nombre: "🧠 Core Team", color: 0xd2a8ff, separado: true, permisos: [P.AttachFiles, P.EmbedLinks, P.UseApplicationCommands] },
  { clave: "colaborador", nombre: "💻 Colaborador", color: 0x58a6ff, separado: true, permisos: [P.AttachFiles, P.EmbedLinks] },
  { clave: "traductor", nombre: "🌍 Traducción", color: 0x56d4dd, separado: false, permisos: [P.AttachFiles, P.EmbedLinks] },
  { clave: "mentor", nombre: "🎓 Mentor", color: 0x3fb950, separado: true, permisos: [P.AttachFiles, P.EmbedLinks] },
  { clave: "leyenda", nombre: "🏆 Leyenda · nivel 50", color: 0xffd33d, separado: true, permisos: [P.AttachFiles, P.EmbedLinks] },
  { clave: "maestro", nombre: "💎 Maestro · nivel 35", color: 0x79c0ff, separado: false, permisos: [P.AttachFiles, P.EmbedLinks] },
  { clave: "experto", nombre: "🚀 Experto · nivel 20", color: 0xa5d6ff, separado: false, permisos: [P.AttachFiles] },
  { clave: "programador", nombre: "⚙️ Programador · nivel 10", color: 0x7ee787, separado: false, permisos: [] },
  { clave: "aprendiz", nombre: "🌱 Aprendiz · nivel 5", color: 0xaff5b4, separado: false, permisos: [] },
  { clave: "verificado", nombre: "✅ Verificado", color: 0x62d962, separado: false, permisos: [] },
  { clave: "aprender", nombre: "🎯 Aprendiendo a programar", color: 0, permisos: [] },
  { clave: "proyectos", nombre: "🏗️ Crea proyectos", color: 0, permisos: [] },
  { clave: "contribuir", nombre: "🛠️ Quiere contribuir", color: 0, permisos: [] },
  { clave: "docente", nombre: "👩‍🏫 Docente", color: 0, permisos: [] },
  { clave: "explorador", nombre: "👀 Explorando", color: 0, permisos: [] },
  { clave: "exp_nuevo", nombre: "🐣 Nunca he programado", color: 0, permisos: [] },
  { clave: "exp_principiante", nombre: "📗 Principiante", color: 0, permisos: [] },
  { clave: "exp_intermedio", nombre: "📘 Intermedio", color: 0, permisos: [] },
  { clave: "exp_avanzado", nombre: "📕 Avanzado", color: 0, permisos: [] },
  { clave: "lang_es", nombre: "🇪🇸 HyperEZ en español", color: 0, permisos: [] },
  { clave: "lang_en", nombre: "🇬🇧 HyperEZ in English", color: 0, permisos: [] },
  { clave: "lang_fr", nombre: "🇫🇷 HyperEZ en français", color: 0, permisos: [] },
  { clave: "lang_pt", nombre: "🇵🇹 HyperEZ em português", color: 0, permisos: [] },
  { clave: "lang_it", nombre: "🇮🇹 HyperEZ in italiano", color: 0, permisos: [] },
  { clave: "lang_de", nombre: "🇩🇪 HyperEZ auf Deutsch", color: 0, permisos: [] },
  { clave: "ping_versiones", nombre: "🔔 Avisos: versiones", color: 0, permisos: [] },
  { clave: "ping_noticias", nombre: "📰 Avisos: noticias", color: 0, permisos: [] },
  { clave: "ping_eventos", nombre: "📅 Avisos: eventos", color: 0, permisos: [] },
  { clave: "ping_retos", nombre: "🧩 Avisos: retos", color: 0, permisos: [] },
  { clave: "ping_github", nombre: "🐙 Avisos: GitHub", color: 0, permisos: [] },
  { clave: "ping_encuestas", nombre: "📊 Avisos: encuestas", color: 0, permisos: [] },
  { clave: "ping_betas", nombre: "🧪 Avisos: betas", color: 0, permisos: [] },
];

export const BUSCA = [
  { valor: "aprender", etiqueta: "Aprender a programar", emoji: "🎯", descripcion: "Empezar desde cero o mejorar con HyperEZ" },
  { valor: "proyectos", etiqueta: "Crear mis proyectos", emoji: "🏗️", descripcion: "Herramientas, juegos, gráficos..." },
  { valor: "contribuir", etiqueta: "Contribuir al lenguaje", emoji: "🛠️", descripcion: "Compilador, biblioteca, editores, docs" },
  { valor: "docente", etiqueta: "Enseñar programación", emoji: "👩‍🏫", descripcion: "Usarlo en clase o con alumnos" },
  { valor: "explorador", etiqueta: "Solo curiosear", emoji: "👀", descripcion: "Ver qué es y cómo avanza" },
];

export const EXPERIENCIA = [
  { valor: "exp_nuevo", etiqueta: "Nunca he programado", emoji: "🐣" },
  { valor: "exp_principiante", etiqueta: "Principiante", emoji: "📗", descripcion: "He hecho cosas sencillas" },
  { valor: "exp_intermedio", etiqueta: "Intermedio", emoji: "📘", descripcion: "Programo con soltura en algún lenguaje" },
  { valor: "exp_avanzado", etiqueta: "Avanzado", emoji: "📕", descripcion: "Compiladores, sistemas, rendimiento..." },
];

export const AVISOS = [
  { valor: "ping_versiones", etiqueta: "Nuevas versiones", emoji: "🔔", descripcion: "Cada versión publicada y sus cambios" },
  { valor: "ping_noticias", etiqueta: "Noticias", emoji: "📰", descripcion: "Novedades importantes del proyecto" },
  { valor: "ping_eventos", etiqueta: "Eventos", emoji: "📅", descripcion: "Directos, charlas y quedadas" },
  { valor: "ping_retos", etiqueta: "Retos de programación", emoji: "🧩", descripcion: "Retos nuevos para resolver en HyperEZ" },
  { valor: "ping_github", etiqueta: "Actividad en GitHub", emoji: "🐙", descripcion: "Cambios en el repositorio" },
  { valor: "ping_encuestas", etiqueta: "Encuestas", emoji: "📊", descripcion: "Decidir juntos el futuro del lenguaje" },
  { valor: "ping_betas", etiqueta: "Betas y pruebas", emoji: "🧪", descripcion: "Probar funciones antes que nadie" },
];

export const NIVELES_ROL = [
  { nivel: 5, clave: "aprendiz" },
  { nivel: 10, clave: "programador" },
  { nivel: 20, clave: "experto" },
  { nivel: 35, clave: "maestro" },
  { nivel: 50, clave: "leyenda" },
];

export const PERMISOS_BASE = [
  P.ViewChannel, P.ReadMessageHistory, P.SendMessages, P.SendMessagesInThreads, P.CreatePublicThreads,
  P.AddReactions, P.UseExternalEmojis, P.Connect, P.Speak, P.Stream, P.UseVAD, P.ChangeNickname, P.CreateInstantInvite,
];

const VER = [P.ViewChannel, P.ReadMessageHistory];
const ESCRIBIR = [P.SendMessages, P.SendMessagesInThreads, P.CreatePublicThreads, P.AddReactions];
const NUNCA_MIEMBROS = [P.AttachFiles, P.EmbedLinks, P.MentionEveryone, P.UseExternalApps, P.UseApplicationCommands, P.CreatePrivateThreads, P.SendTTSMessages, P.UseExternalStickers, P.SendPolls];
const STAFF = ["creador", "admin", "moderador"];
const TODO_STAFF = [...VER, ...ESCRIBIR, P.AttachFiles, P.EmbedLinks, P.ManageMessages, P.ManageThreads, P.UseApplicationCommands, P.MentionEveryone];

export const PERFILES = {
  bienvenida: {
    todos: { permitir: VER, denegar: [...ESCRIBIR, ...NUNCA_MIEMBROS] },
    verificado: { permitir: VER, denegar: ESCRIBIR },
    staff: { permitir: TODO_STAFF },
  },
  lectura: {
    todos: { denegar: [P.ViewChannel, ...ESCRIBIR, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, P.AddReactions], denegar: [P.SendMessages, P.CreatePublicThreads, P.SendMessagesInThreads] },
    staff: { permitir: TODO_STAFF },
  },
  anuncios: {
    todos: { denegar: [P.ViewChannel, ...ESCRIBIR, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, P.AddReactions], denegar: [P.SendMessages, P.CreatePublicThreads, P.SendMessagesInThreads] },
    staff: { permitir: TODO_STAFF },
    moderadorSoloLee: true,
  },
  charla: {
    todos: { denegar: [P.ViewChannel, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, ...ESCRIBIR] },
    staff: { permitir: TODO_STAFF },
  },
  escaparate: {
    todos: { denegar: [P.ViewChannel, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, ...ESCRIBIR] },
    extra: [{ roles: ["programador", "experto", "maestro", "leyenda", "colaborador", "core", "mentor"], permitir: [P.AttachFiles, P.EmbedLinks] }],
    staff: { permitir: TODO_STAFF },
  },
  foro: {
    todos: { denegar: [P.ViewChannel, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, P.SendMessagesInThreads, P.CreatePublicThreads, P.AddReactions] },
    staff: { permitir: TODO_STAFF },
  },
  bot: {
    todos: { denegar: [P.ViewChannel, P.AttachFiles, P.EmbedLinks, P.MentionEveryone, P.UseExternalApps] },
    verificado: { permitir: [...VER, ...ESCRIBIR, P.UseApplicationCommands] },
    staff: { permitir: TODO_STAFF },
  },
  botLectura: {
    todos: { denegar: [P.ViewChannel, ...ESCRIBIR, ...NUNCA_MIEMBROS] },
    verificado: { permitir: [...VER, P.AddReactions], denegar: [P.SendMessages] },
    staff: { permitir: TODO_STAFF },
  },
  staff: {
    todos: { denegar: [P.ViewChannel] },
    roles: [{ roles: STAFF, permitir: TODO_STAFF }],
  },
  core: {
    todos: { denegar: [P.ViewChannel] },
    roles: [{ roles: ["creador", "admin", "core"], permitir: [...TODO_STAFF, P.Connect, P.Speak] }],
  },
  voz: {
    todos: { denegar: [P.ViewChannel, P.Connect] },
    verificado: { permitir: [P.ViewChannel, P.Connect, P.Speak, P.UseVAD, P.Stream] },
    staff: { permitir: [P.ViewChannel, P.Connect, P.Speak, P.MuteMembers, P.MoveMembers, P.PrioritySpeaker] },
  },
  estadistica: {
    todos: { denegar: [P.Connect] },
    verificado: { permitir: [P.ViewChannel], denegar: [P.Connect] },
  },
  tickets: {
    todos: { denegar: [P.ViewChannel] },
    roles: [{ roles: STAFF, permitir: TODO_STAFF }],
  },
};

const T = ChannelType.GuildText;
const A = ChannelType.GuildAnnouncement;
const F = ChannelType.GuildForum;
const V = ChannelType.GuildVoice;

export const CATEGORIAS = [
  {
    clave: "cat_bienvenida",
    nombre: "🚪 EMPIEZA AQUÍ",
    perfil: "bienvenida",
    canales: [
      { clave: "bienvenida", nombre: "👋・bienvenida", tipo: T, tema: "Bienvenido a la comunidad oficial de HyperEZ. Pulsa «Empezar» para entrar." },
      { clave: "normas", nombre: "📜・normas", tipo: T, tema: "Las normas de la comunidad de HyperEZ." },
    ],
  },
  {
    clave: "cat_info",
    nombre: "📢 HYPEREZ OFICIAL",
    perfil: "lectura",
    canales: [
      { clave: "anuncios", nombre: "📢・anuncios", tipo: A, perfil: "anuncios", tema: "Anuncios oficiales del lenguaje HyperEZ." },
      { clave: "versiones", nombre: "🚀・versiones", tipo: A, perfil: "anuncios", tema: "Cada versión de HyperEZ con sus cambios." },
      { clave: "noticias", nombre: "📰・noticias", tipo: T, perfil: "anuncios", tema: "Novedades, artículos y logros del proyecto." },
      { clave: "github", nombre: "🐙・github", tipo: T, perfil: "anuncios", tema: "Actividad del repositorio cuevacaravacaadrian/HyperEZ, en directo." },
      { clave: "hoja_de_ruta", nombre: "🗺️・hoja-de-ruta", tipo: T, tema: "Lo que viene para HyperEZ." },
      { clave: "documentacion", nombre: "📚・documentación", tipo: T, tema: "Guías, referencia del lenguaje y enlaces útiles." },
      { clave: "eventos", nombre: "📅・eventos", tipo: T, perfil: "anuncios", tema: "Directos, charlas y retos en grupo." },
      { clave: "encuestas", nombre: "📊・encuestas", tipo: T, perfil: "anuncios", tema: "Vota el futuro de HyperEZ." },
    ],
  },
  {
    clave: "cat_comunidad",
    nombre: "💬 COMUNIDAD",
    perfil: "charla",
    canales: [
      { clave: "general", nombre: "💬・general", tipo: T, tema: "Charla sobre HyperEZ y programación. Sé amable.", lento: 3 },
      { clave: "presentaciones", nombre: "🙋・presentaciones", tipo: T, tema: "Preséntate: quién eres y qué quieres crear con HyperEZ.", lento: 30 },
      { clave: "internacional", nombre: "🌍・international", tipo: T, tema: "English, français, português, italiano, Deutsch: HyperEZ speaks your language." },
      { clave: "escaparate", nombre: "🎨・hecho-con-hyperez", tipo: T, perfil: "escaparate", tema: "Enseña lo que has creado con HyperEZ.", lento: 60 },
      { clave: "sugerencias", nombre: "💡・sugerencias", tipo: T, perfil: "botLectura", tema: "Propón mejoras con el botón y vota las de los demás." },
      { clave: "offtopic", nombre: "☕・fuera-de-tema", tipo: T, tema: "Todo lo que no es HyperEZ (sin pasarse)." },
    ],
  },
  {
    clave: "cat_lenguaje",
    nombre: "🧑‍💻 EL LENGUAJE",
    perfil: "charla",
    canales: [
      {
        clave: "ayuda",
        nombre: "❓・ayuda",
        tipo: F,
        perfil: "foro",
        tema: "¿Atascado? Abre una publicación con tu código, lo que esperabas y lo que pasa.",
        etiquetas: ["Resuelto", "Principiante", "Errores de compilación", "Biblioteca estándar", "Instalación", "Gráficos", "Rendimiento"],
      },
      {
        clave: "bugs",
        nombre: "🐛・bugs",
        tipo: F,
        perfil: "foro",
        tema: "Errores del compilador, la biblioteca o las herramientas. Incluye versión (`hez version`), código y salida.",
        etiquetas: ["Confirmado", "Arreglado", "Compilador", "Biblioteca", "Editores", "Instalador", "Crítico", "Windows", "Linux", "macOS"],
      },
      {
        clave: "ideas",
        nombre: "✨・ideas-del-lenguaje",
        tipo: F,
        perfil: "foro",
        tema: "Propuestas de sintaxis, tipos y funciones nuevas para HyperEZ.",
        etiquetas: ["Sintaxis", "Tipos", "Biblioteca", "Herramientas", "Idiomas", "Aceptada", "En estudio", "Descartada"],
      },
      { clave: "codigo", nombre: "📝・comparte-código", tipo: T, tema: "Fragmentos útiles, trucos y patrones en HyperEZ." },
      { clave: "biblioteca", nombre: "📦・biblioteca-y-paquetes", tipo: T, tema: "std, paquetes y dependencias de HyperEZ." },
      { clave: "compilador", nombre: "🧠・compilador-y-llvm", tipo: T, tema: "Cómo funciona por dentro: análisis, tipos, LLVM y clang." },
      { clave: "editores", nombre: "🖥️・editores-y-herramientas", tipo: T, tema: "VS Code, Vim, Sublime, LSP, hez fmt, hez test..." },
      { clave: "traducciones", nombre: "🌐・traducciones", tipo: T, tema: "Idiomas de HyperEZ: palabras clave, nombres y mensajes." },
      { clave: "rendimiento", nombre: "⚡・rendimiento", tipo: T, tema: "Benchmarks, optimización y comparaciones con C y Python." },
      { clave: "graficos", nombre: "🎮・gráficos-y-juegos", tipo: T, tema: "std.canvas, std.window, 3D por software y juegos en HyperEZ." },
    ],
  },
  {
    clave: "cat_playground",
    nombre: "🧪 PLAYGROUND",
    perfil: "bot",
    canales: [
      { clave: "playground", nombre: "▶️・playground", tipo: T, tema: "Escribe ```hez``` y el bot lo ejecuta. O usa el editor con el botón.", lento: 5 },
      { clave: "retos", nombre: "🧩・retos", tipo: T, perfil: "botLectura", tema: "Retos de programación: resuélvelos con HyperEZ y gana XP." },
      { clave: "comandos", nombre: "🤖・bot", tipo: T, tema: "Usa /panel y el resto de comandos aquí." },
      { clave: "niveles", nombre: "🏆・niveles", tipo: T, perfil: "botLectura", tema: "Subidas de nivel y ranking de la comunidad." },
    ],
  },
  {
    clave: "cat_soporte",
    nombre: "🎫 SOPORTE Y EQUIPO",
    perfil: "botLectura",
    canales: [
      { clave: "tickets", nombre: "🎫・abrir-ticket", tipo: T, tema: "Habla en privado con el equipo de HyperEZ." },
      { clave: "colabora", nombre: "🤝・únete-al-equipo", tipo: T, tema: "¿Quieres desarrollar HyperEZ? Envía tu solicitud." },
      { clave: "roles", nombre: "🎭・mis-avisos", tipo: T, tema: "Cambia de qué quieres que te avisemos y tus intereses." },
    ],
  },
  {
    clave: "cat_voz",
    nombre: "🔊 VOZ",
    perfil: "voz",
    canales: [
      { clave: "voz_general", nombre: "🔊 Charla", tipo: V },
      { clave: "voz_programando", nombre: "🎧 Programando juntos", tipo: V },
      { clave: "voz_ayuda", nombre: "🆘 Ayuda en directo", tipo: V },
      { clave: "voz_eventos", nombre: "🎙️ Eventos y directos", tipo: V },
    ],
  },
  {
    clave: "cat_estadisticas",
    nombre: "📈 HYPEREZ EN NÚMEROS",
    perfil: "estadistica",
    canales: [
      { clave: "stat_miembros", nombre: "👥 Miembros: …", tipo: V },
      { clave: "stat_estrellas", nombre: "⭐ Estrellas en GitHub: …", tipo: V },
      { clave: "stat_version", nombre: "🚀 Versión: …", tipo: V },
    ],
  },
  {
    clave: "cat_staff",
    nombre: "🛠️ STAFF",
    perfil: "staff",
    canales: [
      { clave: "staff", nombre: "📋・staff", tipo: T, tema: "Coordinación del equipo de moderación." },
      { clave: "panel_bot", nombre: "⚙️・panel-del-bot", tipo: T, tema: "Usa /panel para gestionar el servidor." },
      { clave: "solicitudes", nombre: "📥・solicitudes", tipo: T, tema: "Solicitudes para unirse al equipo de desarrollo." },
      { clave: "moderacion", nombre: "🛡️・moderación", tipo: T, tema: "Acciones de moderación y filtro automático." },
      { clave: "registro", nombre: "🧾・registro", tipo: T, tema: "Entradas, salidas, mensajes borrados y editados." },
      { clave: "registro_tickets", nombre: "🗃️・registro-tickets", tipo: T, tema: "Transcripciones de tickets cerrados." },
      { clave: "voz_staff", nombre: "🔒 Reunión del staff", tipo: V },
    ],
  },
  {
    clave: "cat_core",
    nombre: "🧠 CORE TEAM",
    perfil: "core",
    canales: [
      { clave: "core_general", nombre: "🧠・core-team", tipo: T, tema: "Desarrollo de HyperEZ: el equipo principal." },
      { clave: "core_diseno", nombre: "📐・diseño-del-lenguaje", tipo: T, tema: "Decisiones de sintaxis, semántica y biblioteca." },
      { clave: "core_releases", nombre: "📦・preparar-versiones", tipo: T, tema: "Checklist y notas de cada versión." },
      { clave: "core_ci", nombre: "🔧・ci-y-pruebas", tipo: T, tema: "Integración continua, pruebas y rendimiento." },
      { clave: "voz_core", nombre: "🧠 Reunión Core", tipo: V },
    ],
  },
  {
    clave: "cat_tickets",
    nombre: "📂 TICKETS ABIERTOS",
    perfil: "tickets",
    canales: [],
  },
];

export function plantillaResumen() {
  const canales = CATEGORIAS.reduce((n, c) => n + c.canales.length, 0);
  return { roles: ROLES.length, categorias: CATEGORIAS.length, canales };
}
