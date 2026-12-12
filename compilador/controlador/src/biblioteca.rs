/// Módulos de la biblioteca estándar incluidos en el compilador, con su ruta de módulo.
pub const MODULOS: &[(&str, &str)] = &[
    ("std.core", include_str!("../../../biblioteca/std/core.hez")),
    ("std.text", include_str!("../../../biblioteca/std/text.hez")),
    ("std.list", include_str!("../../../biblioteca/std/list.hez")),
    ("std.map", include_str!("../../../biblioteca/std/map.hez")),
    ("std.math", include_str!("../../../biblioteca/std/math.hez")),
    ("std.fs", include_str!("../../../biblioteca/std/fs.hez")),
    ("std.os", include_str!("../../../biblioteca/std/os.hez")),
    ("std.time", include_str!("../../../biblioteca/std/time.hez")),
    ("std.random", include_str!("../../../biblioteca/std/random.hez")),
    ("std.canvas", include_str!("../../../biblioteca/std/canvas.hez")),
    ("std.window", include_str!("../../../biblioteca/std/window.hez")),
];
