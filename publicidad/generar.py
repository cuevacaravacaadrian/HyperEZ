import hashlib
import json
import math
import pathlib
import re
import shutil
import subprocess
import sys
import tomllib
import wave

import imageio_ffmpeg
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

from guiones import VIDEOS

AQUI = pathlib.Path(__file__).resolve().parent
RAIZ = AQUI.parent
TMP = AQUI / "tmp"
SALIDA = AQUI / "videos"
W, H, FPS = 1080, 1920, 30
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()
HEZ = RAIZ / "target" / "release" / ("hez.exe" if sys.platform == "win32" else "hez")

FONDO = (13, 17, 23)
PANEL = (22, 27, 34)
BORDE = (48, 54, 61)
TEXTO = (230, 237, 243)
APAGADO = (139, 148, 158)
VERDE = (98, 217, 98)
VERDE_OSCURO = (46, 125, 50)
AMARILLO = (240, 180, 41)
ROJO = (248, 81, 73)
AZUL = (88, 166, 255)
MORADO = (210, 168, 255)
NARANJA = (255, 166, 87)
CIAN = (121, 192, 255)

FUENTES = pathlib.Path("C:/Windows/Fonts")


def fuente(nombre, tam):
    clave = (nombre, tam)
    if clave not in fuente.cache:
        fuente.cache[clave] = ImageFont.truetype(str(FUENTES / nombre), tam)
    return fuente.cache[clave]


fuente.cache = {}


def negra(t):
    return fuente("seguibl.ttf", t)


def negrita(t):
    return fuente("segoeuib.ttf", t)


def normal(t):
    return fuente("segoeui.ttf", t)


def mono(t):
    return fuente("consola.ttf", t)


def mono_negrita(t):
    return fuente("consolab.ttf", t)


def suave(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def rebote(t):
    t = max(0.0, min(1.0, t))
    c1, c3 = 1.70158, 2.70158
    return 1 + c3 * (t - 1) ** 3 + c1 * (t - 1) ** 2


def mezclar(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


def huella(*partes):
    return hashlib.sha1("\u0000".join(map(str, partes)).encode("utf-8")).hexdigest()[:16]


def voz(texto, voz_nombre="Laura"):
    carpeta = TMP / "voz"
    carpeta.mkdir(parents=True, exist_ok=True)
    ruta = carpeta / f"{huella(texto, voz_nombre)}.wav"
    if not ruta.exists():
        fuente_txt = carpeta / f"{ruta.stem}.txt"
        fuente_txt.write_text(texto, encoding="utf-8")
        subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                        str(AQUI / "herramientas" / "voz.ps1"), "-Texto", str(fuente_txt), "-Salida", str(ruta),
                        "-Voz", voz_nombre], check=True, capture_output=True)
    with wave.open(str(ruta)) as w:
        datos = np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(np.float32) / 32768.0
        return datos, w.getframerate()


def ejecutar_hez(codigo, orden="run", extra=()):
    carpeta = TMP / "hez"
    carpeta.mkdir(parents=True, exist_ok=True)
    clave = huella(codigo, orden, *extra)
    cache = carpeta / f"{clave}.out"
    if cache.exists():
        return cache.read_text(encoding="utf-8")
    archivo = carpeta / f"p{clave}.hez"
    archivo.write_text(codigo, encoding="utf-8", newline="\n")
    r = subprocess.run([str(HEZ), orden, str(archivo), *extra], capture_output=True, text=True, encoding="utf-8")
    salida = (r.stdout + r.stderr).replace(str(archivo), archivo.name).replace("\r", "")
    salida = re.sub(r" --> .*?p[0-9a-f]+\.hez", " --> main.hez", salida)
    cache.write_text(salida, encoding="utf-8")
    return salida


def palabras_clave():
    clave, tipos = set(), set(["Int", "F64", "Bool", "Text", "Char", "List", "Map", "Option", "Result"])
    for p in (RAIZ / "idiomas").glob("*.toml"):
        d = tomllib.loads(p.read_text(encoding="utf-8"))
        for v in d["keywords"].values():
            clave.update(v if isinstance(v, list) else [v])
        for alias, canon in d.get("names", {}).items():
            if canon in tipos:
                tipos.add(alias)
    return clave, tipos


