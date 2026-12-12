use crate::Estado;
use crate::protocolo::{desplazamiento, rango, ruta_a_uri};
use controlador::Analisis;
use fuente::{IdArchivo, Tramo};
use idiomas::Idioma;
use semantica::Programa;
use semantica::ir::{FormaTipo, IdFuncion, Referencia, Referido};
use semantica::tipos::{Mostrar, Tipo};
use serde_json::{Value, json};
use sintaxis::{ClaseElemento, CuerpoTipo};
use std::collections::HashSet;
use std::path::Path;

fn mostrar(p: &Programa, t: &Tipo) -> String {
    Mostrar { tipo: t, nombres: p }.to_string()
}

fn archivo_de(a: &Analisis, ruta: &Path) -> Option<IdArchivo> {
    a.fuentes.buscar(ruta)
}

fn texto_de(estado: &Estado, ruta: &Path) -> Option<String> {
    estado.abiertos.get(ruta).cloned().or_else(|| std::fs::read_to_string(ruta).ok())
}

fn idioma_archivo(a: &Analisis, id: IdArchivo) -> &'static Idioma {
    a.modulos.iter().position(|(_, i)| *i == id).map(|k| a.arboles[k].idioma).unwrap_or_else(idiomas::ingles)
}

fn referencia_en(a: &Analisis, id: IdArchivo, pos: u32) -> Option<&Referencia> {
    a.programa
        .referencias
        .iter()
        .filter(|r| r.uso.archivo == id && r.uso.inicio <= pos && pos <= r.uso.fin)
        .min_by_key(|r| r.uso.fin - r.uso.inicio)
}

/// Firma legible de una función: `Tipo.nombre[T](a: Int, var b: Text) -> R`.
pub fn firma_funcion(p: &Programa, f: IdFuncion, idioma: &Idioma) -> String {
    let fun = p.funcion(f);
    let mut s = String::new();
    if let Some(r) = &fun.receptor {
        s.push_str(&mostrar(p, r));
        s.push('.');
    }
    s.push_str(idioma.alias_de(&fun.nombre).unwrap_or(&fun.nombre));
    if fun.muta {
        s.push('!');
    }
    let propios: Vec<&String> = fun
        .genericos
        .iter()
        .map(|g| &g.0)
        .skip(if fun.receptor.is_some() { generic_receptor(fun) } else { 0 })
        .collect();
    if !propios.is_empty() {
        s.push('[');
        s.push_str(&propios.iter().map(|g| g.as_str()).collect::<Vec<_>>().join(", "));
        s.push(']');
    }
    s.push('(');
    let params: Vec<String> = fun
        .parametros
        .iter()
        .filter(|l| fun.locales[l.0 as usize].nombre != "self")
        .map(|l| {
            let local = &fun.locales[l.0 as usize];
            let var = if local.referencia { "var " } else { "" };
            format!("{var}{}: {}", local.nombre, mostrar(p, &local.tipo))
        })
        .collect();
    s.push_str(&params.join(", "));
    if fun.externo.as_ref().is_some_and(|e| e.variadica) {
        s.push_str(", ...");
    }
    s.push(')');
    if fun.retorno != Tipo::Unidad {
        s.push_str(" -> ");
        s.push_str(&mostrar(p, &fun.retorno));
    }
    s
}

fn generic_receptor(fun: &semantica::ir::Funcion) -> usize {
    match &fun.receptor {
        Some(Tipo::Definido(_, args)) => args.len(),
        Some(Tipo::Lista(_) | Tipo::Opcional(_) | Tipo::Puntero(_)) => 1,
        _ => 0,
    }
}

fn describir_tipo(p: &Programa, id: semantica::tipos::IdTipo) -> String {
    let def = p.tipo(id);
    let genericos = if def.genericos.is_empty() { String::new() } else { format!("[{}]", def.genericos.join(", ")) };
    let cuerpo = match &def.forma {
        FormaTipo::Registro(c) => {
            let campos: Vec<String> = c.iter().map(|c| format!("    {}: {}", c.nombre, mostrar(p, &c.tipo))).collect();
            campos.join("\n")
        }
        FormaTipo::Eleccion(v) => {
            let variantes: Vec<String> = v
                .iter()
                .map(|v| {
                    if v.campos.is_empty() {
                        format!("    | {}", v.nombre)
                    } else {
                        let c: Vec<String> =
                            v.campos.iter().map(|c| format!("{}: {}", c.nombre, mostrar(p, &c.tipo))).collect();
                        format!("    | {}({})", v.nombre, c.join(", "))
                    }
                })
                .collect();
            variantes.join("\n")
        }
    };
    format!("{}{genericos} {{\n{cuerpo}\n}}", def.nombre)
}

