mod expresiones;
mod llamadas;
mod patrones;

use crate::contexto::{Contexto, Simbolo};
use crate::ir::{self, ClaseExpr, ClaseLugar, Expr, IdFuncion, IdLocal, Instr, Iterable, Local, Lugar};
use crate::tipos::{IdInterfaz, Tipo};
use fuente::Tramo;
use sintaxis::{ClaseExpr as AstExpr, ClaseInstr};

pub(crate) struct Marco {
    pub locales: Vec<Local>,
    pub ambitos: Vec<Vec<(String, IdLocal)>>,
    pub capturas: Vec<(IdLocal, IdLocal)>,
    pub retorno: Tipo,
    pub bucles: Vec<bool>,
    pub usados: Vec<bool>,
}

pub(crate) struct Comprobador<'c, 'a> {
    pub ctx: &'c mut Contexto<'a>,
    pub modulo: usize,
    pub marcos: Vec<Marco>,
    pub genericos: Vec<String>,
    pub cotas: Vec<Vec<IdInterfaz>>,
    pub inseguro: u32,
    pub nombre_funcion: String,
    pub ultimo_repetir_sin_salida: bool,
    pub explicitos: Option<Vec<Tipo>>,
    pub sustitucion: Option<Vec<Tipo>>,
}

pub(crate) enum Resuelto {
    Local(IdLocal),
    Simbolo(Simbolo),
}

impl<'c, 'a> Comprobador<'c, 'a> {
    pub fn nuevo(
        ctx: &'c mut Contexto<'a>,
        modulo: usize,
        genericos: Vec<String>,
        cotas: Vec<Vec<IdInterfaz>>,
    ) -> Self {
        Comprobador {
            ctx,
            modulo,
            marcos: vec![Marco {
                locales: Vec::new(),
                ambitos: vec![Vec::new()],
                capturas: Vec::new(),
                retorno: Tipo::Unidad,
                bucles: Vec::new(),
                usados: Vec::new(),
            }],
            genericos,
            cotas,
            inseguro: 0,
            nombre_funcion: String::new(),
            ultimo_repetir_sin_salida: false,
            explicitos: None,
            sustitucion: None,
        }
    }

    pub fn marco(&mut self) -> &mut Marco {
        self.marcos.last_mut().unwrap_or_else(|| unreachable!())
    }

    pub fn marco_ref(&self) -> &Marco {
        self.marcos.last().unwrap_or_else(|| unreachable!())
    }

    pub fn error(&mut self, codigo: &'static str, tramo: Tramo, argumentos: &[&str]) {
        self.ctx.error(codigo, tramo, argumentos);
    }

    /// Muestra un tipo con los nombres del idioma del módulo que se está comprobando.
    pub fn mostrar(&self, t: &Tipo) -> String {
        let texto = self.ctx.mostrar(t);
        let idioma = self.ctx.modulos[self.modulo].idioma;
        let mut salida = String::with_capacity(texto.len());
        let mut palabra = String::new();
        for c in texto.chars().chain(std::iter::once(' ')) {
            if c.is_alphanumeric() || c == '_' {
                palabra.push(c);
                continue;
            }
            if !palabra.is_empty() {
                let alias = idioma.alias_de(&palabra).filter(|a| a.starts_with(|c: char| c.is_uppercase()));
                salida.push_str(alias.unwrap_or(&palabra));
                palabra.clear();
            }
            salida.push(c);
        }
        salida.pop();
        salida
    }

    pub fn tipo_local(&self, l: IdLocal) -> &Tipo {
        &self.marco_ref().locales[l.0 as usize].tipo
    }

    pub fn nuevo_local(&mut self, nombre: &str, tipo: Tipo, mutable: bool, tramo: Tramo) -> IdLocal {
        let m = self.marco();
        let id = IdLocal(m.locales.len() as u32);
        m.locales.push(Local { nombre: nombre.to_string(), tipo, mutable, tramo, referencia: false });
        m.usados.push(nombre.starts_with('_'));
        id
    }

