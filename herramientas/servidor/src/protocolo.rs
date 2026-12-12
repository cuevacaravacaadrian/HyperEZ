use fuente::{Archivo, Tramo};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

/// Lee un mensaje JSON-RPC con cabecera `Content-Length`.
pub fn leer_mensaje(entrada: &mut impl BufRead) -> Option<Value> {
    let mut largo = None;
    loop {
        let mut linea = String::new();
        if entrada.read_line(&mut linea).ok()? == 0 {
            return None;
        }
        let l = linea.trim_end();
        if l.is_empty() {
            if largo.is_some() {
                break;
            }
            continue;
        }
        if let Some((nombre, valor)) = l.split_once(':')
            && nombre.eq_ignore_ascii_case("content-length")
        {
            largo = valor.trim().parse::<usize>().ok();
        }
    }
    let mut datos = vec![0; largo?];
    entrada.read_exact(&mut datos).ok()?;
    serde_json::from_slice(&datos).ok()
}

pub fn escribir_mensaje(salida: &mut impl Write, v: &Value) {
    let texto = v.to_string();
    let _ = write!(salida, "Content-Length: {}\r\n\r\n{texto}", texto.len());
    let _ = salida.flush();
}

fn decodificar(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut salida = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(&s[i + 1..i + 3], 16)
        {
            salida.push(b);
            i += 3;
            continue;
        }
        salida.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&salida).into_owned()
}

fn codificar(s: &str) -> String {
    let mut salida = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => salida.push(b as char),
            _ => salida.push_str(&format!("%{b:02X}")),
        }
    }
    salida
}

/// Convierte una URI `file://` en una ruta del sistema.
pub fn uri_a_ruta(uri: &str) -> Option<PathBuf> {
    let resto = uri.strip_prefix("file://")?;
    let ruta = decodificar(resto);
    let ruta = match ruta.strip_prefix('/') {
        Some(r) if r.as_bytes().get(1) == Some(&b':') => r.to_string(),
        _ => ruta,
    };
    Some(PathBuf::from(ruta))
}

/// Convierte una ruta del sistema en una URI `file://`.
pub fn ruta_a_uri(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    let s = if s.starts_with('/') { s } else { format!("/{s}") };
    format!("file://{}", codificar(&s))
}

pub fn posicion(archivo: &Archivo, pos: u32) -> Value {
    let (linea, columna) = archivo.posicion_utf16(pos);
    json!({ "line": linea, "character": columna })
}

pub fn rango(archivo: &Archivo, tramo: Tramo) -> Value {
    json!({ "start": posicion(archivo, tramo.inicio), "end": posicion(archivo, tramo.fin) })
}

/// Desplazamiento en bytes de una posición LSP.
pub fn desplazamiento(archivo: &Archivo, posicion: &Value) -> u32 {
    let linea = posicion["line"].as_u64().unwrap_or(0) as u32;
    let columna = posicion["character"].as_u64().unwrap_or(0) as u32;
    archivo.desplazamiento_utf16(linea, columna)
}
