//! Comprueba con gdb que los ejecutables de depuración llevan líneas, funciones y variables.

use controlador::{Herramientas, OpcionesConstruccion, cargar_proyecto, construir};
use std::path::{Path, PathBuf};
use std::process::Command;

const PROGRAMA: &str = "Point { x: Int, y: F64 }

total(xs: [Int], factor: Int) -> Int {
    var sum = 0
    each x in xs {
        sum += x * factor
    }
    sum
}

main() {
    name = \"ana\"
    p = Point(x: 3, y: 1.5)
    maybe: Int? = some(7)
    t = total([1, 2, 3], 10)
    print(name, p, maybe, t)
}
";

fn gdb() -> Option<PathBuf> {
    if let Ok(r) = std::env::var("HEZ_GDB") {
        return Some(PathBuf::from(r));
    }
    let nombre = if cfg!(windows) { "gdb.exe" } else { "gdb" };
    let mut carpetas: Vec<PathBuf> =
        std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    if cfg!(windows) {
        carpetas.push(PathBuf::from(r"C:\msys64\ucrt64\bin"));
    }
    carpetas.into_iter().map(|c| c.join(nombre)).find(|r| r.is_file())
}

#[test]
fn gdb_ve_lineas_funciones_y_variables() {
    let (Ok(_), Some(gdb)) = (Herramientas::localizar(), gdb()) else {
        eprintln!("clang o gdb no disponibles: se omite");
        return;
    };
    let carpeta = std::env::temp_dir().join("hez-depurador");
    std::fs::create_dir_all(&carpeta).unwrap();
    let archivo = carpeta.join("depurado.hez");
    std::fs::write(&archivo, PROGRAMA).unwrap();
    let proyecto = cargar_proyecto(&archivo).unwrap();
    let (c, _) = construir(&proyecto, &OpcionesConstruccion::default(), false).unwrap();
    let impresoras = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../herramientas/depurador/hez_gdb.py");
    let salida = Command::new(gdb)
        .args(["-q", "-batch", "-nx"])
        .args(["-ex", &format!("source {}", impresoras.display()).replace('\\', "/")])
        .args(["-ex", "break total", "-ex", "run", "-ex", "info args", "-ex", "info locals", "-ex", "bt"])
        .args(["-ex", "up", "-ex", "info locals", "-ex", "kill"])
        .arg(&c.ejecutable)
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&salida.stdout).replace("\r\n", "\n");
    for esperado in [
        "depurado.hez, line 4",
        "xs = len 3 = {1, 2, 3}",
        "factor = 10",
        "sum = 0",
        "total (xs=",
        "at depurado.hez:15",
        "name = \"ana\"",
        "p = {x = 3, y = 1.5}",
        "maybe = 7",
    ] {
        assert!(texto.contains(esperado), "falta `{esperado}` en la salida de gdb:\n{texto}");
    }
}
