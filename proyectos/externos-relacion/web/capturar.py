"""Ejecuta los fragmentos de la web con el `hez` real y guarda sus salidas en datos/salidas.json."""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from preparar import AQUI, HEZ, HEZ_WSL, RAIZ

IDIOMAS = ["es", "en", "fr", "pt", "it", "de"]
COLOR = re.compile(r"\x1b\[[0-9;]*m")


def ruta(p):
    p = str(p)
    if HEZ_WSL and p[1:3] == ":\\":
        return f"/mnt/{p[0].lower()}/{p[3:]}".replace("\\", "/")
    return p


def hez(*args, carpeta=AQUI):
    entorno = dict(os.environ, NO_COLOR="1")
    if HEZ_WSL:
        orden = 'cd "$1"; shift; export NO_COLOR=1 HEZ_CLANG="${HEZ_CLANG:-$HOME/clang21/clang}"; exec "$0" "$@"'
        mando = ["wsl", "--exec", "bash", "-c", orden, HEZ_WSL, ruta(carpeta), *map(ruta, args)]
    else:
        mando = [str(HEZ), *map(str, args)]
    r = subprocess.run(mando, capture_output=True, cwd=carpeta, env=entorno, timeout=300)
    texto = COLOR.sub("", (r.stdout + r.stderr).decode("utf-8")).replace("\r", "")
    texto = re.sub(r"--> \S*[/\\](\w+\.hez)", r"--> \1", texto)
    return texto.rstrip("\n"), r.returncode


def traducciones():
    nodo = (
        "const T=require('./estaticos/traductor.cjs'),fs=require('fs');"
        "const d=JSON.parse(fs.readFileSync('datos/idiomas.json','utf8'));const I=T.preparar(d);const r={};"
        "const E='../../../ejemplos/',L=fs.readdirSync('fragmentos').filter(f=>f.endsWith('.hez')&&!/fallo|incompleto|prueba/.test(f)).map(f=>'fragmentos/'+f)"
        ".concat(fs.readdirSync(E).filter(f=>f.endsWith('.hez')).map(f=>E+f));"
        "for(const p of L){const a=p.split('/').pop().slice(0,-4);r[a]={};const c=fs.readFileSync(p,'utf8').replace(/\\r/g,'');"
        "for(const i of Object.keys(d))r[a][i]=T.traducir(I,c,i).map(f=>f.texto).join('')}"
        "process.stdout.write(JSON.stringify(r))"
    )
    return json.loads(subprocess.run(["node", "-e", nodo], capture_output=True, cwd=AQUI, check=True).stdout)


def main():
    salidas = {}
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        for archivo in sorted((AQUI / "fragmentos").glob("*.hez")):
            if archivo.stem in ("fallo", "incompleto", "prueba"):
                continue
            (tmp / archivo.name).write_bytes(archivo.read_bytes())
            texto, codigo = hez("run", archivo.name, carpeta=tmp)
            assert codigo == 0, (archivo.name, texto)
            salidas[archivo.stem] = texto
        mezcla = tmp / "mezcla"
        shutil.copytree(AQUI / "fragmentos" / "mezcla", mezcla, ignore=shutil.ignore_patterns("objetivo"))
        salidas["mezcla"], codigo = hez("run", carpeta=mezcla)
        assert codigo == 0, salidas["mezcla"]
        for orden in ([sys.executable, "primos.py"], ["node", "primos.js"]):
            r = subprocess.run(orden, capture_output=True, cwd=AQUI / "comparar", env=dict(os.environ, PYTHONIOENCODING="utf-8"))
            assert r.stdout.decode("utf-8").replace("\r", "").strip() == salidas["primos"], orden
        cuenta, fallos = 0, []
        for nombre, versiones in traducciones().items():
            for idioma, fuente in versiones.items():
                (tmp / f"{nombre}_{idioma}.hez").write_text(fuente, encoding="utf-8", newline="\n")
                ejecutar = nombre in salidas
                texto, codigo = hez("run" if ejecutar else "check", f"{nombre}_{idioma}.hez", carpeta=tmp)
                if codigo or (ejecutar and texto != salidas[nombre]):
                    fallos.append(f"{nombre} en {idioma}: {texto[:400]}")
                cuenta += 1
        print(f"{cuenta} traducciones comprobadas, {len(fallos)} fallan")
        if fallos:
            raise SystemExit("\n".join(fallos))
        from PIL import Image
        Image.open(tmp / "discos.bmp").save(AQUI / "recursos" / "discos.png", optimize=True)

        for nombre in ("fallo", "incompleto"):
            (tmp / f"{nombre}.hez").write_bytes((AQUI / "fragmentos" / f"{nombre}.hez").read_bytes())
            salidas[nombre] = {i: hez("check", f"{nombre}.hez", "--lang", i, carpeta=tmp)[0] for i in IDIOMAS}
        (tmp / "prueba.hez").write_bytes((AQUI / "fragmentos" / "prueba.hez").read_bytes())
        salidas["test"] = hez("test", "prueba.hez", carpeta=tmp)[0]
        salidas["new"] = hez("new", "saludo", "--lang", "es", carpeta=tmp)[0]
        salidas["new_archivo"] = (tmp / "saludo" / "src" / "principal.hez").read_text(encoding="utf-8")
        salidas["new_run"] = hez("run", carpeta=tmp / "saludo")[0]
        salidas["doc"] = hez("doc", "saludo", "-o", "doc", carpeta=tmp)[0]
        (tmp / "feo.hez").write_text('#es\nprincipal(){\nx=2\n    escribir( x*21 )\n}\n', encoding="utf-8")
        salidas["fmt_antes"] = (tmp / "feo.hez").read_text(encoding="utf-8")
        hez("fmt", "feo.hez", carpeta=tmp)
        salidas["fmt_despues"] = (tmp / "feo.hez").read_text(encoding="utf-8").replace("\r", "")
        salidas["profile"] = hez("run", "-O", "--profile", "primos.hez", carpeta=tmp)[0]
        salidas["languages"] = hez("languages", carpeta=tmp)[0]
        salidas["ayuda"] = hez("help", "--lang", "es", carpeta=tmp)[0]
        for ejemplo in ("hola", "hola_es", "calculadora", "inventario"):
            salidas[f"ejemplo_{ejemplo}"] = hez("run", RAIZ / "ejemplos" / f"{ejemplo}.hez", carpeta=tmp)[0]
        (tmp / "texto.txt").write_text("el mar y el sol y el viento y la sal", encoding="utf-8")
        salidas["ejemplo_contar_palabras"] = hez(
            "run", RAIZ / "ejemplos" / "contar_palabras.hez", "texto.txt", carpeta=tmp)[0]
    (AQUI / "datos" / "salidas.json").write_text(
        json.dumps(salidas, ensure_ascii=False, indent=1), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    sys.exit(main())