CLAVES, TIPOS = palabras_clave()
TOKEN = re.compile(r'(--.*$)|("(?:[^"\\]|\\.)*")|(\b\d[\d_.]*\b)|([\w\u00c0-\u024f]+)(!?\()?|(\s+)|(.)')


def resaltar(linea):
    piezas = []
    for m in TOKEN.finditer(linea):
        comentario, texto, numero, nombre, llamada, espacio, otro = m.groups()
        if comentario:
            piezas.append((comentario, APAGADO))
        elif texto:
            partes = re.split(r"(\{[^}]*\})", texto)
            for p in partes:
                piezas.append((p, CIAN if p.startswith("{") else NARANJA))
        elif numero:
            piezas.append((numero, AZUL))
        elif nombre:
            if nombre in CLAVES:
                color = ROJO if nombre not in ("true", "false", "none", "verdadero", "falso", "nada") else AZUL
            elif nombre in TIPOS or nombre[:1].isupper():
                color = VERDE
            elif llamada:
                color = MORADO
            else:
                color = TEXTO
            piezas.append((nombre, color))
            if llamada:
                piezas.append((llamada, TEXTO))
        else:
            piezas.append((espacio or otro, TEXTO))
    return piezas


def caja(d, xy, radio, relleno=None, borde=None, ancho=2):
    d.rounded_rectangle(xy, radio, fill=relleno, outline=borde, width=ancho)


def texto_centrado(d, y, texto, f, color, x0=0, x1=W, sombra=False):
    ancho = d.textlength(texto, font=f)
    x = x0 + (x1 - x0 - ancho) / 2
    if sombra:
        d.text((x + 4, y + 5), texto, font=f, fill=(0, 0, 0))
    d.text((x, y), texto, font=f, fill=color)


def partir(texto, f, ancho, d):
    lineas, actual = [], ""
    for palabra in texto.split():
        prueba = f"{actual} {palabra}".strip()
        if d.textlength(prueba, font=f) <= ancho or not actual:
            actual = prueba
        else:
            lineas.append(actual)
            actual = palabra
    if actual:
        lineas.append(actual)
    return lineas


class Lienzo:
    logo = None

    def __init__(self):
        if Lienzo.logo is None:
            Lienzo.logo = Image.open(RAIZ / "recursos" / "icono" / "hyperez-256.png").convert("RGBA")
        self.fondo_base = self.crear_fondo()

    def crear_fondo(self):
        y = np.linspace(0, 1, H)[:, None]
        x = np.linspace(0, 1, W)[None, :]
        r = 13 + 8 * (1 - y) + 0 * x
        g = 17 + 14 * np.exp(-((x - 0.2) ** 2 + (y - 0.15) ** 2) * 6) + 6 * (1 - y)
        b = 23 + 18 * np.exp(-((x - 0.85) ** 2 + (y - 0.8) ** 2) * 5) + 6 * y
        img = np.stack([r + 0 * x, g, b + 0 * x], axis=2).clip(0, 255).astype(np.uint8)
        return Image.fromarray(img, "RGB")

    def fondo(self, t):
        img = self.fondo_base.copy()
        d = ImageDraw.Draw(img, "RGBA")
        desplazamiento = (t * 40) % 90
        for i in range(-1, 24):
            y = int(i * 90 + desplazamiento)
            d.line([(0, y), (W, y)], fill=(98, 217, 98, 10), width=1)
        for i in range(13):
            x = i * 90
            d.line([(x, 0), (x, H)], fill=(98, 217, 98, 8), width=1)
        return img

    def cabecera(self, img, d):
        logo = Lienzo.logo.resize((64, 64), Image.LANCZOS)
        img.paste(logo, (60, 150), logo)
        d.text((138, 156), "HyperEZ", font=negra(40), fill=VERDE)


def subtitulos(d, frase, progreso):
    if not frase:
        return
    trozos, actual = [], []
    for palabra in frase.split():
        actual.append(palabra)
        if len(actual) >= 4 or palabra.endswith((".", ",", "?", "!", ":")):
            trozos.append(" ".join(actual))
            actual = []
    if actual:
        trozos.append(" ".join(actual))
    pesos = [len(t) + 4 for t in trozos]
    total = sum(pesos)
    acumulado, elegido = 0, trozos[-1]
    for t, p in zip(trozos, pesos):
        acumulado += p
        if progreso * total <= acumulado:
            elegido = t
            break
    f = negra(66)
    lineas = partir(elegido, f, 900, d)
    y = 1330 - (len(lineas) - 1) * 40
    for linea in lineas:
        ancho = d.textlength(linea, font=f)
        x = (W - ancho) / 2
        d.text((x, y), linea, font=f, fill=(255, 255, 255), stroke_width=7, stroke_fill=(0, 0, 0))
        y += 82


