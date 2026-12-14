//! Analizador léxico de HyperEZ.

mod token;

pub use token::{Clase, Token};

use fuente::{Diagnostico, IdArchivo, Tramo};
use idiomas::{Idioma, Palabra};

/// Resultado del análisis léxico de un archivo.
#[derive(Debug)]
pub struct Lexico {
    pub tokens: Vec<Token>,
    pub documentacion: Vec<(Tramo, String)>,
    pub comentarios: Vec<Tramo>,
    pub diagnosticos: Vec<Diagnostico>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Delimitador {
    Parentesis,
    Corchete,
    Llave,
    Interpolacion(Option<usize>),
}

fn recortar_ultima_linea(contenido: &mut String) {
    if let Some(i) = contenido.rfind('\n')
        && contenido[i + 1..].bytes().all(|b| b == b' ' || b == b'\t')
    {
        contenido.truncate(i);
    }
}

struct Analizador<'a> {
    texto: &'a str,
    bytes: &'a [u8],
    pos: usize,
    archivo: IdArchivo,
    idioma: &'a Idioma,
    tokens: Vec<Token>,
    documentacion: Vec<(Tramo, String)>,
    comentarios: Vec<Tramo>,
    diagnosticos: Vec<Diagnostico>,
    pila: Vec<Delimitador>,
    sangrias: Vec<usize>,
}

/// Divide un texto en tokens según el idioma indicado; `inicio` permite saltar la directiva de idioma.
pub fn analizar(texto: &str, archivo: IdArchivo, idioma: &Idioma, inicio: usize) -> Lexico {
    let mut a = Analizador {
        texto,
        bytes: texto.as_bytes(),
        pos: inicio,
        archivo,
        idioma,
        tokens: Vec::new(),
        documentacion: Vec::new(),
        comentarios: Vec::new(),
        diagnosticos: Vec::new(),
        pila: Vec::new(),
        sangrias: Vec::new(),
    };
    a.ejecutar();
    Lexico {
        tokens: a.tokens,
        documentacion: a.documentacion,
        comentarios: a.comentarios,
        diagnosticos: a.diagnosticos,
    }
}

impl<'a> Analizador<'a> {
    fn tramo(&self, inicio: usize) -> Tramo {
        Tramo::nuevo(self.archivo, inicio as u32, self.pos as u32)
    }

    fn actual(&self) -> u8 {
        *self.bytes.get(self.pos).unwrap_or(&0)
    }

    fn siguiente(&self, n: usize) -> u8 {
        *self.bytes.get(self.pos + n).unwrap_or(&0)
    }

    fn caracter(&self) -> Option<char> {
        self.texto[self.pos..].chars().next()
    }

    fn emitir(&mut self, clase: Clase, inicio: usize) {
        let tramo = self.tramo(inicio);
        self.tokens.push(Token { clase, tramo });
    }

    fn error(&mut self, codigo: &'static str, inicio: usize, argumento: Option<String>) {
        let mut d = Diagnostico::error(codigo, self.tramo(inicio));
        if let Some(a) = argumento {
            d = d.con(a);
        }
        self.diagnosticos.push(d);
    }

    fn abrir(&mut self, d: Delimitador) {
        let linea = self.texto[..self.pos].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let sangria = self.bytes[linea..self.pos].iter().take_while(|b| matches!(b, b' ' | b'\t')).count();
        self.pila.push(d);
        self.sangrias.push(sangria);
    }

    fn cerrar(&mut self) {
        self.pila.pop();
        self.sangrias.pop();
    }

    fn abandonar_delimitadores(&mut self) {
        if !self.ignora_saltos() || !self.tokens.last().is_some_and(|t| t.clase.puede_terminar()) {
            return;
        }
        let mut p = self.pos;
        let mut sangria = 0;
        while p < self.bytes.len() {
            match self.bytes[p] {
                b' ' | b'\t' => sangria += 1,
                b'\r' => {}
                b'\n' => sangria = 0,
                b'-' if self.bytes.get(p + 1) == Some(&b'-') => {
                    while p < self.bytes.len() && self.bytes[p] != b'\n' {
                        p += 1;
                    }
                    continue;
                }
                _ => break,
            }
            p += 1;
        }
        let inicio_de_instruccion = p < self.bytes.len()
            && (self.bytes[p].is_ascii_alphanumeric()
                || matches!(self.bytes[p], b'_' | b'"' | b'\'')
                || self.bytes[p] >= 0x80);
        if !inicio_de_instruccion || self.continua_en_la_siguiente_linea() {
            return;
        }
        while self.ignora_saltos() && self.sangrias.last().is_some_and(|s| *s >= sangria) {
            self.cerrar();
        }
    }

