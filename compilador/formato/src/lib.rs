//! Formateador de código HyperEZ.
//!
//! Trabaja sobre los tokens: conserva los saltos de línea, los comentarios y el texto exacto de cada
//! token (palabras clave en el idioma del archivo, literales tal como se escribieron) y normaliza la
//! sangría (4 espacios), los espacios entre tokens, los espacios finales y las líneas en blanco.

use fuente::IdArchivo;
use idiomas::Palabra;
use lexico::Clase;

#[derive(Clone, Debug, PartialEq)]
enum Tipo {
    Token(Clase),
    Comentario,
    Literal,
}

#[derive(Clone, Debug)]
struct Pieza {
    tipo: Tipo,
    inicio: usize,
    fin: usize,
}

/// Motivo por el que un texto no se puede formatear.
#[derive(Debug, PartialEq, Eq)]
pub enum ErrorFormato {
    IdiomaDesconocido(String),
    ErrorLexico,
}

fn es_apertura(c: &Clase) -> bool {
    matches!(c, Clase::AbreParentesis | Clase::AbreCorchete | Clase::AbreLlave)
}

fn es_cierre(c: &Clase) -> bool {
    matches!(c, Clase::CierraParentesis | Clase::CierraCorchete | Clase::CierraLlave)
}

fn es_valor_palabra(p: Palabra) -> bool {
    matches!(p, Palabra::SelfValue | Palabra::True | Palabra::False | Palabra::None)
}

fn es_valor(c: &Clase) -> bool {
    match c {
        Clase::Identificador(_)
        | Clase::Entero(_)
        | Clase::Decimal(_)
        | Clase::Caracter(_)
        | Clase::Texto(_)
        | Clase::CierraParentesis
        | Clase::CierraCorchete
        | Clase::Interrogacion => true,
        Clase::Palabra(p) => es_valor_palabra(*p),
        _ => false,
    }
}

fn es_binario(c: &Clase) -> bool {
    matches!(
        c,
        Clase::Igual
            | Clase::IgualIgual
            | Clase::Distinto
            | Clase::Menor
            | Clase::MenorIgual
            | Clase::Mayor
            | Clase::MayorIgual
            | Clase::Mas
            | Clase::Menos
            | Clase::Por
            | Clase::Entre
            | Clase::Resto
            | Clase::MasIgual
            | Clase::MenosIgual
            | Clase::PorIgual
            | Clase::EntreIgual
            | Clase::RestoIgual
            | Clase::YBitsIgual
            | Clase::OBitsIgual
            | Clase::OExclusivoIgual
            | Clase::DesplazarIzqIgual
            | Clase::DesplazarDerIgual
            | Clase::YBits
            | Clase::Barra
            | Clase::OExclusivo
            | Clase::DesplazarIzq
            | Clase::DesplazarDer
            | Clase::Y
            | Clase::O
            | Clase::Flecha
            | Clase::FlechaDoble
    )
}

fn valor_previo(p: Option<&Tipo>) -> bool {
    match p {
        Some(Tipo::Token(c)) => es_valor(c),
        Some(Tipo::Literal) => true,
        _ => false,
    }
}

