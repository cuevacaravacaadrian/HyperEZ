use super::expresiones::{desopcional, pista_argumento};
use super::{Comprobador, Resuelto};
use crate::contexto::Simbolo;
use crate::ir::{Argumento, ClaseExpr, Expr, FormaTipo, IdFuncion, InterfazNativa, Nativa};
use crate::nativas;
use crate::tipos::{IdInterfaz, IdTipo, Tipo};
use fuente::Tramo;
use sintaxis::ClaseExpr as A;

struct Parametro {
    nombre: String,
    tipo: Tipo,
    mutable: bool,
}

impl Comprobador<'_, '_> {
    pub fn llamada(
        &mut self,
        funcion: &sintaxis::Expr,
        argumentos: &[sintaxis::Argumento],
        muta: bool,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        match &funcion.clase {
            A::Nombre(n) => match self.resolver_nombre(&n.texto) {
                Some(Resuelto::Simbolo(Simbolo::Funcion(f))) => {
                    self.no_muta(muta, funcion.tramo);
                    self.referir_funcion(n.tramo, f);
                    self.llamada_directa(f, None, argumentos, esperado, tramo)
                }
                Some(Resuelto::Simbolo(Simbolo::Nativa(nat))) => {
                    self.no_muta(muta, funcion.tramo);
                    self.llamada_nativa_global(nat, argumentos, esperado, tramo)
                }
                Some(Resuelto::Simbolo(Simbolo::Tipo(id))) => {
                    self.no_muta(muta, funcion.tramo);
                    self.referir_tipo(n.tramo, id);
                    self.construir(id, argumentos, esperado, tramo)
                }
                Some(Resuelto::Local(_)) => self.llamada_valor(funcion, argumentos, tramo),
                Some(Resuelto::Simbolo(_)) => {
                    self.error("E0406", funcion.tramo, &[&n.texto]);
                    self.descartar(argumentos);
                    Expr::error(tramo)
                }
                None => {
                    let canonico = self.ctx.nombre_canonico(self.modulo, &n.texto).to_string();
                    let envolver = matches!(canonico.as_str(), "some" | "ok" | "err") && argumentos.len() == 1;
                    if let Some(Tipo::Definido(id, _)) = esperado.map(desopcional)
                        && (!envolver || self.tiene_variante(*id, &n.texto, &canonico))
                    {
                        return self.miembro_implicito(n, esperado, argumentos, tramo);
                    }
                    if envolver {
                        self.no_muta(muta, funcion.tramo);
                        return self.envoltura(&canonico, &argumentos[0], esperado, tramo);
                    }
                    self.error("E0301", n.tramo, &[&n.texto]);
                    self.descartar(argumentos);
                    Expr::error(tramo)
                }
            },
            A::MiembroImplicito(n) => self.miembro_implicito(n, esperado, argumentos, tramo),
            A::ConTipos(base, tipos) => {
                let tipos: Vec<Tipo> = tipos.iter().map(|t| self.tipo_escrito(t)).collect();
                let simbolo = match &base.clase {
                    A::Nombre(n) => match self.resolver_nombre(&n.texto) {
                        Some(Resuelto::Simbolo(s)) => Some(s),
                        _ => None,
                    },
                    A::Miembro(..) => self.simbolo_estatico(base),
                    _ => None,
                };
                match simbolo {
                    Some(Simbolo::Tipo(id)) => {
                        let n = self.ctx.programa.tipos[id.0 as usize].genericos.len();
                        if n != tipos.len() {
                            let nombre = self.ctx.programa.tipos[id.0 as usize].nombre.clone();
                            self.error("E0416", base.tramo, &[&nombre, &n.to_string(), &tipos.len().to_string()]);
                        }
                        let pista = Tipo::Definido(id, tipos);
                        self.construir(id, argumentos, Some(&pista), tramo)
                    }
                    Some(Simbolo::Funcion(f)) => {
                        self.explicitos = Some(tipos);
                        self.llamada_directa(f, None, argumentos, esperado, tramo)
                    }
                    _ => {
                        self.error("E0405", base.tramo, &[]);
                        self.descartar(argumentos);
                        Expr::error(tramo)
                    }
                }
            }
            A::Miembro(base, nombre) => {
                if let Some(s) = self.simbolo_estatico(base) {
                    return self.llamada_estatica(s, nombre, argumentos, muta, esperado, tramo);
                }
                self.llamada_metodo(base, nombre, argumentos, muta, esperado, tramo)
            }
            _ => self.llamada_valor(funcion, argumentos, tramo),
        }
    }

