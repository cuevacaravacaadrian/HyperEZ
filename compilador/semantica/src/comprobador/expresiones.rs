use super::{Comprobador, Marco, Resuelto};
use crate::contexto::Simbolo;
use crate::ir::{self, ClaseExpr, Expr, FormaTipo, IdFuncion, InterfazNativa, Local};
use crate::tipos::{Entero, Tipo};
use fuente::Tramo;
use sintaxis::{ClaseExpr as A, OpBinario, OpUnario, ParteTexto};

fn es_literal_numerico(e: &sintaxis::Expr) -> bool {
    match &e.clase {
        A::Entero(_) | A::Decimal(_) => true,
        A::Unario(OpUnario::Negativo, x) => es_literal_numerico(x),
        _ => false,
    }
}

impl Comprobador<'_, '_> {
    pub fn expresion(&mut self, e: &sintaxis::Expr, esperado: Option<&Tipo>) -> Expr {
        let r = self.expresion_sin_registro(e, esperado);
        if !r.tipo.es_error() {
            self.ctx.programa.tipos_expresion.push((r.tramo, r.tipo.clone()));
        }
        r
    }

    fn expresion_sin_registro(&mut self, e: &sintaxis::Expr, esperado: Option<&Tipo>) -> Expr {
        let tramo = e.tramo;
        let hecho = |clase: ClaseExpr, tipo: Tipo| Expr { clase, tipo, tramo };
        match &e.clase {
            A::Entero(v) => self.literal_entero(*v as i128, esperado, tramo),
            A::Decimal(v) => {
                let tipo = match esperado.map(desopcional) {
                    Some(Tipo::Decimal(b)) => Tipo::Decimal(*b),
                    _ => Tipo::F64,
                };
                hecho(ClaseExpr::Decimal(*v), tipo)
            }
            A::Texto(t) => hecho(ClaseExpr::Texto(t.clone()), Tipo::Texto),
            A::ConTipos(..) => {
                self.error("E0405", tramo, &[]);
                Expr::error(tramo)
            }
            A::Caracter(c) => hecho(ClaseExpr::Caracter(*c), Tipo::Caracter),
            A::Logico(b) => hecho(ClaseExpr::Logico(*b), Tipo::Logico),
            A::Nada => match esperado {
                Some(t @ Tipo::Opcional(_)) => hecho(ClaseExpr::Nada, t.clone()),
                Some(Tipo::Error) => Expr::error(tramo),
                Some(t) => {
                    let m = self.mostrar(t);
                    self.error("E0401", tramo, &[&m, "none"]);
                    Expr::error(tramo)
                }
                None => hecho(ClaseExpr::Nada, Tipo::Opcional(Box::new(Tipo::Nunca))),
            },
            A::Interpolacion(partes) => {
                let mut v = Vec::new();
                for p in partes {
                    match p {
                        ParteTexto::Literal(s) => v.push(hecho(ClaseExpr::Texto(s.clone()), Tipo::Texto)),
                        ParteTexto::Expresion(x) => {
                            let x = self.expresion(x, None);
                            v.push(self.a_texto(x));
                        }
                    }
                }
                hecho(ClaseExpr::Interpolacion(v), Tipo::Texto)
            }
            A::Nombre(n) => self.nombre(n, esperado),
            A::Yo => match self.buscar_local("self") {
                Some(l) => {
                    let t = self.tipo_local(l).clone();
                    hecho(ClaseExpr::Local(l), t)
                }
                None => {
                    self.error("E0419", tramo, &[]);
                    Expr::error(tramo)
                }
            },
            A::Miembro(base, nombre) => self.miembro(base, nombre, esperado, tramo),
            A::MiembroImplicito(nombre) => self.miembro_implicito(nombre, esperado, &[], tramo),
            A::Llamada { funcion, argumentos, muta } => self.llamada(funcion, argumentos, *muta, esperado, tramo),
            A::Indice(base, indice) => {
                let b = self.expresion(base, None);
                match b.tipo.clone() {
                    Tipo::Lista(t) => {
                        let i = self.expresion(indice, Some(&Tipo::INT));
                        let i = self.coercer(i, &Tipo::INT);
                        hecho(ClaseExpr::Indice(Box::new(b), Box::new(i)), *t)
                    }
                    Tipo::Error => Expr::error(tramo),
                    otro => {
                        let t = self.mostrar(&otro);
                        self.error("E0407", tramo, &[&t]);
                        Expr::error(tramo)
                    }
                }
            }
            A::Unario(op, x) => self.unario(*op, x, esperado, tramo),
            A::Binario(op, izq, der) => {
                if matches!(op, OpBinario::Y | OpBinario::O) {
                    let a = self.condicion(izq);
                    let b = self.condicion(der);
                    return hecho(ClaseExpr::Binario(*op, Box::new(a), Box::new(b)), Tipo::Logico);
                }
                let a = if es_literal_numerico(izq) && !es_literal_numerico(der) {
                    let b = self.expresion(der, esperado.filter(|t| t.es_numerico()));
                    let a = self.expresion(izq, Some(&b.tipo));
                    return self.binario_tipado(*op, a, b, tramo);
                } else {
                    let pista = if op.es_comparacion() { None } else { esperado };
                    self.expresion(izq, pista)
                };
                self.binario_con(*op, a, der, tramo, esperado)
            }
            A::Rango { .. } => {
                self.error("E0422", tramo, &[]);
                Expr::error(tramo)
            }
            A::Conversion(x, t) => {
                let destino = self.tipo_escrito(t);
                let pista = if destino.es_numerico() && es_literal_numerico(x) { Some(&destino) } else { None };
                let v = self.expresion(x, pista);
                self.conversion(v, destino, tramo)
            }
            A::Propagar(x) => self.propagar(x, tramo),
            A::Alternativa(izq, der) => {
                let a = self.expresion(izq, esperado.map(|t| Tipo::Opcional(Box::new(t.clone()))).as_ref());
                let interior = match &a.tipo {
                    Tipo::Opcional(t) => (**t).clone(),
                    Tipo::Resultado(t, _) => (**t).clone(),
                    Tipo::Error => return Expr::error(tramo),
                    otro => {
                        let m = self.mostrar(otro);
                        self.error("E0423", izq.tramo, &[&m]);
                        return Expr::error(tramo);
                    }
                };
                let objetivo =
                    if interior == Tipo::Nunca { esperado.cloned().unwrap_or(Tipo::Nunca) } else { interior };
                let b = self.expresion(der, Some(&objetivo));
                let objetivo = if objetivo == Tipo::Nunca { b.tipo.clone() } else { objetivo };
                let b = self.coercer(b, &objetivo);
                hecho(ClaseExpr::Alternativa(Box::new(a), Box::new(b)), objetivo)
            }
            A::Lista(elementos) => {
                let elemento_esperado = match esperado {
                    Some(Tipo::Lista(t)) => Some((**t).clone()),
                    _ => None,
                };
                let mut v = Vec::new();
                let mut tipo = elemento_esperado.clone();
                for x in elementos {
                    let ex = self.expresion(x, tipo.as_ref());
                    let ex = match &tipo {
                        Some(t) => self.coercer(ex, t),
                        None => {
                            tipo = Some(ex.tipo.clone());
                            ex
                        }
                    };
                    v.push(ex);
                }
                let t = tipo.unwrap_or(Tipo::Nunca);
                hecho(ClaseExpr::Lista(v), Tipo::Lista(Box::new(t)))
            }
            A::Tupla(elementos) => {
                if elementos.is_empty() {
                    return hecho(ClaseExpr::Unidad, Tipo::Unidad);
                }
                let esperados: Vec<Option<Tipo>> = match esperado {
                    Some(Tipo::Tupla(ts)) if ts.len() == elementos.len() => ts.iter().cloned().map(Some).collect(),
                    _ => vec![None; elementos.len()],
                };
                let mut v = Vec::new();
                for (x, t) in elementos.iter().zip(esperados) {
                    let ex = self.expresion(x, t.as_ref());
                    let ex = match &t {
                        Some(t) => self.coercer(ex, t),
                        None => ex,
                    };
                    v.push(ex);
                }
                let tipos = v.iter().map(|x| x.tipo.clone()).collect();
                hecho(ClaseExpr::Tupla(v), Tipo::Tupla(tipos))
            }
            A::Si { condicion, entonces, sino } => self.si(condicion, entonces, sino.as_deref(), esperado, tramo),
            A::Segun { valor, brazos } => self.segun(valor, brazos, esperado, tramo),
            A::Bloque(b) => {
                let b = self.comprobar_bloque(b, esperado);
                let t = b.tipo.clone();
                hecho(ClaseExpr::Bloque(b), t)
            }
            A::Inseguro(b) => {
                if self.ctx.restringido(self.modulo) {
                    self.error("E0313", tramo, &["unsafe"]);
                }
                self.inseguro += 1;
                let b = self.comprobar_bloque(b, esperado);
                self.inseguro -= 1;
                let t = b.tipo.clone();
                hecho(ClaseExpr::Bloque(b), t)
            }
            A::Cierre { parametros, retorno, cuerpo } => {
                self.cierre(parametros, retorno.as_ref(), cuerpo, esperado, tramo)
            }
            A::Error => Expr::error(tramo),
        }
    }