/// Indica si va un espacio entre dos piezas de la misma línea.
fn espacio(previa: &Tipo, anterior: Option<&Tipo>, actual: &Tipo, siguiente: Option<&Tipo>, ajustada: bool) -> bool {
    let (a, b) = match (previa, actual) {
        (_, Tipo::Comentario) => return true,
        (Tipo::Comentario, _) => return true,
        (Tipo::Literal, Tipo::Token(b)) => (&Clase::Texto(String::new()), b),
        (Tipo::Token(a), Tipo::Literal) => (a, &Clase::Texto(String::new())),
        (Tipo::Literal, Tipo::Literal) => return true,
        (Tipo::Token(a), Tipo::Token(b)) => (a, b),
    };
    let siguiente_es_parentesis = matches!(siguiente, Some(Tipo::Token(Clase::AbreParentesis | Clase::AbreCorchete)));
    match (a, b) {
        (Clase::Punto, Clase::AbreLlave) => false,
        (Clase::AbreLlave, Clase::CierraLlave) => false,
        (Clase::AbreLlave, _) | (_, Clase::CierraLlave) if ajustada => false,
        (Clase::AbreLlave, _) | (_, Clase::CierraLlave) => true,
        (_, Clase::AbreLlave) => true,
        (Clase::AbreParentesis | Clase::AbreCorchete, _) => false,
        (_, Clase::CierraParentesis | Clase::CierraCorchete) => false,
        (_, Clase::Coma | Clase::PuntoYComa | Clase::DosPuntos) => false,
        (Clase::Coma | Clase::PuntoYComa | Clase::DosPuntos, _) => true,
        (Clase::Rango | Clase::RangoAbierto, _) | (_, Clase::Rango | Clase::RangoAbierto) => false,
        (Clase::Arroba, _) => false,
        (Clase::Punto, _) => false,
        (_, Clase::Punto) => !es_valor(a) && !matches!(a, Clase::Exclamacion),
        (_, Clase::Interrogacion) => !es_valor(a),
        (Clase::Identificador(_), Clase::Exclamacion) if siguiente_es_parentesis => false,
        (Clase::Exclamacion, Clase::AbreParentesis)
            if matches!(anterior, Some(Tipo::Token(Clase::Identificador(_)))) =>
        {
            false
        }
        (Clase::Exclamacion, _) if !valor_previo(anterior) => false,
        (Clase::Menos, _) if !valor_previo(anterior) => false,
        (_, Clase::AbreParentesis | Clase::AbreCorchete) => {
            !(es_valor(a) || matches!(a, Clase::Exclamacion) && valor_previo(anterior))
        }
        _ if es_binario(a) || es_binario(b) => true,
        _ => true,
    }
}

fn piezas(texto: &str, lexico: &lexico::Lexico) -> Vec<Pieza> {
    let mut v: Vec<Pieza> = Vec::new();
    let mut profundidad = 0usize;
    let mut inicio_literal = 0usize;
    for t in &lexico.tokens {
        let (i, f) = (t.tramo.inicio as usize, t.tramo.fin as usize);
        match &t.clase {
            Clase::NuevaLinea | Clase::Fin => continue,
            Clase::TextoInicio(_) => {
                if profundidad == 0 {
                    inicio_literal = i;
                }
                profundidad += 1;
                continue;
            }
            Clase::TextoFin(_) => {
                profundidad = profundidad.saturating_sub(1);
                if profundidad == 0 {
                    v.push(Pieza { tipo: Tipo::Literal, inicio: inicio_literal, fin: f });
                }
                continue;
            }
            _ if profundidad > 0 => continue,
            c => v.push(Pieza { tipo: Tipo::Token(c.clone()), inicio: i, fin: f }),
        }
    }
    for c in &lexico.comentarios {
        v.push(Pieza { tipo: Tipo::Comentario, inicio: c.inicio as usize, fin: c.fin as usize });
    }
    for (c, _) in &lexico.documentacion {
        v.push(Pieza { tipo: Tipo::Comentario, inicio: c.inicio as usize, fin: c.fin as usize });
    }
    v.sort_by_key(|p| p.inicio);
    for p in &mut v {
        if p.tipo == Tipo::Comentario {
            p.fin = texto[p.inicio..p.fin].trim_end().len() + p.inicio;
        }
    }
    v
}