    fn tiene_variante(&self, id: IdTipo, nombre: &str, canonico: &str) -> bool {
        match &self.ctx.programa.tipos[id.0 as usize].forma {
            FormaTipo::Eleccion(variantes) => variantes.iter().any(|v| v.nombre == nombre || v.nombre == canonico),
            _ => false,
        }
    }

    fn envoltura(&mut self, cual: &str, a: &sintaxis::Argumento, esperado: Option<&Tipo>, tramo: Tramo) -> Expr {
        let (pista, otro) = match (cual, esperado) {
            ("some", Some(Tipo::Opcional(t))) => (Some((**t).clone()), None),
            ("ok", Some(Tipo::Resultado(t, e))) => (Some((**t).clone()), Some((**e).clone())),
            ("err", Some(Tipo::Resultado(t, e))) => (Some((**e).clone()), Some((**t).clone())),
            _ => (None, None),
        };
        let v = self.expresion(&a.valor, pista.as_ref());
        let v = match &pista {
            Some(p) => self.coercer(v, p),
            None => v,
        };
        if v.tipo.es_error() {
            return Expr::error(tramo);
        }
        match (cual, otro) {
            ("some", _) => {
                let tipo = Tipo::Opcional(Box::new(v.tipo.clone()));
                Expr { clase: ClaseExpr::Envolver(Box::new(v)), tipo, tramo }
            }
            ("ok", Some(e)) => {
                let tipo = Tipo::Resultado(Box::new(v.tipo.clone()), Box::new(e));
                Expr { clase: ClaseExpr::EnvolverBien(Box::new(v)), tipo, tramo }
            }
            ("err", Some(t)) => {
                let tipo = Tipo::Resultado(Box::new(t), Box::new(v.tipo.clone()));
                Expr { clase: ClaseExpr::EnvolverMal(Box::new(v)), tipo, tramo }
            }
            _ => {
                self.error("E0405", tramo, &[]);
                Expr::error(tramo)
            }
        }
    }

    fn no_muta(&mut self, muta: bool, tramo: Tramo) {
        if muta {
            self.error("E0503", tramo, &[]);
        }
    }

    fn descartar(&mut self, argumentos: &[sintaxis::Argumento]) {
        for a in argumentos {
            let _ = self.expresion(&a.valor, None);
        }
    }

    fn llamada_estatica(
        &mut self,
        s: Simbolo,
        nombre: &sintaxis::Nombre,
        argumentos: &[sintaxis::Argumento],
        muta: bool,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        match s {
            Simbolo::Modulo(m) => match self.ctx.buscar_en_modulo(self.modulo, m, &nombre.texto) {
                Some((Simbolo::Funcion(f), true)) => {
                    self.no_muta(muta, nombre.tramo);
                    self.referir_funcion(nombre.tramo, f);
                    self.llamada_directa(f, None, argumentos, esperado, tramo)
                }
                Some((Simbolo::Tipo(id), true)) => self.construir(id, argumentos, esperado, tramo),
                Some((Simbolo::Nativa(n), true)) => self.llamada_nativa_global(n, argumentos, esperado, tramo),
                Some((_, false)) => {
                    self.error("E0304", nombre.tramo, &[&nombre.texto]);
                    Expr::error(tramo)
                }
                Some(_) => {
                    self.error("E0406", nombre.tramo, &[&nombre.texto]);
                    Expr::error(tramo)
                }
                None => {
                    let r = self.ctx.modulos[m].ruta.clone();
                    self.error("E0310", nombre.tramo, &[&nombre.texto, &r]);
                    Expr::error(tramo)
                }
            },
            Simbolo::Tipo(id) => {
                let pista = match esperado.map(desopcional) {
                    Some(e @ Tipo::Definido(i, _)) if *i == id => e.clone(),
                    _ => Tipo::Definido(id, Vec::new()),
                };
                self.miembro_implicito(nombre, Some(&pista), argumentos, tramo)
            }
            _ => {
                self.error("E0406", nombre.tramo, &[&nombre.texto]);
                Expr::error(tramo)
            }
        }
    }