def ventana_codigo(img, d, caja_xy, titulo, lineas, visibles, cursor, tam=34):
    x0, y0, x1, y1 = caja_xy
    sombra = Image.new("RGBA", (x1 - x0 + 60, y1 - y0 + 60), (0, 0, 0, 0))
    ImageDraw.Draw(sombra).rounded_rectangle((30, 40, x1 - x0 + 30, y1 - y0 + 30), 28, fill=(0, 0, 0, 150))
    sombra = sombra.filter(ImageFilter.GaussianBlur(18))
    img.paste(sombra, (x0 - 30, y0 - 30), sombra)
    caja(d, caja_xy, 26, relleno=(16, 20, 27), borde=BORDE)
    d.rounded_rectangle((x0, y0, x1, y0 + 64), 26, fill=PANEL)
    d.rectangle((x0, y0 + 40, x1, y0 + 64), fill=PANEL)
    for i, c in enumerate([(255, 95, 86), (255, 189, 46), (39, 201, 63)]):
        d.ellipse((x0 + 26 + i * 34, y0 + 22, x0 + 46 + i * 34, y0 + 42), fill=c)
    d.text((x0 + 140, y0 + 16), titulo, font=normal(28), fill=APAGADO)
    alto_linea = int(tam * 1.42)
    y = y0 + 88
    f = mono(tam)
    restantes = visibles
    for n, linea in enumerate(lineas):
        if restantes <= 0:
            break
        x = x0 + 30
        d.text((x, y), f"{n + 1:>2}", font=f, fill=(72, 79, 88))
        x += d.textlength("00  ", font=f)
        mostrado = linea[: max(0, restantes)]
        aqui = restantes <= len(linea) or n == len(lineas) - 1
        restantes -= len(linea) + 1
        for pieza, color in resaltar(mostrado):
            d.text((x, y), pieza, font=f, fill=color)
            x += d.textlength(pieza, font=f)
        if cursor and aqui:
            d.rectangle((x + 2, y + 4, x + 16, y + tam + 4), fill=VERDE)
        y += alto_linea
    return y


def terminal(img, d, caja_xy, lineas, progreso, tam=30):
    x0, y0, x1, y1 = caja_xy
    caja(d, caja_xy, 22, relleno=(8, 10, 14), borde=BORDE)
    d.text((x0 + 26, y0 + 16), "terminal", font=normal(26), fill=APAGADO)
    ordenes = [i for i, l in enumerate(lineas) if l.startswith("$")]
    tramo = 1.0 / max(len(ordenes), 1)
    y = y0 + 64
    f = mono(tam)
    for i, linea in enumerate(lineas):
        previas = [k for k in ordenes if k <= i]
        if not previas:
            continue
        orden = len(previas) - 1
        local = (progreso - orden * tramo) / tramo
        if local < 0:
            break
        if linea.startswith("$"):
            visibles = 2 + int((len(linea) - 2) * min(1.0, local / 0.6))
            trozo = linea[:visibles]
        else:
            if local < 0.7:
                break
            trozo = linea
        color = VERDE if linea.startswith("$") else (ROJO if linea.startswith("error") else TEXTO)
        for parte in partir_largo(trozo, int((x1 - x0 - 52) / (tam * 0.55))):
            d.text((x0 + 26, y), parte, font=f, fill=color)
            y += int(tam * 1.35)
            if y > y1 - 40:
                return


def partir_largo(texto, n):
    if not texto:
        return [""]
    return [texto[i:i + n] for i in range(0, len(texto), n)]