    pub fn referir(&mut self, uso: Tramo, referido: ir::Referido, definicion: Option<Tramo>, tipo: Tipo) {
        self.ctx.programa.referencias.push(ir::Referencia { uso, definicion, tipo, referido });
    }

    pub fn referir_local(&mut self, uso: Tramo, l: IdLocal) {
        let local = self.marco_ref().locales[l.0 as usize].clone();
        let referido = ir::Referido::Local { nombre: local.nombre.clone(), mutable: local.mutable };
        self.referir(uso, referido, Some(local.tramo), local.tipo);
    }

    pub fn referir_funcion(&mut self, uso: Tramo, f: IdFuncion) {
        let fun = self.ctx.programa.funcion(f);
        let (tramo, tipo) = (fun.tramo, fun.retorno.clone());
        self.referir(uso, ir::Referido::Funcion(f), Some(tramo), tipo);
    }

    pub fn referir_tipo(&mut self, uso: Tramo, id: crate::tipos::IdTipo) {
        let tramo = self.ctx.programa.tipos[id.0 as usize].tramo;
        self.referir(uso, ir::Referido::Tipo(id), Some(tramo), Tipo::Definido(id, Vec::new()));
    }

    pub fn declarar_local(&mut self, nombre: &sintaxis::Nombre, tipo: Tipo, mutable: bool) -> IdLocal {
        if self.buscar_local_en_marco(&nombre.texto).is_some() {
            self.error("E0507", nombre.tramo, &[&nombre.texto]);
        }
        let referido = ir::Referido::Local { nombre: nombre.texto.clone(), mutable };
        self.referir(nombre.tramo, referido, Some(nombre.tramo), tipo.clone());
        let id = self.nuevo_local(&nombre.texto, tipo, mutable, nombre.tramo);
        let m = self.marco();
        if let Some(a) = m.ambitos.last_mut() {
            a.push((nombre.texto.clone(), id));
        }
        id
    }

    fn buscar_local_en_marco(&self, nombre: &str) -> Option<IdLocal> {
        let m = self.marco_ref();
        for a in m.ambitos.iter().rev() {
            if let Some((_, id)) = a.iter().rev().find(|(n, _)| n == nombre) {
                return Some(*id);
            }
        }
        None
    }

    fn buscar_local_en(&self, indice: usize, nombre: &str) -> Option<IdLocal> {
        let m = &self.marcos[indice];
        for a in m.ambitos.iter().rev() {
            if let Some((_, id)) = a.iter().rev().find(|(n, _)| n == nombre) {
                return Some(*id);
            }
        }
        None
    }

    /// Busca un local visible, capturándolo desde los marcos exteriores si hace falta.
    pub fn buscar_local(&mut self, nombre: &str) -> Option<IdLocal> {
        let n = self.marcos.len();
        for i in (0..n).rev() {
            if let Some(id) = self.buscar_local_en(i, nombre) {
                self.marcos[i].usados[id.0 as usize] = true;
                let mut actual = id;
                for j in i + 1..n {
                    actual = self.capturar(j, actual);
                }
                self.marco().usados[actual.0 as usize] = true;
                return Some(actual);
            }
        }
        None
    }

    fn capturar(&mut self, marco: usize, exterior: IdLocal) -> IdLocal {
        if let Some((_, interior)) = self.marcos[marco].capturas.iter().find(|(e, _)| *e == exterior) {
            return *interior;
        }
        let original = self.marcos[marco - 1].locales[exterior.0 as usize].clone();
        let m = &mut self.marcos[marco];
        let id = IdLocal(m.locales.len() as u32);
        m.locales.push(Local { referencia: false, ..original.clone() });
        m.usados.push(true);
        if let Some(a) = m.ambitos.first_mut() {
            a.push((original.nombre, id));
        }
        m.capturas.push((exterior, id));
        id
    }

