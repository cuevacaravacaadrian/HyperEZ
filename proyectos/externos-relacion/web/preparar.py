"""Genera los recursos de la web: azulejos, clips de la app 3D y vídeos ligeros.

Uso: python preparar.py [azulejos] [clips] [videos]
Sin argumentos lo hace todo. Necesita `hez` compilado (cargo build --release), Pillow e imageio-ffmpeg.
HEZ_BIN cambia el compilador. HEZ_WSL indica la ruta de un `hez` dentro de WSL para usarlo desde Windows.
"""
import base64
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import imageio_ffmpeg
from PIL import Image

AQUI = Path(__file__).resolve().parent
RAIZ = AQUI.parents[2]
HEZ = os.environ.get("HEZ_BIN") or RAIZ / "target" / "release" / ("hez.exe" if sys.platform == "win32" else "hez")
HEZ_WSL = os.environ.get("HEZ_WSL")
RECURSOS = AQUI / "recursos"
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()
ORDEN = ["es", "pt", "it", "fr", "de", "en"]
ESCENAS = ["galeria", "terreno", "particulas", "fisica", "fractal", "vida", "laboratorio"]


def hez(*args):
    if not HEZ_WSL:
        return subprocess.run([HEZ, *map(str, args)], check=True, stdout=subprocess.DEVNULL)
    partes = []
    for arg in map(str, args):
        if arg[1:3] == ":\\":
            arg = f"/mnt/{arg[0].lower()}/{arg[3:]}".replace("\\", "/")
        partes.append(arg)
    orden = 'export HEZ_CLANG="${HEZ_CLANG:-$HOME/clang21/clang}"; exec "$0" "$@"'
    return subprocess.run(["wsl", "--exec", "bash", "-c", orden, HEZ_WSL, *partes], check=True, stdout=subprocess.DEVNULL)


def azulejos():
    destino = RECURSOS / "azulejos"
    destino.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        hez("run", AQUI / "azulejos", "--release", "--", tmp)
        atlas = Image.new("RGB", (256 * 6, 256))
        for i, idioma in enumerate(ORDEN):
            imagen = Image.open(Path(tmp) / f"{idioma}.bmp").convert("RGB")
            imagen.quantize(64).save(destino / f"{idioma}.png", optimize=True)
            atlas.paste(imagen.resize((256, 256), Image.LANCZOS), (i * 256, 0))
        ruta = Path(tmp) / "atlas.png"
        atlas.quantize(160).save(ruta, optimize=True)
        datos = base64.b64encode(ruta.read_bytes()).decode()
    (RECURSOS / "atlas.js").write_text(
        f'window.ATLAS="data:image/png;base64,{datos}";\n', encoding="utf-8", newline="\n"
    )


def ffmpeg(*args):
    subprocess.run([FFMPEG, "-y", "-loglevel", "error", *map(str, args)], check=True)


def clips():
    destino = RECURSOS / "clips"
    destino.mkdir(parents=True, exist_ok=True)
    for n, escena in enumerate(ESCENAS, 1):
        with tempfile.TemporaryDirectory() as tmp:
            hez("run", RAIZ / "limitador", "--release", "--", "--sin-ventana", "--automatico", "--escena", n,
                "--fotogramas", 480, "--cada", 2, "--capturas", tmp)
            fotos = sorted(Path(tmp).rglob("*.bmp"))
            lista = Path(tmp) / "lista.txt"
            lista.write_text("".join(f"file '{f.as_posix()}'\nduration 0.0333\n" for f in fotos), encoding="utf-8")
            ffmpeg("-f", "concat", "-safe", "0", "-i", lista, "-an", "-c:v", "libx264", "-crf", "31", "-maxrate",
                   "900k", "-bufsize", "1800k", "-preset", "slow", "-pix_fmt", "yuv420p", "-r", "30", "-movflags", "+faststart", destino / f"{escena}.mp4")
            Image.open(fotos[len(fotos) // 2]).convert("RGB").save(destino / f"{escena}.webp", quality=82)
            print(escena, len(fotos))


def videos():
    origen = RAIZ / "publicidad" / "videos"
    destino = RECURSOS / "videos"
    destino.mkdir(parents=True, exist_ok=True)
    for video in sorted(origen.glob("*.mp4")):
        ffmpeg("-i", video, "-vf", "scale=720:-2", "-c:v", "libx264", "-crf", "31", "-preset", "slow", "-pix_fmt",
               "yuv420p", "-c:a", "aac", "-b:a", "72k", "-movflags", "+faststart", destino / video.name)
        portada = Image.open(origen / f"{video.stem}_portada.png").convert("RGB")
        portada.resize((540, 960), Image.LANCZOS).save(destino / f"{video.stem}.webp", quality=80)
        print(video.name)


if __name__ == "__main__":
    tareas = {"azulejos": azulejos, "clips": clips, "videos": videos}
    for nombre in sys.argv[1:] or tareas:
        tareas[nombre]()
    shutil.rmtree(AQUI / "azulejos" / "objetivo", ignore_errors=True)
