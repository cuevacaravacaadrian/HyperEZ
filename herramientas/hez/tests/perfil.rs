//! `hez run --profile` cuenta las llamadas de cada función.

use std::process::Command;

#[test]
fn cuenta_llamadas_y_recursion() {
    if controlador::Herramientas::localizar().is_err() {
        eprintln!("clang no disponible: se omite");
        return;
    }
    let carpeta = std::env::temp_dir().join("hez-perfil");
    std::fs::create_dir_all(&carpeta).unwrap();
    let archivo = carpeta.join("perfilado.hez");
    std::fs::write(
        &archivo,
        "fib(n: Int) -> Int = if n < 2 { n } else { fib(n - 1) + fib(n - 2) }\n\n\
         square(x: Int) -> Int = x * x\n\n\
         main() {\n    var total = 0\n    each i in 0..<7 {\n        total += square(i)\n    }\n    print(fib(10), total)\n}\n",
    )
    .unwrap();
    let salida = Command::new(env!("CARGO_BIN_EXE_hez"))
        .args(["run", "--profile"])
        .arg(&archivo)
        .env("HEZ_IDIOMA", "en")
        .output()
        .unwrap();
    assert!(salida.status.success());
    assert_eq!(String::from_utf8_lossy(&salida.stdout).trim(), "55 91");
    let informe = String::from_utf8_lossy(&salida.stderr).to_string();
    let llamadas = |funcion: &str| -> Option<u64> {
        informe.lines().find(|l| l.ends_with(funcion))?.split_whitespace().nth(1)?.parse().ok()
    };
    assert_eq!(llamadas("main.fib"), Some(177), "{informe}");
    assert_eq!(llamadas("main.square"), Some(7), "{informe}");
    assert_eq!(llamadas("main.main"), Some(1), "{informe}");
    assert!(informe.contains("profile:"), "{informe}");
}
