import { MARCA } from "../config.js";
import { ahora, ejecutar as sql, uno } from "../db.js";
import { ejecutar, esperaPendiente } from "../playground/ejecutor.js";
import { RETOS, comprobar, reto, retoDelDia } from "../playground/retos.js";
import { EFIMERO, Estilo, bloqueCodigo, boton, campoTexto, fallo, fila, filas, formulario, menu, partes, responder, tarjeta, valorTexto } from "../util.js";
import { sumarXp } from "./niveles.js";

export const PREGUNTAS = [
  { p: "¿Con qué palabra se recorre una lista en HyperEZ en español?", r: ["cada", "para", "por", "mientras"], ok: 0 },
  { p: "¿Qué genera el compilador de HyperEZ antes de crear el ejecutable?", r: ["IR de LLVM", "Bytecode de Java", "JavaScript", "Python"], ok: 0 },
  { p: "¿En cuántos idiomas se puede escribir HyperEZ?", r: ["6", "2", "1", "12"], ok: 0 },
  { p: "¿Qué indica el `!` en `lista.agregar!(3)`?", r: ["Que el método cambia el objeto", "Que es urgente", "Que puede fallar", "Que es privado"], ok: 0 },
  { p: "¿Cómo se escribe el tipo de una función que devuelve un Entero o un error de Texto?", r: ["-> Entero ! Texto", "-> Entero | Texto", "-> Resultado<Entero>", "-> Entero throws Texto"], ok: 0 },
  { p: "¿Qué significa `Entero?`", r: ["Puede haber un entero o nada", "Un entero positivo", "Un entero aleatorio", "Un error"], ok: 0 },
  { p: "¿Con qué orden creas un proyecto nuevo?", r: ["hez new", "hez init", "hez create", "hez start"], ok: 0 },
  { p: "¿Qué hace `hez fmt`?", r: ["Formatea el código", "Formatea el disco", "Compila en modo rápido", "Borra los comentarios"], ok: 0 },
  { p: "¿Qué palabra usa HyperEZ (en español) para el `match` de otros lenguajes?", r: ["según", "caso", "elegir", "match"], ok: 0 },
  { p: "¿En qué lenguaje está escrito el compilador de HyperEZ?", r: ["Rust", "Python", "Go", "HyperEZ"], ok: 0 },
  { p: "¿Qué valor existe en HyperEZ en lugar de `null`?", r: ["nada (none) dentro de un opcional", "null", "undefined", "No hay nada parecido"], ok: 0 },
  { p: "En un archivo `#fr`, ¿cómo se escribe `si`?", r: ["si", "if", "wenn", "se"], ok: 0 },
  { p: "¿Qué orden ejecuta las pruebas de un proyecto?", r: ["hez test", "hez check", "hez verify", "hez spec"], ok: 0 },
  { p: "¿Qué hace `x = a sino 0` cuando `a` no tiene valor?", r: ["x vale 0", "El programa se detiene", "x vale nada", "Da un error de compilación"], ok: 0 },
  { p: "¿Qué módulo de la biblioteca sirve para dibujar imágenes?", r: ["std.canvas", "std.draw", "std.gfx", "std.paint"], ok: 0 },
];

const RESPUESTAS_8 = [
  "Compila a la primera. ✅",
  "Hay un `sino` que lo arregla todo.",
  "Pregúntale al compilador: los errores te lo explican en tu idioma.",
  "Sí, pero con `!` porque cambia cosas.",
  "Eso es un `Entero?`: quizá sí, quizá nada.",
  "Rotundamente `verdadero`.",
  "Rotundamente `falso`.",
  "Error E0401: tipos incompatibles con la realidad.",
  "Vuelve a intentarlo tras `hez fmt`.",
  "Abre un ticket y lo vemos. 🎫",
  "La respuesta está en el IR de LLVM.",
  "Solo si lo escribes en seis idiomas.",
];

const DATOS = [
  "HyperEZ compila a código nativo con LLVM: el mismo motor que usan Rust, Swift y clang.",
  "Ordenando 2 millones de números, HyperEZ fue algo más rápido que la versión en C del repositorio.",
  "En el benchmark de n cuerpos, HyperEZ es unas 47 veces más rápido que Python.",
  "Puedes mezclar archivos en español e inglés en el mismo proyecto de HyperEZ.",
  "Los mensajes de error de HyperEZ están traducidos a seis idiomas, y ahora también los nombres de los tipos.",
  "El limitador del repositorio es una app 3D de unas 2700 líneas escrita entera en HyperEZ.",
  "HyperEZ no tiene `null`: lo que puede faltar se escribe con `?` y se resuelve con `sino`.",
  "El playground de este servidor compila tu código con `hez build --aislado`: sin archivos, procesos ni red.",
  "`hez test` ejecuta los bloques `test` de tu código y te dice cuántos pasan en tu idioma.",
  "Los métodos que cambian el objeto llevan `!`, así se ve de un vistazo qué modifica tus datos.",
];

