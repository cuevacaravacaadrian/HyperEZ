use crate::Generador;
use crate::emisor::Emisor;
use semantica::ir::FormaTipo;
use semantica::tipos::Tipo;

/// Genera una función auxiliar para un tipo: retener (`r`), soltar (`s`), sus versiones por puntero
/// (`R`, `S`), texto (`t`, `q` entre comillas, `Q` por puntero), igualdad (`e`, `E` por puntero),
/// copia única de una caja (`u`) y liberación del entorno de un cierre (`x`).
pub(crate) fn generar(g: &mut Generador<'_>, clase: char, t: &Tipo, nombre: &str) -> String {
    let ty = g.d.llvm(t);
    let mut e = Emisor::default();
    let cabecera = match clase {
        'r' | 's' => format!("define internal void {nombre}({ty} %v)"),
        'R' | 'S' | 'u' | 'x' => format!("define internal void {nombre}(ptr %p)"),
        't' | 'q' => format!("define internal ptr {nombre}({ty} %v)"),
        'Q' => format!("define internal ptr {nombre}(ptr %p)"),
        'e' => format!("define internal i1 {nombre}({ty} %a, {ty} %b)"),
        'h' => format!("define internal i64 {nombre}({ty} %v)"),
        'H' => format!("define internal i64 {nombre}(ptr %p)"),
        _ => format!("define internal i32 {nombre}(ptr %a, ptr %b)"),
    };
    match clase {
        'r' => {
            retener(g, &mut e, "%v", t);
            e.terminar("ret void");
        }
        's' => {
            soltar(g, &mut e, "%v", t);
            e.terminar("ret void");
        }
        'R' | 'S' => {
            let v = e.valor(format!("load {ty}, ptr %p"));
            let f = g.glue(clase.to_ascii_lowercase(), t);
            e.linea(format!("call void {f}({ty} {v})"));
            e.terminar("ret void");
        }
        'Q' => {
            let v = e.valor(format!("load {ty}, ptr %p"));
            let f = g.glue('q', t);
            let r = e.valor(format!("call ptr {f}({ty} {v})"));
            e.terminar(format!("ret ptr {r}"));
        }
        'E' => {
            let a = e.valor(format!("load {ty}, ptr %a"));
            let b = e.valor(format!("load {ty}, ptr %b"));
            let f = g.glue('e', t);
            let r = e.valor(format!("call i1 {f}({ty} {a}, {ty} {b})"));
            let z = e.valor(format!("zext i1 {r} to i32"));
            e.terminar(format!("ret i32 {z}"));
        }
        't' | 'q' => {
            let r = a_texto(g, &mut e, "%v", t, clase == 'q');
            e.terminar(format!("ret ptr {r}"));
        }
        'e' => {
            let r = igual(g, &mut e, "%a", "%b", t);
            e.terminar(format!("ret i1 {r}"));
        }
        'h' => {
            let r = hash(g, &mut e, "%v", t);
            e.terminar(format!("ret i64 {r}"));
        }
        'H' => {
            let v = e.valor(format!("load {ty}, ptr %p"));
            let r = hash_simple(g, &mut e, &v, t);
            e.terminar(format!("ret i64 {r}"));
        }
        'u' => {
            let celda = g.d.celda(t);
            let interior = g.d.interior(t);
            let caja = e.valor("load ptr, ptr %p");
            let unico = e.valor(format!("call i32 @hez_es_unico(ptr {caja})"));
            let es = e.valor(format!("icmp ne i32 {unico}, 0"));
            e.bifurcar(&es, "listo", "copiar");
            e.bloque("copiar");
            let tam = e.valor(format!("getelementptr {celda}, ptr null, i32 1"));
            let n = e.valor(format!("ptrtoint ptr {tam} to i64"));
            let nueva = e.valor(format!("call ptr @hez_reservar(i64 {n})"));
            e.linea(format!("store i64 1, ptr {nueva}"));
            let origen = e.valor(format!("getelementptr {celda}, ptr {caja}, i32 0, i32 1"));
            let valor = e.valor(format!("load {interior}, ptr {origen}"));
            retener_interior(g, &mut e, &valor, t);
            let destino = e.valor(format!("getelementptr {celda}, ptr {nueva}, i32 0, i32 1"));
            e.linea(format!("store {interior} {valor}, ptr {destino}"));
            e.linea(format!("store ptr {nueva}, ptr %p"));
            soltar(g, &mut e, &caja, t);
            e.saltar("listo");
            e.bloque("listo");
            e.terminar("ret void");
        }
        'x' => {
            let Tipo::Tupla(capturas) = t else { return String::new() };
            let mut partes = vec!["i64".to_string(), "ptr".to_string()];
            for c in capturas {
                partes.push(g.d.llvm(c));
            }
            let ety = format!("{{ {} }}", partes.join(", "));
            for (i, c) in capturas.iter().enumerate() {
                if g.d.trivial(c) {
                    continue;
                }
                let cty = g.d.llvm(c);
                let p = e.valor(format!("getelementptr {ety}, ptr %p, i32 0, i32 {}", i + 2));
                let v = e.valor(format!("load {cty}, ptr {p}"));
                soltar(g, &mut e, &v, c);
            }
            e.terminar("ret void");
        }
        _ => e.terminar("ret i32 0"),
    }
    e.ensamblar(&cabecera)
}