    fn ignora_saltos(&self) -> bool {
        matches!(self.pila.last(), Some(Delimitador::Parentesis | Delimitador::Corchete))
    }

    fn ejecutar(&mut self) {
        while self.pos < self.bytes.len() {
            let c = self.actual();
            let inicio = self.pos;
            match c {
                b' ' | b'\t' | b'\r' => self.pos += 1,
                b'\n' => {
                    self.pos += 1;
                    self.salto_de_linea(inicio);
                }
                b'-' if self.siguiente(1) == b'-' => self.comentario(),
                b'"' if self.siguiente(1) == b'"' && self.siguiente(2) == b'"' => {
                    self.pos += 3;
                    if self.actual() == b'\r' && self.siguiente(1) == b'\n' {
                        self.pos += 2;
                    } else if self.actual() == b'\n' {
                        self.pos += 1;
                    }
                    let sangria = self.sangria_de_cierre();
                    let mut quitar = sangria;
                    while quitar > 0 && matches!(self.actual(), b' ' | b'\t') {
                        self.pos += 1;
                        quitar -= 1;
                    }
                    self.texto_literal(inicio, true, Some(sangria));
                }
                b'"' => {
                    self.pos += 1;
                    self.texto_literal(inicio, true, None);
                }
                b'\'' => self.caracter_literal(),
                b'`' => self.identificador_crudo(),
                b'0'..=b'9' => self.numero(),
                _ if c == b'_' || c.is_ascii_alphabetic() || c >= 0x80 => {
                    let ch = self.caracter().unwrap_or('\0');
                    if ch == '_' || unicode_ident::is_xid_start(ch) {
                        self.identificador();
                    } else {
                        self.pos += ch.len_utf8();
                        self.error("E0101", inicio, Some(ch.to_string()));
                        self.emitir(Clase::Error, inicio);
                    }
                }
                _ => self.simbolo(),
            }
        }
        let fin = self.bytes.len();
        if self.pila.iter().any(|d| matches!(d, Delimitador::Interpolacion(_))) {
            self.diagnosticos.push(Diagnostico::error("E0107", Tramo::vacio_en(self.archivo, fin as u32)));
        }
        if let Some(t) = self.tokens.last()
            && t.clase.puede_terminar()
        {
            self.tokens.push(Token { clase: Clase::NuevaLinea, tramo: Tramo::vacio_en(self.archivo, fin as u32) });
        }
        self.tokens.push(Token { clase: Clase::Fin, tramo: Tramo::vacio_en(self.archivo, fin as u32) });
    }

    fn salto_de_linea(&mut self, inicio: usize) {
        self.abandonar_delimitadores();
        if self.ignora_saltos() {
            return;
        }
        let Some(ultimo) = self.tokens.last() else {
            return;
        };
        if !ultimo.clase.puede_terminar() {
            return;
        }
        if self.continua_en_la_siguiente_linea() {
            return;
        }
        self.tokens.push(Token {
            clase: Clase::NuevaLinea,
            tramo: Tramo::nuevo(self.archivo, inicio as u32, inicio as u32 + 1),
        });
    }