    pub fn literal_entero(&mut self, v: i128, esperado: Option<&Tipo>, tramo: Tramo) -> Expr {
        let tipo = match esperado.map(desopcional) {
            Some(Tipo::Entero(e)) => Tipo::Entero(*e),
            Some(Tipo::Decimal(b)) => {
                return Expr { clase: ClaseExpr::Decimal(v as f64), tipo: Tipo::Decimal(*b), tramo };
            }
            Some(t @ Tipo::Parametro(..)) if self.parametro_cumple(t, InterfazNativa::Numerica) => {
                return Expr { clase: ClaseExpr::Entero(v), tipo: t.clone(), tramo };
            }
            _ => Tipo::INT,
        };
        if let Tipo::Entero(e) = tipo
            && !e.admite(v)
        {
            self.error("E0417", tramo, &[&v.to_string(), e.nombre()]);
        }
        Expr { clase: ClaseExpr::Entero(v), tipo, tramo }
    }

    pub fn a_texto(&mut self, x: Expr) -> Expr {
        if x.tipo == Tipo::Texto || x.tipo.es_error() {
            return x;
        }
        if matches!(x.tipo, Tipo::Unidad | Tipo::Nunca | Tipo::Funcion(..)) {
            let t = self.mostrar(&x.tipo);
            self.error("E0424", x.tramo, &[&t]);
        }
        let tramo = x.tramo;
        Expr { clase: ClaseExpr::ATexto(Box::new(x)), tipo: Tipo::Texto, tramo }
    }

