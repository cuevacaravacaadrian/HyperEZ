import pathlib
import platform
import subprocess
import sys
import time

RAIZ = pathlib.Path(__file__).resolve().parent
PROGRAMAS = RAIZ / "programas"
SALIDA = RAIZ / "objetivo"


def medir(orden):
    inicio = time.perf_counter()
    r = subprocess.run(orden, capture_output=True, text=True)
    if r.returncode != 0:
        sys.exit(f"falló {orden}:\n{r.stdout}{r.stderr}")
    return time.perf_counter() - inicio, r.stdout


def main():
    previos = {}
    resultados = SALIDA / "resultados.md"
    if resultados.exists():
        for linea in resultados.read_text(encoding="utf-8").splitlines():
            partes = [p.strip() for p in linea.strip("|").split("|")]
            if len(partes) == 4 and partes[1].replace(".", "").isdigit():
                previos[partes[0]] = (float(partes[1]), float(partes[2]))
    filas = []
    for fuente in sorted(PROGRAMAS.glob("*.py")):
        nombre = fuente.stem
        t, salida = medir([sys.executable, str(fuente)])
        filas.append((nombre, t, salida.strip()))
        print(f"{nombre:12} python {t:8.2f} s   {salida.strip()}", flush=True)
    lineas = [
        f"Python {platform.python_version()} · una ejecución por programa",
        "",
        "| Programa | HyperEZ (s) | C (s) | Python (s) | Python / HyperEZ |",
        "|---|---:|---:|---:|---:|",
    ]
    for nombre, t, _ in filas:
        hez, c = previos.get(nombre, (float("nan"), float("nan")))
        lineas.append(f"| {nombre} | {hez:.3f} | {c:.3f} | {t:.2f} | {t / hez:.0f}× |")
    (SALIDA / "python.md").write_text("\n".join(lineas) + "\n", encoding="utf-8", newline="\n")
    print("\n".join(lineas))


if __name__ == "__main__":
    main()