    pub fn resolver_nombre(&mut self, nombre: &str) -> Option<Resuelto> {
        if let Some(l) = self.buscar_local(nombre) {
            return Some(Resuelto::Local(l));
        }
        if nombre == "self" {
            return None;
        }
        if let Some(s) = self.ctx.buscar(self.modulo, nombre) {
            return Some(Resuelto::Simbolo(s));
        }
        None
    }

    pub fn abrir_ambito(&mut self) {
        self.marco().ambitos.push(Vec::new());
    }

    pub fn cerrar_ambito(&mut self) {
        let m = self.marco();
        if let Some(a) = m.ambitos.pop() {
            let mut sin_usar = Vec::new();
            for (n, id) in a {
                if !m.usados[id.0 as usize] && !m.locales[id.0 as usize].referencia {
                    sin_usar.push((n, m.locales[id.0 as usize].tramo));
                }
            }
            for (n, t) in sin_usar {
                self.ctx.aviso("W0301", t, &[&n]);
            }
        }
    }

    /// Ajusta una expresión al tipo esperado, envolviendo opcionales y resultados cuando corresponde.
    pub fn coercer(&mut self, e: Expr, destino: &Tipo) -> Expr {
        if &e.tipo == destino || e.tipo.es_error() || destino.es_error() || e.tipo == Tipo::Nunca {
            return e;
        }
        if destino == &Tipo::Unidad {
            let tramo = e.tramo;
            return Expr { clase: e.clase, tipo: e.tipo, tramo };
        }
        match (destino, &e.tipo) {
            (Tipo::Lista(_), Tipo::Lista(x)) if **x == Tipo::Nunca => return Expr { tipo: destino.clone(), ..e },
            (Tipo::Opcional(_), Tipo::Opcional(x)) if **x == Tipo::Nunca => return Expr { tipo: destino.clone(), ..e },
            _ => {}
        }
        match destino {
            Tipo::Opcional(interior) => {
                if matches!(e.clase, ClaseExpr::Nada) {
                    return Expr { tipo: destino.clone(), ..e };
                }
                let tramo = e.tramo;
                let interior = self.coercer(e, interior);
                if interior.tipo.es_error() {
                    return interior;
                }
                return Expr { clase: ClaseExpr::Envolver(Box::new(interior)), tipo: destino.clone(), tramo };
            }
            Tipo::Resultado(bien, _) if !matches!(e.tipo, Tipo::Resultado(..)) => {
                let tramo = e.tramo;
                let interior = self.coercer(e, bien);
                if interior.tipo.es_error() {
                    return interior;
                }
                return Expr { clase: ClaseExpr::EnvolverBien(Box::new(interior)), tipo: destino.clone(), tramo };
            }
            _ => {}
        }
        let a = self.mostrar(destino);
        let b = self.mostrar(&e.tipo);
        self.error("E0401", e.tramo, &[&a, &b]);
        Expr { tipo: Tipo::Error, ..e }
    }

    /// Tipo escrito en el código, con los genéricos sustituidos si se está comprobando un valor por defecto.
    pub fn tipo_escrito(&mut self, t: &sintaxis::ExprTipo) -> Tipo {
        let tipo = self.ctx.resolver_tipo(self.modulo, t, &self.genericos);
        match &self.sustitucion {
            Some(args) => tipo.sustituir(args),
            None => tipo,
        }
    }