function azar(lista) {
  return lista[Math.floor(Math.random() * lista.length)];
}

function barajar(pregunta) {
  const orden = pregunta.r.map((t, i) => ({ t, i })).sort(() => Math.random() - 0.5);
  return orden;
}

function nuevaPregunta() {
  const indice = Math.floor(Math.random() * PREGUNTAS.length);
  const q = PREGUNTAS[indice];
  const letras = ["🇦", "🇧", "🇨", "🇩"];
  return {
    embeds: [tarjeta({ titulo: "🧠 Quiz de HyperEZ", texto: `**${q.p}**`, color: MARCA.morado })],
    components: [fila(...barajar(q).map((o, i) => boton(`div:respuesta:${indice}:${o.i}`, o.t.slice(0, 80), Estilo.Secondary, letras[i])))],
  };
}

export function panelRetos() {
  const hoy = retoDelDia();
  return {
    embeds: [
      tarjeta({
        titulo: "🧩 Retos de HyperEZ",
        color: MARCA.amarillo,
        texto: [
          `**Reto del día: ${hoy.titulo}** (${hoy.dificultad} · ${hoy.xp} XP)`,
          hoy.enunciado,
          "",
          "Resuélvelos con el botón: el bot ejecuta tu código y comprueba la salida. Cada reto resuelto da XP una vez.",
          "",
          RETOS.map((r) => `${r.dificultad} **${r.titulo}** · ${r.xp} XP`).join("\n"),
        ].join("\n"),
      }),
    ],
    components: [
      fila(boton(`div:resolver:${hoy.id}`, "Resolver el reto del día", Estilo.Success, "⚡"), boton("div:mios", "Mis retos", Estilo.Secondary, "📈")),
      fila(menu("div:elegir", "Elegir otro reto…", RETOS.map((r) => ({ valor: r.id, etiqueta: r.titulo, descripcion: `${r.dificultad} · ${r.xp} XP` })))),
    ],
  };
}

export function panelDiversion() {
  return {
    embeds: [tarjeta({ titulo: "🎲 Diversión", texto: "Pon a prueba lo que sabes de HyperEZ o deja que el azar decida.", color: MARCA.morado })],
    components: filas([
      boton("div:quiz", "Quiz de HyperEZ", Estilo.Primary, "🧠"),
      boton("div:adivina", "Adivina la salida", Estilo.Primary, "🔮"),
      boton("div:bola", "Bola 8 programadora", Estilo.Secondary, "🎱"),
      boton("div:dado", "Tirar un dado", Estilo.Secondary, "🎲"),
      boton("div:moneda", "Cara o cruz", Estilo.Secondary, "🪙"),
      boton("div:dato", "Dato curioso", Estilo.Secondary, "🤓"),
      boton("div:retos", "Retos", Estilo.Success, "🧩"),
    ]),
  };
}

function vistaReto(r, usuario) {
  const hecho = uno("SELECT 1 AS si FROM retos WHERE usuario = ? AND reto = ?", usuario, r.id);
  return {
    embeds: [
      tarjeta({
        titulo: `🧩 ${r.titulo}`,
        color: MARCA.amarillo,
        texto: r.enunciado,
        campos: [
          { nombre: "Dificultad", valor: r.dificultad, enLinea: true },
          { nombre: "Premio", valor: `${r.xp} XP`, enLinea: true },
          { nombre: "Estado", valor: hecho ? "✅ Resuelto" : "⏳ Pendiente", enLinea: true },
          { nombre: "Salida esperada", valor: bloqueCodigo(r.esperado, "", 500) },
        ],
      }),
    ],
    components: [fila(boton(`div:resolver:${r.id}`, "Resolver", Estilo.Success, "⚡"), boton(`div:pista:${r.id}`, "Pista", Estilo.Secondary, "💡"))],
  };
}