/// Formatea un archivo completo. Devuelve el texto con saltos de línea `\n` y un salto final.
pub fn formatear(texto: &str) -> Result<String, ErrorFormato> {
    let mut salida = String::new();
    let (idioma, inicio) = match idiomas::directiva(texto) {
        Some((codigo, _)) => {
            let idioma =
                idiomas::incluido(codigo).ok_or_else(|| ErrorFormato::IdiomaDesconocido(codigo.to_string()))?;
            salida.push('#');
            salida.push_str(codigo);
            salida.push('\n');
            let pos = texto.find('#').unwrap_or(0);
            let fin = texto[pos..].find('\n').map(|n| pos + n + 1).unwrap_or(texto.len());
            (idioma, fin)
        }
        None => (idiomas::ingles(), 0),
    };
    let lexico = lexico::analizar(texto, IdArchivo(0), idioma, inicio);
    if !lexico.diagnosticos.is_empty() {
        return Err(ErrorFormato::ErrorLexico);
    }
    let piezas = piezas(texto, &lexico);
    let mut inicios_linea = vec![0usize];
    for (i, b) in texto.bytes().enumerate() {
        if b == b'\n' {
            inicios_linea.push(i + 1);
        }
    }
    let linea_de = |pos: usize| match inicios_linea.binary_search(&pos) {
        Ok(i) => i,
        Err(i) => i - 1,
    };
    let mut pila: Vec<usize> = Vec::new();
    let mut llaves: Vec<bool> = Vec::new();
    let mut ultimo_de_linea: Option<Tipo> = None;
    let mut i = 0;
    while i < piezas.len() {
        let linea = linea_de(piezas[i].inicio);
        let mut j = i;
        let mut ultima = linea;
        while j < piezas.len() && linea_de(piezas[j].inicio) == ultima {
            ultima = linea_de(piezas[j].fin.max(piezas[j].inicio + 1) - 1);
            j += 1;
        }
        let grupo = &piezas[i..j];
        let linea_previa = if i > 0 {
            Some(linea_de(piezas[i - 1].fin.max(piezas[i - 1].inicio + 1) - 1))
        } else if inicio > 0 {
            Some(linea_de(inicio - 1))
        } else {
            None
        };
        if let Some(previa) = linea_previa
            && (previa + 1..linea).any(|l| texto_linea(texto, &inicios_linea, l).trim().is_empty())
        {
            salida.push('\n');
        }
        let cierres_iniciales =
            grupo.iter().take_while(|p| matches!(&p.tipo, Tipo::Token(c) if es_cierre(c))).count().min(pila.len());
        let mut lineas: Vec<usize> = pila[..pila.len() - cierres_iniciales].to_vec();
        lineas.dedup();
        let mut nivel = lineas.len();
        if matches!(&grupo[0].tipo, Tipo::Token(Clase::Punto | Clase::Y | Clase::O))
            && valor_previo(ultimo_de_linea.as_ref())
        {
            nivel += 1;
        }
        if matches!(ultimo_de_linea, Some(Tipo::Token(Clase::Igual))) && cierres_iniciales == 0 {
            nivel += 1;
        }
        for _ in 0..nivel {
            salida.push_str("    ");
        }
        for (k, p) in grupo.iter().enumerate() {
            if k > 0 {
                let anterior = if k >= 2 { Some(&grupo[k - 2].tipo) } else { None };
                let siguiente = grupo.get(k + 1).map(|p| &p.tipo);
                let ajustada = match (&grupo[k - 1].tipo, &p.tipo) {
                    (Tipo::Token(Clase::AbreLlave), _) => llaves.last().copied().unwrap_or(false),
                    (_, Tipo::Token(Clase::CierraLlave)) => llaves.last().copied().unwrap_or(false),
                    _ => false,
                };
                if espacio(&grupo[k - 1].tipo, anterior, &p.tipo, siguiente, ajustada) {
                    salida.push(' ');
                }
            }
            salida.push_str(&texto[p.inicio..p.fin]);
            if let Tipo::Token(c) = &p.tipo {
                if es_apertura(c) {
                    pila.push(linea);
                    if *c == Clase::AbreLlave {
                        let tras_punto = k > 0 && grupo[k - 1].tipo == Tipo::Token(Clase::Punto);
                        llaves.push(tras_punto);
                    }
                } else if es_cierre(c) {
                    pila.pop();
                    if *c == Clase::CierraLlave {
                        llaves.pop();
                    }
                }
            }
            if p.tipo != Tipo::Comentario {
                ultimo_de_linea = Some(p.tipo.clone());
            }
        }
        salida.push('\n');
        i = j;
    }
    Ok(salida)
}

fn texto_linea<'a>(texto: &'a str, inicios: &[usize], linea: usize) -> &'a str {
    let inicio = inicios[linea];
    let fin = inicios.get(linea + 1).copied().unwrap_or(texto.len());
    &texto[inicio..fin]
}

#[cfg(test)]
mod pruebas;