fn contenido(a: &Analisis, r: &Referencia, idioma: &Idioma) -> String {
    let p = &a.programa;
    let (codigo, doc) = match &r.referido {
        Referido::Local { nombre, mutable } => {
            (format!("{}{nombre}: {}", if *mutable { "var " } else { "" }, mostrar(p, &r.tipo)), None)
        }
        Referido::Global(g) => {
            let gl = &p.globales[g.0 as usize];
            (format!("{}: {}", gl.nombre, mostrar(p, &gl.tipo)), None)
        }
        Referido::Funcion(f) => (firma_funcion(p, *f, idioma), p.funcion(*f).documentacion.clone()),
        Referido::Tipo(id) => (describir_tipo(p, *id), p.tipo(*id).documentacion.clone()),
        Referido::Interfaz(i) => (p.interfaces[i.0 as usize].nombre.clone(), None),
        Referido::Campo { nombre } => (format!("{nombre}: {}", mostrar(p, &r.tipo)), None),
        Referido::Modulo(m) => (format!("use {m}"), None),
    };
    let mut s = format!("```hez\n{codigo}\n```");
    if let Some(d) = doc {
        s.push_str("\n\n");
        s.push_str(&d);
    }
    s
}

pub fn informacion(estado: &Estado, ruta: &Path, posicion: &Value) -> Option<Value> {
    let (_, a) = estado.analizar(ruta)?;
    let id = archivo_de(&a, ruta)?;
    let archivo = a.fuentes.archivo(id);
    let pos = desplazamiento(archivo, posicion);
    let idioma = idioma_archivo(&a, id);
    if let Some(r) = referencia_en(&a, id, pos) {
        return Some(json!({
            "contents": { "kind": "markdown", "value": contenido(&a, r, idioma) },
            "range": rango(archivo, r.uso),
        }));
    }
    let (tramo, tipo) = a
        .programa
        .tipos_expresion
        .iter()
        .filter(|(t, _)| t.archivo == id && t.inicio <= pos && pos < t.fin)
        .min_by_key(|(t, _)| t.fin - t.inicio)?;
    Some(json!({
        "contents": { "kind": "markdown", "value": format!("```hez\n{}\n```", mostrar(&a.programa, tipo)) },
        "range": rango(archivo, *tramo),
    }))
}

pub fn definicion(estado: &Estado, ruta: &Path, posicion: &Value) -> Option<Value> {
    let (_, a) = estado.analizar(ruta)?;
    let id = archivo_de(&a, ruta)?;
    let archivo = a.fuentes.archivo(id);
    let pos = desplazamiento(archivo, posicion);
    let destino = referencia_en(&a, id, pos)?.definicion?;
    let da = a.fuentes.archivo(destino.archivo);
    let ruta_destino = estado.ruta_archivo(&da.ruta, &da.texto);
    Some(json!({ "uri": ruta_a_uri(&ruta_destino), "range": rango(da, destino) }))
}

