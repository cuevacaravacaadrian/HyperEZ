import { ChannelType } from "discord.js";
import { MARCA, config } from "../config.js";
import { ajuste, canal, guardarAjuste, rol } from "../db.js";
import { recortar, tarjeta } from "../util.js";

const API = "https://api.github.com";

async function pedir(ruta) {
  const cabeceras = { Accept: "application/vnd.github+json", "User-Agent": "hyperez-discord-bot", "X-GitHub-Api-Version": "2022-11-28" };
  if (config.githubToken) cabeceras.Authorization = `Bearer ${config.githubToken}`;
  const r = await fetch(`${API}${ruta}`, { headers: cabeceras, signal: AbortSignal.timeout(15000) });
  if (!r.ok) throw new Error(`GitHub ${r.status}`);
  return r.json();
}

export async function datosRepositorio() {
  const [repo, releases, tags] = await Promise.all([
    pedir(`/repos/${config.github}`),
    pedir(`/repos/${config.github}/releases?per_page=5`).catch(() => []),
    pedir(`/repos/${config.github}/tags?per_page=1`).catch(() => []),
  ]);
  return {
    estrellas: repo.stargazers_count,
    forks: repo.forks_count,
    issues: repo.open_issues_count,
    rama: repo.default_branch,
    version: releases[0]?.tag_name ?? tags[0]?.name ?? null,
    releases,
  };
}

async function enviar(guild, clave, datos) {
  const destino = guild.channels.cache.get(canal(clave));
  if (!destino) return null;
  const m = await destino.send(datos).catch(() => null);
  if (m && destino.type === ChannelType.GuildAnnouncement) await m.crosspost().catch(() => {});
  return m;
}

export async function revisar(guild) {
  const estado = ajuste("github", { release: null, commit: null, iniciado: false });
  const datos = await datosRepositorio();
  const commits = await pedir(`/repos/${config.github}/commits?sha=${encodeURIComponent(datos.rama)}&per_page=10`).catch(() => []);
  if (!estado.iniciado) {
    guardarAjuste("github", { release: datos.releases[0]?.id ?? null, commit: commits[0]?.sha ?? null, iniciado: true });
    return datos;
  }
  const nuevos = [];
  for (const c of commits) {
    if (c.sha === estado.commit) break;
    nuevos.push(c);
  }
  if (nuevos.length) {
    const ping = rol("ping_github");
    await enviar(guild, "github", {
      content: ping ? `<@&${ping}>` : undefined,
      embeds: [
        tarjeta({
          titulo: `🐙 ${nuevos.length} ${nuevos.length === 1 ? "cambio nuevo" : "cambios nuevos"} en ${datos.rama}`,
          color: MARCA.gris,
          texto: nuevos
            .slice(0, 10)
            .map((c) => `[\`${c.sha.slice(0, 7)}\`](${c.html_url}) ${recortar(c.commit.message.split("\n")[0], 90)} · ${c.commit.author?.name ?? ""}`)
            .join("\n"),
          pie: config.github,
        }),
      ],
      allowedMentions: { roles: ping ? [ping] : [] },
    });
  }
  const nuevasVersiones = [];
  for (const r of datos.releases) {
    if (r.id === estado.release) break;
    if (!r.draft) nuevasVersiones.push(r);
  }
  for (const r of nuevasVersiones.reverse()) {
    const ping = rol(r.prerelease ? "ping_betas" : "ping_versiones");
    await enviar(guild, "versiones", {
      content: ping ? `<@&${ping}>` : undefined,
      embeds: [
        tarjeta({
          titulo: `🚀 HyperEZ ${r.tag_name}${r.prerelease ? " (beta)" : ""}`,
          texto: `${recortar(r.body || "Nueva versión publicada.", 3500)}\n\n[Descargar en GitHub](${r.html_url})`,
          color: MARCA.verde,
          pie: r.name || r.tag_name,
        }),
      ],
      allowedMentions: { roles: ping ? [ping] : [] },
    });
  }
  guardarAjuste("github", { release: datos.releases[0]?.id ?? estado.release, commit: commits[0]?.sha ?? estado.commit, iniciado: true });
  return datos;
}

async function renombrar(guild, clave, nombre) {
  const c = guild.channels.cache.get(canal(clave));
  if (c && c.name !== nombre) await c.setName(nombre).catch(() => {});
}

export async function estadisticas(guild, datos) {
  await renombrar(guild, "stat_miembros", `👥 Miembros: ${guild.memberCount}`);
  if (datos) {
    await renombrar(guild, "stat_estrellas", `⭐ Estrellas en GitHub: ${datos.estrellas}`);
    if (datos.version) await renombrar(guild, "stat_version", `🚀 Versión: ${datos.version}`);
  }
}

export async function ciclo(guild) {
  let datos = null;
  try {
    datos = await revisar(guild);
  } catch (e) {
    console.error(`[github] ${e.message}`);
  }
  await estadisticas(guild, datos);
}
