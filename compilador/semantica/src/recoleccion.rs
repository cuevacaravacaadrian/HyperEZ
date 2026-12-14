use crate::contexto::{Contexto, CuerpoPendiente, Entrada, InfoModulo, ModuloEntrada, Pendiente, Simbolo};
use crate::ir::{
    Campo, DefInterfaz, DefTipo, Externo, Firma, FormaTipo, Funcion, Global, IdFuncion, IdGlobal, InterfazNativa,
    Local, Variante,
};
use crate::nativas;
use crate::programa::{ClaveTipo, Programa};
use crate::tipos::{Entero, IdInterfaz, IdTipo, Tipo};
use fuente::Tramo;
use sintaxis::{ClaseElemento, ClaseExpr, ClaseTipo, CuerpoTipo, ExprTipo};
use std::collections::HashMap;

pub(crate) struct MetodoPendiente<'a> {
    pub funcion: IdFuncion,
    pub modulo: usize,
    pub ast: &'a sintaxis::Funcion,
    pub publico: bool,
}

pub(crate) struct ConstantePendiente<'a> {
    pub global: IdGlobal,
    pub modulo: usize,
    pub ast: &'a sintaxis::Constante,
}

pub(crate) type DatosExterno = (Option<String>, Vec<sintaxis::Atributo>);

