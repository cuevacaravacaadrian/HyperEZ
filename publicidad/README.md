# Publicidad

Vídeos verticales (1080×1920, 30 FPS, voz en español y subtítulos) para TikTok, Reels y Shorts.
Todo sale de código: los textos están en [guiones.py](guiones.py) y [generar.py](generar.py) dibuja cada fotograma,
ejecuta de verdad con `hez` los fragmentos que aparecen en pantalla, graba la app [limitador](../limitador) y mezcla
la voz con una música sintetizada.

```sh
cargo build --release
python publicidad/generar.py                      # los siete vídeos
python publicidad/generar.py 03_hyperez_vs_c_vs_python
```

Los vídeos quedan en `publicidad/videos/` junto con una portada por vídeo; `publicidad/tmp/` guarda la voz,
las salidas de `hez` y el metraje para no repetir trabajo. Ninguna de las dos carpetas va al repositorio.

Requisitos: Windows (la voz usa las voces del sistema, `herramientas/voz.ps1`), Python con `numpy`, `Pillow` e
`imageio-ffmpeg`.

## Vídeos y texto para publicar

| Vídeo | Duración | Texto sugerido |
|---|---:|---|
| `01_que_es_hyperez` | 63 s | ¿Programar en español y que vaya casi tan rápido como C? Esto es HyperEZ 🚀 #programacion #aprenderaprogramar #coding #hyperez |
| `02_programa_en_tu_idioma` | 46 s | El mismo programa en 6 idiomas. Cambias una línea y el lenguaje habla tu idioma 🌍 #programacion #codigo #espanol #hyperez |
| `03_hyperez_vs_c_vs_python` | 54 s | HyperEZ vs C vs Python con números reales. ¿Quién gana? ⚡ #python #c #rendimiento #programacion #hyperez |
| `04_tutorial_60_segundos` | 58 s | Tu primer programa en HyperEZ en un minuto 👨‍💻 #tutorial #aprenderaprogramar #programacion #hyperez |
| `05_app_3d_hecha_en_hyperez` | 55 s | Una app 3D entera escrita en HyperEZ, sin librerías gráficas 🎮 #gamedev #3d #programacion #hyperez |
| `06_errores_que_ayudan` | 39 s | Errores que se entienden, en tu idioma. Sin null y sin excepciones escondidas ✅ #programacion #bugs #codigo #hyperez |
| `07_por_que_hyperez` | 56 s | 5 razones para probar HyperEZ, y cuándo es mejor usar otra cosa 🤔 #programacion #lenguajes #python #hyperez |
| `08_hyperez_academy` | 42 s | Aprende a programar en español, gratis, y consigue un certificado que cualquiera puede comprobar 🎓 #programacion #aprenderaprogramar #cursogratis #coding #hyperez |

El octavo se genera aparte con [academy/](academy): `capturas.mjs` fotografía la web publicada con Chrome y `generar.py`
monta la voz, la música y la animación de `video.html`.

```sh
node publicidad/academy/capturas.mjs
python publicidad/academy/generar.py
```

## Lo que dicen los números

Todas las cifras salen de [rendimiento](../rendimiento): mediana de 9 ejecuciones para HyperEZ y C, una para Python,
en el mismo PC. Los vídeos no exageran: dicen que C sigue delante en diccionarios y textos y que Python tiene muchas
más librerías.
