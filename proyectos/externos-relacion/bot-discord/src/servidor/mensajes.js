import { ChannelType } from "discord.js";
import { MARCA } from "../config.js";
import { ajuste, canal, guardarAjuste } from "../db.js";
import { panelSugerencias } from "../modulos/comunidad.js";
import { panelRetos } from "../modulos/diversion.js";
import { panelPlayground } from "../modulos/playground.js";
import { panelSolicitudes } from "../modulos/solicitudes.js";
import { panelTickets } from "../modulos/tickets.js";
import { panelAvisos, panelBienvenida, panelNormas } from "../modulos/verificacion.js";
import { Estilo, boton, enlace, fila, tarjeta } from "../util.js";

const BLOB = `${MARCA.repositorio}/blob/main`;

function documentacion() {
  return {
    embeds: [
      tarjeta({
        titulo: "📚 Documentación de HyperEZ",
        color: MARCA.azul,
        texto: [
          `**[Empezar](${BLOB}/docs/empezar.md)**: instalar y escribir tu primer programa.`,
          `**[El lenguaje](${BLOB}/docs/lenguaje.md)**: tipos, funciones, opcionales, resultados, genéricos, módulos…`,
          `**[Idiomas](${BLOB}/docs/idiomas.md)**: las palabras clave en español, inglés, francés, portugués, italiano y alemán.`,
          `**[Herramientas](${BLOB}/docs/herramientas.md)**: \`hez\`, formateador, pruebas, paquetes y editores.`,
          `**[Biblioteca estándar](${MARCA.repositorio}/tree/main/docs/biblioteca)**: listas, textos, diccionarios, matemáticas, lienzo…`,
          `**[Estado y limitaciones](${BLOB}/docs/estado.md)**: lo que funciona, lo verificado y lo que falta.`,
          "",
          "¿Algo no está claro? Pregunta en el foro de ayuda: así mejoramos la documentación.",
        ].join("\n"),
      }),
    ],
    components: [fila(enlace(MARCA.repositorio, "Repositorio", "🐙"), enlace(`${MARCA.repositorio}/releases`, "Descargas", "📦"), enlace(`${BLOB}/README.md`, "README", "📖"))],
  };
}

function hojaDeRuta() {
  return {
    embeds: [
      tarjeta({
        titulo: "🗺️ Hacia dónde va HyperEZ",
        color: MARCA.azul,
        texto: [
          "Ideas en las que se trabaja o se quiere trabajar. **No son promesas con fecha**: el orden puede cambiar según lo que vote la comunidad.",
          "",
          "**Lenguaje**",
          "• Rangos como valores (`(1..10).filtrar(…)`) e indexar diccionarios con `d[clave]`.",
          "• Interfaces como tipo de valor, no solo como restricción de genéricos.",
          "• Concurrencia: hilos o tareas.",
          "",
          "**Herramientas**",
          "• La orden `hez` con ayuda y mensajes en los seis idiomas.",
          "• Publicar la extensión en el Marketplace de VS Code y en Open VSX.",
          "• Un registro de paquetes de la comunidad.",
          "",
          "**Plataformas**",
          "• Verificar macOS y Android de punta a punta.",
          "",
          "**Comunidad**",
          "• Más idiomas para programar (¿catalán, gallego, euskera, japonés…?). ¡Propón el tuyo!",
          "",
          "Las decisiones se discuten en el foro de ideas y en las encuestas.",
        ].join("\n"),
      }),
    ],
  };
}

function guiaForo(tipo) {
  const textos = {
    ayuda: {
      titulo: "📌 Cómo pedir ayuda (y que te respondan rápido)",
      texto: [
        "1. **Un título claro**: «E0401 al sumar un Entero y un Real», no «ayuda porfa».",
        "2. **Tu código** en un bloque ```hez``` (el mínimo que muestre el problema).",
        "3. **Qué esperabas** y **qué pasa** (copia el error completo).",
        "4. Tu versión: `hez version`.",
        "5. Cuando se resuelva, marca la etiqueta **Resuelto**.",
        "",
        "💡 Prueba tu código en el playground antes: a veces el error ya te dice la solución.",
      ],
    },
    bugs: {
      titulo: "📌 Cómo reportar un bug",
      texto: [
        "Un buen reporte se arregla antes. Incluye:",
        "• **Versión y sistema** (`hez version`, Windows/Linux/macOS).",
        "• **Código mínimo** que lo provoque.",
        "• **Qué esperabas** y **qué pasó** (salida completa).",
        "",
        "Puedes usar el formulario del botón, que crea la publicación por ti.",
        "🔐 Las vulnerabilidades **nunca** van aquí: abre un ticket de seguridad.",
      ],
    },
    ideas: {
      titulo: "📌 Cómo proponer una idea para el lenguaje",
      texto: [
        "• **El problema** que resuelve, con un ejemplo de código de hoy.",
        "• **La propuesta**, con el código como quedaría.",
        "• **Alternativas** que hayas pensado.",
        "• Si cambia cosas en los seis idiomas, cómo se diría en cada uno.",
        "",
        "Las etiquetas **En estudio**, **Aceptada** y **Descartada** las pone el Core Team.",
      ],
    },
  };
  const t = textos[tipo];
  return { embeds: [tarjeta({ titulo: t.titulo, texto: t.texto.join("\n"), color: MARCA.azul })], components: tipo === "bugs" ? [fila(boton("com:bug", "Reportar con formulario", Estilo.Danger, "🐛"))] : [] };
}