    fn nombre(&mut self, n: &sintaxis::Nombre, esperado: Option<&Tipo>) -> Expr {
        let tramo = n.tramo;
        match self.resolver_nombre(&n.texto) {
            Some(Resuelto::Local(l)) => {
                self.referir_local(tramo, l);
                let t = self.tipo_local(l).clone();
                Expr { clase: ClaseExpr::Local(l), tipo: t, tramo }
            }
            Some(Resuelto::Simbolo(Simbolo::Global(g))) => {
                let global = &self.ctx.programa.globales[g.0 as usize];
                let (t, def) = (global.tipo.clone(), global.tramo);
                self.referir(tramo, crate::ir::Referido::Global(g), Some(def), t.clone());
                Expr { clase: ClaseExpr::Global(g), tipo: t, tramo }
            }
            Some(Resuelto::Simbolo(Simbolo::Funcion(f))) => {
                self.referir_funcion(tramo, f);
                self.valor_funcion(f, esperado, tramo)
            }
            Some(Resuelto::Simbolo(_)) => {
                if let Some(e) = self.variante_implicita_por_nombre(n, esperado) {
                    return e;
                }
                self.error("E0306", tramo, &[&n.texto]);
                Expr::error(tramo)
            }
            None => {
                if let Some(e) = self.variante_implicita_por_nombre(n, esperado) {
                    return e;
                }
                self.error("E0301", tramo, &[&n.texto]);
                Expr::error(tramo)
            }
        }
    }

    fn variante_implicita_por_nombre(&mut self, n: &sintaxis::Nombre, esperado: Option<&Tipo>) -> Option<Expr> {
        let Some(Tipo::Definido(id, _)) = esperado.map(desopcional) else { return None };
        let FormaTipo::Eleccion(v) = &self.ctx.programa.tipos[id.0 as usize].forma else { return None };
        if v.iter().any(|v| v.nombre == n.texto && v.campos.is_empty()) {
            return Some(self.miembro_implicito(n, esperado, &[], n.tramo));
        }
        None
    }

