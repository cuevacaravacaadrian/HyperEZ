import json
import pathlib
import re
import subprocess
import sys
import wave

import numpy as np

AQUI = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI.parent))
import generar as comun

TMP = comun.TMP / "academy"
SR = 44100
FPS = 30
ENTRA = 0.22
COLA = 0.28


def voz(texto):
    dicho = re.sub("HyperEZ", "Jáiper Í Zi", texto)
    datos, sr = comun.voz(dicho)
    ruta = TMP / f"voz_{comun.huella(dicho)}.wav"
    if not ruta.exists():
        origen = comun.TMP / "voz" / f"{comun.huella(dicho, 'Laura')}.wav"
        subprocess.run([comun.FFMPEG, "-y", "-v", "error", "-i", str(origen), "-af",
                        "silenceremove=start_periods=1:start_threshold=-45dB,areverse,"
                        "silenceremove=start_periods=1:start_threshold=-45dB,areverse,"
                        "silenceremove=stop_periods=-1:stop_duration=0.22:stop_threshold=-45dB,atempo=1.1,"
                        f"highpass=f=90,acompressor=threshold=-20dB:ratio=3:makeup=2,aresample={SR}",
                        "-ac", "1", str(ruta)], check=True)
    with wave.open(str(ruta)) as w:
        return np.frombuffer(w.readframes(w.getnframes()), dtype=np.int16).astype(np.float32) / 32768


def sumar(pista, en, sonido):
    i = max(0, int(en * SR))
    sonido = sonido[: max(0, len(pista) - i)]
    pista[i:i + len(sonido)] += sonido


def tono(nota):
    return 440 * 2 ** ((nota - 69) / 12)


