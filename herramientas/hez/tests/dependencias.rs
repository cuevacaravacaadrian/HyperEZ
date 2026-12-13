//! Dependencias por ruta y por git, con `hez.lock` y `hez update`.

use std::path::{Path, PathBuf};
use std::process::Command;

fn escribir(ruta: &Path, texto: &str) {
    std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
    std::fs::write(ruta, texto).unwrap();
}

fn git(carpeta: &Path, argumentos: &[&str]) -> String {
    let salida = Command::new("git")
        .arg("-C")
        .arg(carpeta)
        .args(["-c", "user.name=prueba", "-c", "user.email=prueba@example.invalid", "-c", "commit.gpgsign=false"])
        .args(argumentos)
        .output()
        .unwrap();
    assert!(salida.status.success(), "git {argumentos:?}: {}", String::from_utf8_lossy(&salida.stderr));
    String::from_utf8_lossy(&salida.stdout).trim().to_string()
}

fn version_en(repo: &Path, n: u32) -> String {
    escribir(&repo.join("src/lib.hez"), &format!("pub version() -> Int = {n}\n"));
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", &format!("v{n}")]);
    git(repo, &["rev-parse", "HEAD"])
}

fn hez(cache: &Path, argumentos: &[&str]) -> (bool, String) {
    hez_con(cache, argumentos, &[])
}

fn hez_con(cache: &Path, argumentos: &[&str], entorno: &[(&str, &str)]) -> (bool, String) {
    let salida = Command::new(env!("CARGO_BIN_EXE_hez"))
        .args(argumentos)
        .env("HEZ_CACHE", cache)
        .env("HEZ_IDIOMA", "en")
        .envs(entorno.iter().copied())
        .output()
        .unwrap();
    let mut texto = String::from_utf8_lossy(&salida.stdout).replace("\r\n", "\n");
    if !salida.status.success() {
        texto.push_str(&String::from_utf8_lossy(&salida.stderr));
    }
    (salida.status.success(), texto)
}

fn manifiesto_app(app: &Path, repo: &Path, extra: &str) {
    let url = repo.to_string_lossy().replace('\\', "/");
    escribir(
        &app.join("hez.toml"),
        &format!(
            "[package]\nname = \"app\"\n\n[dependencies]\ncolores = {{ git = \"{url}\"{extra} }}\nutil = {{ path = \"../util\" }}\n"
        ),
    );
}

#[test]
fn rutas_git_bloqueo_y_actualizacion() {
    if controlador::Herramientas::localizar().is_err() || Command::new("git").arg("--version").output().is_err() {
        eprintln!("clang o git no disponibles: se omite");
        return;
    }
    let raiz: PathBuf = std::env::temp_dir().join("hez-dependencias");
    let _ = std::fs::remove_dir_all(&raiz);
    let cache = raiz.join("cache");
    let repo = raiz.join("colores");
    let app = raiz.join("app");

    escribir(&raiz.join("base/hez.toml"), "[package]\nname = \"base\"\n");
    escribir(&raiz.join("base/src/lib.hez"), "pub greeting() -> Text = \"hello\"\n");
    escribir(
        &raiz.join("util/hez.toml"),
        "[package]\nname = \"util\"\n\n[dependencies]\nbase = { path = \"../base\" }\n",
    );
    escribir(&raiz.join("util/src/lib.hez"), "use base\n\npub phrase() -> Text = base.greeting()\n");

    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q"]);
    version_en(&repo, 1);
    git(&repo, &["tag", "v1"]);
    let segunda = version_en(&repo, 2);

    escribir(
        &app.join("src/main.hez"),
        "use colores\nuse util\n\nmain() {\n    print(colores.version(), util.phrase())\n}\n",
    );
    manifiesto_app(&app, &repo, "");
    let app_txt = app.to_string_lossy().to_string();

    assert_eq!(hez(&cache, &["run", &app_txt]), (true, "2 hello\n".into()));
    let bloqueo = std::fs::read_to_string(app.join("hez.lock")).unwrap();
    assert!(bloqueo.contains(&segunda), "{bloqueo}");
    assert!(!bloqueo.contains("base") && !bloqueo.contains("util"), "{bloqueo}");

    version_en(&repo, 3);
    assert_eq!(hez(&cache, &["run", &app_txt]), (true, "2 hello\n".into()));
    assert!(hez(&cache, &["update", &app_txt]).0);
    assert_eq!(hez(&cache, &["run", &app_txt]), (true, "3 hello\n".into()));

    let sin_red = Command::new(env!("CARGO_BIN_EXE_hez"))
        .args(["run", &app_txt])
        .env("HEZ_CACHE", &cache)
        .env("HEZ_SIN_DESCARGAS", "1")
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&sin_red.stdout).replace("\r\n", "\n"), "3 hello\n");
    manifiesto_app(&app, &repo, ", branch = \"otra\"");
    let (bien, texto) = hez_con(&cache, &["check", &app_txt], &[("HEZ_SIN_DESCARGAS", "1")]);
    assert!(!bien && texto.contains("HEZ_SIN_DESCARGAS"), "{texto}");

    manifiesto_app(&app, &repo, ", tag = \"v1\"");
    assert_eq!(hez(&cache, &["run", &app_txt]), (true, "1 hello\n".into()));

    manifiesto_app(&app, &repo, ", branch = \"no-existe\"");
    let (bien, texto) = hez(&cache, &["run", &app_txt]);
    assert!(!bien && texto.contains("no-existe"), "{texto}");

    for peligrosa in ["colores = { git = \"--upload-pack=touch x\" }", "colores = { git = \"ext::sh -c x\" }"] {
        escribir(&app.join("hez.toml"), &format!("[package]\nname = \"app\"\n\n[dependencies]\n{peligrosa}\n"));
        let (bien, texto) = hez(&cache, &["check", &app_txt]);
        assert!(!bien && texto.contains("not a valid git URL"), "{texto}");
    }
    manifiesto_app(&app, &repo, ", rev = \"--output=x\"");
    let (bien, texto) = hez(&cache, &["check", &app_txt]);
    assert!(!bien && texto.contains("not a valid git reference"), "{texto}");

    escribir(&app.join("hez.toml"), "[package]\nname = \"app\"\n\n[dependencies]\ncolores = { version = \"1.0\" }\n");
    let (bien, texto) = hez(&cache, &["check", &app_txt]);
    assert!(!bien && texto.contains("registry"), "{texto}");
}