def escena_portada(p):
    def dibujar(lz, img, d, t, dur):
        e = rebote(t / 0.8)
        tam = int(330 * max(e, 0.01))
        if tam > 4:
            logo = Lienzo.logo.resize((tam, tam), Image.LANCZOS)
            img.paste(logo, ((W - tam) // 2, 470 - tam // 2 + 120), logo)
        a = suave((t - 0.5) / 0.5)
        if a > 0:
            f = negra(120)
            texto_centrado(d, 790 + int((1 - a) * 40), p["titulo"], f, mezclar(FONDO, VERDE, a), sombra=True)
        b = suave((t - 0.9) / 0.5)
        if b > 0:
            f = negrita(52)
            y = 950
            for linea in partir(p["subtitulo"], f, 900, d):
                texto_centrado(d, y + int((1 - b) * 30), linea, f, mezclar(FONDO, TEXTO, b))
                y += 66
        if p.get("etiquetas"):
            f = negrita(36)
            anchos = [d.textlength(e, font=f) + 48 for e in p["etiquetas"]]
            inicio = (W - sum(anchos) - 20 * (len(anchos) - 1)) / 2
            for i, etiqueta in enumerate(p["etiquetas"]):
                ancho = anchos[i]
                x = inicio + sum(anchos[:i]) + 20 * i
                y = 1110
                c = suave((t - 1.3 - i * 0.25) / 0.4)
                if c <= 0:
                    continue
                caja(d, (x, y, x + ancho, y + 66), 33, relleno=mezclar(FONDO, VERDE_OSCURO, c), borde=mezclar(FONDO, VERDE, c))
                d.text((x + 24, y + 9), etiqueta, font=f, fill=mezclar(FONDO, (255, 255, 255), c))
    return dibujar


def escena_titulo(d, texto, t, y=290, color=TEXTO):
    a = suave(t / 0.4)
    f = negra(68)
    for i, linea in enumerate(partir(texto, f, 960, d)):
        texto_centrado(d, y + i * 80 + int((1 - a) * 30), linea, f, mezclar(FONDO, color, a))


def escena_codigo(p):
    codigo = p["codigo"]
    salida = p.get("salida")
    if salida is None and p.get("ejecutar", True):
        salida = ejecutar_hez(codigo, *p.get("orden", ("run",))).rstrip("\n")
    lineas = codigo.rstrip("\n").split("\n")
    if p.get("ocultar_directiva") and lineas and lineas[0].startswith("#"):
        lineas = lineas[2:] if len(lineas) > 1 and not lineas[1].strip() else lineas[1:]
    total = sum(len(l) + 1 for l in lineas)
    largo = max(len(l) for l in lineas) + 4
    tam = min(p.get("tam", 34), int(900 / (largo * 0.55)))

    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        escribir_hasta = dur * p.get("escritura", 0.55)
        progreso = min(1.0, max(0.0, (t - 0.3) / max(escribir_hasta, 0.1)))
        visibles = int(total * progreso)
        alto = 88 + len(lineas) * int(tam * 1.42) + 30
        y0 = 420
        ventana_codigo(img, d, (50, y0, 1030, y0 + alto), p.get("archivo", "main.hez"), lineas, visibles, int(t * 2) % 2 == 0, tam)
        if salida:
            s = suave((t - 0.3 - escribir_hasta) / 0.5)
            if s > 0:
                y = y0 + alto + 30 + int((1 - s) * 40)
                tam_s = 28
                lineas_salida = [trozo for l in salida.split("\n") for trozo in partir_largo(l, int(900 / (tam_s * 0.55)))]
                alto_s = 70 + len(lineas_salida) * 40 + 10
                caja(d, (50, y, 1030, y + alto_s), 22, relleno=mezclar(FONDO, (8, 10, 14), s), borde=mezclar(FONDO, VERDE_OSCURO, s))
                d.text((76, y + 14), p.get("etiqueta_salida", "salida"), font=negrita(26), fill=mezclar(FONDO, VERDE, s))
                for i, l in enumerate(lineas_salida):
                    color = ROJO if re.match(r"^(error|erreur|erro|errore|Fehler)\b", l) else TEXTO
                    d.text((76, y + 58 + i * 40), l, font=mono(tam_s), fill=mezclar(FONDO, color, s))
    return dibujar


def escena_puntos(p):
    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        n = len(p["puntos"])
        paso = (dur - 1.0) / max(n, 1)
        y = 470
        for i, (titulo, detalle) in enumerate(p["puntos"]):
            a = suave((t - 0.4 - i * paso) / 0.4)
            if a <= 0:
                continue
            x = 60 + int((1 - a) * 80)
            alto = 150 if detalle else 100
            caja(d, (x, y, x + 960, y + alto), 26, relleno=mezclar(FONDO, PANEL, a), borde=mezclar(FONDO, BORDE, a))
            d.ellipse((x + 28, y + 30, x + 84, y + 86), fill=mezclar(FONDO, VERDE, a))
            d.line([(x + 42, y + 58), (x + 53, y + 70), (x + 72, y + 46)], fill=FONDO, width=7)
            d.text((x + 110, y + 26), titulo, font=negrita(42), fill=mezclar(FONDO, TEXTO, a))
            if detalle:
                d.text((x + 110, y + 84), detalle, font=normal(32), fill=mezclar(FONDO, APAGADO, a))
            y += alto + 22
    return dibujar


def escena_barras(p):
    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        series = p["series"]
        colores = {"HyperEZ": VERDE, "C": AZUL, "Python": AMARILLO}
        leyenda_x = 90
        for nombre in series:
            d.rounded_rectangle((leyenda_x, 445, leyenda_x + 34, 479), 8, fill=colores[nombre])
            d.text((leyenda_x + 46, 438), nombre, font=negrita(36), fill=TEXTO)
            leyenda_x += d.textlength(nombre, font=negrita(36)) + 110
        y = 530
        for i, (prog, valores) in enumerate(p["datos"]):
            a = suave((t - 0.3 - i * 0.35) / 0.8)
            if a <= 0:
                continue
            maximo = max(valores.values())
            d.text((90, y), prog, font=negrita(40), fill=mezclar(FONDO, TEXTO, a))
            y += 56
            for nombre in series:
                v = valores[nombre]
                largo = int(740 * (v / maximo) * a)
                d.rounded_rectangle((90, y, 90 + max(largo, 8), y + 36), 10, fill=colores[nombre])
                etiqueta = f"{v:.2f} s" if v < 10 else f"{v:.1f} s"
                d.text((90 + max(largo, 8) + 16, y - 2), etiqueta, font=negrita(32), fill=mezclar(FONDO, TEXTO, a))
                y += 46
            y += 26
        if p.get("nota"):
            nota_a = suave((t - dur * 0.6) / 0.5)
            if nota_a > 0:
                for i, linea in enumerate(partir(p["nota"], normal(30), 900, d)):
                    texto_centrado(d, 1215 + i * 38, linea, normal(30), mezclar(FONDO, APAGADO, nota_a))
    return dibujar


def escena_tabla(p):
    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        cab = p["columnas"]
        filas = p["filas"]
        x0, ancho_nombre = 50, 330
        ancho_col = (980 - ancho_nombre) / len(cab)
        y = 450
        for j, c in enumerate(cab):
            x = x0 + ancho_nombre + j * ancho_col
            color = VERDE if j == 0 else TEXTO
            texto_centrado(d, y, c, negrita(32), color, x, x + ancho_col)
        y += 60
        for i, (nombre, celdas) in enumerate(filas):
            a = suave((t - 0.4 - i * 0.3) / 0.4)
            if a <= 0:
                continue
            caja(d, (x0, y, x0 + 980, y + 88), 18, relleno=mezclar(FONDO, PANEL if i % 2 == 0 else (18, 22, 29), a))
            d.text((x0 + 22, y + 22), nombre, font=negrita(32), fill=mezclar(FONDO, TEXTO, a))
            for j, celda in enumerate(celdas):
                x = x0 + ancho_nombre + j * ancho_col
                cx, cy = x + ancho_col / 2, y + 44
                if celda is True:
                    d.ellipse((cx - 22, cy - 22, cx + 22, cy + 22), fill=mezclar(FONDO, VERDE, a))
                    d.line([(cx - 11, cy), (cx - 3, cy + 9), (cx + 12, cy - 9)], fill=FONDO, width=6)
                elif celda is False:
                    d.ellipse((cx - 22, cy - 22, cx + 22, cy + 22), outline=mezclar(FONDO, ROJO, a), width=4)
                    d.line([(cx - 9, cy - 9), (cx + 9, cy + 9)], fill=mezclar(FONDO, ROJO, a), width=5)
                    d.line([(cx - 9, cy + 9), (cx + 9, cy - 9)], fill=mezclar(FONDO, ROJO, a), width=5)
                else:
                    texto_centrado(d, y + 24, str(celda), negrita(30), mezclar(FONDO, AMARILLO, a), x, x + ancho_col)
            y += 98
        if p.get("nota"):
            n_a = suave((t - dur * 0.55) / 0.5)
            if n_a > 0:
                for i, linea in enumerate(partir(p["nota"], normal(30), 920, d)):
                    texto_centrado(d, y + 20 + i * 38, linea, normal(30), mezclar(FONDO, APAGADO, n_a))
    return dibujar


def escena_idiomas(p):
    programas = p["programas"]

    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        tramo = (dur - 0.4) / len(programas)
        i = min(int(max(t - 0.4, 0) / tramo), len(programas) - 1)
        nombre, codigo = programas[i]
        local = (t - 0.4 - i * tramo) / tramo
        a = suave(local / 0.15) * (1 - suave((local - 0.9) / 0.1)) if i < len(programas) - 1 else suave(local / 0.15)
        f = negra(84)
        texto_centrado(d, 430, nombre, f, mezclar(FONDO, VERDE, a))
        lineas = codigo.rstrip("\n").split("\n")
        tam = min(36, int(900 / ((max(len(l) for l in lineas) + 4) * 0.55)))
        alto = 88 + len(lineas) * int(tam * 1.42) + 30
        ventana_codigo(img, d, (50, 570, 1030, 570 + alto), p.get("archivo", "main.hez"), lineas, 10 ** 6, False, tam=tam)
        if a < 1:
            velo = Image.new("RGBA", (W, alto + 20), (*FONDO, int(255 * (1 - a))))
            img.paste(velo, (0, 560), velo)
        for k in range(len(programas)):
            cx = W / 2 + (k - (len(programas) - 1) / 2) * 44
            d.ellipse((cx - 9, 1210, cx + 9, 1228), fill=VERDE if k == i else BORDE)
    return dibujar


def escena_terminal(p):
    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        terminal(img, d, (50, 440, 1030, 1220), p["lineas"], max(0.0, t - 0.3) / (dur * 0.75))
    return dibujar


def escena_metraje(p):
    fotogramas = p["fotogramas"]

    def dibujar(lz, img, d, t, dur):
        escena_titulo(d, p["titulo"], t)
        if not fotogramas:
            return
        i = min(int(t * FPS), len(fotogramas) - 1)
        cuadro = Image.open(fotogramas[i]).convert("RGB")
        ancho = 1000
        alto = int(cuadro.height * ancho / cuadro.width)
        cuadro = cuadro.resize((ancho, alto), Image.LANCZOS)
        y = 440 + max(0, (780 - alto) // 2)
        caja(d, (34, y - 6, 34 + ancho + 12, y + alto + 6), 20, relleno=BORDE)
        img.paste(cuadro, (40, y))
        if p.get("pie"):
            texto_centrado(d, y + alto + 30, p["pie"], negrita(34), VERDE)
    return dibujar


def escena_cierre(p):
    def dibujar(lz, img, d, t, dur):
        e = rebote(t / 0.7)
        tam = int(220 * max(e, 0.01))
        if tam > 4:
            logo = Lienzo.logo.resize((tam, tam), Image.LANCZOS)
            img.paste(logo, ((W - tam) // 2, 400 - tam // 2 + 60), logo)
        a = suave((t - 0.4) / 0.5)
        texto_centrado(d, 610, p.get("titulo", "HyperEZ"), negra(96), mezclar(FONDO, VERDE, a), sombra=True)
        y = 740
        for linea in p["lineas"]:
            b = suave((t - 0.7) / 0.5)
            texto_centrado(d, y, linea, negrita(44), mezclar(FONDO, TEXTO, b))
            y += 64
        c = suave((t - 1.2) / 0.5)
        if c > 0:
            f = mono_negrita(34)
            url = p.get("url", "github.com/cuevacaravacaadrian/HyperEZ")
            ancho = d.textlength(url, font=f) + 60
            x = (W - ancho) / 2
            caja(d, (x, y + 30, x + ancho, y + 110), 40, relleno=mezclar(FONDO, VERDE_OSCURO, c), borde=mezclar(FONDO, VERDE, c))
            d.text((x + 30, y + 50), url, font=f, fill=mezclar(FONDO, (255, 255, 255), c))
        if p.get("llamada"):
            g = suave((t - 1.6) / 0.5)
            pulso = 1 + 0.04 * math.sin(t * 6)
            f = negra(int(54 * pulso))
            texto_centrado(d, y + 160, p["llamada"], f, mezclar(FONDO, AMARILLO, g))
    return dibujar


CONSTRUCTORES = {
    "portada": escena_portada,
    "codigo": escena_codigo,
    "puntos": escena_puntos,
    "barras": escena_barras,
    "tabla": escena_tabla,
    "idiomas": escena_idiomas,
    "terminal": escena_terminal,
    "metraje": escena_metraje,
    "cierre": escena_cierre,
}


def grabar_limitador(escena, segundos, carpeta, recorte):
    destino = TMP / "metraje" / carpeta
    marca = destino / "hecho"
    if marca.exists():
        return sorted(destino.glob("*.jpg"))
    if destino.exists():
        shutil.rmtree(destino)
    bruto = TMP / "metraje" / f"{carpeta}_bmp"
    if bruto.exists():
        shutil.rmtree(bruto)
    bruto.mkdir(parents=True)
    fotogramas = int(segundos * 60) + 2
    subprocess.run([str(HEZ), "run", str(RAIZ / "limitador"), "--release", "--", "--sin-ventana", "--automatico",
                    "--escena", str(escena), "--fotogramas", str(fotogramas), "--capturas", str(bruto), "--cada", "2"],
                   check=True, capture_output=True)
    destino.mkdir(parents=True)
    for i, f in enumerate(sorted(bruto.glob("*.bmp"))):
        im = Image.open(f).convert("RGB")
        if recorte:
            im = im.crop(recorte)
        im.save(destino / f"{i:05d}.jpg", quality=90)
    shutil.rmtree(bruto)
    marca.write_text("ok")
    return sorted(destino.glob("*.jpg"))


def musica(segundos, semilla, ruta):
    sr = 44100
    n = int(segundos * sr) + sr
    t = np.arange(n) / sr
    bpm = 104
    pulso = 60 / bpm
    progresiones = [[57, 60, 64], [53, 57, 60], [48, 52, 55], [55, 59, 62]]
    if semilla % 2:
        progresiones = [[50, 53, 57], [46, 50, 53], [41, 45, 48], [48, 52, 55]]
    salida = np.zeros(n, dtype=np.float32)
    compas = pulso * 4
    for k in range(int(segundos / compas) + 2):
        acorde = progresiones[k % 4]
        i0, i1 = int(k * compas * sr), min(n, int((k + 1) * compas * sr))
        if i0 >= n:
            break
        tt = t[i0:i1] - k * compas
        env = np.minimum(tt / 0.4, 1) * np.exp(-tt * 0.25)
        for nota in acorde:
            fr = 440 * 2 ** ((nota - 69) / 12)
            salida[i0:i1] += 0.05 * env * (np.sin(2 * np.pi * fr * tt) + 0.3 * np.sin(2 * np.pi * fr * 2 * tt + 0.5))
        bajo = 440 * 2 ** ((acorde[0] - 12 - 69) / 12)
        salida[i0:i1] += 0.08 * env * np.sin(2 * np.pi * bajo * tt)
        for b in range(8):
            j0 = int((k * compas + b * pulso / 2) * sr)
            j1 = min(n, j0 + int(0.25 * sr))
            if j0 >= n:
                break
            ta = t[j0:j1] - t[j0]
            nota = acorde[(b + semilla) % 3] + 12 + (12 if b % 4 == 3 else 0)
            fr = 440 * 2 ** ((nota - 69) / 12)
            salida[j0:j1] += 0.035 * np.exp(-ta * 14) * np.sign(np.sin(2 * np.pi * fr * ta)) * 0.6
        for b in range(4):
            j0 = int((k * compas + b * pulso) * sr)
            j1 = min(n, j0 + int(0.18 * sr))
            if j0 >= n:
                break
            ta = t[j0:j1] - t[j0]
            salida[j0:j1] += 0.22 * np.exp(-ta * 22) * np.sin(2 * np.pi * (50 + 90 * np.exp(-ta * 40)) * ta)
            h0 = j0 + int(pulso / 2 * sr)
            h1 = min(n, h0 + int(0.04 * sr))
            if h0 < n:
                ruido = np.random.default_rng(k * 8 + b).standard_normal(h1 - h0).astype(np.float32)
                salida[h0:h1] += 0.03 * ruido * np.exp(-np.arange(h1 - h0) / sr * 90)
    entrada = np.minimum(t / 1.5, 1)
    final = np.minimum((segundos - t) / 2.0, 1).clip(0, 1)
    salida *= entrada * final
    salida = np.tanh(salida * 1.6) * 0.7
    with wave.open(str(ruta), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes((salida * 32767).astype(np.int16).tobytes())


def preparar(video):
    escenas = []
    for p in video["escenas"]:
        p = dict(p)
        if p["tipo"] == "metraje":
            p["fotogramas"] = grabar_limitador(p["escena"], p["segundos"], p["carpeta"], p.get("recorte"))
        datos, sr = voz(p["voz"]) if p.get("voz") else (np.zeros(1, dtype=np.float32), 16000)
        dur_voz = len(datos) / sr
        dur = max(dur_voz + 0.7, p.get("minimo", 2.5))
        if p["tipo"] == "metraje":
            dur = min(dur, len(p["fotogramas"]) / FPS) if p["fotogramas"] else dur
            dur = max(dur, dur_voz + 0.3)
        escenas.append((p, CONSTRUCTORES[p["tipo"]](p), datos, sr, dur))
    return escenas


def renderizar(video):
    nombre = video["archivo"]
    SALIDA.mkdir(exist_ok=True)
    escenas = preparar(video)
    total = sum(e[4] for e in escenas)
    sr = escenas[0][3] if escenas else 16000
    pista = np.zeros(int((total + 1) * sr), dtype=np.float32)
    inicio = 0.0
    for p, _, datos, srv, dur in escenas:
        i = int((inicio + 0.25) * srv)
        pista[i:i + len(datos)] += datos[: max(0, len(pista) - i)]
        inicio += dur
    voz_ruta = TMP / f"{nombre}_voz.wav"
    with wave.open(str(voz_ruta), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(sr)
        w.writeframes((np.clip(pista, -1, 1) * 32767).astype(np.int16).tobytes())
    musica_ruta = TMP / f"{nombre}_musica.wav"
    musica(total + 0.5, video.get("semilla", 0), musica_ruta)
    salida = SALIDA / f"{nombre}.mp4"
    orden = [FFMPEG, "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{W}x{H}", "-r", str(FPS),
             "-i", "-", "-i", str(voz_ruta), "-i", str(musica_ruta), "-filter_complex",
             "[1:a]aresample=44100,volume=1.7,asplit=2[v1][v2];[2:a]volume=0.55[m];"
             "[m][v2]sidechaincompress=threshold=0.02:ratio=8:attack=15:release=350[md];"
             "[v1][md]amix=inputs=2:normalize=0,alimiter=limit=0.95[a]",
             "-map", "0:v", "-map", "[a]", "-c:v", "libx264", "-preset", "medium", "-crf", "20", "-pix_fmt", "yuv420p",
             "-c:a", "aac", "-b:a", "160k", "-t", f"{total:.3f}", "-movflags", "+faststart", str(salida)]
    proceso = subprocess.Popen(orden, stdin=subprocess.PIPE)
    lz = Lienzo()
    inicio = 0.0
    portada_guardada = False
    for p, dibujar, _, _, dur in escenas:
        for k in range(int(round(dur * FPS))):
            t = k / FPS
            global_t = inicio + t
            img = lz.fondo(global_t)
            d = ImageDraw.Draw(img, "RGBA")
            if p["tipo"] not in ("portada", "cierre"):
                lz.cabecera(img, d)
            dibujar(lz, img, d, t, dur)
            if p.get("voz") and video.get("subtitulos", True):
                subtitulos(d, p["voz"], min(1.0, max(0.0, (t - 0.25) / max(dur - 0.7, 0.1))))
            d.rectangle((0, 0, int(W * global_t / total), 10), fill=VERDE)
            if not portada_guardada and p["tipo"] == "portada" and t >= 2.2:
                img.save(SALIDA / f"{nombre}_portada.png")
                portada_guardada = True
            proceso.stdin.write(img.tobytes())
        inicio += dur
    proceso.stdin.close()
    if proceso.wait() != 0:
        sys.exit(f"ffmpeg falló con {nombre}")
    print(f"{salida.name}: {total:.1f} s", flush=True)
    return total


def main():
    elegidos = [a for a in sys.argv[1:] if not a.startswith("-")]
    registro = SALIDA / "duraciones.json"
    duraciones = json.loads(registro.read_text(encoding="utf-8")) if registro.exists() else {}
    for video in VIDEOS:
        if elegidos and video["archivo"] not in elegidos:
            continue
        duraciones[video["archivo"]] = renderizar(video)
    registro.write_text(json.dumps(duraciones, indent=1), encoding="utf-8")


if __name__ == "__main__":
    main()
