//! Archivos fuente, posiciones y diagnósticos del compilador de HyperEZ.

mod diagnostico;

pub use diagnostico::{Diagnostico, Diagnosticos, Gravedad, Nota, Plantillas};

use std::path::{Path, PathBuf};

/// Identificador de un archivo dentro de [`Fuentes`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct IdArchivo(pub u32);

/// Rango de bytes `[inicio, fin)` dentro de un archivo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Tramo {
    pub archivo: IdArchivo,
    pub inicio: u32,
    pub fin: u32,
}

impl Tramo {
    pub fn nuevo(archivo: IdArchivo, inicio: u32, fin: u32) -> Self {
        Tramo {
            archivo,
            inicio,
            fin,
        }
    }

    pub fn unir(self, otro: Tramo) -> Tramo {
        Tramo {
            archivo: self.archivo,
            inicio: self.inicio.min(otro.inicio),
            fin: self.fin.max(otro.fin),
        }
    }

    pub fn vacio_en(archivo: IdArchivo, pos: u32) -> Tramo {
        Tramo {
            archivo,
            inicio: pos,
            fin: pos,
        }
    }

    pub fn contiene(&self, pos: u32) -> bool {
        self.inicio <= pos && pos <= self.fin
    }

    pub fn longitud(&self) -> u32 {
        self.fin - self.inicio
    }
}

/// Un archivo de código cargado en memoria.
#[derive(Debug)]
pub struct Archivo {
    pub ruta: PathBuf,
    pub texto: String,
    inicios_linea: Vec<u32>,
}

impl Archivo {
    pub fn nuevo(ruta: PathBuf, texto: String) -> Self {
        let mut inicios_linea = vec![0];
        for (i, b) in texto.bytes().enumerate() {
            if b == b'\n' {
                inicios_linea.push(i as u32 + 1);
            }
        }
        Archivo {
            ruta,
            texto,
            inicios_linea,
        }
    }

    /// Línea y columna (ambas desde 1) de un desplazamiento en bytes; la columna cuenta caracteres.
    pub fn linea_columna(&self, pos: u32) -> (u32, u32) {
        let linea = match self.inicios_linea.binary_search(&pos) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let inicio = self.inicios_linea[linea] as usize;
        let fin = (pos as usize).min(self.texto.len());
        let columna = self
            .texto
            .get(inicio..fin)
            .map(|s| s.chars().count())
            .unwrap_or(fin - inicio);
        (linea as u32 + 1, columna as u32 + 1)
    }

    /// Desplazamiento en bytes de una línea y columna (ambas desde 0, columna en unidades UTF-16).
    pub fn desplazamiento_utf16(&self, linea: u32, columna: u32) -> u32 {
        let Some(&inicio) = self.inicios_linea.get(linea as usize) else {
            return self.texto.len() as u32;
        };
        let texto_linea = self.texto_linea_desde(inicio as usize);
        let mut unidades = 0u32;
        for (i, c) in texto_linea.char_indices() {
            if unidades >= columna {
                return inicio + i as u32;
            }
            unidades += c.len_utf16() as u32;
        }
        inicio + texto_linea.len() as u32
    }

    /// Línea y columna (ambas desde 0, columna en unidades UTF-16) de un desplazamiento.
    pub fn posicion_utf16(&self, pos: u32) -> (u32, u32) {
        let linea = match self.inicios_linea.binary_search(&pos) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let inicio = self.inicios_linea[linea] as usize;
        let fin = (pos as usize).min(self.texto.len());
        let columna = self
            .texto
            .get(inicio..fin)
            .map(|s| s.encode_utf16().count())
            .unwrap_or(0);
        (linea as u32, columna as u32)
    }

    fn texto_linea_desde(&self, inicio: usize) -> &str {
        let resto = &self.texto[inicio..];
        match resto.find('\n') {
            Some(fin) => resto[..fin].trim_end_matches('\r'),
            None => resto,
        }
    }

    pub fn texto_linea(&self, linea: u32) -> &str {
        match self.inicios_linea.get(linea as usize - 1) {
            Some(&inicio) => self.texto_linea_desde(inicio as usize),
            None => "",
        }
    }

    pub fn numero_lineas(&self) -> usize {
        self.inicios_linea.len()
    }

    pub fn texto_de(&self, tramo: Tramo) -> &str {
        &self.texto[tramo.inicio as usize..tramo.fin as usize]
    }
}

/// Conjunto de archivos fuente de una compilación.
#[derive(Debug, Default)]
pub struct Fuentes {
    archivos: Vec<Archivo>,
}

impl Fuentes {
    pub fn nueva() -> Self {
        Fuentes::default()
    }

    pub fn agregar(&mut self, ruta: impl Into<PathBuf>, texto: impl Into<String>) -> IdArchivo {
        let id = IdArchivo(self.archivos.len() as u32);
        self.archivos
            .push(Archivo::nuevo(ruta.into(), texto.into()));
        id
    }

    pub fn archivo(&self, id: IdArchivo) -> &Archivo {
        &self.archivos[id.0 as usize]
    }

    pub fn buscar(&self, ruta: &Path) -> Option<IdArchivo> {
        self.archivos
            .iter()
            .position(|a| a.ruta == ruta)
            .map(|i| IdArchivo(i as u32))
    }

    pub fn reemplazar(&mut self, id: IdArchivo, texto: String) {
        let ruta = self.archivos[id.0 as usize].ruta.clone();
        self.archivos[id.0 as usize] = Archivo::nuevo(ruta, texto);
    }

    pub fn ids(&self) -> impl Iterator<Item = IdArchivo> + '_ {
        (0..self.archivos.len()).map(|i| IdArchivo(i as u32))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lineas_y_columnas() {
        let a = Archivo::nuevo("a.hez".into(), "uno\ndós tres\n\nfin".into());
        assert_eq!(a.linea_columna(0), (1, 1));
        assert_eq!(a.linea_columna(4), (2, 1));
        assert_eq!(a.linea_columna(9), (2, 5));
        assert_eq!(a.linea_columna(14), (3, 1));
        assert_eq!(a.linea_columna(15), (4, 1));
        assert_eq!(a.texto_linea(2), "dós tres");
        assert_eq!(a.numero_lineas(), 4);
    }

    #[test]
    fn posiciones_utf16() {
        let a = Archivo::nuevo("a.hez".into(), "x\nañ😀b\n".into());
        let pos_b = a.texto.find('b').unwrap() as u32;
        assert_eq!(a.posicion_utf16(pos_b), (1, 4));
        assert_eq!(a.desplazamiento_utf16(1, 4), pos_b);
    }

    #[test]
    fn unir_tramos() {
        let t = Tramo::nuevo(IdArchivo(0), 3, 5).unir(Tramo::nuevo(IdArchivo(0), 1, 4));
        assert_eq!((t.inicio, t.fin), (1, 5));
    }
}
