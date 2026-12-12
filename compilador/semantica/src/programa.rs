use crate::ir::{DefInterfaz, DefTipo, Funcion, Global, IdFuncion, Referencia};
use crate::tipos::{Entero, IdTipo, Mostrar, NombresTipos, Tipo};
use fuente::Tramo;
use std::collections::HashMap;

/// Clave con la que se agrupan los métodos de un tipo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClaveTipo {
    Definido(IdTipo),
    Entero(Entero),
    Decimal(u8),
    Logico,
    Caracter,
    Texto,
    Lista,
    Opcional,
    Resultado,
    Puntero,
}

impl ClaveTipo {
    pub fn de(t: &Tipo) -> Option<ClaveTipo> {
        Some(match t {
            Tipo::Definido(id, _) => ClaveTipo::Definido(*id),
            Tipo::Entero(e) => ClaveTipo::Entero(*e),
            Tipo::Decimal(b) => ClaveTipo::Decimal(*b),
            Tipo::Logico => ClaveTipo::Logico,
            Tipo::Caracter => ClaveTipo::Caracter,
            Tipo::Texto => ClaveTipo::Texto,
            Tipo::Lista(_) => ClaveTipo::Lista,
            Tipo::Opcional(_) => ClaveTipo::Opcional,
            Tipo::Resultado(..) => ClaveTipo::Resultado,
            Tipo::Puntero(_) => ClaveTipo::Puntero,
            _ => return None,
        })
    }
}

/// Programa completo tras el análisis semántico, listo para generar código.
#[derive(Debug, Default)]
pub struct Programa {
    pub tipos: Vec<DefTipo>,
    pub funciones: Vec<Funcion>,
    pub interfaces: Vec<DefInterfaz>,
    pub globales: Vec<Global>,
    pub metodos: HashMap<ClaveTipo, HashMap<String, IdFuncion>>,
    pub principal: Option<IdFuncion>,
    pub pruebas: Vec<IdFuncion>,
    pub referencias: Vec<Referencia>,
    pub tipos_expresion: Vec<(Tramo, Tipo)>,
}

impl NombresTipos for Programa {
    fn nombre_tipo(&self, id: IdTipo) -> &str {
        &self.tipos[id.0 as usize].nombre
    }
}

impl Programa {
    pub fn mostrar(&self, t: &Tipo) -> String {
        Mostrar { tipo: t, nombres: self }.to_string()
    }

    pub fn funcion(&self, id: IdFuncion) -> &Funcion {
        &self.funciones[id.0 as usize]
    }

    pub fn tipo(&self, id: IdTipo) -> &DefTipo {
        &self.tipos[id.0 as usize]
    }

    pub fn metodo(&self, t: &Tipo, nombre: &str) -> Option<IdFuncion> {
        let clave = ClaveTipo::de(t)?;
        self.metodos.get(&clave)?.get(nombre).copied()
    }

    /// Tipos de los campos de un registro con sus argumentos genéricos aplicados.
    pub fn campos_de(&self, id: IdTipo, args: &[Tipo]) -> Vec<(String, Tipo)> {
        match &self.tipo(id).forma {
            crate::ir::FormaTipo::Registro(c) => c.iter().map(|c| (c.nombre.clone(), c.tipo.sustituir(args))).collect(),
            crate::ir::FormaTipo::Eleccion(_) => Vec::new(),
        }
    }

    pub fn variantes_de(&self, id: IdTipo, args: &[Tipo]) -> Vec<(String, Vec<Tipo>)> {
        match &self.tipo(id).forma {
            crate::ir::FormaTipo::Eleccion(v) => v
                .iter()
                .map(|v| (v.nombre.clone(), v.campos.iter().map(|c| c.tipo.sustituir(args)).collect()))
                .collect(),
            crate::ir::FormaTipo::Registro(_) => Vec::new(),
        }
    }
}
