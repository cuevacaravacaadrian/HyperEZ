use crate::ir::{IdFuncion, IdGlobal, Nativa};
use crate::programa::Programa;
use crate::tipos::{IdInterfaz, IdTipo, Tipo};
use fuente::{Diagnostico, IdArchivo, Tramo};
use idiomas::Idioma;
use std::collections::HashMap;

/// Un módulo ya analizado sintácticamente, listo para el análisis semántico.
pub struct ModuloEntrada<'a> {
    pub ruta: String,
    pub modulo: &'a sintaxis::Modulo,
    pub idioma: &'static Idioma,
    pub archivo: IdArchivo,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Simbolo {
    Tipo(IdTipo),
    Interfaz(IdInterfaz),
    Funcion(IdFuncion),
    Global(IdGlobal),
    Modulo(usize),
    Primitivo(Tipo),
    Lista,
    Puntero,
    Opcion,
    Resultado,
    Nativa(Nativa),
}

#[derive(Clone, Debug)]
pub(crate) struct Entrada {
    pub simbolo: Simbolo,
    pub publico: bool,
    pub tramo: Tramo,
}

pub(crate) struct InfoModulo {
    pub ruta: String,
    pub idioma: &'static Idioma,
    pub ambito: HashMap<String, Entrada>,
    pub usados: Vec<(String, Tramo)>,
}

pub(crate) enum CuerpoPendiente<'a> {
    Funcion(&'a sintaxis::Funcion),
    Prueba(&'a sintaxis::Bloque),
}

pub(crate) struct Pendiente<'a> {
    pub funcion: IdFuncion,
    pub modulo: usize,
    pub cuerpo: CuerpoPendiente<'a>,
    pub genericos: Vec<String>,
}

pub(crate) struct Contexto<'a> {
    pub programa: Programa,
    pub modulos: Vec<InfoModulo>,
    pub entradas: &'a [ModuloEntrada<'a>],
    pub diagnosticos: Vec<Diagnostico>,
    pub preludio: HashMap<String, Simbolo>,
    pub pendientes: Vec<Pendiente<'a>>,
    pub genericos_tipo: HashMap<IdTipo, Vec<String>>,
    pub parametros_tipo: HashMap<IdTipo, (usize, &'a [sintaxis::ParamGenerico])>,
    pub aislado: bool,
}

impl<'a> Contexto<'a> {
    pub fn error(&mut self, codigo: &'static str, tramo: Tramo, argumentos: &[&str]) {
        let mut d = Diagnostico::error(codigo, tramo);
        for a in argumentos {
            d = d.con(*a);
        }
        self.diagnosticos.push(d);
    }

    pub fn aviso(&mut self, codigo: &'static str, tramo: Tramo, argumentos: &[&str]) {
        let mut d = Diagnostico::aviso(codigo, tramo);
        for a in argumentos {
            d = d.con(*a);
        }
        self.diagnosticos.push(d);
    }

    pub fn mostrar(&self, t: &Tipo) -> String {
        self.programa.mostrar(t)
    }

    /// Busca un nombre visible en un módulo: primero su ámbito, luego el preludio y por último los alias del idioma.
    pub fn buscar(&self, modulo: usize, nombre: &str) -> Option<Simbolo> {
        if let Some(e) = self.modulos[modulo].ambito.get(nombre) {
            return Some(e.simbolo.clone());
        }
        if let Some(s) = self.preludio.get(nombre) {
            return Some(s.clone());
        }
        let canonico = self.modulos[modulo].idioma.canonico(nombre)?;
        if let Some(e) = self.modulos[modulo].ambito.get(canonico) {
            return Some(e.simbolo.clone());
        }
        self.preludio.get(canonico).cloned()
    }

    /// Busca un nombre exportado por otro módulo.
    pub fn buscar_en_modulo(&self, desde: usize, modulo: usize, nombre: &str) -> Option<(Simbolo, bool)> {
        let ambito = &self.modulos[modulo].ambito;
        let e = ambito.get(nombre).or_else(|| {
            let canonico = self.modulos[desde].idioma.canonico(nombre)?;
            ambito.get(canonico)
        })?;
        if matches!(e.simbolo, Simbolo::Modulo(_)) && !e.publico {
            return None;
        }
        Some((e.simbolo.clone(), e.publico))
    }

    pub fn nombre_canonico<'b>(&'b self, modulo: usize, nombre: &'b str) -> &'b str {
        self.modulos[modulo].idioma.canonico(nombre).unwrap_or(nombre)
    }

    /// Indica si el módulo es código del usuario y el análisis es aislado.
    pub fn restringido(&self, modulo: usize) -> bool {
        self.aislado && !self.modulos[modulo].ruta.starts_with("std")
    }

    pub fn modulo_por_ruta(&self, ruta: &str) -> Option<usize> {
        self.modulos.iter().position(|m| m.ruta == ruta)
    }
}