    pub fn comprobar_bloque(&mut self, b: &sintaxis::Bloque, esperado: Option<&Tipo>) -> ir::Bloque {
        self.abrir_ambito();
        let mut instrucciones = Vec::new();
        let mut valor = None;
        let mut diverge = false;
        let n = b.instrucciones.len();
        for (i, ins) in b.instrucciones.iter().enumerate() {
            if i + 1 == n
                && let ClaseInstr::Expresion(e) = &ins.clase
            {
                let ex = match esperado {
                    Some(Tipo::Unidad) if es_control(e) => self.expresion(e, Some(&Tipo::Unidad)),
                    Some(Tipo::Unidad) => self.expresion(e, None),
                    _ => self.expresion(e, esperado),
                };
                if ex.tipo == Tipo::Nunca {
                    diverge = true;
                }
                valor = Some(Box::new(ex));
                continue;
            }
            if let Some(ins) = self.instruccion(ins) {
                if matches!(ins, Instr::Devolver(..) | Instr::Salir(_) | Instr::Siguiente(_))
                    || matches!(&ins, Instr::Expresion(e) if e.tipo == Tipo::Nunca)
                    || matches!(&ins, Instr::Repetir { .. }) && self.ultimo_repetir_sin_salida
                {
                    diverge = true;
                }
                instrucciones.push(ins);
            }
        }
        self.cerrar_ambito();
        let tipo = match (&valor, diverge) {
            (_, true) => Tipo::Nunca,
            (Some(v), false) => v.tipo.clone(),
            (None, false) => Tipo::Unidad,
        };
        ir::Bloque { instrucciones, valor, tipo, tramo: b.tramo }
    }

    pub fn lugar(&mut self, e: &sintaxis::Expr, para_mutar: bool) -> Option<Lugar> {
        match &e.clase {
            AstExpr::Nombre(n) => match self.resolver_nombre(&n.texto) {
                Some(Resuelto::Local(l)) => {
                    let local = self.marco_ref().locales[l.0 as usize].clone();
                    if para_mutar && !local.mutable {
                        self.error("E0501", e.tramo, &[&local.nombre]);
                    }
                    let tipo = local.tipo.clone();
                    Some(Lugar { clase: ClaseLugar::Local(l), tipo, tramo: e.tramo })
                }
                Some(Resuelto::Simbolo(Simbolo::Global(_))) => {
                    self.error("E0501", e.tramo, &[&n.texto]);
                    None
                }
                _ => {
                    self.error("E0301", e.tramo, &[&n.texto]);
                    None
                }
            },
            AstExpr::Yo => match self.buscar_local("self") {
                Some(l) => {
                    let local = self.marco_ref().locales[l.0 as usize].clone();
                    if para_mutar && !local.mutable {
                        self.error("E0508", e.tramo, &[]);
                    }
                    let tipo = local.tipo.clone();
                    Some(Lugar { clase: ClaseLugar::Local(l), tipo, tramo: e.tramo })
                }
                None => {
                    self.error("E0419", e.tramo, &[]);
                    None
                }
            },
            AstExpr::Miembro(base, nombre) => {
                if let AstExpr::Nombre(n) = &base.clase
                    && matches!(self.resolver_nombre(&n.texto), Some(Resuelto::Simbolo(Simbolo::Modulo(_))))
                {
                    self.error("E0206", e.tramo, &[]);
                    return None;
                }
                let base = self.lugar(base, para_mutar)?;
                let (indice, tipo) = self.campo(&base.tipo, nombre)?;
                Some(Lugar { clase: ClaseLugar::Campo(Box::new(base), indice), tipo, tramo: e.tramo })
            }
            AstExpr::Indice(base, indice) => {
                let base = self.lugar(base, para_mutar)?;
                let Tipo::Lista(elemento) = base.tipo.clone() else {
                    let t = self.mostrar(&base.tipo);
                    self.error("E0407", e.tramo, &[&t]);
                    return None;
                };
                let i = self.expresion(indice, Some(&Tipo::INT));
                let i = self.coercer(i, &Tipo::INT);
                Some(Lugar { clase: ClaseLugar::Indice(Box::new(base), Box::new(i)), tipo: *elemento, tramo: e.tramo })
            }
            _ => {
                if para_mutar {
                    self.error("E0206", e.tramo, &[]);
                }
                None
            }
        }
    }