function infoComandos() {
  return {
    embeds: [
      tarjeta({
        titulo: "🤖 Comandos del bot de HyperEZ",
        texto: [
          "**/panel** · todo en un sitio: playground, proyectos, retos, tickets, perfil y más.",
          "**/ejecutar** · abre el editor de código.",
          "**/proyectos** · tus proyectos guardados.",
          "**/reto** · el reto del día y los demás.",
          "**/quiz** · una pregunta sobre HyperEZ.",
          "**/nivel** · tu nivel o el de otra persona.",
          "**/top** · el ranking de la comunidad.",
        ].join("\n"),
      }),
    ],
  };
}

function infoStaff() {
  return {
    embeds: [
      tarjeta({
        titulo: "⚙️ Panel del bot",
        color: MARCA.rojo,
        texto: "Usa **/panel**: además de lo que ven los miembros, el staff tiene publicaciones, encuestas, moderación, tickets, solicitudes y ajustes del filtro.",
      }),
    ],
  };
}

function primerAnuncio() {
  return {
    embeds: [
      tarjeta({
        titulo: "🎉 ¡Bienvenidos al servidor oficial de HyperEZ!",
        color: MARCA.verde,
        texto: [
          "Este es el hogar de **HyperEZ**, el lenguaje de programación compilado que **habla tu idioma**.",
          "",
          "• Aprende y pregunta en el foro de ayuda.",
          "• Ejecuta HyperEZ aquí mismo en el playground, sin instalar nada.",
          "• Resuelve retos, sube de nivel y enseña lo que creas.",
          "• Reporta bugs, propón ideas y vota el futuro del lenguaje.",
          "• ¿Quieres desarrollarlo? Envía tu solicitud para unirte al equipo.",
          "",
          "Gracias por estar aquí desde el principio. 💚",
        ].join("\n"),
      }),
    ],
    components: [fila(enlace(MARCA.repositorio, "HyperEZ en GitHub", "🐙"))],
  };
}

export const PANELES = [
  { clave: "bienvenida", canal: "bienvenida", crear: panelBienvenida },
  { clave: "normas", canal: "normas", crear: panelNormas },
  { clave: "documentacion", canal: "documentacion", crear: documentacion },
  { clave: "hoja", canal: "hoja_de_ruta", crear: hojaDeRuta },
  { clave: "anuncio", canal: "anuncios", crear: primerAnuncio, unaVez: true },
  { clave: "tickets", canal: "tickets", crear: panelTickets },
  { clave: "colabora", canal: "colabora", crear: panelSolicitudes },
  { clave: "roles", canal: "roles", crear: panelAvisos },
  { clave: "playground", canal: "playground", crear: panelPlayground },
  { clave: "retos", canal: "retos", crear: panelRetos },
  { clave: "sugerencias", canal: "sugerencias", crear: panelSugerencias },
  { clave: "comandos", canal: "comandos", crear: infoComandos },
  { clave: "staff", canal: "panel_bot", crear: infoStaff },
  { clave: "foro_ayuda", canal: "ayuda", crear: () => guiaForo("ayuda"), foro: true },
  { clave: "foro_bugs", canal: "bugs", crear: () => guiaForo("bugs"), foro: true },
  { clave: "foro_ideas", canal: "ideas", crear: () => guiaForo("ideas"), foro: true },
];

export async function publicarPaneles(guild, { solo } = {}) {
  const guardados = ajuste("paneles", {});
  const resultado = [];
  for (const p of PANELES) {
    if (solo && !solo.includes(p.clave)) continue;
    if (p.unaVez && guardados[p.clave] && !solo) continue;
    const destino = guild.channels.cache.get(canal(p.canal));
    if (!destino) {
      resultado.push(`⚠️ ${p.clave}: falta el canal`);
      continue;
    }
    try {
      const previo = guardados[p.clave];
      if (previo) {
        if (destino.type === ChannelType.GuildForum) {
          const hilo = await guild.channels.fetch(previo).catch(() => null);
          await hilo?.delete().catch(() => {});
        } else {
          const m = await destino.messages?.fetch(previo).catch(() => null);
          await m?.delete().catch(() => {});
        }
      }
      const datos = p.crear();
      if (destino.type === ChannelType.GuildForum) {
        const hilo = await destino.threads.create({ name: datos.embeds[0].data.title.slice(0, 100), message: datos });
        await hilo.pin().catch(() => {});
        await hilo.setLocked(true).catch(() => {});
        guardados[p.clave] = hilo.id;
      } else {
        const m = await destino.send(datos);
        await m.pin().catch(() => {});
        guardados[p.clave] = m.id;
      }
      resultado.push(`✅ ${p.clave}`);
    } catch (e) {
      resultado.push(`⚠️ ${p.clave}: ${e.message}`);
    }
  }
  guardarAjuste("paneles", guardados);
  return resultado;
}
