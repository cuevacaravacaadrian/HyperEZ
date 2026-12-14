import { InteractionContextType, SlashCommandBuilder } from "discord.js";

export const COMANDOS = [
  new SlashCommandBuilder().setName("panel").setDescription("Todo HyperEZ en un panel: playground, retos, tickets, perfil y más"),
  new SlashCommandBuilder().setName("ejecutar").setDescription("Abre el editor y ejecuta código HyperEZ"),
  new SlashCommandBuilder().setName("proyectos").setDescription("Tus proyectos de HyperEZ guardados"),
  new SlashCommandBuilder().setName("reto").setDescription("El reto del día y el resto de retos"),
  new SlashCommandBuilder().setName("quiz").setDescription("Una pregunta sobre HyperEZ"),
  new SlashCommandBuilder()
    .setName("nivel")
    .setDescription("Tu nivel en la comunidad o el de otra persona")
    .addUserOption((o) => o.setName("usuario").setDescription("De quién").setRequired(false)),
  new SlashCommandBuilder().setName("top").setDescription("El ranking de la comunidad de HyperEZ"),
].map((c) => c.setContexts(InteractionContextType.Guild).toJSON());