def musica(segundos, cortes):
    n = int(segundos * SR)
    azar = np.random.default_rng(7)
    armonia, ritmo = np.zeros(n, np.float32), np.zeros(n, np.float32)
    pulso = 60 / 120
    bombeo = np.ones(n, np.float32)
    acordes = [(45, 57, 60, 64, 71), (41, 57, 60, 65, 69), (48, 55, 60, 64, 71), (43, 55, 59, 62, 69)]
    k_t = np.arange(int(0.3 * SR)) / SR
    bombo = 0.75 * np.exp(-k_t * 13) * np.sin(2 * np.pi * (48 * k_t + 5 * (1 - np.exp(-k_t * 38))))
    h_t = np.arange(int(0.07 * SR)) / SR
    p_t = np.arange(int(0.22 * SR)) / SR
    final = segundos - 2.4
    for b in range(int(segundos / pulso) + 1):
        t0 = b * pulso
        acorde = acordes[(b // 4) % 4]
        if b % 4 == 0:
            tt = np.arange(int(4 * pulso * SR)) / SR
            env = np.minimum(tt / 0.05, 1) * np.minimum((4 * pulso - tt) / 0.1, 1)
            capa = sum(np.sin(2 * np.pi * tono(x) * d * tt + x) * (0.6 if d > 1.5 else 1) for x in acorde[1:] for d in (0.997, 1.003, 2.0))
            sumar(armonia, t0, 0.028 * env * capa)
        if t0 < final:
            sumar(ritmo, t0, bombo)
            i = int(t0 * SR)
            m = min(n - i, int(pulso * SR))
            bombeo[i:i + m] = np.minimum(0.25 + 0.75 * np.arange(m) / (0.3 * SR), 1)
            if b >= 4:
                golpe = azar.standard_normal(len(h_t)) * np.exp(-h_t * 70)
                sumar(ritmo, t0 + pulso / 2, 0.11 * np.diff(golpe, prepend=0))
                if b % 2:
                    palma = azar.standard_normal(len(p_t)) * np.exp(-p_t * 24)
                    sumar(ritmo, t0, 0.13 * np.diff(palma, prepend=0))
            for j in range(2):
                bt = np.arange(int(pulso / 2 * SR)) / SR
                f = tono(acorde[0] - 12 + (12 if j else 0))
                onda = np.tanh(2 * np.sin(2 * np.pi * f * bt)) * np.exp(-bt * 5)
                sumar(armonia, t0 + j * pulso / 2, 0.17 * onda)
        for j in range(4):
            at = np.arange(int(0.3 * SR)) / SR
            nota = acorde[1 + (b * 4 + j * 3) % 4] + 12
            pinza = np.exp(-at * 13) * (np.sin(2 * np.pi * tono(nota) * at) + 0.35 * np.sin(4 * np.pi * tono(nota) * at))
            for eco, v in ((0, 1), (0.375, 0.4), (0.75, 0.16)):
                sumar(armonia, t0 + j * pulso / 4 + eco, 0.05 * v * pinza)
    efectos = np.zeros(n, np.float32)
    for c in cortes:
        wt = np.arange(int(0.6 * SR)) / SR
        ruido = np.convolve(azar.standard_normal(len(wt)), np.ones(12) / 12, "same")
        sumar(efectos, c - 0.42, 0.4 * ruido * np.sin(np.pi * wt / 0.6) ** 3)
        gt = np.arange(int(0.7 * SR)) / SR
        sumar(efectos, c, 0.4 * np.exp(-gt * 6) * np.sin(2 * np.pi * (42 * gt + 3 * (1 - np.exp(-gt * 22)))))
    return armonia * bombeo + ritmo, efectos


def main():
    TMP.mkdir(parents=True, exist_ok=True)
    guion = json.loads((AQUI / "guion.json").read_text(encoding="utf-8"))
    ahora, voces = 0.0, []
    for e in guion:
        v = voz(e["voz"])
        habla = len(v) / SR
        e.update(desde=round(ahora, 4), entra=ENTRA, habla=habla, dura=round(max(e["minimo"], ENTRA + habla + COLA) * FPS) / FPS)
        voces.append((ahora + ENTRA, v))
        ahora += e["dura"]
    guion[-1]["dura"] += 1
    ahora += 1
    (TMP / "tiempos.json").write_text(json.dumps(guion, ensure_ascii=False), encoding="utf-8")
    total = round(ahora * FPS)
    print(f"{ahora:.1f} s, {total} fotogramas", [round(e["desde"], 2) for e in guion])
    if sys.argv[1:] == ["muestras"]:
        marcas = [round((e["desde"] + e["dura"] * k) * FPS) for e in guion for k in (0.3, 0.6, 0.9)] + [round(guion[1]["desde"] * FPS) - 3]
        return subprocess.run(["node", str(AQUI / "grabar.mjs"), str(total), *map(str, marcas)], check=True)
    hablado = np.zeros(int(ahora * SR), np.float32)
    for en, v in voces:
        sumar(hablado, en, v / np.max(np.abs(v)) * 0.8)
    fondo, efectos = musica(ahora, [e["desde"] for e in guion[1:]])
    nivel = np.convolve(np.abs(hablado[::100]), np.ones(90) / 90, "same")
    agacha = 1 - 0.62 * np.minimum(np.repeat(nivel, 100)[: len(hablado)] / 0.05, 1)
    salida = np.minimum((ahora - np.arange(len(hablado)) / SR) / 1.2, 1)
    mezcla = np.tanh((hablado * 1.15 + fondo * 0.62 * agacha + efectos * 0.6) * salida) * 0.95
    with wave.open(str(TMP / "mezcla.wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((mezcla * 32767).astype(np.int16).tobytes())
    if sys.argv[1:] != ["montar"]:
        subprocess.run(["node", str(AQUI / "grabar.mjs"), str(total)], check=True)
    destino = comun.SALIDA / "08_hyperez_academy.mp4"
    subprocess.run([comun.FFMPEG, "-y", "-v", "error", "-framerate", str(FPS), "-i", str(TMP / "fotogramas" / "%05d.jpg"), "-i", str(TMP / "mezcla.wav"),
                    "-c:v", "libx264", "-preset", "fast", "-crf", "17", "-vf", "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
                    "-af", "loudnorm=I=-14:TP=-1.5:LRA=9", "-c:a", "aac", "-b:a", "192k", "-ar", "48000", "-ac", "2", "-movflags", "+faststart", "-shortest", str(destino)], check=True)
    subprocess.run([comun.FFMPEG, "-y", "-v", "error", "-i", str(TMP / "fotogramas" / "00092.jpg"), str(comun.SALIDA / f"{destino.stem}_portada.png")], check=True)
    print(destino)


main()