fn llamar_glue(g: &mut Generador<'_>, e: &mut Emisor, clase: char, v: &str, t: &Tipo) {
    if g.d.trivial(t) {
        return;
    }
    let ty = g.d.llvm(t);
    let f = g.glue(clase, t);
    e.linea(format!("call void {f}({ty} {v})"));
}

fn retener(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo) {
    match t {
        Tipo::Texto | Tipo::Lista(_) => e.linea(format!("call void @hez_retener(ptr {v})")),
        Tipo::Funcion(..) => {
            let env = e.valor(format!("extractvalue {{ ptr, ptr }} {v}, 1"));
            e.linea(format!("call void @hez_retener(ptr {env})"));
        }
        Tipo::Definido(..) if g.d.es_caja(t) => e.linea(format!("call void @hez_retener(ptr {v})")),
        _ => recorrer(g, e, v, t, 'r'),
    }
}

fn retener_interior(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo) {
    recorrer_interior(g, e, v, t, 'r');
}

fn soltar(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo) {
    match t {
        Tipo::Texto => e.linea(format!("call void @hez_texto_soltar(ptr {v})")),
        Tipo::Lista(_) => e.linea(format!("call void @hez_lista_soltar(ptr {v})")),
        Tipo::Funcion(..) => {
            let env = e.valor(format!("extractvalue {{ ptr, ptr }} {v}, 1"));
            e.linea(format!("call void @hez_entorno_soltar(ptr {env})"));
        }
        Tipo::Definido(..) if g.d.es_caja(t) => {
            let cero = e.valor(format!("call i32 @hez_soltar_cuenta(ptr {v})"));
            let es = e.valor(format!("icmp ne i32 {cero}, 0"));
            let libre = e.etiqueta("libre");
            let fin = e.etiqueta("fin");
            e.bifurcar(&es, &libre, &fin);
            e.bloque(&libre);
            let celda = g.d.celda(t);
            let interior = g.d.interior(t);
            let p = e.valor(format!("getelementptr {celda}, ptr {v}, i32 0, i32 1"));
            let x = e.valor(format!("load {interior}, ptr {p}"));
            recorrer_interior(g, e, &x, t, 's');
            e.linea(format!("call void @hez_liberar_memoria(ptr {v})"));
            e.saltar(&fin);
            e.bloque(&fin);
        }
        _ => recorrer(g, e, v, t, 's'),
    }
}

/// Aplica retener o soltar a cada componente no trivial de un valor compuesto.
fn recorrer(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo, clase: char) {
    let ty = g.d.llvm(t);
    match t {
        Tipo::Opcional(x) => {
            let etiqueta = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("hay");
            let fin = e.etiqueta("fin");
            e.bifurcar(&etiqueta, &si, &fin);
            e.bloque(&si);
            let interior = e.valor(format!("extractvalue {ty} {v}, 1"));
            llamar_glue(g, e, clase, &interior, x);
            e.saltar(&fin);
            e.bloque(&fin);
        }
        Tipo::Resultado(a, b) => {
            let etiqueta = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("bien");
            let no = e.etiqueta("mal");
            let fin = e.etiqueta("fin");
            e.bifurcar(&etiqueta, &si, &no);
            e.bloque(&si);
            let x = e.valor(format!("extractvalue {ty} {v}, 1"));
            llamar_glue(g, e, clase, &x, a);
            e.saltar(&fin);
            e.bloque(&no);
            let y = e.valor(format!("extractvalue {ty} {v}, 2"));
            llamar_glue(g, e, clase, &y, b);
            e.saltar(&fin);
            e.bloque(&fin);
        }
        Tipo::Tupla(v_tipos) => {
            for (i, x) in v_tipos.iter().enumerate() {
                if g.d.trivial(x) {
                    continue;
                }
                let c = e.valor(format!("extractvalue {ty} {v}, {i}"));
                llamar_glue(g, e, clase, &c, x);
            }
        }
        Tipo::Definido(..) => recorrer_interior(g, e, v, t, clase),
        _ => {}
    }
}

