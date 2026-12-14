# Bot de Discord de HyperEZ

El bot del servidor oficial de HyperEZ. Monta el servidor entero, recibe a los miembros nuevos, ejecuta HyperEZ
dentro de Discord y da al equipo las herramientas de moderación, anuncios, tickets y solicitudes.

Todo se maneja desde **`/panel`**, que muestra a cada persona solo las secciones que puede usar.

## Qué hace

| Parte | Qué incluye |
|---|---|
| **Configurar servidor** | Un botón, solo para el propietario y de un solo uso, que borra canales y roles y crea el servidor completo: 11 categorías, más de 50 canales, 35 roles, permisos, modo comunidad, foros con etiquetas, AutoMod y los mensajes fijos de cada canal |
| **Bienvenida** | Todo es privado hasta verificarse. El miembro responde qué busca, su experiencia, sus idiomas y de qué quiere avisos, resuelve una suma y recibe sus roles. Los avisos se cambian cuando quiera |
| **Playground** | Un editor en un formulario que compila y ejecuta HyperEZ de verdad en cualquiera de los seis idiomas, con entrada estándar, imágenes de `std.canvas`, formateo, traducción entre idiomas y bloques ```` ```hez ```` que se ejecutan solos en `#playground` |
| **Proyectos** | Hasta 25 proyectos por persona con varios archivos, públicos o privados, una galería, clonar y descargar con su `hez.toml` |
| **Retos** | 10 retos que se corrigen ejecutando la solución, uno destacado cada día con XP extra |
| **Diversión** | Quiz del lenguaje, adivina la salida, bola 8, dados, monedas y datos curiosos |
| **Niveles** | XP por participar y por retos, roles de nivel y ranking |
| **Tickets** | Ayuda, bugs, seguridad (solo el Core Team), colaboración, moderación y otros, con transcripción al cerrar |
| **Solicitudes** | Formulario para entrar como desarrollador; el equipo acepta, rechaza con motivo o abre una entrevista |
| **Comunidad** | Anuncios y versiones con pings por tema e idioma, encuestas, sugerencias con votos y estados, y reporte de bugs al foro |
| **Moderación** | Avisos, silencios, expulsiones, baneos, historial, limpieza, bloqueo de canal, modo lento, filtro de enlaces y anti-flood |
| **GitHub** | Publica los commits nuevos en `#github`, las versiones en `#versiones` y mantiene los contadores de miembros, estrellas y versión |

### Seguridad del servidor

- `@everyone` no puede adjuntar archivos, insertar enlaces, usar aplicaciones externas ni comandos fuera de los
  canales del bot.
- Los canales de anuncios, versiones, noticias, GitHub y hoja de ruta solo admiten mensajes del creador y de los
  administradores.
- El bot borra enlaces fuera de una lista de dominios permitidos (los bloques de código se respetan),
  invitaciones, menciones masivas y ráfagas de mensajes. AutoMod de Discord añade una segunda capa.
- Los roles `Programador` y superiores pueden compartir imágenes y enlaces en `#hecho-con-hyperez`.

### Comandos

| Comando | Qué hace |
|---|---|
| `/panel` | Abre el panel |
| `/ejecutar` | Abre el editor del playground |
| `/proyectos` | Tus proyectos |
| `/reto` | El reto del día |
| `/quiz` | Una pregunta sobre HyperEZ |
| `/nivel [usuario]` | Nivel y XP |
| `/top` | Ranking |

## Puesta en marcha

### 1. Crear la aplicación

1. En <https://discord.com/developers/applications>, **New Application** y luego **Bot**.
2. Pulsa **Reset Token** y copia el token.
3. Activa **Server Members Intent** y **Message Content Intent** en *Privileged Gateway Intents*.
4. En **OAuth2 → URL Generator**, marca `bot` y `applications.commands` y el permiso **Administrator**. Abre la URL
   e invita al bot al servidor.
5. En *Ajustes del servidor → Roles*, arrastra el rol del bot **por encima de todos los demás**. Sin eso no podrá
   borrar ni asignar roles.

### 2. Preparar HyperEZ

El playground necesita el compilador `hez` y `clang` en la máquina del bot. Desde la raíz del repositorio:

```sh
cargo build --release
```

El bot usa `target/release/hez` y la carpeta `idiomas/` del repositorio. Si el bot vive en otra carpeta, indica
`HEZ_BIN` y `HEZ_IDIOMAS`.

### 3. Configurar y arrancar

Necesitas Node 22.5 o posterior.

```sh
cp .env.ejemplo .env
npm install
npm start
```

En `.env`:

| Variable | Qué es |
|---|---|
| `DISCORD_TOKEN` | El token del bot (obligatorio) |
| `GUILD_ID` | El id del servidor; el bot ignora cualquier otro |
| `OWNER_ID` | Tu id de usuario; si falta, se usa el propietario del servidor |
| `GITHUB_TOKEN` | Opcional, para no agotar el límite de la API de GitHub |
| `LIMITE_*`, `EJECUCIONES_SIMULTANEAS` | Límites del playground |

Para copiar ids, activa el *Modo desarrollador* en *Ajustes de Discord → Avanzado* y usa clic derecho → *Copiar ID*.

### 4. Configurar el servidor

1. Escribe `/panel` en cualquier canal y entra en **Servidor**.
2. Pulsa **Configurar servidor** y escribe `CONFIGURAR HYPEREZ` para confirmar.
3. El bot te avisa del progreso por mensaje directo. Tarda uno o dos minutos por los límites de Discord.

**Borra todos los canales y roles que haya**, salvo los de otros bots. Solo se puede hacer una vez: después el
botón queda desactivado. Los mensajes fijos se pueden volver a publicar desde la misma sección.

## Cómo se ejecuta el código

Cada programa se compila con `hez build --aislado`:

- El compilador rechaza `std.fs`, `std.os`, `std.window`, `extern` y `unsafe`.
- El programa limita su memoria (128 MB) y su CPU (5 s), no puede crear procesos y solo escribe un máximo de 8
  archivos con nombre simple en su carpeta temporal.
- El bot lo corta a los 8 segundos o al pasar de 256 KB de salida, ejecuta dos a la vez y espera 4 segundos entre
  ejecuciones de una misma persona.

El modo aislado no es una máquina virtual. Para abrir el playground a mucha gente, ejecuta el bot con un usuario
sin privilegios o dentro de un contenedor.

## Datos

Todo se guarda en `datos/bot.db` (SQLite integrado en Node, sin dependencias). Haz copia de esa carpeta para
no perder proyectos, niveles ni tickets.

## Pruebas

```sh
npm test
```

Las pruebas simulan el servidor y las interacciones de Discord y validan cada mensaje con los constructores de
discord.js. También compilan y ejecutan los ejemplos, los retos y el traductor con el `hez` real.