    fn llamada_valor(&mut self, funcion: &sintaxis::Expr, argumentos: &[sintaxis::Argumento], tramo: Tramo) -> Expr {
        let f = self.expresion(funcion, None);
        let Tipo::Funcion(parametros, retorno) = f.tipo.clone() else {
            if !f.tipo.es_error() {
                let t = self.mostrar(&f.tipo);
                self.error("E0406", funcion.tramo, &[&t]);
            }
            self.descartar(argumentos);
            return Expr::error(tramo);
        };
        if parametros.len() != argumentos.len() {
            self.error("E0402", tramo, &[&parametros.len().to_string(), &argumentos.len().to_string()]);
            return Expr::error(tramo);
        }
        let mut args = Vec::new();
        for (a, p) in argumentos.iter().zip(&parametros) {
            let v = self.expresion(&a.valor, Some(p));
            let v = self.coercer(v, p);
            args.push(Argumento { valor: v, mutable: None });
        }
        Expr { clase: ClaseExpr::LlamadaValor { funcion: Box::new(f), argumentos: args }, tipo: *retorno, tramo }
    }

    fn parametros_de(&self, f: IdFuncion) -> (Vec<Parametro>, Tipo, usize, bool, bool) {
        let fun = self.ctx.programa.funcion(f);
        let parametros = fun
            .parametros
            .iter()
            .map(|p| {
                let l = &fun.locales[p.0 as usize];
                Parametro { nombre: l.nombre.clone(), tipo: l.tipo.clone(), mutable: l.referencia }
            })
            .collect();
        let variadica = fun.externo.as_ref().is_some_and(|e| e.variadica);
        (parametros, fun.retorno.clone(), fun.genericos.len(), variadica, fun.muta)
    }