fn recorrer_interior(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo, clase: char) {
    let Tipo::Definido(id, args) = t else { return };
    let interior = g.d.interior(t);
    match g.p.tipo(*id).forma.clone() {
        FormaTipo::Registro(campos) => {
            for (i, c) in campos.iter().enumerate() {
                let ct = c.tipo.sustituir(args);
                if g.d.trivial(&ct) {
                    continue;
                }
                let x = e.valor(format!("extractvalue {interior} {v}, {i}"));
                llamar_glue(g, e, clase, &x, &ct);
            }
        }
        FormaTipo::Eleccion(variantes) => {
            let slot = e.reservar(&interior);
            e.linea(format!("store {interior} {v}, ptr {slot}"));
            let etiqueta_ptr = e.valor(format!("getelementptr {interior}, ptr {slot}, i32 0, i32 0"));
            let etiqueta = e.valor(format!("load i32, ptr {etiqueta_ptr}"));
            let carga = e.valor(format!("getelementptr {interior}, ptr {slot}, i32 0, i32 1"));
            let fin = e.etiqueta("fin");
            let mut casos = Vec::new();
            let mut cuerpos = Vec::new();
            for (i, var) in variantes.iter().enumerate() {
                let tipos: Vec<Tipo> = var.campos.iter().map(|c| c.tipo.sustituir(args)).collect();
                if tipos.iter().all(|x| g.d.trivial(x)) {
                    continue;
                }
                let et = e.etiqueta("variante");
                casos.push(format!("i32 {i}, label %{et}"));
                cuerpos.push((et, tipos, i));
            }
            e.terminar(format!("switch i32 {etiqueta}, label %{fin} [ {} ]", casos.join(" ")));
            for (et, tipos, i) in cuerpos {
                e.bloque(&et);
                let (vty, _) = g.d.variante(t, i as u32);
                for (k, x) in tipos.iter().enumerate() {
                    if g.d.trivial(x) {
                        continue;
                    }
                    let xty = g.d.llvm(x);
                    let p = e.valor(format!("getelementptr {vty}, ptr {carga}, i32 0, i32 {k}"));
                    let val = e.valor(format!("load {xty}, ptr {p}"));
                    llamar_glue(g, e, clase, &val, x);
                }
                e.saltar(&fin);
            }
            e.bloque(&fin);
        }
    }
}

fn agregar_texto(e: &mut Emisor, c: &str, texto: &str) {
    e.linea(format!("call void @hez_constructor_agregar(ptr {c}, ptr {texto})"));
}

fn agregar_soltando(e: &mut Emisor, c: &str, texto: &str) {
    agregar_texto(e, c, texto);
    e.linea(format!("call void @hez_texto_soltar(ptr {texto})"));
}

fn texto_de(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo, citar: bool) -> String {
    let ty = g.d.llvm(t);
    let f = g.glue(if citar { 'q' } else { 't' }, t);
    e.valor(format!("call ptr {f}({ty} {v})"))
}