    pub fn valor_funcion(&mut self, f: IdFuncion, esperado: Option<&Tipo>, tramo: Tramo) -> Expr {
        let fun = self.ctx.programa.funcion(f);
        let parametros: Vec<Tipo> = fun.parametros.iter().map(|p| fun.locales[p.0 as usize].tipo.clone()).collect();
        let retorno = fun.retorno.clone();
        let n_genericos = fun.genericos.len();
        let tiene_var = fun.parametros.iter().any(|p| fun.locales[p.0 as usize].referencia);
        if tiene_var || fun.receptor.is_some() || fun.externo.as_ref().is_some_and(|e| e.variadica) {
            self.error("E0425", tramo, &[]);
            return Expr::error(tramo);
        }
        let generico = Tipo::Funcion(parametros, Box::new(retorno));
        let mut deducidos = vec![None; n_genericos];
        if let Some(e) = esperado {
            generico.deducir(e, &mut deducidos);
        }
        if deducidos.iter().any(|d| d.is_none()) && n_genericos > 0 {
            self.error("E0405", tramo, &[]);
            return Expr::error(tramo);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let tipo = generico.sustituir(&args);
        Expr { clase: ClaseExpr::Funcion { funcion: f, genericos: args }, tipo, tramo }
    }

    fn miembro(
        &mut self,
        base: &sintaxis::Expr,
        nombre: &sintaxis::Nombre,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        if let Some(s) = self.simbolo_estatico(base) {
            match s {
                Simbolo::Modulo(m) => {
                    return match self.ctx.buscar_en_modulo(self.modulo, m, &nombre.texto) {
                        Some((Simbolo::Global(g), true)) => {
                            let global = &self.ctx.programa.globales[g.0 as usize];
                            let (t, def) = (global.tipo.clone(), global.tramo);
                            self.referir(nombre.tramo, crate::ir::Referido::Global(g), Some(def), t.clone());
                            Expr { clase: ClaseExpr::Global(g), tipo: t, tramo }
                        }
                        Some((Simbolo::Funcion(f), true)) => {
                            self.referir_funcion(nombre.tramo, f);
                            self.valor_funcion(f, esperado, tramo)
                        }
                        Some((_, false)) => {
                            self.error("E0304", nombre.tramo, &[&nombre.texto]);
                            Expr::error(tramo)
                        }
                        Some(_) => {
                            self.error("E0306", nombre.tramo, &[&nombre.texto]);
                            Expr::error(tramo)
                        }
                        None => {
                            let r = self.ctx.modulos[m].ruta.clone();
                            self.error("E0310", nombre.tramo, &[&nombre.texto, &r]);
                            Expr::error(tramo)
                        }
                    };
                }
                Simbolo::Tipo(id) => {
                    let t = Tipo::Definido(id, Vec::new());
                    let pista = match esperado.map(desopcional) {
                        Some(e @ Tipo::Definido(i, _)) if *i == id => e.clone(),
                        _ => t,
                    };
                    return self.miembro_implicito(nombre, Some(&pista), &[], tramo);
                }
                _ => {}
            }
        }
        let b = self.expresion(base, None);
        if b.tipo.es_error() {
            return Expr::error(tramo);
        }
        if let Tipo::Opcional(_) = &b.tipo {
            let t = self.mostrar(&b.tipo);
            self.error("E0426", nombre.tramo, &[&t, &nombre.texto]);
            return Expr::error(tramo);
        }
        let tipo_base = b.tipo.clone();
        match self.campo(&tipo_base, nombre) {
            Some((i, t)) => {
                let def = match &tipo_base {
                    Tipo::Definido(id, _) => match &self.ctx.programa.tipos[id.0 as usize].forma {
                        FormaTipo::Registro(c) => c.get(i as usize).map(|c| c.tramo),
                        FormaTipo::Eleccion(_) => None,
                    },
                    _ => None,
                };
                let referido = crate::ir::Referido::Campo { nombre: nombre.texto.clone() };
                self.referir(nombre.tramo, referido, def, t.clone());
                Expr { clase: ClaseExpr::Campo(Box::new(b), i), tipo: t, tramo }
            }
            None => Expr::error(tramo),
        }
    }

    /// Si la expresión nombra un módulo o un tipo (no un valor), devuelve ese símbolo.
    pub fn simbolo_estatico(&mut self, e: &sintaxis::Expr) -> Option<Simbolo> {
        match &e.clase {
            A::Nombre(n) => {
                if self.buscar_local(&n.texto).is_some() {
                    return None;
                }
                match self.ctx.buscar(self.modulo, &n.texto)? {
                    s @ (Simbolo::Modulo(_) | Simbolo::Tipo(_) | Simbolo::Interfaz(_)) => Some(s),
                    _ => None,
                }
            }
            A::Miembro(b, n) => match self.simbolo_estatico(b)? {
                Simbolo::Modulo(m) => match self.ctx.buscar_en_modulo(self.modulo, m, &n.texto)? {
                    (s @ (Simbolo::Modulo(_) | Simbolo::Tipo(_)), true) => Some(s),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }

    /// `.variante` o `Tipo.variante`, con o sin argumentos.
    pub fn miembro_implicito(
        &mut self,
        nombre: &sintaxis::Nombre,
        esperado: Option<&Tipo>,
        argumentos: &[sintaxis::Argumento],
        tramo: Tramo,
    ) -> Expr {
        let tipo = match esperado.map(desopcional) {
            Some(t @ Tipo::Definido(..)) => t.clone(),
            Some(Tipo::Error) => return Expr::error(tramo),
            _ => {
                self.error("E0427", tramo, &[&nombre.texto]);
                return Expr::error(tramo);
            }
        };
        let Tipo::Definido(id, args) = &tipo else { return Expr::error(tramo) };
        let def = &self.ctx.programa.tipos[id.0 as usize];
        let FormaTipo::Eleccion(variantes) = &def.forma else {
            let t = self.mostrar(&tipo);
            self.error("E0308", nombre.tramo, &[&nombre.texto, &t]);
            return Expr::error(tramo);
        };
        let canonico = self.ctx.nombre_canonico(self.modulo, &nombre.texto).to_string();
        let Some(i) = variantes.iter().position(|v| v.nombre == nombre.texto || v.nombre == canonico) else {
            let t = self.mostrar(&tipo);
            self.error("E0308", nombre.tramo, &[&nombre.texto, &t]);
            return Expr::error(tramo);
        };
        let campos: Vec<(String, Tipo)> =
            variantes[i].campos.iter().map(|c| (c.nombre.clone(), c.tipo.clone())).collect();
        let n_genericos = def.genericos.len();
        let mut args = args.clone();
        if args.len() != n_genericos {
            args = vec![Tipo::Error; n_genericos];
        }
        let mut deducidos: Vec<Option<Tipo>> =
            args.iter().map(|a| if a.es_error() { None } else { Some(a.clone()) }).collect();
        if argumentos.len() != campos.len() {
            self.error("E0402", tramo, &[&campos.len().to_string(), &argumentos.len().to_string()]);
            return Expr::error(tramo);
        }
        let mut valores = Vec::new();
        for (a, (_, t)) in argumentos.iter().zip(&campos) {
            let parcial = sustituir_parcial(t, &deducidos);
            let pista = if parcial.tiene_parametros() { None } else { Some(&parcial) };
            let v = self.expresion(&a.valor, pista);
            t.deducir(&v.tipo, &mut deducidos);
            valores.push(v);
        }
        if deducidos.iter().any(|d| d.is_none()) {
            self.error("E0405", tramo, &[]);
            return Expr::error(tramo);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let valores = valores
            .into_iter()
            .zip(&campos)
            .map(|(v, (_, t))| {
                let t = t.sustituir(&args);
                self.coercer(v, &t)
            })
            .collect();
        Expr {
            clase: ClaseExpr::Variante { variante: i as u32, campos: valores },
            tipo: Tipo::Definido(*id, args),
            tramo,
        }
    }

    fn unario(&mut self, op: OpUnario, x: &sintaxis::Expr, esperado: Option<&Tipo>, tramo: Tramo) -> Expr {
        if op == OpUnario::Negativo
            && let A::Entero(v) = &x.clase
        {
            return self.literal_entero(-(*v as i128), esperado, tramo);
        }
        let v = match op {
            OpUnario::No => self.expresion(x, Some(&Tipo::Logico)),
            _ => self.expresion(x, esperado),
        };
        let valido = match op {
            OpUnario::Negativo => {
                v.tipo.es_numerico() && !matches!(v.tipo, Tipo::Entero(e) if !e.con_signo())
                    || self.parametro_cumple(&v.tipo, InterfazNativa::Numerica)
            }
            OpUnario::No => v.tipo == Tipo::Logico,
            OpUnario::NoBits => v.tipo.es_entero(),
        };
        if !valido && !v.tipo.es_error() {
            let s = match op {
                OpUnario::Negativo => "-",
                OpUnario::No => "!",
                OpUnario::NoBits => "~",
            };
            let t = self.mostrar(&v.tipo);
            self.error("E0403", tramo, &[s, &t]);
            return Expr::error(tramo);
        }
        let t = v.tipo.clone();
        Expr { clase: ClaseExpr::Unario(op, Box::new(v)), tipo: t, tramo }
    }

    pub fn operandos_numericos(
        &mut self,
        a: &sintaxis::Expr,
        b: &sintaxis::Expr,
        esperado: Option<&Tipo>,
    ) -> (Expr, Expr) {
        if es_literal_numerico(a) && !es_literal_numerico(b) {
            let y = self.expresion(b, esperado);
            let x = self.expresion(a, Some(&y.tipo));
            let x = self.coercer(x, &y.tipo);
            return (x, y);
        }
        let x = self.expresion(a, esperado);
        let y = self.expresion(b, Some(&x.tipo));
        let t = x.tipo.clone();
        let y = self.coercer(y, &t);
        (x, y)
    }

    pub fn binario_con(
        &mut self,
        op: OpBinario,
        a: Expr,
        der: &sintaxis::Expr,
        tramo: Tramo,
        _esperado: Option<&Tipo>,
    ) -> Expr {
        let pista = match op {
            OpBinario::DesplazarIzq | OpBinario::DesplazarDer => None,
            _ => Some(a.tipo.clone()),
        };
        let b = self.expresion(der, pista.as_ref().filter(|t| !matches!(t, Tipo::Nunca)));
        self.binario_tipado(op, a, b, tramo)
    }

    pub fn parametro_cumple(&self, t: &Tipo, n: InterfazNativa) -> bool {
        let Tipo::Parametro(i, _) = t else { return false };
        let Some(cotas) = self.cotas.get(*i as usize) else { return false };
        cotas.iter().any(|c| {
            let interfaz = &self.ctx.programa.interfaces[c.0 as usize];
            match (interfaz.nativa, n) {
                (Some(x), y) if x == y => true,
                (Some(InterfazNativa::Ordenable), InterfazNativa::Igualable) => true,
                (Some(InterfazNativa::Numerica), InterfazNativa::Igualable | InterfazNativa::Ordenable) => true,
                _ => false,
            }
        })
    }

    pub fn binario_tipado(&mut self, op: OpBinario, a: Expr, b: Expr, tramo: Tramo) -> Expr {
        if a.tipo.es_error() || b.tipo.es_error() {
            return Expr::error(tramo);
        }
        let comparacion = matches!(op, OpBinario::Igual | OpBinario::Distinto);
        let (a, b) = match (&a.tipo, &b.tipo) {
            (Tipo::Opcional(x) | Tipo::Resultado(x, _), y) if comparacion && **x == *y => {
                let t = a.tipo.clone();
                let b = self.coercer(b, &t);
                (a, b)
            }
            (y, Tipo::Opcional(x) | Tipo::Resultado(x, _)) if comparacion && **x == *y => {
                let t = b.tipo.clone();
                let a = self.coercer(a, &t);
                (a, b)
            }
            _ => (a, b),
        };
        let b = if a.tipo != b.tipo && !matches!(op, OpBinario::DesplazarIzq | OpBinario::DesplazarDer) {
            let t = a.tipo.clone();
            if matches!(t, Tipo::Opcional(_)) && matches!(b.clase, ClaseExpr::Nada) {
                Expr { tipo: t, ..b }
            } else if matches!(b.tipo, Tipo::Opcional(_)) && matches!(a.clase, ClaseExpr::Nada) {
                b
            } else {
                let x = self.mostrar(&a.tipo);
                let y = self.mostrar(&b.tipo);
                self.error("E0404", tramo, &[op.simbolo(), &x, &y]);
                return Expr::error(tramo);
            }
        } else {
            b
        };
        let t = a.tipo.clone();
        let (valido, resultado) = match op {
            OpBinario::Suma => {
                (t.es_numerico() || t == Tipo::Texto || self.parametro_cumple(&t, InterfazNativa::Numerica), t.clone())
            }
            OpBinario::Resta | OpBinario::Producto | OpBinario::Division | OpBinario::Resto => {
                (t.es_numerico() || self.parametro_cumple(&t, InterfazNativa::Numerica), t.clone())
            }
            OpBinario::Igual | OpBinario::Distinto => (self.es_igualable(&t), Tipo::Logico),
            OpBinario::Menor | OpBinario::MenorIgual | OpBinario::Mayor | OpBinario::MayorIgual => {
                (self.es_ordenable(&t), Tipo::Logico)
            }
            OpBinario::YBits | OpBinario::OBits | OpBinario::OExclusivo => (t.es_entero(), t.clone()),
            OpBinario::DesplazarIzq | OpBinario::DesplazarDer => (t.es_entero() && b.tipo.es_entero(), t.clone()),
            OpBinario::Y | OpBinario::O => (t == Tipo::Logico, Tipo::Logico),
        };
        if !valido {
            let x = self.mostrar(&a.tipo);
            let y = self.mostrar(&b.tipo);
            self.error("E0404", tramo, &[op.simbolo(), &x, &y]);
            return Expr::error(tramo);
        }
        Expr { clase: ClaseExpr::Binario(op, Box::new(a), Box::new(b)), tipo: resultado, tramo }
    }

    pub fn es_igualable(&self, t: &Tipo) -> bool {
        match t {
            Tipo::Funcion(..) | Tipo::Unidad | Tipo::Nunca => false,
            Tipo::Parametro(..) => self.parametro_cumple(t, InterfazNativa::Igualable),
            Tipo::Lista(x) | Tipo::Opcional(x) => self.es_igualable(x),
            Tipo::Resultado(x, y) => self.es_igualable(x) && self.es_igualable(y),
            Tipo::Tupla(v) => v.iter().all(|x| self.es_igualable(x)),
            Tipo::Definido(id, args) => {
                if self.ctx.programa.metodo(t, "equals").is_some() {
                    return true;
                }
                match &self.ctx.programa.tipos[id.0 as usize].forma {
                    FormaTipo::Registro(c) => c.iter().all(|c| {
                        let ct = c.tipo.sustituir(args);
                        ct == *t || self.es_igualable(&ct)
                    }),
                    FormaTipo::Eleccion(v) => v.iter().all(|v| {
                        v.campos.iter().all(|c| {
                            let ct = c.tipo.sustituir(args);
                            matches!(&ct, Tipo::Definido(i, _) if i == id) || self.es_igualable(&ct)
                        })
                    }),
                }
            }
            _ => true,
        }
    }

    pub fn es_ordenable(&self, t: &Tipo) -> bool {
        match t {
            Tipo::Entero(_) | Tipo::Decimal(_) | Tipo::Caracter | Tipo::Texto => true,
            Tipo::Parametro(..) => self.parametro_cumple(t, InterfazNativa::Ordenable),
            Tipo::Definido(..) => self.ctx.programa.metodo(t, "compare").is_some(),
            _ => false,
        }
    }

    fn conversion(&mut self, v: Expr, destino: Tipo, tramo: Tramo) -> Expr {
        if v.tipo.es_error() || destino.es_error() {
            return Expr::error(tramo);
        }
        if destino == Tipo::Texto {
            return self.a_texto(v);
        }
        let origen = v.tipo.clone();
        let valido = match (&origen, &destino) {
            (a, b) if a == b => true,
            (Tipo::Entero(_) | Tipo::Decimal(_), Tipo::Entero(_) | Tipo::Decimal(_)) => true,
            (Tipo::Caracter, Tipo::Entero(_)) | (Tipo::Entero(_), Tipo::Caracter) => true,
            (Tipo::Logico, Tipo::Entero(_)) => true,
            (Tipo::Puntero(_), Tipo::Puntero(_)) | (Tipo::Puntero(_), Tipo::Entero(Entero::I64 | Entero::U64)) => {
                if self.inseguro == 0 {
                    self.error("E0509", tramo, &[]);
                }
                true
            }
            (Tipo::Entero(Entero::I64 | Entero::U64), Tipo::Puntero(_)) => {
                if self.inseguro == 0 {
                    self.error("E0509", tramo, &[]);
                }
                true
            }
            _ => false,
        };
        if !valido {
            let a = self.mostrar(&origen);
            let b = self.mostrar(&destino);
            self.error("E0409", tramo, &[&a, &b]);
            return Expr::error(tramo);
        }
        Expr { clase: ClaseExpr::Conversion(Box::new(v)), tipo: destino, tramo }
    }

    fn propagar(&mut self, x: &sintaxis::Expr, tramo: Tramo) -> Expr {
        let v = self.expresion(x, None);
        let retorno = self.marco_ref().retorno.clone();
        let interior = match (&v.tipo, &retorno) {
            (Tipo::Error, _) | (_, Tipo::Error) => return Expr::error(tramo),
            (Tipo::Opcional(t), Tipo::Opcional(_)) => (**t).clone(),
            (Tipo::Resultado(t, e), Tipo::Resultado(_, f)) if e == f => (**t).clone(),
            (Tipo::Opcional(_) | Tipo::Resultado(..), _) => {
                let a = self.mostrar(&v.tipo);
                let b = self.mostrar(&retorno);
                self.error("E0428", tramo, &[&a, &b]);
                return Expr::error(tramo);
            }
            _ => {
                let a = self.mostrar(&v.tipo);
                self.error("E0410", tramo, &[&a]);
                return Expr::error(tramo);
            }
        };
        Expr { clase: ClaseExpr::Propagar(Box::new(v)), tipo: interior, tramo }
    }

    fn si(
        &mut self,
        condicion: &sintaxis::Expr,
        entonces: &sintaxis::Bloque,
        sino: Option<&sintaxis::Expr>,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let c = self.condicion(condicion);
        let esperado_ramas = if sino.is_none() { Some(&Tipo::Unidad) } else { esperado };
        let a = self.comprobar_bloque(entonces, esperado_ramas);
        let Some(sino) = sino else {
            return Expr {
                clase: ClaseExpr::Si { condicion: Box::new(c), entonces: a, sino: None },
                tipo: Tipo::Unidad,
                tramo,
            };
        };
        let objetivo = match esperado {
            Some(t) => Some(t.clone()),
            None if a.tipo != Tipo::Nunca => Some(a.tipo.clone()),
            None => None,
        };
        let b = self.expresion(sino, objetivo.as_ref());
        let tipo = match objetivo {
            Some(Tipo::Unidad) => Tipo::Unidad,
            Some(t) => {
                if a.tipo == Tipo::Nunca && b.tipo == Tipo::Nunca {
                    Tipo::Nunca
                } else {
                    t
                }
            }
            None => b.tipo.clone(),
        };
        let a = if tipo != Tipo::Unidad && tipo != Tipo::Nunca { self.ajustar_bloque(a, &tipo) } else { a };
        let b = if tipo != Tipo::Unidad && tipo != Tipo::Nunca { self.coercer(b, &tipo) } else { b };
        Expr { clase: ClaseExpr::Si { condicion: Box::new(c), entonces: a, sino: Some(Box::new(b)) }, tipo, tramo }
    }

    fn cierre(
        &mut self,
        parametros: &[sintaxis::ParamCierre],
        anotado: Option<&sintaxis::ExprTipo>,
        cuerpo: &sintaxis::Expr,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let (esperados, retorno_esperado) = match esperado {
            Some(Tipo::Funcion(p, r)) if p.len() == parametros.len() => (p.clone(), Some((**r).clone())),
            _ => (vec![Tipo::Error; parametros.len()], None),
        };
        let retorno_esperado = match anotado {
            Some(t) => Some(self.tipo_escrito(t)),
            None => retorno_esperado,
        };
        let mut locales = Vec::new();
        let mut tipos = Vec::new();
        for (p, e) in parametros.iter().zip(&esperados) {
            let t = match &p.tipo {
                Some(t) => self.tipo_escrito(t),
                None => {
                    if e.es_error() {
                        self.error("E0429", p.nombre.tramo, &[&p.nombre.texto]);
                    }
                    e.clone()
                }
            };
            tipos.push(t.clone());
            locales.push(Local {
                nombre: p.nombre.texto.clone(),
                tipo: t,
                mutable: false,
                tramo: p.nombre.tramo,
                referencia: false,
            });
        }
        let retorno = retorno_esperado.clone().unwrap_or(Tipo::Error);
        let ambito = locales.iter().enumerate().map(|(i, l)| (l.nombre.clone(), ir::IdLocal(i as u32))).collect();
        let n = locales.len();
        self.marcos.push(Marco {
            locales,
            ambitos: vec![ambito],
            capturas: Vec::new(),
            retorno: retorno.clone(),
            bucles: Vec::new(),
            usados: vec![true; n],
        });
        let pista = retorno_esperado.as_ref().filter(|t| !t.es_error());
        let v = self.expresion(cuerpo, pista);
        let v = match pista {
            Some(t) => self.coercer(v, t),
            None => v,
        };
        let retorno = if retorno.es_error() { v.tipo.clone() } else { retorno };
        let marco = self.marcos.pop().unwrap_or_else(|| unreachable!());
        let id = IdFuncion(self.ctx.programa.funciones.len() as u32);
        let capturas_tipos: Vec<Tipo> =
            marco.capturas.iter().map(|(_, i)| marco.locales[i.0 as usize].tipo.clone()).collect();
        let mut parametros_ids: Vec<ir::IdLocal> = (0..n as u32).map(ir::IdLocal).collect();
        let interiores: Vec<ir::IdLocal> = marco.capturas.iter().map(|(_, i)| *i).collect();
        parametros_ids.splice(0..0, interiores.iter().copied());
        let modulo = self.ctx.modulos[self.modulo].ruta.clone();
        let genericos = self
            .genericos
            .iter()
            .zip(self.cotas.iter().chain(std::iter::repeat(&Vec::new())))
            .map(|(g, c)| (g.clone(), c.clone()))
            .collect();
        let bloque =
            ir::Bloque { instrucciones: Vec::new(), tipo: v.tipo.clone(), tramo: v.tramo, valor: Some(Box::new(v)) };
        self.ctx.programa.funciones.push(ir::Funcion {
            nombre: format!("{}.cierre{}", self.nombre_funcion, id.0),
            modulo,
            genericos,
            parametros: parametros_ids,
            locales: marco.locales,
            retorno: retorno.clone(),
            cuerpo: Some(bloque),
            externo: None,
            receptor: None,
            muta: false,
            publica: false,
            tramo,
            capturas: capturas_tipos,
            es_cierre: true,
            documentacion: None,
            prueba: None,
        });
        let exteriores = marco.capturas.iter().map(|(e, _)| *e).collect();
        Expr {
            clase: ClaseExpr::Cierre { funcion: id, capturas: exteriores },
            tipo: Tipo::Funcion(tipos, Box::new(retorno)),
            tramo,
        }
    }
}

pub fn desopcional(t: &Tipo) -> &Tipo {
    match t {
        Tipo::Opcional(x) => desopcional(x),
        Tipo::Resultado(x, _) => desopcional(x),
        otro => otro,
    }
}

/// Tipo esperado para un argumento con genéricos aún sin deducir. Un cierre recibe los tipos
/// ya conocidos de sus parámetros y deduce del cuerpo lo que falta.
pub fn pista_argumento(t: &Tipo, deducidos: &[Option<Tipo>]) -> Option<Tipo> {
    let parcial = sustituir_parcial(t, deducidos);
    if !parcial.tiene_parametros() {
        return Some(parcial);
    }
    if !matches!(parcial, Tipo::Funcion(..)) {
        return None;
    }
    let abiertos: Vec<Tipo> = deducidos.iter().map(|d| d.clone().unwrap_or(Tipo::Error)).collect();
    Some(t.sustituir(&abiertos))
}

pub fn sustituir_parcial(t: &Tipo, deducidos: &[Option<Tipo>]) -> Tipo {
    match t {
        Tipo::Parametro(i, _) => match deducidos.get(*i as usize) {
            Some(Some(d)) => d.clone(),
            _ => t.clone(),
        },
        Tipo::Lista(x) => Tipo::Lista(Box::new(sustituir_parcial(x, deducidos))),
        Tipo::Opcional(x) => Tipo::Opcional(Box::new(sustituir_parcial(x, deducidos))),
        Tipo::Puntero(x) => Tipo::Puntero(Box::new(sustituir_parcial(x, deducidos))),
        Tipo::Resultado(a, b) => {
            Tipo::Resultado(Box::new(sustituir_parcial(a, deducidos)), Box::new(sustituir_parcial(b, deducidos)))
        }
        Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(|x| sustituir_parcial(x, deducidos)).collect()),
        Tipo::Definido(id, v) => Tipo::Definido(*id, v.iter().map(|x| sustituir_parcial(x, deducidos)).collect()),
        Tipo::Funcion(p, r) => Tipo::Funcion(
            p.iter().map(|x| sustituir_parcial(x, deducidos)).collect(),
            Box::new(sustituir_parcial(r, deducidos)),
        ),
        otro => otro.clone(),
    }
}