async function corregir(interaccion, r, codigo) {
  const espera = esperaPendiente(interaccion.user.id);
  if (espera > 0) return responder(interaccion, { embeds: [fallo(`Espera ${Math.ceil(espera / 1000)} s.`, "Un momento")] });
  await interaccion.deferReply({ flags: EFIMERO });
  let res;
  try {
    res = await ejecutar({ archivos: [{ nombre: "main", codigo }], entrada: r.entrada ?? "", usuario: interaccion.user.id });
  } catch (e) {
    return interaccion.editReply({ embeds: [fallo(e.message)] });
  }
  if (res.fase === "compilacion") {
    return interaccion.editReply({ embeds: [tarjeta({ titulo: "🧱 No compila", texto: bloqueCodigo(res.diagnostico, "", 3500), color: MARCA.amarillo })], components: [fila(boton(`div:resolver:${r.id}`, "Intentar de nuevo", Estilo.Primary, "🔁"))] });
  }
  if (!comprobar(r, res.salida)) {
    return interaccion.editReply({
      embeds: [
        tarjeta({
          titulo: "❌ Casi…",
          color: MARCA.rojo,
          campos: [
            { nombre: "Tu salida", valor: bloqueCodigo(res.salida || "(vacía)", "", 800), enLinea: true },
            { nombre: "Esperada", valor: bloqueCodigo(r.esperado, "", 800), enLinea: true },
            ...(res.errores ? [{ nombre: "Errores", valor: bloqueCodigo(res.errores, "", 600) }] : []),
          ],
        }),
      ],
      components: [fila(boton(`div:resolver:${r.id}`, "Intentar de nuevo", Estilo.Primary, "🔁"), boton(`div:pista:${r.id}`, "Pista", Estilo.Secondary, "💡"))],
    });
  }
  const yaHecho = uno("SELECT 1 AS si FROM retos WHERE usuario = ? AND reto = ?", interaccion.user.id, r.id);
  if (!yaHecho) {
    sql("INSERT INTO retos (usuario, reto, fecha) VALUES (?, ?, ?)", interaccion.user.id, r.id, ahora());
    const bonus = retoDelDia().id === r.id ? Math.round(r.xp / 2) : 0;
    await sumarXp(interaccion.member, r.xp + bonus);
    return interaccion.editReply({
      embeds: [tarjeta({ titulo: "🏆 ¡Reto superado!", texto: `Has ganado **${r.xp + bonus} XP**${bonus ? " (incluye el extra del reto del día)" : ""}. Tiempo de ejecución: ${Math.round(res.msEjecucion)} ms.`, color: MARCA.verde })],
    });
  }
  return interaccion.editReply({ embeds: [tarjeta({ titulo: "✅ Correcto otra vez", texto: "Ya lo tenías resuelto, así que esta vez no suma XP. ¡Prueba otro reto!", color: MARCA.verde })] });
}