fn es_ident(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

struct Elemento {
    etiqueta: String,
    clase: u32,
    detalle: String,
}

fn agregar(lista: &mut Vec<Elemento>, vistos: &mut HashSet<String>, etiqueta: &str, clase: u32, detalle: String) {
    if etiqueta.is_empty() || etiqueta.starts_with("c_") || !vistos.insert(etiqueta.to_string()) {
        return;
    }
    lista.push(Elemento { etiqueta: etiqueta.to_string(), clase, detalle });
}

fn agregar_nombre(
    lista: &mut Vec<Elemento>,
    vistos: &mut HashSet<String>,
    idioma: &Idioma,
    canonico: &str,
    clase: u32,
    detalle: String,
) {
    if let Some(alias) = idioma.alias_de(canonico) {
        agregar(lista, vistos, alias, clase, detalle.clone());
    }
    agregar(lista, vistos, canonico, clase, detalle);
}

fn miembros(a: &Analisis, tipo: &Tipo, idioma: &Idioma, lista: &mut Vec<Elemento>, vistos: &mut HashSet<String>) {
    let p = &a.programa;
    if let Tipo::Definido(id, args) = tipo {
        for (n, t) in p.campos_de(*id, args) {
            agregar_nombre(lista, vistos, idioma, &n, 5, mostrar(p, &t));
        }
    }
    if let Tipo::Tupla(ts) = tipo {
        for (i, t) in ts.iter().enumerate() {
            agregar(lista, vistos, &i.to_string(), 5, mostrar(p, t));
        }
    }
    if let Some(clave) = semantica::ClaveTipo::de(tipo)
        && let Some(metodos) = p.metodos.get(&clave)
    {
        let mut nombres: Vec<(&String, &IdFuncion)> = metodos.iter().collect();
        nombres.sort();
        for (n, f) in nombres {
            if !p.funcion(*f).publica && p.funcion(*f).modulo.starts_with("std.") {
                continue;
            }
            agregar_nombre(lista, vistos, idioma, n, 2, firma_funcion(p, *f, idioma));
        }
    }
    for (n, muta, params, ret) in semantica::metodos_nativos(tipo) {
        let ps: Vec<String> = params.iter().map(|t| mostrar(p, t)).collect();
        let detalle = format!("{n}{}({}) -> {}", if muta { "!" } else { "" }, ps.join(", "), mostrar(p, &ret));
        agregar_nombre(lista, vistos, idioma, n, 2, detalle);
    }
}

fn elementos_publicos(arbol: &sintaxis::Analisis, solo_publicos: bool) -> Vec<(String, u32)> {
    let mut v = Vec::new();
    for el in &arbol.modulo.elementos {
        if solo_publicos && !el.publico {
            continue;
        }
        match &el.clase {
            ClaseElemento::Funcion(f) if f.receptor.is_none() => v.push((f.nombre.texto.clone(), 3)),
            ClaseElemento::Tipo(t) => {
                let clase = match t.cuerpo {
                    CuerpoTipo::Registro(_) => 22,
                    CuerpoTipo::Eleccion(_) => 13,
                    CuerpoTipo::Interfaz(_) => 8,
                };
                v.push((t.nombre.texto.clone(), clase));
            }
            ClaseElemento::Constante(c) => v.push((c.nombre.texto.clone(), 21)),
            _ => {}
        }
    }
    v
}

fn modulo_importado(a: &Analisis, k: usize, nombre: &str) -> Option<usize> {
    let idioma = a.arboles[k].idioma;
    for el in &a.arboles[k].modulo.elementos {
        let ClaseElemento::Uso(u) = &el.clase else { continue };
        if u.seleccion.is_some() {
            continue;
        }
        let local = u.alias.as_ref().or(u.ruta.last()).map(|n| n.texto.as_str()).unwrap_or("");
        if local != nombre {
            continue;
        }
        let ruta: Vec<String> =
            u.ruta.iter().map(|n| idioma.canonico(&n.texto).unwrap_or(&n.texto).to_string()).collect();
        let ruta = ruta.join(".");
        return a.modulos.iter().position(|(m, _)| *m == ruta);
    }
    None
}

fn respuesta(lista: Vec<Elemento>) -> Value {
    let items: Vec<Value> =
        lista.into_iter().map(|e| json!({ "label": e.etiqueta, "kind": e.clase, "detail": e.detalle })).collect();
    json!({ "isIncomplete": false, "items": items })
}

pub fn completar(estado: &Estado, ruta: &Path, posicion: &Value) -> Option<Value> {
    let texto = texto_de(estado, ruta)?;
    let archivo = fuente::Archivo::nuevo(ruta.to_path_buf(), texto.clone());
    let pos = desplazamiento(&archivo, posicion) as usize;
    let antes = &texto[..pos.min(texto.len())];
    let inicio_prefijo =
        antes.char_indices().rev().take_while(|(_, c)| es_ident(*c)).last().map(|(i, _)| i).unwrap_or(pos);
    let punto = antes[..inicio_prefijo].trim_end_matches([' ', '\t']).ends_with('.')
        && !antes[..inicio_prefijo].trim_end_matches([' ', '\t']).ends_with("..");
    let mut lista = Vec::new();
    let mut vistos = HashSet::new();
    if punto {
        let pos_punto = antes[..inicio_prefijo].trim_end_matches([' ', '\t']).len() - 1;
        let mut modificado = texto[..pos_punto].to_string();
        modificado.push_str(&texto[pos..]);
        let mut abiertos = estado.textos();
        abiertos.retain(|(r, _)| r != ruta);
        abiertos.push((ruta.to_path_buf(), modificado));
        let proyecto = estado.proyecto_de(ruta)?;
        let a = controlador::analizar(&proyecto, &abiertos, None);
        let id = archivo_de(&a, ruta)?;
        let idioma = idioma_archivo(&a, id);
        let k = a.modulos.iter().position(|(_, i)| *i == id)?;
        let base = texto[..pos_punto].chars().rev().take_while(|c| es_ident(*c)).collect::<String>();
        let base: String = base.chars().rev().collect();
        if let Some(m) = modulo_importado(&a, k, &base) {
            for (n, clase) in elementos_publicos(&a.arboles[m], true) {
                agregar_nombre(&mut lista, &mut vistos, idioma, &n, clase, a.modulos[m].0.clone());
            }
            return Some(respuesta(lista));
        }
        let tipo = a
            .programa
            .tipos_expresion
            .iter()
            .filter(|(t, _)| t.archivo == id && t.fin as usize == pos_punto)
            .max_by_key(|(t, _)| t.fin - t.inicio)
            .map(|(_, t)| t.clone());
        if let Some(t) = tipo {
            miembros(&a, &t, idioma, &mut lista, &mut vistos);
        } else if let Some(r) =
            a.programa.referencias.iter().find(|r| r.uso.archivo == id && r.uso.fin as usize == pos_punto)
            && let Referido::Tipo(tid) = r.referido
            && let FormaTipo::Eleccion(vs) = &a.programa.tipo(tid).forma
        {
            for v in vs {
                agregar_nombre(&mut lista, &mut vistos, idioma, &v.nombre, 20, a.programa.tipo(tid).nombre.clone());
            }
        }
        return Some(respuesta(lista));
    }
    let (_, a) = estado.analizar(ruta)?;
    let id = archivo_de(&a, ruta)?;
    let idioma = idioma_archivo(&a, id);
    let k = a.modulos.iter().position(|(_, i)| *i == id)?;
    let funcion_actual = a.arboles[k]
        .modulo
        .elementos
        .iter()
        .find(|e| e.tramo.inicio as usize <= pos && pos <= e.tramo.fin as usize)
        .map(|e| e.tramo);
    if let Some(f) = funcion_actual {
        for r in &a.programa.referencias {
            if let Referido::Local { nombre, .. } = &r.referido
                && r.uso.archivo == id
                && r.definicion == Some(r.uso)
                && r.uso.inicio >= f.inicio
                && (r.uso.fin as usize) <= pos
                && nombre != "self"
            {
                agregar(&mut lista, &mut vistos, nombre, 6, mostrar(&a.programa, &r.tipo));
            }
        }
    }
    for (n, clase) in elementos_publicos(&a.arboles[k], false) {
        agregar(&mut lista, &mut vistos, &n, clase, String::new());
    }
    for el in &a.arboles[k].modulo.elementos {
        if let ClaseElemento::Uso(u) = &el.clase {
            match &u.seleccion {
                Some(sel) => {
                    for (n, alias) in sel {
                        agregar(&mut lista, &mut vistos, &alias.as_ref().unwrap_or(n).texto, 3, String::new());
                    }
                }
                None => {
                    if let Some(n) = u.alias.as_ref().or(u.ruta.last()) {
                        agregar(&mut lista, &mut vistos, &n.texto, 9, String::new());
                    }
                }
            }
        }
    }
    for (m, idm) in &a.modulos {
        if semantica::PRELUDIO.contains(&m.as_str())
            && let Some(km) = a.modulos.iter().position(|(_, i)| i == idm)
        {
            for (n, clase) in elementos_publicos(&a.arboles[km], true) {
                agregar_nombre(&mut lista, &mut vistos, idioma, &n, clase, m.clone());
            }
        }
    }
    for (n, _) in semantica::GLOBALES {
        agregar_nombre(&mut lista, &mut vistos, idioma, n, 3, String::new());
    }
    for (alias, canonico) in idioma.alias() {
        if matches!(canonico, "Text" | "Int" | "F64" | "Bool" | "Char" | "List" | "Option" | "Map") {
            agregar(&mut lista, &mut vistos, alias, 7, canonico.to_string());
        }
    }
    for t in [
        "Int", "I8", "I16", "I32", "I64", "U8", "U16", "U32", "U64", "F32", "F64", "Bool", "Char", "Text", "List",
        "Option", "Ptr",
    ] {
        agregar(&mut lista, &mut vistos, t, 7, String::new());
    }
    for (texto_palabra, _) in idioma.palabras() {
        agregar(&mut lista, &mut vistos, texto_palabra, 14, String::new());
    }
    Some(respuesta(lista))
}

fn llamada_abierta(texto: &str, pos: usize) -> Option<(usize, usize)> {
    let bytes = texto.as_bytes();
    let mut profundidad = 0i32;
    let mut comas = 0;
    let mut i = pos.min(bytes.len());
    while i > 0 {
        i -= 1;
        match bytes[i] {
            b')' | b']' | b'}' => profundidad += 1,
            b'(' if profundidad == 0 => return Some((i, comas)),
            b'(' | b'[' | b'{' => {
                if profundidad == 0 {
                    return None;
                }
                profundidad -= 1;
            }
            b',' if profundidad == 0 => comas += 1,
            b'\n' if profundidad == 0 && i + 1 < pos && texto[i + 1..pos].trim().is_empty() => {}
            _ => {}
        }
    }
    None
}

pub fn firma(estado: &Estado, ruta: &Path, posicion: &Value) -> Option<Value> {
    let texto = texto_de(estado, ruta)?;
    let archivo = fuente::Archivo::nuevo(ruta.to_path_buf(), texto.clone());
    let pos = desplazamiento(&archivo, posicion) as usize;
    let (parentesis, activo) = llamada_abierta(&texto, pos)?;
    let antes = texto[..parentesis].trim_end_matches('!');
    let fin_nombre = antes.len();
    let inicio_nombre = antes.char_indices().rev().take_while(|(_, c)| es_ident(*c)).last().map(|(i, _)| i)?;
    let buscar = |a: &Analisis| -> Option<(String, Option<String>, Vec<String>)> {
        let id = archivo_de(a, ruta)?;
        let idioma = idioma_archivo(a, id);
        let r = a.programa.referencias.iter().find(|r| {
            r.uso.archivo == id && r.uso.inicio as usize == inicio_nombre && r.uso.fin as usize == fin_nombre
        })?;
        let f = match r.referido {
            Referido::Funcion(f) => f,
            Referido::Tipo(tid) => {
                let def = a.programa.tipo(tid);
                let FormaTipo::Registro(campos) = &def.forma else { return None };
                let params: Vec<String> =
                    campos.iter().map(|c| format!("{}: {}", c.nombre, mostrar(&a.programa, &c.tipo))).collect();
                return Some((format!("{}({})", def.nombre, params.join(", ")), def.documentacion.clone(), params));
            }
            _ => return None,
        };
        let fun = a.programa.funcion(f);
        let params: Vec<String> = fun
            .parametros
            .iter()
            .filter(|l| fun.locales[l.0 as usize].nombre != "self")
            .map(|l| {
                let local = &fun.locales[l.0 as usize];
                format!("{}: {}", local.nombre, mostrar(&a.programa, &local.tipo))
            })
            .collect();
        Some((firma_funcion(&a.programa, f, idioma), fun.documentacion.clone(), params))
    };
    let resultado = estado.analizar(ruta).and_then(|(_, a)| buscar(&a)).or_else(|| {
        let fin_linea = texto[parentesis..].find('\n').map(|n| parentesis + n).unwrap_or(texto.len());
        let mut modificado = texto[..parentesis].to_string();
        modificado.push_str("()");
        modificado.push_str(&texto[fin_linea..]);
        let mut abiertos = estado.textos();
        abiertos.retain(|(r, _)| r != ruta);
        abiertos.push((ruta.to_path_buf(), modificado));
        let proyecto = estado.proyecto_de(ruta)?;
        let a = controlador::analizar(&proyecto, &abiertos, None);
        buscar(&a)
    });
    let (etiqueta, doc, params) = resultado?;
    let parametros: Vec<Value> = params.iter().map(|p| json!({ "label": p })).collect();
    let mut firma = json!({ "label": etiqueta, "parameters": parametros });
    if let Some(d) = doc {
        firma["documentation"] = json!({ "kind": "markdown", "value": d });
    }
    Some(json!({ "signatures": [firma], "activeSignature": 0, "activeParameter": activo }))
}

pub fn simbolos(estado: &Estado, ruta: &Path) -> Option<Value> {
    let texto = texto_de(estado, ruta)?;
    let archivo = fuente::Archivo::nuevo(ruta.to_path_buf(), texto.clone());
    let analisis = sintaxis::analizar_archivo(&texto, IdArchivo(0), idiomas::ingles());
    let mut v = Vec::new();
    let simbolo = |nombre: String, clase: u32, tramo: Tramo, nombre_tramo: Tramo, hijos: Vec<Value>| {
        json!({
            "name": nombre,
            "kind": clase,
            "range": rango(&archivo, tramo),
            "selectionRange": rango(&archivo, nombre_tramo),
            "children": hijos,
        })
    };
    for el in &analisis.modulo.elementos {
        match &el.clase {
            ClaseElemento::Funcion(f) => {
                let nombre = match &f.receptor {
                    Some(r) => format!("{}.{}", r.tipo.texto, f.nombre.texto),
                    None => f.nombre.texto.clone(),
                };
                let clase = if f.receptor.is_some() { 6 } else { 12 };
                v.push(simbolo(nombre, clase, el.tramo, f.nombre.tramo, Vec::new()));
            }
            ClaseElemento::Tipo(t) => {
                let (clase, hijos) = match &t.cuerpo {
                    CuerpoTipo::Registro(c) => (
                        23,
                        c.iter()
                            .map(|c| simbolo(c.nombre.texto.clone(), 8, c.nombre.tramo, c.nombre.tramo, Vec::new()))
                            .collect(),
                    ),
                    CuerpoTipo::Eleccion(vs) => (
                        10,
                        vs.iter()
                            .map(|x| simbolo(x.nombre.texto.clone(), 22, x.nombre.tramo, x.nombre.tramo, Vec::new()))
                            .collect(),
                    ),
                    CuerpoTipo::Interfaz(fs) => (
                        11,
                        fs.iter()
                            .map(|x| simbolo(x.nombre.texto.clone(), 6, x.nombre.tramo, x.nombre.tramo, Vec::new()))
                            .collect(),
                    ),
                };
                v.push(simbolo(t.nombre.texto.clone(), clase, el.tramo, t.nombre.tramo, hijos));
            }
            ClaseElemento::Constante(c) => {
                v.push(simbolo(c.nombre.texto.clone(), 14, el.tramo, c.nombre.tramo, Vec::new()))
            }
            ClaseElemento::Prueba(p) => {
                v.push(simbolo(format!("\"{}\"", p.nombre), 12, el.tramo, el.tramo, Vec::new()))
            }
            _ => {}
        }
    }
    Some(Value::Array(v))
}

pub fn formatear(estado: &Estado, ruta: &Path) -> Option<Value> {
    let texto = texto_de(estado, ruta)?;
    let nuevo = formato::formatear(&texto).ok()?;
    if nuevo == texto {
        return Some(json!([]));
    }
    let archivo = fuente::Archivo::nuevo(ruta.to_path_buf(), texto.clone());
    let fin = archivo.posicion_utf16(texto.len() as u32);
    Some(json!([{
        "range": { "start": { "line": 0, "character": 0 }, "end": { "line": fin.0, "character": fin.1 } },
        "newText": nuevo,
    }]))
}