/// Construye el texto que representa un valor: `print` y la interpolación usan esta forma.
fn a_texto(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo, citar: bool) -> String {
    let ty = g.d.llvm(t);
    if let Tipo::Definido(..) = t
        && let Some(f) = g.p.metodo(t, "to_text")
    {
        let fun = g.p.funcion(f);
        let mut deducidos = vec![None; fun.genericos.len()];
        if let Some(r) = &fun.receptor {
            r.deducir(t, &mut deducidos);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let destino = g.instancia(f, &args);
        return e.valor(format!("call ptr {destino}({ty} {v})"));
    }
    match t {
        Tipo::Entero(ent) => {
            let x = if ent.bits() == 64 {
                v.to_string()
            } else {
                let instr = if ent.con_signo() { "sext" } else { "zext" };
                e.valor(format!("{instr} {ty} {v} to i64"))
            };
            e.valor(format!("call ptr @hez_entero_a_texto(i64 {x}, i32 {})", i32::from(ent.con_signo())))
        }
        Tipo::Decimal(b) => {
            let x = if *b == 32 { e.valor(format!("fpext float {v} to double")) } else { v.to_string() };
            e.valor(format!("call ptr @hez_decimal_a_texto(double {x})"))
        }
        Tipo::Logico => {
            let x = e.valor(format!("zext i1 {v} to i32"));
            e.valor(format!("call ptr @hez_logico_a_texto(i32 {x})"))
        }
        Tipo::Caracter => {
            let s = e.valor(format!("call ptr @hez_caracter_a_texto(i32 {v})"));
            if citar {
                let c = e.valor("call ptr @hez_constructor_nuevo()");
                let q = g.texto("'");
                agregar_texto(e, &c, &q);
                agregar_soltando(e, &c, &s);
                agregar_texto(e, &c, &q);
                return e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"));
            }
            s
        }
        Tipo::Texto => {
            if citar {
                let c = e.valor("call ptr @hez_constructor_nuevo()");
                let q = g.texto("\"");
                agregar_texto(e, &c, &q);
                agregar_texto(e, &c, v);
                agregar_texto(e, &c, &q);
                return e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"));
            }
            e.linea(format!("call void @hez_retener(ptr {v})"));
            v.to_string()
        }
        Tipo::Lista(x) => {
            let f = g.glue('Q', x);
            e.valor(format!("call ptr @hez_lista_a_texto(ptr {v}, ptr {f})"))
        }
        Tipo::Unidad | Tipo::Nunca | Tipo::Error | Tipo::Parametro(..) => g.texto("()"),
        Tipo::Funcion(..) => g.texto("<function>"),
        Tipo::Puntero(_) => {
            let n = e.valor(format!("ptrtoint ptr {v} to i64"));
            e.valor(format!("call ptr @hez_entero_a_texto(i64 {n}, i32 0)"))
        }
        Tipo::Opcional(x) => {
            let slot = e.reservar("ptr");
            let etiqueta = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("hay");
            let no = e.etiqueta("nada");
            let fin = e.etiqueta("fin");
            e.bifurcar(&etiqueta, &si, &no);
            e.bloque(&si);
            let interior = e.valor(format!("extractvalue {ty} {v}, 1"));
            let s = texto_de(g, e, &interior, x, citar);
            e.linea(format!("store ptr {s}, ptr {slot}"));
            e.saltar(&fin);
            e.bloque(&no);
            let n = g.texto("none");
            e.linea(format!("store ptr {n}, ptr {slot}"));
            e.saltar(&fin);
            e.bloque(&fin);
            e.valor(format!("load ptr, ptr {slot}"))
        }
        Tipo::Resultado(a, b) => {
            let slot = e.reservar("ptr");
            let etiqueta = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("bien");
            let no = e.etiqueta("mal");
            let fin = e.etiqueta("fin");
            e.bifurcar(&etiqueta, &si, &no);
            for (et, campo, sub, prefijo) in [(&si, 1, a, "ok("), (&no, 2, b, "err(")] {
                e.bloque(et);
                let x = e.valor(format!("extractvalue {ty} {v}, {campo}"));
                let c = e.valor("call ptr @hez_constructor_nuevo()");
                let p = g.texto(prefijo);
                agregar_texto(e, &c, &p);
                let s = texto_de(g, e, &x, sub, true);
                agregar_soltando(e, &c, &s);
                let cierra = g.texto(")");
                agregar_texto(e, &c, &cierra);
                let r = e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"));
                e.linea(format!("store ptr {r}, ptr {slot}"));
                e.saltar(&fin);
            }
            e.bloque(&fin);
            e.valor(format!("load ptr, ptr {slot}"))
        }
        Tipo::Tupla(tipos) => {
            let c = e.valor("call ptr @hez_constructor_nuevo()");
            let abre = g.texto("(");
            agregar_texto(e, &c, &abre);
            for (i, x) in tipos.iter().enumerate() {
                if i > 0 {
                    let sep = g.texto(", ");
                    agregar_texto(e, &c, &sep);
                }
                let campo = e.valor(format!("extractvalue {ty} {v}, {i}"));
                let s = texto_de(g, e, &campo, x, true);
                agregar_soltando(e, &c, &s);
            }
            let cierra = g.texto(")");
            agregar_texto(e, &c, &cierra);
            e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"))
        }
        Tipo::Definido(id, args) => {
            let def = g.p.tipo(*id).clone();
            let interior = g.d.interior(t);
            let valor = if g.d.es_caja(t) {
                let celda = g.d.celda(t);
                let p = e.valor(format!("getelementptr {celda}, ptr {v}, i32 0, i32 1"));
                e.valor(format!("load {interior}, ptr {p}"))
            } else {
                v.to_string()
            };
            match &def.forma {
                FormaTipo::Registro(campos) => {
                    let c = e.valor("call ptr @hez_constructor_nuevo()");
                    let abre = g.texto(&format!("{}(", def.nombre));
                    agregar_texto(e, &c, &abre);
                    for (i, campo) in campos.iter().enumerate() {
                        let sep = g.texto(&format!("{}{}: ", if i > 0 { ", " } else { "" }, campo.nombre));
                        agregar_texto(e, &c, &sep);
                        let ct = campo.tipo.sustituir(args);
                        let x = e.valor(format!("extractvalue {interior} {valor}, {i}"));
                        let s = texto_de(g, e, &x, &ct, true);
                        agregar_soltando(e, &c, &s);
                    }
                    let cierra = g.texto(")");
                    agregar_texto(e, &c, &cierra);
                    e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"))
                }
                FormaTipo::Eleccion(variantes) => {
                    let slot_valor = e.reservar(&interior);
                    e.linea(format!("store {interior} {valor}, ptr {slot_valor}"));
                    let resultado = e.reservar("ptr");
                    let ep = e.valor(format!("getelementptr {interior}, ptr {slot_valor}, i32 0, i32 0"));
                    let etiqueta = e.valor(format!("load i32, ptr {ep}"));
                    let carga = e.valor(format!("getelementptr {interior}, ptr {slot_valor}, i32 0, i32 1"));
                    let fin = e.etiqueta("fin");
                    let mut casos = Vec::new();
                    let mut bloques = Vec::new();
                    for i in 0..variantes.len() {
                        let et = e.etiqueta("variante");
                        casos.push(format!("i32 {i}, label %{et}"));
                        bloques.push(et);
                    }
                    e.terminar(format!("switch i32 {etiqueta}, label %{fin} [ {} ]", casos.join(" ")));
                    for (i, var) in variantes.iter().enumerate() {
                        e.bloque(&bloques[i]);
                        let tipos: Vec<Tipo> = var.campos.iter().map(|c| c.tipo.sustituir(args)).collect();
                        if tipos.is_empty() {
                            let s = g.texto(&var.nombre);
                            e.linea(format!("store ptr {s}, ptr {resultado}"));
                            e.saltar(&fin);
                            continue;
                        }
                        let (vty, _) = g.d.variante(t, i as u32);
                        let c = e.valor("call ptr @hez_constructor_nuevo()");
                        let abre = g.texto(&format!("{}(", var.nombre));
                        agregar_texto(e, &c, &abre);
                        for (k, x) in tipos.iter().enumerate() {
                            if k > 0 {
                                let sep = g.texto(", ");
                                agregar_texto(e, &c, &sep);
                            }
                            let nombre_campo = &var.campos[k].nombre;
                            if !nombre_campo.chars().all(|ch| ch.is_ascii_digit()) {
                                let etq = g.texto(&format!("{nombre_campo}: "));
                                agregar_texto(e, &c, &etq);
                            }
                            let xty = g.d.llvm(x);
                            let p = e.valor(format!("getelementptr {vty}, ptr {carga}, i32 0, i32 {k}"));
                            let val = e.valor(format!("load {xty}, ptr {p}"));
                            let s = texto_de(g, e, &val, x, true);
                            agregar_soltando(e, &c, &s);
                        }
                        let cierra = g.texto(")");
                        agregar_texto(e, &c, &cierra);
                        let r = e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"));
                        e.linea(format!("store ptr {r}, ptr {resultado}"));
                        e.saltar(&fin);
                    }
                    e.bloque(&fin);
                    let vacio = g.texto("");
                    let r = e.valor(format!("load ptr, ptr {resultado}"));
                    let _ = vacio;
                    r
                }
            }
        }
    }
}

/// Compara dos valores del mismo tipo componente a componente.
fn igual(g: &mut Generador<'_>, e: &mut Emisor, a: &str, b: &str, t: &Tipo) -> String {
    let ty = g.d.llvm(t);
    if let Tipo::Definido(..) = t
        && let Some(f) = g.p.metodo(t, "equals")
    {
        let fun = g.p.funcion(f);
        let mut deducidos = vec![None; fun.genericos.len()];
        if let Some(r) = &fun.receptor {
            r.deducir(t, &mut deducidos);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let destino = g.instancia(f, &args);
        return e.valor(format!("call i1 {destino}({ty} {a}, {ty} {b})"));
    }
    let sub = |g: &mut Generador<'_>, e: &mut Emisor, x: &str, y: &str, t: &Tipo| -> String {
        match t {
            Tipo::Entero(_) | Tipo::Logico | Tipo::Caracter | Tipo::Puntero(_) => {
                let ty = g.d.llvm(t);
                e.valor(format!("icmp eq {ty} {x}, {y}"))
            }
            Tipo::Decimal(_) => {
                let ty = g.d.llvm(t);
                e.valor(format!("fcmp oeq {ty} {x}, {y}"))
            }
            Tipo::Texto => {
                let r = e.valor(format!("call i32 @hez_texto_igual(ptr {x}, ptr {y})"));
                e.valor(format!("icmp ne i32 {r}, 0"))
            }
            Tipo::Unidad | Tipo::Nunca => "true".to_string(),
            _ => {
                let ty = g.d.llvm(t);
                let f = g.glue('e', t);
                e.valor(format!("call i1 {f}({ty} {x}, {ty} {y})"))
            }
        }
    };
    match t {
        Tipo::Lista(x) => {
            let f = g.glue('E', x);
            let r = e.valor(format!("call i32 @hez_lista_igual(ptr {a}, ptr {b}, ptr {f})"));
            e.valor(format!("icmp ne i32 {r}, 0"))
        }
        Tipo::Opcional(x) => {
            let slot = e.reservar("i1");
            let ta = e.valor(format!("extractvalue {ty} {a}, 0"));
            let tb = e.valor(format!("extractvalue {ty} {b}, 0"));
            let mismas = e.valor(format!("icmp eq i1 {ta}, {tb}"));
            e.linea(format!("store i1 {mismas}, ptr {slot}"));
            let ambos = e.valor(format!("and i1 {mismas}, {ta}"));
            let comparar = e.etiqueta("comparar");
            let fin = e.etiqueta("fin");
            e.bifurcar(&ambos, &comparar, &fin);
            e.bloque(&comparar);
            let xa = e.valor(format!("extractvalue {ty} {a}, 1"));
            let xb = e.valor(format!("extractvalue {ty} {b}, 1"));
            let r = sub(g, e, &xa, &xb, x);
            e.linea(format!("store i1 {r}, ptr {slot}"));
            e.saltar(&fin);
            e.bloque(&fin);
            e.valor(format!("load i1, ptr {slot}"))
        }
        Tipo::Resultado(x, y) => {
            let slot = e.reservar("i1");
            let ta = e.valor(format!("extractvalue {ty} {a}, 0"));
            let tb = e.valor(format!("extractvalue {ty} {b}, 0"));
            let mismas = e.valor(format!("icmp eq i1 {ta}, {tb}"));
            e.linea(format!("store i1 false, ptr {slot}"));
            let comparar = e.etiqueta("comparar");
            let bien = e.etiqueta("bien");
            let mal = e.etiqueta("mal");
            let fin = e.etiqueta("fin");
            e.bifurcar(&mismas, &comparar, &fin);
            e.bloque(&comparar);
            e.bifurcar(&ta, &bien, &mal);
            for (et, campo, s) in [(&bien, 1, x), (&mal, 2, y)] {
                e.bloque(et);
                let xa = e.valor(format!("extractvalue {ty} {a}, {campo}"));
                let xb = e.valor(format!("extractvalue {ty} {b}, {campo}"));
                let r = sub(g, e, &xa, &xb, s);
                e.linea(format!("store i1 {r}, ptr {slot}"));
                e.saltar(&fin);
            }
            e.bloque(&fin);
            e.valor(format!("load i1, ptr {slot}"))
        }
        Tipo::Tupla(tipos) => {
            let mut acc = "true".to_string();
            for (i, x) in tipos.iter().enumerate() {
                let xa = e.valor(format!("extractvalue {ty} {a}, {i}"));
                let xb = e.valor(format!("extractvalue {ty} {b}, {i}"));
                let r = sub(g, e, &xa, &xb, x);
                acc = e.valor(format!("and i1 {acc}, {r}"));
            }
            acc
        }
        Tipo::Definido(id, args) => {
            let def = g.p.tipo(*id).clone();
            let interior = g.d.interior(t);
            let (va, vb) = if g.d.es_caja(t) {
                let celda = g.d.celda(t);
                let pa = e.valor(format!("getelementptr {celda}, ptr {a}, i32 0, i32 1"));
                let pb = e.valor(format!("getelementptr {celda}, ptr {b}, i32 0, i32 1"));
                (e.valor(format!("load {interior}, ptr {pa}")), e.valor(format!("load {interior}, ptr {pb}")))
            } else {
                (a.to_string(), b.to_string())
            };
            match &def.forma {
                FormaTipo::Registro(campos) => {
                    let mut acc = "true".to_string();
                    for (i, c) in campos.iter().enumerate() {
                        let ct = c.tipo.sustituir(args);
                        let xa = e.valor(format!("extractvalue {interior} {va}, {i}"));
                        let xb = e.valor(format!("extractvalue {interior} {vb}, {i}"));
                        let r = sub(g, e, &xa, &xb, &ct);
                        acc = e.valor(format!("and i1 {acc}, {r}"));
                    }
                    acc
                }
                FormaTipo::Eleccion(variantes) => {
                    let resultado = e.reservar("i1");
                    e.linea(format!("store i1 false, ptr {resultado}"));
                    let sa = e.reservar(&interior);
                    let sb = e.reservar(&interior);
                    e.linea(format!("store {interior} {va}, ptr {sa}"));
                    e.linea(format!("store {interior} {vb}, ptr {sb}"));
                    let pa = e.valor(format!("getelementptr {interior}, ptr {sa}, i32 0, i32 0"));
                    let pb = e.valor(format!("getelementptr {interior}, ptr {sb}, i32 0, i32 0"));
                    let ea = e.valor(format!("load i32, ptr {pa}"));
                    let eb = e.valor(format!("load i32, ptr {pb}"));
                    let mismas = e.valor(format!("icmp eq i32 {ea}, {eb}"));
                    let comparar = e.etiqueta("comparar");
                    let fin = e.etiqueta("fin");
                    e.bifurcar(&mismas, &comparar, &fin);
                    e.bloque(&comparar);
                    let ca = e.valor(format!("getelementptr {interior}, ptr {sa}, i32 0, i32 1"));
                    let cb = e.valor(format!("getelementptr {interior}, ptr {sb}, i32 0, i32 1"));
                    let mut casos = Vec::new();
                    let mut bloques = Vec::new();
                    for i in 0..variantes.len() {
                        let et = e.etiqueta("variante");
                        casos.push(format!("i32 {i}, label %{et}"));
                        bloques.push(et);
                    }
                    e.terminar(format!("switch i32 {ea}, label %{fin} [ {} ]", casos.join(" ")));
                    for (i, var) in variantes.iter().enumerate() {
                        e.bloque(&bloques[i]);
                        let tipos: Vec<Tipo> = var.campos.iter().map(|c| c.tipo.sustituir(args)).collect();
                        let (vty, _) = g.d.variante(t, i as u32);
                        let mut acc = "true".to_string();
                        for (k, x) in tipos.iter().enumerate() {
                            let xty = g.d.llvm(x);
                            let p1 = e.valor(format!("getelementptr {vty}, ptr {ca}, i32 0, i32 {k}"));
                            let p2 = e.valor(format!("getelementptr {vty}, ptr {cb}, i32 0, i32 {k}"));
                            let x1 = e.valor(format!("load {xty}, ptr {p1}"));
                            let x2 = e.valor(format!("load {xty}, ptr {p2}"));
                            let r = sub(g, e, &x1, &x2, x);
                            acc = e.valor(format!("and i1 {acc}, {r}"));
                        }
                        e.linea(format!("store i1 {acc}, ptr {resultado}"));
                        e.saltar(&fin);
                    }
                    e.bloque(&fin);
                    e.valor(format!("load i1, ptr {resultado}"))
                }
            }
        }
        otro => sub(g, e, a, b, otro),
    }
}

fn hash_simple(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo) -> String {
    match t {
        Tipo::Entero(k) => {
            let ty = g.d.llvm(t);
            let x = if ty == "i64" {
                v.to_string()
            } else if k.con_signo() {
                e.valor(format!("sext {ty} {v} to i64"))
            } else {
                e.valor(format!("zext {ty} {v} to i64"))
            };
            e.valor(format!("call i64 @hez_hash_mezclar(i64 {x})"))
        }
        Tipo::Logico => {
            let x = e.valor(format!("zext i1 {v} to i64"));
            e.valor(format!("call i64 @hez_hash_mezclar(i64 {x})"))
        }
        Tipo::Caracter => {
            let x = e.valor(format!("zext i32 {v} to i64"));
            e.valor(format!("call i64 @hez_hash_mezclar(i64 {x})"))
        }
        Tipo::Decimal(_) => {
            let ty = g.d.llvm(t);
            let d = if ty == "double" { v.to_string() } else { e.valor(format!("fpext {ty} {v} to double")) };
            let cero = e.valor(format!("fadd double {d}, 0.0"));
            let x = e.valor(format!("bitcast double {cero} to i64"));
            e.valor(format!("call i64 @hez_hash_mezclar(i64 {x})"))
        }
        Tipo::Puntero(_) => {
            let x = e.valor(format!("ptrtoint ptr {v} to i64"));
            e.valor(format!("call i64 @hez_hash_mezclar(i64 {x})"))
        }
        Tipo::Texto => e.valor(format!("call i64 @hez_texto_hash(ptr {v})")),
        Tipo::Unidad | Tipo::Nunca | Tipo::Funcion(..) => "0".to_string(),
        _ => {
            let ty = g.d.llvm(t);
            let f = g.glue('h', t);
            e.valor(format!("call i64 {f}({ty} {v})"))
        }
    }
}

fn combinar(e: &mut Emisor, acc: &str, x: &str) -> String {
    e.valor(format!("call i64 @hez_hash_combinar(i64 {acc}, i64 {x})"))
}

/// Calcula el hash estructural de un valor (o llama al método `hash` del tipo si existe).
pub(crate) fn hash(g: &mut Generador<'_>, e: &mut Emisor, v: &str, t: &Tipo) -> String {
    let ty = g.d.llvm(t);
    if let Tipo::Definido(..) = t
        && let Some(f) = g.p.metodo(t, "hash")
    {
        let fun = g.p.funcion(f);
        let mut deducidos = vec![None; fun.genericos.len()];
        if let Some(r) = &fun.receptor {
            r.deducir(t, &mut deducidos);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let destino = g.instancia(f, &args);
        return e.valor(format!("call i64 {destino}({ty} {v})"));
    }
    match t {
        Tipo::Lista(x) => {
            let f = g.glue('H', x);
            e.valor(format!("call i64 @hez_lista_hash(ptr {v}, ptr {f})"))
        }
        Tipo::Opcional(x) => {
            let slot = e.reservar("i64");
            e.linea(format!("store i64 0, ptr {slot}"));
            let tag = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("hay");
            let fin = e.etiqueta("fin");
            e.bifurcar(&tag, &si, &fin);
            e.bloque(&si);
            let x0 = e.valor(format!("extractvalue {ty} {v}, 1"));
            let h = hash_simple(g, e, &x0, x);
            let r = combinar(e, "1", &h);
            e.linea(format!("store i64 {r}, ptr {slot}"));
            e.saltar(&fin);
            e.bloque(&fin);
            e.valor(format!("load i64, ptr {slot}"))
        }
        Tipo::Resultado(a, b) => {
            let slot = e.reservar("i64");
            let tag = e.valor(format!("extractvalue {ty} {v}, 0"));
            let si = e.etiqueta("bien");
            let no = e.etiqueta("mal");
            let fin = e.etiqueta("fin");
            e.bifurcar(&tag, &si, &no);
            for (et, campo, sub, semilla) in [(&si, 1, a, "1"), (&no, 2, b, "2")] {
                e.bloque(et);
                let x = e.valor(format!("extractvalue {ty} {v}, {campo}"));
                let h = hash_simple(g, e, &x, sub);
                let r = combinar(e, semilla, &h);
                e.linea(format!("store i64 {r}, ptr {slot}"));
                e.saltar(&fin);
            }
            e.bloque(&fin);
            e.valor(format!("load i64, ptr {slot}"))
        }
        Tipo::Tupla(tipos) => {
            let mut acc = "7".to_string();
            for (i, x) in tipos.iter().enumerate() {
                let xi = e.valor(format!("extractvalue {ty} {v}, {i}"));
                let h = hash_simple(g, e, &xi, x);
                acc = combinar(e, &acc, &h);
            }
            acc
        }
        Tipo::Definido(id, args) => {
            let def = g.p.tipo(*id).clone();
            let interior = g.d.interior(t);
            let vi = if g.d.es_caja(t) {
                let celda = g.d.celda(t);
                let p = e.valor(format!("getelementptr {celda}, ptr {v}, i32 0, i32 1"));
                e.valor(format!("load {interior}, ptr {p}"))
            } else {
                v.to_string()
            };
            match &def.forma {
                FormaTipo::Registro(campos) => {
                    let mut acc = "11".to_string();
                    for (i, c) in campos.iter().enumerate() {
                        let ct = c.tipo.sustituir(args);
                        let x = e.valor(format!("extractvalue {interior} {vi}, {i}"));
                        let h = hash_simple(g, e, &x, &ct);
                        acc = combinar(e, &acc, &h);
                    }
                    acc
                }
                FormaTipo::Eleccion(variantes) => {
                    let resultado = e.reservar("i64");
                    let s = e.reservar(&interior);
                    e.linea(format!("store {interior} {vi}, ptr {s}"));
                    let pe = e.valor(format!("getelementptr {interior}, ptr {s}, i32 0, i32 0"));
                    let etiqueta = e.valor(format!("load i32, ptr {pe}"));
                    let et64 = e.valor(format!("zext i32 {etiqueta} to i64"));
                    let base = e.valor(format!("call i64 @hez_hash_mezclar(i64 {et64})"));
                    e.linea(format!("store i64 {base}, ptr {resultado}"));
                    let carga = e.valor(format!("getelementptr {interior}, ptr {s}, i32 0, i32 1"));
                    let fin = e.etiqueta("fin");
                    let mut casos = Vec::new();
                    let mut bloques = Vec::new();
                    for i in 0..variantes.len() {
                        let et = e.etiqueta("variante");
                        casos.push(format!("i32 {i}, label %{et}"));
                        bloques.push(et);
                    }
                    e.terminar(format!("switch i32 {etiqueta}, label %{fin} [ {} ]", casos.join(" ")));
                    for (i, var) in variantes.iter().enumerate() {
                        e.bloque(&bloques[i]);
                        let tipos: Vec<Tipo> = var.campos.iter().map(|c| c.tipo.sustituir(args)).collect();
                        let (vty, _) = g.d.variante(t, i as u32);
                        let mut acc = base.clone();
                        for (k, x) in tipos.iter().enumerate() {
                            let xty = g.d.llvm(x);
                            let p = e.valor(format!("getelementptr {vty}, ptr {carga}, i32 0, i32 {k}"));
                            let xv = e.valor(format!("load {xty}, ptr {p}"));
                            let h = hash_simple(g, e, &xv, x);
                            acc = combinar(e, &acc, &h);
                        }
                        e.linea(format!("store i64 {acc}, ptr {resultado}"));
                        e.saltar(&fin);
                    }
                    e.bloque(&fin);
                    e.valor(format!("load i64, ptr {resultado}"))
                }
            }
        }
        otro => hash_simple(g, e, v, otro),
    }
}