    /// Índice y tipo del campo `nombre` en un tipo registro o tupla.
    pub fn campo(&mut self, tipo: &Tipo, nombre: &sintaxis::Nombre) -> Option<(u32, Tipo)> {
        match tipo {
            Tipo::Definido(id, args) => {
                let campos = self.ctx.programa.campos_de(*id, args);
                let canonico = self.ctx.nombre_canonico(self.modulo, &nombre.texto).to_string();
                let pos = campos.iter().position(|(n, _)| *n == nombre.texto || *n == canonico);
                match pos {
                    Some(i) => {
                        let def = &self.ctx.programa.tipos[id.0 as usize];
                        if let ir::FormaTipo::Registro(c) = &def.forma
                            && !c[i].publico
                            && def.modulo != self.ctx.modulos[self.modulo].ruta
                            && def.modulo.starts_with("std")
                        {
                            self.error("E0304", nombre.tramo, &[&nombre.texto]);
                        }
                        Some((i as u32, campos[i].1.clone()))
                    }
                    None => {
                        let t = self.mostrar(tipo);
                        self.error("E0307", nombre.tramo, &[&t, &nombre.texto]);
                        None
                    }
                }
            }
            Tipo::Tupla(v) => match nombre.texto.parse::<usize>() {
                Ok(i) if i < v.len() => Some((i as u32, v[i].clone())),
                _ => {
                    let t = self.mostrar(tipo);
                    self.error("E0307", nombre.tramo, &[&t, &nombre.texto]);
                    None
                }
            },
            Tipo::Error => None,
            _ => {
                let t = self.mostrar(tipo);
                self.error("E0307", nombre.tramo, &[&t, &nombre.texto]);
                None
            }
        }
    }