pub(crate) struct Recoleccion<'a> {
    pub metodos: Vec<MetodoPendiente<'a>>,
    pub constantes: Vec<ConstantePendiente<'a>>,
    pub funciones: Vec<(IdFuncion, usize, &'a sintaxis::Funcion, Option<DatosExterno>)>,
    pub tipos: Vec<(IdTipo, usize, &'a sintaxis::DefTipo)>,
    pub interfaces: Vec<(IdInterfaz, usize, &'a sintaxis::DefTipo)>,
}

fn funcion_vacia(nombre: String, modulo: String, tramo: Tramo, publica: bool) -> Funcion {
    Funcion {
        nombre,
        modulo,
        genericos: Vec::new(),
        parametros: Vec::new(),
        locales: Vec::new(),
        retorno: Tipo::Unidad,
        cuerpo: None,
        externo: None,
        receptor: None,
        muta: false,
        publica,
        tramo,
        capturas: Vec::new(),
        es_cierre: false,
        documentacion: None,
        prueba: None,
    }
}

impl<'a> Contexto<'a> {
    pub fn nuevo(entradas: &'a [ModuloEntrada<'a>]) -> Self {
        let modulos = entradas
            .iter()
            .map(|e| InfoModulo { ruta: e.ruta.clone(), idioma: e.idioma, ambito: HashMap::new(), usados: Vec::new() })
            .collect();
        let mut preludio = HashMap::new();
        for (nombre, e) in [
            ("Int", Entero::I64),
            ("I8", Entero::I8),
            ("I16", Entero::I16),
            ("I32", Entero::I32),
            ("I64", Entero::I64),
            ("U8", Entero::U8),
            ("U16", Entero::U16),
            ("U32", Entero::U32),
            ("U64", Entero::U64),
        ] {
            preludio.insert(nombre.to_string(), Simbolo::Primitivo(Tipo::Entero(e)));
        }
        preludio.insert("F32".into(), Simbolo::Primitivo(Tipo::Decimal(32)));
        preludio.insert("F64".into(), Simbolo::Primitivo(Tipo::Decimal(64)));
        preludio.insert("Bool".into(), Simbolo::Primitivo(Tipo::Logico));
        preludio.insert("Char".into(), Simbolo::Primitivo(Tipo::Caracter));
        preludio.insert("Text".into(), Simbolo::Primitivo(Tipo::Texto));
        preludio.insert("List".into(), Simbolo::Lista);
        preludio.insert("Ptr".into(), Simbolo::Puntero);
        preludio.insert("Option".into(), Simbolo::Opcion);
        preludio.insert("Result".into(), Simbolo::Resultado);
        for (nombre, nativa) in nativas::GLOBALES {
            preludio.insert(nombre.to_string(), Simbolo::Nativa(*nativa));
        }
        let mut programa = Programa::default();
        for (nombre, nativa) in [
            ("Equatable", InterfazNativa::Igualable),
            ("Comparable", InterfazNativa::Ordenable),
            ("Numeric", InterfazNativa::Numerica),
        ] {
            let id = IdInterfaz(programa.interfaces.len() as u32);
            programa.interfaces.push(DefInterfaz {
                nombre: nombre.into(),
                modulo: String::new(),
                metodos: Vec::new(),
                tramo: Tramo::default(),
                nativa: Some(nativa),
            });
            preludio.insert(nombre.into(), Simbolo::Interfaz(id));
        }
        Contexto {
            programa,
            modulos,
            entradas,
            diagnosticos: Vec::new(),
            preludio,
            pendientes: Vec::new(),
            genericos_tipo: HashMap::new(),
            parametros_tipo: HashMap::new(),
            aislado: false,
        }
    }

    fn declarar(&mut self, modulo: usize, nombre: &str, simbolo: Simbolo, publico: bool, tramo: Tramo) {
        if let Some(previo) = self.modulos[modulo].ambito.get(nombre) {
            let t = previo.tramo;
            let d = fuente::Diagnostico::error("E0302", tramo).con(nombre).nota("N0001", Some(t), Vec::new());
            self.diagnosticos.push(d);
            return;
        }
        self.modulos[modulo].ambito.insert(nombre.to_string(), Entrada { simbolo, publico, tramo });
    }

    pub fn recolectar(&mut self) -> Recoleccion<'a> {
        let mut r = Recoleccion {
            metodos: Vec::new(),
            constantes: Vec::new(),
            funciones: Vec::new(),
            tipos: Vec::new(),
            interfaces: Vec::new(),
        };
        let entradas = self.entradas;
        for (m, entrada) in entradas.iter().enumerate() {
            let ruta = entrada.ruta.clone();
            for el in &entrada.modulo.elementos {
                match &el.clase {
                    ClaseElemento::Uso(_) => {}
                    ClaseElemento::Tipo(def) => match &def.cuerpo {
                        CuerpoTipo::Interfaz(_) => {
                            let id = IdInterfaz(self.programa.interfaces.len() as u32);
                            self.programa.interfaces.push(DefInterfaz {
                                nombre: def.nombre.texto.clone(),
                                modulo: ruta.clone(),
                                metodos: Vec::new(),
                                tramo: def.nombre.tramo,
                                nativa: None,
                            });
                            self.declarar(m, &def.nombre.texto, Simbolo::Interfaz(id), el.publico, def.nombre.tramo);
                            r.interfaces.push((id, m, def));
                        }
                        _ => {
                            let id = IdTipo(self.programa.tipos.len() as u32);
                            let genericos: Vec<String> = def.genericos.iter().map(|g| g.nombre.texto.clone()).collect();
                            self.genericos_tipo.insert(id, genericos.clone());
                            self.parametros_tipo.insert(id, (m, &def.genericos));
                            self.programa.tipos.push(DefTipo {
                                nombre: def.nombre.texto.clone(),
                                modulo: ruta.clone(),
                                genericos,
                                forma: FormaTipo::Registro(Vec::new()),
                                publico: el.publico,
                                tramo: def.nombre.tramo,
                                documentacion: el.documentacion.clone(),
                            });
                            self.declarar(m, &def.nombre.texto, Simbolo::Tipo(id), el.publico, def.nombre.tramo);
                            r.tipos.push((id, m, def));
                        }
                    },
                    ClaseElemento::Funcion(f) => {
                        let id = IdFuncion(self.programa.funciones.len() as u32);
                        let mut fun = funcion_vacia(f.nombre.texto.clone(), ruta.clone(), f.nombre.tramo, el.publico);
                        fun.documentacion = el.documentacion.clone();
                        self.programa.funciones.push(fun);
                        if f.receptor.is_some() {
                            r.metodos.push(MetodoPendiente { funcion: id, modulo: m, ast: f, publico: el.publico });
                        } else {
                            self.declarar(m, &f.nombre.texto, Simbolo::Funcion(id), el.publico, f.nombre.tramo);
                        }
                        r.funciones.push((id, m, f, None));
                    }
                    ClaseElemento::Constante(c) => {
                        let id = IdGlobal(self.programa.globales.len() as u32);
                        self.programa.globales.push(Global {
                            nombre: c.nombre.texto.clone(),
                            modulo: ruta.clone(),
                            tipo: Tipo::Error,
                            valor: crate::ir::Expr::error(c.nombre.tramo),
                            tramo: c.nombre.tramo,
                        });
                        self.declarar(m, &c.nombre.texto, Simbolo::Global(id), el.publico, c.nombre.tramo);
                        r.constantes.push(ConstantePendiente { global: id, modulo: m, ast: c });
                    }
                    ClaseElemento::Externo(ext) => {
                        if self.restringido(m) {
                            self.error("E0313", el.tramo, &["extern"]);
                        }
                        for (f, tramo, atributos) in &ext.funciones {
                            let id = IdFuncion(self.programa.funciones.len() as u32);
                            let fun = funcion_vacia(f.nombre.texto.clone(), ruta.clone(), *tramo, el.publico);
                            self.programa.funciones.push(fun);
                            self.declarar(m, &f.nombre.texto, Simbolo::Funcion(id), el.publico, f.nombre.tramo);
                            r.funciones.push((id, m, f, Some((ext.biblioteca.clone(), atributos.clone()))));
                        }
                    }
                    ClaseElemento::Prueba(p) => {
                        let id = IdFuncion(self.programa.funciones.len() as u32);
                        let mut fun = funcion_vacia(
                            format!("prueba_{}", self.programa.pruebas.len()),
                            ruta.clone(),
                            el.tramo,
                            false,
                        );
                        fun.prueba = Some(p.nombre.clone());
                        self.programa.funciones.push(fun);
                        self.programa.pruebas.push(id);
                        self.pendientes.push(Pendiente {
                            funcion: id,
                            modulo: m,
                            cuerpo: CuerpoPendiente::Prueba(&p.cuerpo),
                            genericos: Vec::new(),
                        });
                    }
                }
            }
        }
        r
    }

    pub fn resolver_usos(&mut self) {
        let entradas = self.entradas;
        for (m, entrada) in entradas.iter().enumerate() {
            for el in &entrada.modulo.elementos {
                let ClaseElemento::Uso(uso) = &el.clase else { continue };
                let literales: Vec<String> = uso.ruta.iter().map(|n| n.texto.clone()).collect();
                let canonicos: Vec<String> =
                    uso.ruta.iter().map(|n| self.nombre_canonico(m, &n.texto).to_string()).collect();
                let existe = |s: &[String]| self.modulo_por_ruta(&s.join(".")).is_some();
                let padre_literal = literales.len() > 1 && existe(&literales[..literales.len() - 1]);
                let segmentos =
                    if existe(&literales) || (padre_literal && !existe(&canonicos)) { literales } else { canonicos };
                let tramo = uso.ruta[0].tramo.unir(uso.ruta[uso.ruta.len() - 1].tramo);
                let ruta = segmentos.join(".");
                let destino = match self.modulo_por_ruta(&ruta) {
                    Some(d) => Some((d, None)),
                    None if segmentos.len() > 1 && uso.seleccion.is_none() => {
                        let padre = segmentos[..segmentos.len() - 1].join(".");
                        self.modulo_por_ruta(&padre).map(|d| (d, Some(uso.ruta[uso.ruta.len() - 1].clone())))
                    }
                    None => None,
                };
                let Some((destino, elemento)) = destino else {
                    self.error("E0303", tramo, &[&ruta]);
                    continue;
                };
                if self.restringido(m) && crate::AISLADOS.contains(&self.modulos[destino].ruta.as_str()) {
                    let destino_ruta = self.modulos[destino].ruta.clone();
                    self.error("E0312", tramo, &[&destino_ruta]);
                }
                if let Some(nombre) = elemento {
                    self.importar_elemento(m, destino, &nombre, uso.alias.as_ref(), el.publico);
                    continue;
                }
                match &uso.seleccion {
                    Some(lista) => {
                        for (nombre, alias) in lista {
                            self.importar_elemento(m, destino, nombre, alias.as_ref(), el.publico);
                        }
                    }
                    None => {
                        let local = uso.alias.as_ref().unwrap_or(&uso.ruta[uso.ruta.len() - 1]);
                        self.modulos[m].usados.push((local.texto.clone(), local.tramo));
                        self.declarar(m, &local.texto, Simbolo::Modulo(destino), el.publico, local.tramo);
                    }
                }
            }
        }
    }

    fn importar_elemento(
        &mut self,
        m: usize,
        destino: usize,
        nombre: &sintaxis::Nombre,
        alias: Option<&sintaxis::Nombre>,
        publico: bool,
    ) {
        match self.buscar_en_modulo(m, destino, &nombre.texto) {
            Some((simbolo, true)) => {
                let local = alias.unwrap_or(nombre);
                self.declarar(m, &local.texto, simbolo, publico, local.tramo);
            }
            Some((_, false)) => self.error("E0304", nombre.tramo, &[&nombre.texto]),
            None => {
                let ruta = self.modulos[destino].ruta.clone();
                self.error("E0310", nombre.tramo, &[&nombre.texto, &ruta]);
            }
        }
    }

    /// Convierte un tipo escrito en el código en un tipo resuelto.
    pub fn resolver_tipo(&mut self, m: usize, t: &ExprTipo, genericos: &[String]) -> Tipo {
        match &t.clase {
            ClaseTipo::Nombre(ruta, args) => {
                let args_resueltos: Vec<Tipo> = args.iter().map(|a| self.resolver_tipo(m, a, genericos)).collect();
                if ruta.len() == 1
                    && let Some(i) = genericos.iter().position(|g| *g == ruta[0].texto)
                {
                    if !args.is_empty() {
                        self.error("E0416", t.tramo, &[&ruta[0].texto, "0", &args.len().to_string()]);
                    }
                    return Tipo::Parametro(i as u32, ruta[0].texto.clone());
                }
                let simbolo = self.resolver_ruta(m, ruta);
                let Some(simbolo) = simbolo else { return Tipo::Error };
                let nombre = ruta.iter().map(|n| n.texto.as_str()).collect::<Vec<_>>().join(".");
                let aridad = |esperada: usize, ctx: &mut Contexto, args: Vec<Tipo>| -> Option<Vec<Tipo>> {
                    if args.len() != esperada {
                        ctx.error("E0416", t.tramo, &[&nombre, &esperada.to_string(), &args.len().to_string()]);
                        None
                    } else {
                        Some(args)
                    }
                };
                match simbolo {
                    Simbolo::Primitivo(p) => match aridad(0, self, args_resueltos) {
                        Some(_) => p,
                        None => Tipo::Error,
                    },
                    Simbolo::Lista => match aridad(1, self, args_resueltos) {
                        Some(mut a) => Tipo::Lista(Box::new(a.remove(0))),
                        None => Tipo::Error,
                    },
                    Simbolo::Puntero => match aridad(1, self, args_resueltos) {
                        Some(mut a) => Tipo::Puntero(Box::new(a.remove(0))),
                        None => Tipo::Error,
                    },
                    Simbolo::Opcion => match aridad(1, self, args_resueltos) {
                        Some(mut a) => Tipo::Opcional(Box::new(a.remove(0))),
                        None => Tipo::Error,
                    },
                    Simbolo::Resultado => match aridad(2, self, args_resueltos) {
                        Some(mut a) => {
                            let e = a.remove(1);
                            Tipo::Resultado(Box::new(a.remove(0)), Box::new(e))
                        }
                        None => Tipo::Error,
                    },
                    Simbolo::Tipo(id) => {
                        if let Some(ultimo) = ruta.last() {
                            let def = self.programa.tipos[id.0 as usize].tramo;
                            self.programa.referencias.push(crate::ir::Referencia {
                                uso: ultimo.tramo,
                                definicion: Some(def),
                                tipo: Tipo::Definido(id, Vec::new()),
                                referido: crate::ir::Referido::Tipo(id),
                            });
                        }
                        let n = self.genericos_tipo.get(&id).map(|g| g.len()).unwrap_or(0);
                        match aridad(n, self, args_resueltos) {
                            Some(a) => Tipo::Definido(id, a),
                            None => Tipo::Error,
                        }
                    }
                    _ => {
                        self.error("E0305", t.tramo, &[&nombre]);
                        Tipo::Error
                    }
                }
            }
            ClaseTipo::Lista(e) => Tipo::Lista(Box::new(self.resolver_tipo(m, e, genericos))),
            ClaseTipo::Opcional(e) => Tipo::Opcional(Box::new(self.resolver_tipo(m, e, genericos))),
            ClaseTipo::Resultado(a, b) => Tipo::Resultado(
                Box::new(self.resolver_tipo(m, a, genericos)),
                Box::new(self.resolver_tipo(m, b, genericos)),
            ),
            ClaseTipo::Funcion(p, r) => {
                let p = p.iter().map(|x| self.resolver_tipo(m, x, genericos)).collect();
                let r = match r {
                    Some(r) => self.resolver_tipo(m, r, genericos),
                    None => Tipo::Unidad,
                };
                Tipo::Funcion(p, Box::new(r))
            }
            ClaseTipo::Tupla(v) if v.is_empty() => Tipo::Unidad,
            ClaseTipo::Tupla(v) => Tipo::Tupla(v.iter().map(|x| self.resolver_tipo(m, x, genericos)).collect()),
            ClaseTipo::Error => Tipo::Error,
        }
    }

    /// Resuelve una ruta `a.b.c` a un símbolo, atravesando módulos.
    pub fn resolver_ruta(&mut self, m: usize, ruta: &[sintaxis::Nombre]) -> Option<Simbolo> {
        let Some(mut simbolo) = self.buscar(m, &ruta[0].texto) else {
            self.error("E0301", ruta[0].tramo, &[&ruta[0].texto]);
            return None;
        };
        for n in &ruta[1..] {
            let Simbolo::Modulo(sub) = simbolo else {
                self.error("E0303", n.tramo, &[&n.texto]);
                return None;
            };
            match self.buscar_en_modulo(m, sub, &n.texto) {
                Some((s, true)) => simbolo = s,
                Some((_, false)) => {
                    self.error("E0304", n.tramo, &[&n.texto]);
                    return None;
                }
                None => {
                    let r = self.modulos[sub].ruta.clone();
                    self.error("E0310", n.tramo, &[&n.texto, &r]);
                    return None;
                }
            }
        }
        Some(simbolo)
    }

    fn cotas(&mut self, m: usize, g: &sintaxis::ParamGenerico) -> Vec<IdInterfaz> {
        let mut cotas = Vec::new();
        for c in &g.cotas {
            if let ClaseTipo::Nombre(ruta, _) = &c.clase {
                match self.resolver_ruta(m, ruta) {
                    Some(Simbolo::Interfaz(i)) => cotas.push(i),
                    Some(_) => {
                        let n = ruta.iter().map(|n| n.texto.as_str()).collect::<Vec<_>>().join(".");
                        self.error("E0311", c.tramo, &[&n]);
                    }
                    None => {}
                }
            }
        }
        cotas
    }

    pub fn resolver_firmas(&mut self, r: &Recoleccion<'a>) {
        for (id, m, def) in &r.tipos {
            let genericos: Vec<String> = def.genericos.iter().map(|g| g.nombre.texto.clone()).collect();
            let forma = match &def.cuerpo {
                CuerpoTipo::Registro(campos) => FormaTipo::Registro(
                    campos
                        .iter()
                        .map(|c| Campo {
                            nombre: c.nombre.texto.clone(),
                            tipo: self.resolver_tipo(*m, &c.tipo, &genericos),
                            valor: c.valor.clone(),
                            tramo: c.nombre.tramo,
                            publico: c.publico,
                        })
                        .collect(),
                ),
                CuerpoTipo::Eleccion(variantes) => FormaTipo::Eleccion(
                    variantes
                        .iter()
                        .map(|v| Variante {
                            nombre: v.nombre.texto.clone(),
                            tramo: v.nombre.tramo,
                            campos: v
                                .campos
                                .iter()
                                .map(|c| Campo {
                                    nombre: c.nombre.texto.clone(),
                                    tipo: self.resolver_tipo(*m, &c.tipo, &genericos),
                                    valor: None,
                                    tramo: c.nombre.tramo,
                                    publico: true,
                                })
                                .collect(),
                        })
                        .collect(),
                ),
                CuerpoTipo::Interfaz(_) => continue,
            };
            self.comprobar_duplicados(&forma);
            self.programa.tipos[id.0 as usize].forma = forma;
        }
        for (id, m, def) in &r.interfaces {
            let CuerpoTipo::Interfaz(firmas) = &def.cuerpo else { continue };
            let metodos = firmas
                .iter()
                .map(|f| Firma {
                    nombre: f.nombre.texto.clone(),
                    parametros: f
                        .parametros
                        .iter()
                        .map(|p| (p.nombre.texto.clone(), self.resolver_tipo(*m, &p.tipo, &[]), p.mutable))
                        .collect(),
                    retorno: match &f.retorno {
                        Some(t) => self.resolver_tipo(*m, t, &[]),
                        None => Tipo::Unidad,
                    },
                    muta: f.muta,
                })
                .collect();
            self.programa.interfaces[id.0 as usize].metodos = metodos;
        }
        for (id, m, f, externo) in &r.funciones {
            self.resolver_funcion(*id, *m, f, externo.as_ref());
        }
        for mp in &r.metodos {
            let f = &self.programa.funciones[mp.funcion.0 as usize];
            let Some(receptor) = f.receptor.clone() else { continue };
            let Some(clave) = ClaveTipo::de(&receptor) else { continue };
            let nombre = mp.ast.nombre.texto.clone();
            let tabla = self.programa.metodos.entry(clave).or_default();
            if let std::collections::hash_map::Entry::Vacant(e) = tabla.entry(nombre.clone()) {
                e.insert(mp.funcion);
            } else {
                self.error("E0302", mp.ast.nombre.tramo, &[&nombre]);
            }
            let _ = mp.publico;
            let _ = mp.modulo;
        }
    }

    fn comprobar_duplicados(&mut self, forma: &FormaTipo) {
        let mut vistos: Vec<(&str, Tramo)> = Vec::new();
        let nombres: Vec<(&str, Tramo)> = match forma {
            FormaTipo::Registro(c) => c.iter().map(|c| (c.nombre.as_str(), c.tramo)).collect(),
            FormaTipo::Eleccion(v) => v.iter().map(|v| (v.nombre.as_str(), v.tramo)).collect(),
        };
        let mut errores = Vec::new();
        for (n, t) in nombres {
            if vistos.iter().any(|(v, _)| *v == n) {
                errores.push((n.to_string(), t));
            }
            vistos.push((n, t));
        }
        for (n, t) in errores {
            self.error("E0302", t, &[&n]);
        }
    }

    fn resolver_funcion(&mut self, id: IdFuncion, m: usize, f: &'a sintaxis::Funcion, externo: Option<&DatosExterno>) {
        let mut genericos: Vec<(String, Vec<IdInterfaz>)> = Vec::new();
        let mut receptor_tipo = None;
        if let Some(rec) = &f.receptor {
            let implicitos = match self.buscar(m, &rec.tipo.texto) {
                Some(Simbolo::Tipo(t)) if rec.genericos.is_empty() => self.parametros_tipo.get(&t).copied(),
                _ => None,
            };
            match implicitos {
                Some((mt, gs)) => {
                    for g in gs {
                        let c = self.cotas(mt, g);
                        genericos.push((g.nombre.texto.clone(), c));
                    }
                }
                None => {
                    for g in &rec.genericos {
                        let c = self.cotas(m, g);
                        genericos.push((g.nombre.texto.clone(), c));
                    }
                }
            }
            let nombres: Vec<String> = genericos.iter().map(|g| g.0.clone()).collect();
            let params: Vec<Tipo> =
                nombres.iter().enumerate().map(|(i, n)| Tipo::Parametro(i as u32, n.clone())).collect();
            receptor_tipo = match self.buscar(m, &rec.tipo.texto) {
                Some(Simbolo::Tipo(t)) => {
                    let esperados = self.genericos_tipo.get(&t).map(|g| g.len()).unwrap_or(0);
                    if esperados != params.len() {
                        self.error(
                            "E0416",
                            rec.tipo.tramo,
                            &[&rec.tipo.texto, &esperados.to_string(), &params.len().to_string()],
                        );
                        Some(Tipo::Error)
                    } else {
                        Some(Tipo::Definido(t, params))
                    }
                }
                Some(Simbolo::Primitivo(p)) if params.is_empty() => Some(p),
                Some(Simbolo::Lista) if params.len() == 1 => Some(Tipo::Lista(Box::new(params[0].clone()))),
                Some(Simbolo::Opcion) if params.len() == 1 => Some(Tipo::Opcional(Box::new(params[0].clone()))),
                Some(Simbolo::Resultado) if params.len() == 2 => {
                    Some(Tipo::Resultado(Box::new(params[0].clone()), Box::new(params[1].clone())))
                }
                Some(Simbolo::Puntero) if params.len() == 1 => Some(Tipo::Puntero(Box::new(params[0].clone()))),
                Some(_) => {
                    self.error("E0305", rec.tipo.tramo, &[&rec.tipo.texto]);
                    Some(Tipo::Error)
                }
                None => {
                    self.error("E0301", rec.tipo.tramo, &[&rec.tipo.texto]);
                    Some(Tipo::Error)
                }
            };
        }
        for g in &f.genericos {
            let c = self.cotas(m, g);
            genericos.push((g.nombre.texto.clone(), c));
        }
        let nombres: Vec<String> = genericos.iter().map(|g| g.0.clone()).collect();
        let mut locales = Vec::new();
        let mut parametros = Vec::new();
        if let Some(rt) = &receptor_tipo {
            parametros.push(crate::ir::IdLocal(0));
            locales.push(Local {
                nombre: "self".into(),
                tipo: rt.clone(),
                mutable: f.muta,
                tramo: f.nombre.tramo,
                referencia: f.muta,
            });
        }
        for p in &f.parametros {
            let tipo = self.resolver_tipo(m, &p.tipo, &nombres);
            parametros.push(crate::ir::IdLocal(locales.len() as u32));
            locales.push(Local {
                nombre: p.nombre.texto.clone(),
                tipo,
                mutable: p.mutable,
                tramo: p.nombre.tramo,
                referencia: p.mutable,
            });
        }
        let retorno = match &f.retorno {
            Some(t) => self.resolver_tipo(m, t, &nombres),
            None => Tipo::Unidad,
        };
        let externo = externo.map(|(biblioteca, atributos)| {
            let mut simbolo = f.nombre.texto.clone();
            for a in atributos {
                if self.nombre_canonico(m, &a.nombre.texto) == "name"
                    && let Some(sintaxis::Expr { clase: ClaseExpr::Texto(s), .. }) = a.argumentos.first()
                {
                    simbolo = s.clone();
                }
            }
            Externo { simbolo, biblioteca: biblioteca.clone(), variadica: f.variadica }
        });
        let es_externo = externo.is_some();
        let fun = &mut self.programa.funciones[id.0 as usize];
        fun.genericos = genericos;
        fun.parametros = parametros;
        fun.locales = locales;
        fun.retorno = retorno;
        fun.externo = externo;
        fun.receptor = receptor_tipo;
        fun.muta = f.muta;
        if !es_externo || f.cuerpo.is_some() {
            self.pendientes.push(Pendiente {
                funcion: id,
                modulo: m,
                cuerpo: CuerpoPendiente::Funcion(f),
                genericos: nombres,
            });
        }
    }
}
