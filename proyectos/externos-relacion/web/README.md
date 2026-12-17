# La web de HyperEZ

La web oficial del lenguaje: portada, documentación completa, diccionario de palabras en los seis idiomas, catálogo
de errores, ejemplos, vídeos y la página del autor. Es un sitio estático: no necesita servidor ni base de datos.

## Verla

Hace falta Node.js 20 o posterior.

```bash
cd proyectos/externos-relacion/web
npm install
npm run ver
```

Abre <http://127.0.0.1:4173>. `npm run construir` solo genera la web en `publico/`; también funciona abriendo
`publico/index.html` con doble clic.

Si tu sistema tiene desactivados los efectos de animación, la web se muestra quieta. El botón «Activar las
animaciones» de la portada las enciende y recuerda tu elección.

## Publicarla

Sube el contenido de `publico/` a cualquier alojamiento de archivos estáticos. Antes, rellena en `sitio.mjs`:

- `SITIO`: la dirección final, sin barra al final (por ejemplo, `https://midominio.com`). Con ella, la imagen
  aparece al compartir un enlace.
- `DISCORD`: la invitación al servidor. Mientras esté vacía, el enlace no se muestra.

## De dónde sale cada cosa

| Contenido | Origen |
|---|---|
| Documentación | `docs/`, `CHANGELOG.md` y los demás `.md` del repositorio |
| Biblioteca estándar | `docs/biblioteca/`, generada con `hez doc` |
| Diccionario y errores | `idiomas/*.toml` |
| Ejemplos | `ejemplos/` |
| Textos de la portada y enlaces | `sitio.mjs` y `portada.mjs` |
| Programas de la portada y su salida | `fragmentos/` y `datos/salidas.json` |
| Azulejos | `azulejos/`, un paquete escrito en HyperEZ |

Al cambiar la documentación basta con volver a construir. El constructor avisa de los enlaces internos rotos.

## Regenerar los recursos

Estos guiones necesitan Python, `pip install pillow imageio-ffmpeg` y el compilador `hez`. Lo buscan en `target/release`; `HEZ_BIN` indica otra ruta y
`HEZ_WSL`, la ruta de un `hez` de Linux dentro de WSL.

```bash
python capturar.py
python preparar.py azulejos
python preparar.py clips videos
```

- `capturar.py` ejecuta los programas de la portada, guarda su salida real y compila todas las traducciones de los
  programas y ejemplos a los seis idiomas.
- `preparar.py` dibuja los azulejos y prepara los clips de Limitador y los vídeos.

Los vídeos no están en git: se generan a partir de `publicidad/videos/`. Sin ellos, la web se construye igual, pero
no incluye la página de vídeos.

Las tipografías (Anybody y Atkinson Hyperlegible) se distribuyen con la licencia SIL Open Font; los textos están en
`recursos/fuentes/`.