    fn instruccion(&mut self, ins: &sintaxis::Instr) -> Option<Instr> {
        self.ultimo_repetir_sin_salida = false;
        match &ins.clase {
            ClaseInstr::Declaracion { mutable, nombre, tipo, valor } => {
                let tipo = tipo.as_ref().map(|t| self.tipo_escrito(t));
                let v = self.expresion(valor, tipo.as_ref());
                let v = match &tipo {
                    Some(t) => self.coercer(v, t),
                    None => v,
                };
                let t = tipo.unwrap_or_else(|| v.tipo.clone());
                if matches!(t, Tipo::Nunca | Tipo::Unidad) && tipo_no_almacenable(&v) {
                    let m = self.mostrar(&t);
                    self.error("E0421", valor.tramo, &[&m]);
                }
                let local = self.declarar_local(nombre, t, *mutable);
                Some(Instr::Declarar { local, valor: v })
            }
            ClaseInstr::Asignacion { destino, operador, valor } => {
                if operador.is_none()
                    && let AstExpr::Nombre(n) = &destino.clase
                    && self.buscar_local(&n.texto).is_none()
                    && !matches!(self.ctx.buscar(self.modulo, &n.texto), Some(Simbolo::Global(_)))
                {
                    let v = self.expresion(valor, None);
                    if tipo_no_almacenable(&v) {
                        let m = self.mostrar(&v.tipo);
                        self.error("E0421", valor.tramo, &[&m]);
                    }
                    if matches!(v.clase, ClaseExpr::Nada) || matches!(&v.clase, ClaseExpr::Lista(l) if l.is_empty()) {
                        self.error("E0405", valor.tramo, &[]);
                    }
                    let local = self.declarar_local(n, v.tipo.clone(), false);
                    return Some(Instr::Declarar { local, valor: v });
                }
                let lugar = self.lugar(destino, true)?;
                let v = match operador {
                    None => {
                        let v = self.expresion(valor, Some(&lugar.tipo));
                        self.coercer(v, &lugar.tipo)
                    }
                    Some(op) => {
                        let actual = Expr {
                            clase: ClaseExpr::Lugar(Box::new(lugar.clone())),
                            tipo: lugar.tipo.clone(),
                            tramo: destino.tramo,
                        };
                        self.binario_con(*op, actual, valor, ins.tramo, Some(&lugar.tipo))
                    }
                };
                Some(Instr::Asignar { destino: lugar, valor: v })
            }
            ClaseInstr::Expresion(e) => {
                let e = self.expresion(e, if es_control(e) { Some(&Tipo::Unidad) } else { None });
                Some(Instr::Expresion(e))
            }
            ClaseInstr::Cada { indice, variable, iterable, cuerpo } => {
                let (iter, elemento) = match &iterable.clase {
                    AstExpr::Rango { desde, hasta, inclusivo } => {
                        let (d, h) = self.operandos_numericos(desde, hasta, None);
                        if !d.tipo.es_entero() && !d.tipo.es_error() {
                            let t = self.mostrar(&d.tipo);
                            self.error("E0413", iterable.tramo, &[&t]);
                        }
                        let t = d.tipo.clone();
                        (Iterable::Rango { desde: d, hasta: h, inclusivo: *inclusivo }, t)
                    }
                    _ => {
                        let e = self.expresion(iterable, None);
                        match e.tipo.clone() {
                            Tipo::Lista(t) => (Iterable::Lista(e), *t),
                            Tipo::Texto => (Iterable::Texto(e), Tipo::Caracter),
                            Tipo::Error => (Iterable::Lista(e), Tipo::Error),
                            otro => {
                                let t = self.mostrar(&otro);
                                self.error("E0413", iterable.tramo, &[&t]);
                                (Iterable::Lista(e), Tipo::Error)
                            }
                        }
                    }
                };
                self.abrir_ambito();
                let indice = indice.as_ref().map(|n| self.declarar_local(n, Tipo::INT, false));
                let local = self.declarar_local(variable, elemento, false);
                self.marco().bucles.push(false);
                let cuerpo = self.comprobar_bloque(cuerpo, Some(&Tipo::Unidad));
                self.marco().bucles.pop();
                self.cerrar_ambito();
                Some(Instr::Cada { local, indice, iterable: iter, cuerpo })
            }
            ClaseInstr::Mientras { condicion, cuerpo } => {
                let c = self.condicion(condicion);
                self.marco().bucles.push(false);
                let cuerpo = self.comprobar_bloque(cuerpo, Some(&Tipo::Unidad));
                self.marco().bucles.pop();
                Some(Instr::Mientras { condicion: c, cuerpo })
            }
            ClaseInstr::Repetir { cuerpo } => {
                self.marco().bucles.push(false);
                let cuerpo = self.comprobar_bloque(cuerpo, Some(&Tipo::Unidad));
                let salio = self.marco().bucles.pop().unwrap_or(false);
                self.ultimo_repetir_sin_salida = !salio;
                Some(Instr::Repetir { cuerpo })
            }
            ClaseInstr::Salir => {
                match self.marco().bucles.last_mut() {
                    Some(s) => *s = true,
                    None => self.error("E0506", ins.tramo, &[]),
                }
                Some(Instr::Salir(ins.tramo))
            }
            ClaseInstr::Siguiente => {
                if self.marco().bucles.is_empty() {
                    self.error("E0506", ins.tramo, &[]);
                }
                Some(Instr::Siguiente(ins.tramo))
            }
            ClaseInstr::Devolver(valor) => {
                let retorno = self.marco_ref().retorno.clone();
                let v = match valor {
                    Some(v) => {
                        let e = self.expresion(v, Some(&retorno));
                        Some(self.coercer(e, &retorno))
                    }
                    None => {
                        if retorno != Tipo::Unidad && !retorno.es_error() {
                            let t = self.mostrar(&retorno);
                            self.error("E0412", ins.tramo, &[&t]);
                        }
                        None
                    }
                };
                Some(Instr::Devolver(v, ins.tramo))
            }
            ClaseInstr::Fallar(valor) => {
                let retorno = self.marco_ref().retorno.clone();
                let Tipo::Resultado(_, error) = &retorno else {
                    self.error("E0411", ins.tramo, &[]);
                    let _ = self.expresion(valor, None);
                    return Some(Instr::Expresion(Expr {
                        clase: ClaseExpr::Error,
                        tipo: Tipo::Nunca,
                        tramo: ins.tramo,
                    }));
                };
                let e = self.expresion(valor, Some(error));
                let e = self.coercer(e, error);
                let tramo = e.tramo;
                let envuelto = Expr { clase: ClaseExpr::EnvolverMal(Box::new(e)), tipo: retorno.clone(), tramo };
                Some(Instr::Devolver(Some(envuelto), ins.tramo))
            }
        }
    }

