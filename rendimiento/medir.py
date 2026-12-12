import os
import pathlib
import platform
import shutil
import statistics
import subprocess
import sys
import time

RAIZ = pathlib.Path(__file__).resolve().parent
PROGRAMAS = RAIZ / "programas"
SALIDA = RAIZ / "objetivo"
REPETICIONES = int(os.environ.get("HEZ_REPETICIONES", "5"))


def localizar(nombre, entorno, candidatos):
    valor = os.environ.get(entorno)
    if valor:
        return valor
    encontrado = shutil.which(nombre)
    if encontrado:
        return encontrado
    for candidato in candidatos:
        if pathlib.Path(candidato).exists():
            return candidato
    sys.exit(f"no se encuentra {nombre}; define {entorno}")


def ejecutar(orden):
    resultado = subprocess.run(orden, capture_output=True, text=True)
    if resultado.returncode != 0:
        sys.exit(f"falló {' '.join(map(str, orden))}:\n{resultado.stdout}{resultado.stderr}")
    return resultado.stdout + resultado.stderr


def cronometrar(ejecutable):
    tiempos = []
    salida = None
    for _ in range(REPETICIONES):
        inicio = time.perf_counter()
        salida = ejecutar([ejecutable])
        tiempos.append(time.perf_counter() - inicio)
    return statistics.median(tiempos), salida


def main():
    extension = ".exe" if os.name == "nt" else ""
    hez = localizar("hez", "HEZ", [RAIZ.parent / "target" / "release" / f"hez{extension}"])
    clang = localizar("clang", "HEZ_CLANG", ["C:/msys64/ucrt64/bin/clang.exe"])
    SALIDA.mkdir(exist_ok=True)
    filas = []
    for fuente in sorted(PROGRAMAS.glob("*.hez")):
        nombre = fuente.stem
        c = fuente.with_suffix(".c")
        exe_c = SALIDA / f"{nombre}_c{extension}"
        ejecutar([clang, "-O2", "-o", exe_c, c, "-lm"] if os.name != "nt" else [clang, "-O2", "-o", exe_c, c])
        texto = ejecutar([hez, "build", "--release", fuente])
        exe_hez = pathlib.Path(texto.strip().splitlines()[-1].split(": ", 1)[1])
        t_hez, s_hez = cronometrar(exe_hez)
        t_c, s_c = cronometrar(exe_c)
        if s_hez.split() != s_c.split():
            sys.exit(f"{nombre}: salidas distintas\nhez: {s_hez}\nc:   {s_c}")
        filas.append((nombre, t_hez, t_c))
        print(f"{nombre:12} hez {t_hez:7.3f} s   c {t_c:7.3f} s   x{t_hez / t_c:5.2f}", flush=True)
    version = ejecutar([clang, "--version"]).splitlines()[0]
    lineas = [
        f"Máquina: {platform.processor() or platform.machine()} · {platform.system()} {platform.release()}",
        f"Compilador C: {version} (-O2) · HyperEZ: hez build --release",
        f"Mediana de {REPETICIONES} ejecuciones, tiempo de pared incluyendo el arranque del proceso.",
        "",
        "| Programa | HyperEZ (s) | C (s) | Relación |",
        "|---|---:|---:|---:|",
    ]
    for nombre, t_hez, t_c in filas:
        lineas.append(f"| {nombre} | {t_hez:.3f} | {t_c:.3f} | {t_hez / t_c:.2f}× |")
    (SALIDA / "resultados.md").write_text("\n".join(lineas) + "\n", encoding="utf-8", newline="\n")
    print("\n".join(lineas))


if __name__ == "__main__":
    main()
