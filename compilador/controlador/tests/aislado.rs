//! Modo aislado: el código del usuario no puede tocar archivos, procesos ni código nativo, y el ejecutable
//! respeta los límites de memoria y de nombres de archivo.

use controlador::{OpcionesConstruccion, analizar_con, cargar_proyecto, construir};
use std::path::PathBuf;
use std::process::Command;

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("hez_aislado_{}_{nombre}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn codigos(nombre: &str, texto: &str, aislado: bool) -> Vec<&'static str> {
    let d = carpeta(nombre);
    let archivo = d.join("main.hez");
    std::fs::write(&archivo, texto).unwrap();
    let proyecto = cargar_proyecto(&archivo).unwrap();
    analizar_con(&proyecto, &[], None, aislado).diagnosticos.iter().map(|d| d.codigo).collect()
}

#[test]
fn rechaza_modulos_del_sistema() {
    for (i, m) in ["std.fs", "std.os", "std.window"].iter().enumerate() {
        let texto = format!("use {m}\n\nmain() {{\n    print(1)\n}}\n");
        assert!(codigos(&format!("m{i}"), &texto, true).contains(&"E0312"), "{m}");
        assert!(!codigos(&format!("n{i}"), &texto, false).contains(&"E0312"), "{m}");
    }
    let es = "#es\nusar std.archivos\n\nprincipal() {\n    escribir(1)\n}\n";
    assert!(codigos("es", es, true).contains(&"E0312"));
}

#[test]
fn rechaza_extern_y_unsafe() {
    let texto = "extern \"c\" {\n    abs(x: I32) -> I32\n}\n\nmain() {\n    unsafe { print(1) }\n}\n";
    let c = codigos("ext", texto, true);
    assert_eq!(c.iter().filter(|c| **c == "E0313").count(), 2, "{c:?}");
    assert!(!codigos("ext2", texto, false).contains(&"E0313"));
}

#[test]
fn permite_el_resto_de_la_biblioteca() {
    let texto = "use std.math\nuse std.random\nuse std.canvas\nuse std.time\n\nmain() {\n    var r = random.seeded(1)\n    print(math.sqrt(4.0), r.int!(1, 3) > 0, canvas.rgb(1, 2, 3))\n}\n";
    assert!(codigos("ok", texto, true).is_empty());
}

#[test]
fn limita_archivos_y_memoria() {
    let d = carpeta("ejecucion");
    let archivo = d.join("main.hez");
    std::fs::write(
        &archivo,
        "use std.canvas\n\nmain() {\n    var c = canvas.canvas(8, 8)\n    print(c.save_bmp(\"bien.bmp\").is_ok())\n    print(c.save_bmp(\"../mal.bmp\").is_ok())\n    if arguments().len() > 0 {\n        var xs: [Int] = []\n        loop { xs.push!(1) }\n    }\n}\n",
    )
    .unwrap();
    let proyecto = cargar_proyecto(&archivo).unwrap();
    let opciones = OpcionesConstruccion { optimizar: true, aislado: true, ..Default::default() };
    let (c, _) = construir(&proyecto, &opciones, false).map_err(|e| e.to_string()).unwrap();
    let salida = Command::new(&c.ejecutable).current_dir(&d).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&salida.stdout).replace('\r', ""), "true\nfalse\n");
    assert!(d.join("bien.bmp").exists());
    assert!(!d.parent().unwrap().join("mal.bmp").exists());
    let salida = Command::new(&c.ejecutable).arg("x").env("HEZ_LIMITE_MEMORIA", "32").current_dir(&d).output().unwrap();
    assert!(!salida.status.success());
    let _ = std::fs::remove_dir_all(&d);
}