    /// Ordena los argumentos según los nombres de los parámetros.
    fn ordenar<'s>(
        &mut self,
        parametros: &[Parametro],
        argumentos: &'s [sintaxis::Argumento],
        variadica: bool,
        tramo: Tramo,
    ) -> Option<Vec<Option<&'s sintaxis::Argumento>>> {
        let mut ranuras: Vec<Option<&sintaxis::Argumento>> = vec![None; parametros.len()];
        let mut extra = Vec::new();
        let mut posicion = 0;
        for a in argumentos {
            match &a.nombre {
                Some(n) => {
                    let canonico = self.ctx.nombre_canonico(self.modulo, &n.texto).to_string();
                    match parametros.iter().position(|p| p.nombre == n.texto || p.nombre == canonico) {
                        Some(i) if ranuras[i].is_none() => ranuras[i] = Some(a),
                        Some(_) => {
                            self.error("E0430", n.tramo, &[&n.texto]);
                            return None;
                        }
                        None => {
                            self.error("E0309", n.tramo, &[&n.texto]);
                            return None;
                        }
                    }
                }
                None => {
                    while posicion < ranuras.len() && ranuras[posicion].is_some() {
                        posicion += 1;
                    }
                    if posicion < ranuras.len() {
                        ranuras[posicion] = Some(a);
                    } else if variadica {
                        extra.push(Some(a));
                    } else {
                        self.error("E0402", tramo, &[&parametros.len().to_string(), &argumentos.len().to_string()]);
                        return None;
                    }
                }
            }
        }
        ranuras.extend(extra);
        Some(ranuras)
    }

    fn argumento(&mut self, a: &sintaxis::Argumento, p: &Parametro, pista: Option<&Tipo>) -> Argumento {
        if p.mutable {
            if !a.mutable {
                self.error("E0505", a.valor.tramo, &[&p.nombre]);
            }
            let lugar = self.lugar(&a.valor, true);
            return match lugar {
                Some(l) => {
                    let v = Expr {
                        clase: ClaseExpr::Lugar(Box::new(l.clone())),
                        tipo: l.tipo.clone(),
                        tramo: a.valor.tramo,
                    };
                    Argumento { valor: v, mutable: Some(l) }
                }
                None => Argumento { valor: Expr::error(a.valor.tramo), mutable: None },
            };
        }
        if a.mutable {
            self.error("E0510", a.valor.tramo, &[&p.nombre]);
        }
        let v = self.expresion(&a.valor, pista);
        Argumento { valor: v, mutable: None }
    }

    /// Llamada a una función conocida; `receptor` es el valor (o lugar) sobre el que se llama un método.
    pub fn llamada_directa(
        &mut self,
        f: IdFuncion,
        receptor: Option<Argumento>,
        argumentos: &[sintaxis::Argumento],
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let (mut parametros, retorno, n_genericos, variadica, _) = self.parametros_de(f);
        let mut deducidos: Vec<Option<Tipo>> = vec![None; n_genericos];
        if let Some(tipos) = self.explicitos.take() {
            if tipos.len() == n_genericos {
                deducidos = tipos.into_iter().map(Some).collect();
            } else {
                let nombre = self.ctx.programa.funcion(f).nombre.clone();
                self.error("E0416", tramo, &[&nombre, &n_genericos.to_string(), &tipos.len().to_string()]);
            }
        }
        let mut previos = Vec::new();
        if let Some(r) = receptor {
            let p = parametros.remove(0);
            p.tipo.deducir(&r.valor.tipo, &mut deducidos);
            previos.push((r, p.tipo));
        }
        if let Some(e) = esperado
            && retorno.tiene_parametros()
            && !e.es_error()
            && e != &Tipo::Unidad
        {
            let mut prueba = deducidos.clone();
            if retorno.deducir(e, &mut prueba) {
                deducidos = prueba;
            }
        }
        let Some(ranuras) = self.ordenar(&parametros, argumentos, variadica, tramo) else {
            self.descartar(argumentos);
            return Expr::error(tramo);
        };
        let mut valores: Vec<(Option<Argumento>, Tipo)> = Vec::new();
        let n_fijos = parametros.len();
        for (i, ranura) in ranuras.iter().enumerate() {
            if i >= n_fijos {
                let a = ranura.unwrap_or_else(|| unreachable!());
                let v = self.expresion(&a.valor, None);
                let t = v.tipo.clone();
                valores.push((Some(Argumento { valor: v, mutable: None }), t));
                continue;
            }
            let p = &parametros[i];
            let Some(a) = ranura else {
                valores.push((None, p.tipo.clone()));
                continue;
            };
            let pista = pista_argumento(&p.tipo, &deducidos);
            let arg = self.argumento(a, p, pista.as_ref());
            let mut prueba = deducidos.clone();
            if p.tipo.deducir(&arg.valor.tipo, &mut prueba) {
                deducidos = prueba;
            }
            valores.push((Some(arg), p.tipo.clone()));
        }
        let faltan: Vec<String> =
            valores.iter().zip(&parametros).filter(|((a, _), _)| a.is_none()).map(|(_, p)| p.nombre.clone()).collect();
        if !faltan.is_empty() {
            self.error("E0431", tramo, &[&faltan.join(", ")]);
            return Expr::error(tramo);
        }
        if deducidos.iter().any(|d| d.is_none()) {
            self.error("E0405", tramo, &[]);
            return Expr::error(tramo);
        }
        let genericos: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        self.comprobar_cotas(f, &genericos, tramo);
        let mut args = Vec::new();
        for (r, t) in previos {
            let t = t.sustituir(&genericos);
            if r.mutable.is_some() {
                args.push(r);
            } else {
                let v = self.coercer(r.valor, &t);
                args.push(Argumento { valor: v, mutable: None });
            }
        }
        for (i, (a, t)) in valores.into_iter().enumerate() {
            let Some(a) = a else { continue };
            if i >= n_fijos {
                args.push(a);
                continue;
            }
            let t = t.sustituir(&genericos);
            if let Some(l) = &a.mutable {
                if l.tipo != t && !l.tipo.es_error() && !t.es_error() {
                    let x = self.mostrar(&t);
                    let y = self.mostrar(&l.tipo);
                    self.error("E0401", a.valor.tramo, &[&x, &y]);
                }
                args.push(a);
            } else {
                let v = self.coercer(a.valor, &t);
                args.push(Argumento { valor: v, mutable: None });
            }
        }
        let tipo = retorno.sustituir(&genericos);
        Expr { clase: ClaseExpr::Llamada { funcion: f, genericos, argumentos: args }, tipo, tramo }
    }

    fn comprobar_cotas(&mut self, f: IdFuncion, genericos: &[Tipo], tramo: Tramo) {
        let cotas: Vec<Vec<IdInterfaz>> = self.ctx.programa.funcion(f).genericos.iter().map(|g| g.1.clone()).collect();
        for (t, cs) in genericos.iter().zip(cotas) {
            for c in cs {
                if let Err(falta) = self.satisface(t, c) {
                    let a = self.mostrar(t);
                    let b = self.ctx.programa.interfaces[c.0 as usize].nombre.clone();
                    self.error("E0415", tramo, &[&a, &b, &falta]);
                }
            }
        }
    }

    pub fn satisface(&self, t: &Tipo, i: IdInterfaz) -> Result<(), String> {
        if t.es_error() {
            return Ok(());
        }
        if let Tipo::Parametro(p, _) = t {
            let cumple = self.cotas.get(*p as usize).is_some_and(|c| c.contains(&i));
            let interfaz = &self.ctx.programa.interfaces[i.0 as usize];
            return match interfaz.nativa {
                Some(n) if self.parametro_cumple(t, n) => Ok(()),
                _ if cumple => Ok(()),
                _ => Err(interfaz.nombre.clone()),
            };
        }
        let interfaz = &self.ctx.programa.interfaces[i.0 as usize];
        match interfaz.nativa {
            Some(InterfazNativa::Igualable) => {
                if self.es_igualable(t) {
                    Ok(())
                } else {
                    Err("==".into())
                }
            }
            Some(InterfazNativa::Ordenable) => {
                if self.es_ordenable(t) {
                    Ok(())
                } else {
                    Err("compare".into())
                }
            }
            Some(InterfazNativa::Numerica) => {
                if t.es_numerico() {
                    Ok(())
                } else {
                    Err("+".into())
                }
            }
            None => {
                for firma in &interfaz.metodos {
                    let Some(m) = self.ctx.programa.metodo(t, &firma.nombre) else {
                        return Err(firma.nombre.clone());
                    };
                    let f = self.ctx.programa.funcion(m);
                    if f.parametros.len() != firma.parametros.len() + 1 || f.muta != firma.muta {
                        return Err(firma.nombre.clone());
                    }
                }
                Ok(())
            }
        }
    }

    fn llamada_metodo(
        &mut self,
        base: &sintaxis::Expr,
        nombre: &sintaxis::Nombre,
        argumentos: &[sintaxis::Argumento],
        muta: bool,
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let valor = self.expresion(base, None);
        if valor.tipo.es_error() {
            self.descartar(argumentos);
            return Expr::error(tramo);
        }
        let tipo = valor.tipo.clone();
        let canonico = self.ctx.nombre_canonico(self.modulo, &nombre.texto).to_string();
        let metodo =
            self.ctx.programa.metodo(&tipo, &nombre.texto).or_else(|| self.ctx.programa.metodo(&tipo, &canonico));
        if let Some(f) = metodo {
            self.referir_funcion(nombre.tramo, f);
            let fun_muta = self.ctx.programa.funcion(f).muta;
            let receptor = self.receptor(base, valor, fun_muta, muta, &nombre.texto, nombre.tramo);
            return self.llamada_directa(f, Some(receptor), argumentos, esperado, tramo);
        }
        let nativa = nativas::metodo(&tipo, &nombre.texto).or_else(|| nativas::metodo(&tipo, &canonico));
        if let Some((nat, nat_muta, parametros, retorno)) = nativa {
            if nativas::es_insegura(nat) && self.inseguro == 0 {
                self.error("E0509", tramo, &[]);
            }
            let receptor = self.receptor(base, valor, nat_muta, muta, &nombre.texto, nombre.tramo);
            if parametros.len() != argumentos.len() {
                self.error("E0402", tramo, &[&parametros.len().to_string(), &argumentos.len().to_string()]);
                return Expr::error(tramo);
            }
            let mut args = vec![receptor];
            for (a, p) in argumentos.iter().zip(&parametros) {
                let v = self.expresion(&a.valor, Some(p));
                let v = self.coercer(v, p);
                args.push(Argumento { valor: v, mutable: None });
            }
            return Expr { clase: ClaseExpr::LlamadaNativa { nativa: nat, argumentos: args }, tipo: retorno, tramo };
        }
        if let Tipo::Parametro(p, _) = &tipo {
            let cotas = self.cotas.get(*p as usize).cloned().unwrap_or_default();
            for c in cotas {
                let interfaz = self.ctx.programa.interfaces[c.0 as usize].clone();
                if let Some(firma) = interfaz.metodos.iter().find(|m| m.nombre == nombre.texto || m.nombre == canonico)
                {
                    let receptor = self.receptor(base, valor, firma.muta, muta, &nombre.texto, nombre.tramo);
                    if firma.parametros.len() != argumentos.len() {
                        self.error(
                            "E0402",
                            tramo,
                            &[&firma.parametros.len().to_string(), &argumentos.len().to_string()],
                        );
                        return Expr::error(tramo);
                    }
                    let mut args = vec![receptor];
                    for (a, (_, t, _)) in argumentos.iter().zip(&firma.parametros) {
                        let v = self.expresion(&a.valor, Some(t));
                        let v = self.coercer(v, t);
                        args.push(Argumento { valor: v, mutable: None });
                    }
                    return Expr {
                        clase: ClaseExpr::LlamadaInterfaz {
                            interfaz: c,
                            metodo: firma.nombre.clone(),
                            argumentos: args,
                        },
                        tipo: firma.retorno.clone(),
                        tramo,
                    };
                }
            }
        }
        if let Tipo::Definido(id, _) = &tipo
            && let Some(e) = self.campo_funcion(*id, &tipo, base, nombre, argumentos, tramo)
        {
            return e;
        }
        let t = self.mostrar(&tipo);
        self.error("E0307", nombre.tramo, &[&t, &nombre.texto]);
        self.descartar(argumentos);
        Expr::error(tramo)
    }

    fn campo_funcion(
        &mut self,
        id: IdTipo,
        tipo: &Tipo,
        base: &sintaxis::Expr,
        nombre: &sintaxis::Nombre,
        argumentos: &[sintaxis::Argumento],
        tramo: Tramo,
    ) -> Option<Expr> {
        let Tipo::Definido(_, args) = tipo else { return None };
        let campos = self.ctx.programa.campos_de(id, args);
        let (_, t) = campos.iter().find(|(n, _)| *n == nombre.texto)?;
        if !matches!(t, Tipo::Funcion(..)) {
            return None;
        }
        let callee = sintaxis::Expr {
            clase: A::Miembro(Box::new(base.clone()), nombre.clone()),
            tramo: base.tramo.unir(nombre.tramo),
        };
        Some(self.llamada_valor(&callee, argumentos, tramo))
    }

    fn receptor(
        &mut self,
        base: &sintaxis::Expr,
        valor: Expr,
        metodo_muta: bool,
        escrito_muta: bool,
        nombre: &str,
        tramo: Tramo,
    ) -> Argumento {
        if metodo_muta && !escrito_muta {
            self.error("E0502", tramo, &[nombre]);
        }
        if !metodo_muta && escrito_muta {
            self.error("E0503", tramo, &[]);
        }
        if metodo_muta {
            if let Some(l) = self.lugar(base, true) {
                let v = Expr { clase: ClaseExpr::Lugar(Box::new(l.clone())), tipo: l.tipo.clone(), tramo: base.tramo };
                return Argumento { valor: v, mutable: Some(l) };
            }
            return Argumento { valor: Expr::error(base.tramo), mutable: None };
        }
        Argumento { valor, mutable: None }
    }

    fn llamada_nativa_global(
        &mut self,
        nat: Nativa,
        argumentos: &[sintaxis::Argumento],
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let previos: Vec<Tipo> = argumentos.iter().map(|_| Tipo::Error).collect();
        let Some((parametros, retorno)) = nativas::firma_global(nat, &previos, esperado) else {
            self.error("E0405", tramo, &[]);
            return Expr::error(tramo);
        };
        if nativas::es_insegura(nat) && self.inseguro == 0 {
            self.error("E0509", tramo, &[]);
        }
        if parametros.len() != argumentos.len() {
            self.error("E0402", tramo, &[&parametros.len().to_string(), &argumentos.len().to_string()]);
            self.descartar(argumentos);
            return Expr::error(tramo);
        }
        let mut args = Vec::new();
        for (a, p) in argumentos.iter().zip(&parametros) {
            let v = self.expresion(&a.valor, p.as_ref());
            let v = match p {
                Some(t) => self.coercer(v, t),
                None => v,
            };
            let v = if matches!(nat, Nativa::Escribir | Nativa::EscribirSinSalto) { self.a_texto(v) } else { v };
            args.push(Argumento { valor: v, mutable: None });
        }
        Expr { clase: ClaseExpr::LlamadaNativa { nativa: nat, argumentos: args }, tipo: retorno, tramo }
    }

    fn construir(
        &mut self,
        id: IdTipo,
        argumentos: &[sintaxis::Argumento],
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let def = self.ctx.programa.tipos[id.0 as usize].clone();
        let FormaTipo::Registro(campos) = &def.forma else {
            self.error("E0432", tramo, &[&def.nombre]);
            self.descartar(argumentos);
            return Expr::error(tramo);
        };
        let parametros: Vec<Parametro> = campos
            .iter()
            .map(|c| Parametro { nombre: c.nombre.clone(), tipo: c.tipo.clone(), mutable: false })
            .collect();
        let Some(ranuras) = self.ordenar(&parametros, argumentos, false, tramo) else {
            self.descartar(argumentos);
            return Expr::error(tramo);
        };
        let mut deducidos: Vec<Option<Tipo>> = vec![None; def.genericos.len()];
        if let Some(Tipo::Definido(i, args)) = esperado.map(desopcional)
            && *i == id
            && args.len() == deducidos.len()
        {
            deducidos = args.iter().map(|a| Some(a.clone())).collect();
        }
        let mut valores: Vec<Option<Expr>> = vec![None; ranuras.len()];
        for (i, ranura) in ranuras.iter().enumerate() {
            if let Some(a) = ranura {
                let c = &campos[i];
                let pista = pista_argumento(&c.tipo, &deducidos);
                let v = self.expresion(&a.valor, pista.as_ref());
                c.tipo.deducir(&v.tipo, &mut deducidos);
                valores[i] = Some(v);
            }
        }
        for (i, ranura) in ranuras.iter().enumerate() {
            if ranura.is_some() {
                continue;
            }
            let c = &campos[i];
            let v = match &c.valor {
                Some(defecto) => self.valor_por_defecto(&def, defecto, &c.tipo, &deducidos),
                None => {
                    self.error("E0418", tramo, &[&c.nombre, &def.nombre]);
                    Expr::error(tramo)
                }
            };
            c.tipo.deducir(&v.tipo, &mut deducidos);
            valores[i] = Some(v);
        }
        let valores: Vec<Expr> = valores.into_iter().map(|v| v.unwrap_or_else(|| Expr::error(tramo))).collect();
        if deducidos.iter().any(|d| d.is_none()) {
            self.error("E0405", tramo, &[]);
            return Expr::error(tramo);
        }
        let args: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
        let valores = valores
            .into_iter()
            .zip(campos)
            .map(|(v, c)| {
                let t = c.tipo.sustituir(&args);
                self.coercer(v, &t)
            })
            .collect();
        Expr { clase: ClaseExpr::Construir(valores), tipo: Tipo::Definido(id, args), tramo }
    }

    fn valor_por_defecto(
        &mut self,
        def: &crate::ir::DefTipo,
        defecto: &sintaxis::Expr,
        tipo: &Tipo,
        deducidos: &[Option<Tipo>],
    ) -> Expr {
        let modulo = self.ctx.modulos.iter().position(|m| m.ruta == def.modulo).unwrap_or(self.modulo);
        let concretos = deducidos.iter().all(Option::is_some);
        let pista = pista_argumento(tipo, deducidos);
        let modulo_previo = std::mem::replace(&mut self.modulo, modulo);
        let genericos_previos = std::mem::replace(&mut self.genericos, def.genericos.clone());
        let sustitucion_previa = std::mem::replace(
            &mut self.sustitucion,
            if concretos { Some(deducidos.iter().map(|d| d.clone().unwrap_or(Tipo::Error)).collect()) } else { None },
        );
        let v = self.expresion(defecto, pista.as_ref());
        self.modulo = modulo_previo;
        self.genericos = genericos_previos;
        self.sustitucion = sustitucion_previa;
        v
    }
}