export async function botones(interaccion) {
  const [, accion, a, b] = partes(interaccion.customId);
  const usuario = interaccion.user.id;
  switch (accion) {
    case "retos":
      return responder(interaccion, panelRetos());
    case "resolver": {
      const r = reto(a);
      if (!r) return responder(interaccion, { embeds: [fallo("Reto no encontrado.")] });
      return interaccion.showModal(
        formulario(`div:enviar:${r.id}`, `Reto: ${r.titulo}`, [
          campoTexto("codigo", "Tu solución en HyperEZ", { largo: true, maximo: 4000, valor: "#es\n\nprincipal() {\n    \n}\n", descripcion: r.entrada ? "Usa leer_linea(): el bot pondrá la entrada de prueba." : "Escribe exactamente la salida pedida." }),
        ]),
      );
    }
    case "pista": {
      const r = reto(a);
      return responder(interaccion, { embeds: [tarjeta({ titulo: `💡 Pista: ${r?.titulo ?? ""}`, texto: r?.pista ?? "—", color: MARCA.amarillo })] });
    }
    case "mios": {
      const hechos = new Set(
        RETOS.filter((r) => uno("SELECT 1 AS si FROM retos WHERE usuario = ? AND reto = ?", usuario, r.id)).map((r) => r.id),
      );
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "📈 Mis retos", texto: RETOS.map((r) => `${hechos.has(r.id) ? "✅" : "⬜"} ${r.titulo} · ${r.xp} XP`).join("\n"), pie: `${hechos.size}/${RETOS.length} resueltos` })],
      });
    }
    case "quiz":
      return responder(interaccion, nuevaPregunta());
    case "respuesta": {
      const q = PREGUNTAS[Number(a)];
      if (!q) return responder(interaccion, { embeds: [fallo("Pregunta no encontrada.")] });
      const bien = Number(b) === q.ok;
      if (bien) await sumarXp(interaccion.member, 5);
      return interaccion.update({
        embeds: [
          tarjeta({
            titulo: bien ? "✅ ¡Correcto! +5 XP" : "❌ No era esa",
            texto: `**${q.p}**\nRespuesta: **${q.r[q.ok]}**`,
            color: bien ? MARCA.verde : MARCA.rojo,
          }),
        ],
        components: [fila(boton("div:quiz", "Otra pregunta", Estilo.Primary, "🧠"))],
      });
    }
    case "adivina": {
      const casos = [
        { codigo: "#es\n\nprincipal() {\n    var x = 3\n    x += 4\n    escribir(x * 2)\n}", opciones: ["14", "10", "7", "34"] },
        { codigo: "#es\n\nprincipal() {\n    xs = [3, 1, 2]\n    escribir(xs.largo())\n}", opciones: ["3", "2", "6", "[3, 1, 2]"] },
        { codigo: "#es\n\nprincipal() {\n    n = 17\n    escribir(n % 5)\n}", opciones: ["2", "3", "5", "17"] },
        { codigo: "#es\n\nprincipal() {\n    escribir(\"{2 + 3}{2 + 3}\")\n}", opciones: ["55", "10", "2 + 32 + 3", "5 5"] },
        { codigo: "#es\n\nprincipal() {\n    var t = 0\n    cada i en 1..4 { t += i }\n    escribir(t)\n}", opciones: ["10", "6", "4", "15"] },
      ];
      const i = Math.floor(Math.random() * casos.length);
      const c = casos[i];
      const orden = c.opciones.map((t, k) => ({ t, k })).sort(() => Math.random() - 0.5);
      return responder(interaccion, {
        embeds: [tarjeta({ titulo: "🔮 ¿Qué escribe este programa?", texto: bloqueCodigo(c.codigo, "rust", 1500), color: MARCA.morado })],
        components: [fila(...orden.map((o) => boton(`div:adivinado:${i}:${o.k}`, o.t, Estilo.Secondary)))],
      });
    }
    case "adivinado": {
      const bien = Number(b) === 0;
      if (bien) await sumarXp(interaccion.member, 5);
      return interaccion.update({
        embeds: [tarjeta({ titulo: bien ? "✅ ¡Exacto! +5 XP" : "❌ Nope", texto: bien ? "Lees HyperEZ como un compilador." : "Ejecútalo en el playground para verlo.", color: bien ? MARCA.verde : MARCA.rojo })],
        components: [fila(boton("div:adivina", "Otro", Estilo.Primary, "🔮"))],
      });
    }
    case "bola":
      return responder(interaccion, { embeds: [tarjeta({ titulo: "🎱 La bola 8 programadora dice…", texto: `**${azar(RESPUESTAS_8)}**`, color: MARCA.morado })], efimero: false });
    case "dado":
      return responder(interaccion, { embeds: [tarjeta({ texto: `🎲 <@${usuario}> saca un **${1 + Math.floor(Math.random() * 6)}**`, color: MARCA.morado })], efimero: false, allowedMentions: { parse: [] } });
    case "moneda":
      return responder(interaccion, { embeds: [tarjeta({ texto: `🪙 ¡**${Math.random() < 0.5 ? "Cara" : "Cruz"}**!`, color: MARCA.morado })], efimero: false });
    case "dato":
      return responder(interaccion, { embeds: [tarjeta({ titulo: "🤓 ¿Sabías que…?", texto: azar(DATOS), color: MARCA.azul })] });
    default:
      return responder(interaccion, { embeds: [fallo("Acción desconocida.")] });
  }
}

export async function menus(interaccion) {
  const r = reto(interaccion.values[0]);
  if (!r) return responder(interaccion, { embeds: [fallo("Reto no encontrado.")] });
  return responder(interaccion, vistaReto(r, interaccion.user.id));
}

export async function modales(interaccion) {
  const [, , id] = partes(interaccion.customId);
  const r = reto(id);
  if (!r) return responder(interaccion, { embeds: [fallo("Reto no encontrado.")] });
  return corregir(interaccion, r, valorTexto(interaccion, "codigo"));
}

export async function comandoReto(interaccion) {
  return responder(interaccion, panelRetos());
}

export async function comandoQuiz(interaccion) {
  return responder(interaccion, nuevaPregunta());
}