    pub fn condicion(&mut self, e: &sintaxis::Expr) -> Expr {
        let c = self.expresion(e, Some(&Tipo::Logico));
        if c.tipo != Tipo::Logico && !c.tipo.es_error() && c.tipo != Tipo::Nunca {
            let t = self.mostrar(&c.tipo);
            self.error("E0408", e.tramo, &[&t]);
        }
        c
    }

    /// Comprueba el cuerpo de una función ya registrada.
    pub fn comprobar_funcion(&mut self, id: IdFuncion, cuerpo: &sintaxis::Expr) {
        let f = self.ctx.programa.funcion(id).clone();
        self.nombre_funcion = f.nombre.clone();
        {
            let m = self.marco();
            m.retorno = f.retorno.clone();
            m.locales = f.locales.clone();
            m.usados = vec![true; f.locales.len()];
        }
        for (i, l) in f.locales.iter().enumerate() {
            let m = self.marco();
            if let Some(a) = m.ambitos.last_mut() {
                a.push((l.nombre.clone(), IdLocal(i as u32)));
            }
            if l.nombre != "self" {
                let referido = ir::Referido::Local { nombre: l.nombre.clone(), mutable: l.mutable };
                self.referir(l.tramo, referido, Some(l.tramo), l.tipo.clone());
            }
        }
        self.referir_funcion(f.tramo, id);
        let bloque = match &cuerpo.clase {
            AstExpr::Bloque(b) => self.comprobar_bloque(b, Some(&f.retorno)),
            _ => {
                self.abrir_ambito();
                let e = self.expresion(cuerpo, Some(&f.retorno));
                self.cerrar_ambito();
                ir::Bloque { instrucciones: Vec::new(), tipo: e.tipo.clone(), tramo: e.tramo, valor: Some(Box::new(e)) }
            }
        };
        let bloque = self.ajustar_bloque(bloque, &f.retorno);
        let marco = self.marcos.pop().unwrap_or_else(|| unreachable!());
        let fun = &mut self.ctx.programa.funciones[id.0 as usize];
        fun.locales = marco.locales;
        fun.cuerpo = Some(bloque);
    }

    pub fn ajustar_bloque(&mut self, mut bloque: ir::Bloque, retorno: &Tipo) -> ir::Bloque {
        if bloque.tipo == Tipo::Nunca || retorno == &Tipo::Unidad {
            return bloque;
        }
        match bloque.valor.take() {
            Some(v) if v.tipo == Tipo::Unidad && !retorno.es_error() => {
                let t = self.mostrar(retorno);
                self.error("E0412", v.tramo, &[&t]);
                bloque.valor = Some(v);
            }
            Some(v) => {
                let v = self.coercer(*v, retorno);
                bloque.tipo = v.tipo.clone();
                bloque.valor = Some(Box::new(v));
            }
            None => {
                if !retorno.es_error() {
                    let t = self.mostrar(retorno);
                    let tramo = Tramo::vacio_en(bloque.tramo.archivo, bloque.tramo.fin.saturating_sub(1));
                    self.error("E0412", tramo, &[&t]);
                }
            }
        }
        bloque
    }
}

fn tipo_no_almacenable(e: &Expr) -> bool {
    matches!(e.tipo, Tipo::Unidad | Tipo::Nunca) && !e.tipo.es_error()
}

fn es_control(e: &sintaxis::Expr) -> bool {
    matches!(e.clase, sintaxis::ClaseExpr::Si { .. } | sintaxis::ClaseExpr::Segun { .. })
}