    fn continua_en_la_siguiente_linea(&self) -> bool {
        let mut p = self.pos;
        loop {
            while p < self.bytes.len() && matches!(self.bytes[p], b' ' | b'\t' | b'\r' | b'\n') {
                p += 1;
            }
            if p + 1 < self.bytes.len() && self.bytes[p] == b'-' && self.bytes[p + 1] == b'-' {
                while p < self.bytes.len() && self.bytes[p] != b'\n' {
                    p += 1;
                }
                continue;
            }
            break;
        }
        let resto = &self.texto[p..];
        if resto.starts_with("..") {
            return false;
        }
        if resto.starts_with('.') || resto.starts_with("&&") || resto.starts_with("||") {
            return true;
        }
        let fin = resto
            .char_indices()
            .find(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
            .map(|(i, _)| i)
            .unwrap_or(resto.len());
        fin > 0
            && self.idioma.palabra_clave(&resto[..fin]) == Some(Palabra::Else)
            && !resto[fin..].trim_start_matches([' ', '\t']).starts_with("=>")
    }

    fn comentario(&mut self) {
        let inicio = self.pos;
        let documental = self.siguiente(2) == b'-' && self.siguiente(3) != b'-';
        while self.pos < self.bytes.len() && self.actual() != b'\n' {
            self.pos += 1;
        }
        let tramo = self.tramo(inicio);
        if documental {
            let contenido = self.texto[inicio + 3..self.pos].trim_end_matches('\r');
            let contenido = contenido.strip_prefix(' ').unwrap_or(contenido);
            self.documentacion.push((tramo, contenido.to_string()));
        } else {
            self.comentarios.push(tramo);
        }
    }

    fn identificador(&mut self) {
        let inicio = self.pos;
        while let Some(c) = self.caracter() {
            if c == '_' || unicode_ident::is_xid_continue(c) {
                self.pos += c.len_utf8();
            } else {
                break;
            }
        }
        let palabra = &self.texto[inicio..self.pos];
        let tras_punto = matches!(self.tokens.last().map(|t| &t.clase), Some(Clase::Punto));
        let clase = match self.idioma.palabra_clave(palabra) {
            Some(p) if !tras_punto => Clase::Palabra(p),
            _ => Clase::Identificador(palabra.to_string()),
        };
        self.emitir(clase, inicio);
    }

    fn identificador_crudo(&mut self) {
        let inicio = self.pos;
        self.pos += 1;
        let desde = self.pos;
        while self.pos < self.bytes.len() && self.actual() != b'`' && self.actual() != b'\n' {
            self.pos += 1;
        }
        let nombre = self.texto[desde..self.pos].to_string();
        if self.actual() == b'`' && idiomas::es_identificador(&nombre) {
            self.pos += 1;
            self.emitir(Clase::Identificador(nombre), inicio);
        } else {
            if self.actual() == b'`' {
                self.pos += 1;
            }
            self.error("E0101", inicio, Some("`".into()));
            self.emitir(Clase::Error, inicio);
        }
    }

    fn numero(&mut self) {
        let inicio = self.pos;
        let base = match (self.actual(), self.siguiente(1)) {
            (b'0', b'x' | b'X') => 16,
            (b'0', b'b' | b'B') => 2,
            (b'0', b'o' | b'O') => 8,
            _ => 10,
        };
        if base != 10 {
            self.pos += 2;
            let desde = self.pos;
            while self.actual().is_ascii_alphanumeric() || self.actual() == b'_' {
                self.pos += 1;
            }
            let digitos: String = self.texto[desde..self.pos].chars().filter(|c| *c != '_').collect();
            match u64::from_str_radix(&digitos, base) {
                Ok(v) if !digitos.is_empty() => self.emitir(Clase::Entero(v), inicio),
                _ => {
                    let t = self.texto[inicio..self.pos].to_string();
                    self.error("E0104", inicio, Some(t));
                    self.emitir(Clase::Error, inicio);
                }
            }
            return;
        }
        while self.actual().is_ascii_digit() || self.actual() == b'_' {
            self.pos += 1;
        }
        let mut decimal = false;
        if self.actual() == b'.' && self.siguiente(1).is_ascii_digit() {
            decimal = true;
            self.pos += 1;
            while self.actual().is_ascii_digit() || self.actual() == b'_' {
                self.pos += 1;
            }
        }
        if matches!(self.actual(), b'e' | b'E')
            && (self.siguiente(1).is_ascii_digit()
                || (matches!(self.siguiente(1), b'+' | b'-') && self.siguiente(2).is_ascii_digit()))
        {
            decimal = true;
            self.pos += 2;
            while self.actual().is_ascii_digit() {
                self.pos += 1;
            }
        }
        let mal_terminado = self.actual().is_ascii_alphabetic() || self.actual() == b'_';
        while self.actual().is_ascii_alphanumeric() || self.actual() == b'_' {
            self.pos += 1;
        }
        let texto: String = self.texto[inicio..self.pos].chars().filter(|c| *c != '_').collect();
        if mal_terminado {
            let t = self.texto[inicio..self.pos].to_string();
            self.error("E0104", inicio, Some(t));
            self.emitir(Clase::Error, inicio);
        } else if decimal {
            match texto.parse::<f64>() {
                Ok(v) => self.emitir(Clase::Decimal(v), inicio),
                Err(_) => {
                    self.error("E0104", inicio, Some(texto));
                    self.emitir(Clase::Error, inicio);
                }
            }
        } else {
            match texto.parse::<u64>() {
                Ok(v) => self.emitir(Clase::Entero(v), inicio),
                Err(_) => {
                    self.error("E0104", inicio, Some(texto));
                    self.emitir(Clase::Error, inicio);
                }
            }
        }
    }

    fn escape(&mut self) -> Option<char> {
        let inicio = self.pos;
        self.pos += 1;
        let c = self.caracter()?;
        self.pos += c.len_utf8();
        let r = match c {
            'n' => Some('\n'),
            't' => Some('\t'),
            'r' => Some('\r'),
            '0' => Some('\0'),
            '\\' => Some('\\'),
            '"' => Some('"'),
            '\'' => Some('\''),
            '{' => Some('{'),
            '}' => Some('}'),
            'u' if self.actual() == b'{' => {
                self.pos += 1;
                let desde = self.pos;
                while self.actual().is_ascii_hexdigit() {
                    self.pos += 1;
                }
                let hex = &self.texto[desde..self.pos];
                if self.actual() == b'}' {
                    self.pos += 1;
                    u32::from_str_radix(hex, 16).ok().and_then(char::from_u32)
                } else {
                    None
                }
            }
            _ => None,
        };
        if r.is_none() {
            let t = self.texto[inicio..self.pos].to_string();
            self.error("E0103", inicio, Some(t));
        }
        r
    }

    fn texto_literal(&mut self, inicio: usize, primero: bool, largo: Option<usize>) {
        let mut contenido = String::new();
        let terminar = |contenido: String| if primero { Clase::Texto(contenido) } else { Clase::TextoFin(contenido) };
        loop {
            match self.actual() {
                0 if self.pos >= self.bytes.len() => {
                    self.error("E0102", inicio, None);
                    self.emitir(terminar(contenido), inicio);
                    return;
                }
                b'\n' if largo.is_none() => {
                    self.error("E0102", inicio, None);
                    self.emitir(terminar(contenido), inicio);
                    return;
                }
                b'\r' if largo.is_some() && self.siguiente(1) == b'\n' => self.pos += 1,
                b'\n' => {
                    self.pos += 1;
                    contenido.push('\n');
                    let mut quitar = largo.unwrap_or(0);
                    while quitar > 0 && matches!(self.actual(), b' ' | b'\t') {
                        self.pos += 1;
                        quitar -= 1;
                    }
                }
                b'"' if largo.is_some() => {
                    if self.siguiente(1) == b'"' && self.siguiente(2) == b'"' {
                        self.pos += 3;
                        recortar_ultima_linea(&mut contenido);
                        self.emitir(terminar(contenido), inicio);
                        return;
                    }
                    self.pos += 1;
                    contenido.push('"');
                }
                b'"' => {
                    self.pos += 1;
                    self.emitir(terminar(contenido), inicio);
                    return;
                }
                b'\\' => {
                    if let Some(c) = self.escape() {
                        contenido.push(c);
                    }
                }
                b'{' => {
                    self.pos += 1;
                    self.emitir(
                        if primero { Clase::TextoInicio(contenido) } else { Clase::TextoMedio(contenido) },
                        inicio,
                    );
                    self.abrir(Delimitador::Interpolacion(largo));
                    return;
                }
                _ => {
                    let c = self.caracter().unwrap_or('\0');
                    self.pos += c.len_utf8();
                    contenido.push(c);
                }
            }
        }
    }

    fn sangria_de_cierre(&self) -> usize {
        let mut p = self.pos;
        while p < self.bytes.len() {
            let blancos = self.bytes[p..].iter().take_while(|b| matches!(b, b' ' | b'\t')).count();
            if self.bytes[p + blancos..].starts_with(b"\"\"\"") {
                return blancos;
            }
            let fin = self.bytes[p..].iter().position(|&b| b == b'\n').map_or(self.bytes.len(), |n| p + n);
            if self.bytes[p..fin].windows(3).any(|v| v == b"\"\"\"") {
                return 0;
            }
            p = fin + 1;
        }
        0
    }

    fn caracter_literal(&mut self) {
        let inicio = self.pos;
        self.pos += 1;
        let valor = match self.actual() {
            b'\\' => self.escape(),
            b'\'' | b'\n' => None,
            _ => {
                let c = self.caracter();
                if let Some(c) = c {
                    self.pos += c.len_utf8();
                }
                c
            }
        };
        if self.actual() == b'\'' {
            self.pos += 1;
            match valor {
                Some(c) => self.emitir(Clase::Caracter(c), inicio),
                None => {
                    self.error("E0105", inicio, None);
                    self.emitir(Clase::Error, inicio);
                }
            }
        } else {
            while self.pos < self.bytes.len() && !matches!(self.actual(), b'\'' | b'\n') {
                self.pos += 1;
            }
            if self.actual() == b'\'' {
                self.pos += 1;
            }
            self.error("E0105", inicio, None);
            self.emitir(Clase::Error, inicio);
        }
    }

    fn simbolo(&mut self) {
        let inicio = self.pos;
        let c = self.actual();
        let d = self.siguiente(1);
        let e = self.siguiente(2);
        let (clase, largo) = match (c, d, e) {
            (b'.', b'.', b'<') => (Clase::RangoAbierto, 3),
            (b'<', b'<', b'=') => (Clase::DesplazarIzqIgual, 3),
            (b'>', b'>', b'=') => (Clase::DesplazarDerIgual, 3),
            (b'.', b'.', _) => (Clase::Rango, 2),
            (b'-', b'>', _) => (Clase::Flecha, 2),
            (b'=', b'>', _) => (Clase::FlechaDoble, 2),
            (b'=', b'=', _) => (Clase::IgualIgual, 2),
            (b'!', b'=', _) => (Clase::Distinto, 2),
            (b'<', b'=', _) => (Clase::MenorIgual, 2),
            (b'>', b'=', _) => (Clase::MayorIgual, 2),
            (b'<', b'<', _) => (Clase::DesplazarIzq, 2),
            (b'>', b'>', _) => (Clase::DesplazarDer, 2),
            (b'&', b'&', _) => (Clase::Y, 2),
            (b'|', b'|', _) => (Clase::O, 2),
            (b'+', b'=', _) => (Clase::MasIgual, 2),
            (b'&', b'=', _) => (Clase::YBitsIgual, 2),
            (b'|', b'=', _) => (Clase::OBitsIgual, 2),
            (b'^', b'=', _) => (Clase::OExclusivoIgual, 2),
            (b'-', b'=', _) => (Clase::MenosIgual, 2),
            (b'*', b'=', _) => (Clase::PorIgual, 2),
            (b'/', b'=', _) => (Clase::EntreIgual, 2),
            (b'%', b'=', _) => (Clase::RestoIgual, 2),
            (b'(', _, _) => (Clase::AbreParentesis, 1),
            (b')', _, _) => (Clase::CierraParentesis, 1),
            (b'[', _, _) => (Clase::AbreCorchete, 1),
            (b']', _, _) => (Clase::CierraCorchete, 1),
            (b'{', _, _) => (Clase::AbreLlave, 1),
            (b'}', _, _) => (Clase::CierraLlave, 1),
            (b',', _, _) => (Clase::Coma, 1),
            (b';', _, _) => (Clase::PuntoYComa, 1),
            (b':', _, _) => (Clase::DosPuntos, 1),
            (b'.', _, _) => (Clase::Punto, 1),
            (b'=', _, _) => (Clase::Igual, 1),
            (b'<', _, _) => (Clase::Menor, 1),
            (b'>', _, _) => (Clase::Mayor, 1),
            (b'+', _, _) => (Clase::Mas, 1),
            (b'-', _, _) => (Clase::Menos, 1),
            (b'*', _, _) => (Clase::Por, 1),
            (b'/', _, _) => (Clase::Entre, 1),
            (b'%', _, _) => (Clase::Resto, 1),
            (b'&', _, _) => (Clase::YBits, 1),
            (b'|', _, _) => (Clase::Barra, 1),
            (b'^', _, _) => (Clase::OExclusivo, 1),
            (b'~', _, _) => (Clase::Virgulilla, 1),
            (b'!', _, _) => (Clase::Exclamacion, 1),
            (b'?', _, _) => (Clase::Interrogacion, 1),
            (b'@', _, _) => (Clase::Arroba, 1),
            _ => {
                let ch = self.caracter().unwrap_or('\0');
                self.pos += ch.len_utf8().max(1);
                self.error("E0101", inicio, Some(ch.to_string()));
                self.emitir(Clase::Error, inicio);
                return;
            }
        };
        self.pos += largo;
        match clase {
            Clase::AbreParentesis => self.abrir(Delimitador::Parentesis),
            Clase::AbreCorchete => self.abrir(Delimitador::Corchete),
            Clase::AbreLlave => self.abrir(Delimitador::Llave),
            Clase::CierraParentesis | Clase::CierraCorchete => self.cerrar(),
            Clase::CierraLlave => {
                if let Some(&Delimitador::Interpolacion(largo)) = self.pila.last() {
                    self.cerrar();
                    self.texto_literal(inicio, false, largo);
                    return;
                }
                self.cerrar();
            }
            _ => {}
        }
        self.emitir(clase, inicio);
    }
}

#[cfg(test)]
mod pruebas;
