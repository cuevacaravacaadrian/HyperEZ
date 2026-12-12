use super::Comprobador;
use crate::ir::{Brazo, ClaseExpr, Expr, FormaTipo, Patron};
use crate::tipos::Tipo;
use fuente::Tramo;
use sintaxis::ClasePatron as P;

impl Comprobador<'_, '_> {
    pub fn segun(
        &mut self,
        valor: &sintaxis::Expr,
        brazos: &[sintaxis::Brazo],
        esperado: Option<&Tipo>,
        tramo: Tramo,
    ) -> Expr {
        let v = self.expresion(valor, None);
        let tipo_valor = v.tipo.clone();
        let mut resultado: Option<Tipo> = esperado.cloned();
        let mut salida = Vec::new();
        let mut patrones_sin_guarda = Vec::new();
        for b in brazos {
            self.abrir_ambito();
            let patron = self.patron(&b.patron, &tipo_valor);
            let guarda = b.guarda.as_ref().map(|g| self.condicion(g));
            let cuerpo = self.expresion(&b.cuerpo, resultado.as_ref().filter(|t| **t != Tipo::Unidad));
            self.cerrar_ambito();
            let cuerpo = match &resultado {
                Some(Tipo::Unidad) => cuerpo,
                Some(t) => self.coercer(cuerpo, t),
                None => {
                    if cuerpo.tipo != Tipo::Nunca {
                        resultado = Some(cuerpo.tipo.clone());
                    }
                    cuerpo
                }
            };
            if guarda.is_none() {
                patrones_sin_guarda.push(patron.clone());
            }
            salida.push(Brazo { patron, guarda, cuerpo });
        }
        if !tipo_valor.es_error()
            && let Some(falta) = self.falta_cubrir(&tipo_valor, &patrones_sin_guarda)
        {
            self.error("E0414", tramo, &[&falta]);
        }
        let tipo = match resultado {
            Some(t) => t,
            None => Tipo::Nunca,
        };
        let tipo =
            if salida.iter().all(|b| b.cuerpo.tipo == Tipo::Nunca) && !salida.is_empty() { Tipo::Nunca } else { tipo };
        Expr { clase: ClaseExpr::Segun { valor: Box::new(v), brazos: salida }, tipo, tramo }
    }

    fn patron(&mut self, p: &sintaxis::Patron, tipo: &Tipo) -> Patron {
        match &p.clase {
            P::Comodin => Patron::Comodin,
            P::Error => Patron::Comodin,
            P::Nada => {
                if !matches!(tipo, Tipo::Opcional(_) | Tipo::Error) {
                    let t = self.mostrar(tipo);
                    self.error("E0433", p.tramo, &[&t]);
                }
                Patron::Nada
            }
            P::Nombre(n) => {
                if let Some(v) = self.variante_sin_campos(tipo, &n.texto) {
                    return Patron::Variante { variante: v, campos: Vec::new() };
                }
                let local = self.declarar_local(n, tipo.clone(), false);
                Patron::Enlace(local)
            }
            P::Variante(ruta, sub) => {
                let nombre = &ruta[ruta.len() - 1];
                let canonico = self.ctx.nombre_canonico(self.modulo, &nombre.texto).to_string();
                match tipo {
                    Tipo::Opcional(t) if canonico == "some" && sub.len() == 1 => {
                        Patron::Algo(Box::new(self.patron(&sub[0], t)))
                    }
                    Tipo::Resultado(t, _) if canonico == "ok" && sub.len() == 1 => {
                        Patron::Bien(Box::new(self.patron(&sub[0], t)))
                    }
                    Tipo::Resultado(_, e) if canonico == "err" && sub.len() == 1 => {
                        Patron::Mal(Box::new(self.patron(&sub[0], e)))
                    }
                    Tipo::Definido(id, args) => {
                        let variantes = self.ctx.programa.variantes_de(*id, args);
                        let Some(i) = variantes.iter().position(|(n, _)| *n == nombre.texto || *n == canonico) else {
                            let t = self.mostrar(tipo);
                            self.error("E0308", nombre.tramo, &[&nombre.texto, &t]);
                            return Patron::Comodin;
                        };
                        let campos = &variantes[i].1;
                        if campos.len() != sub.len() {
                            self.error("E0402", p.tramo, &[&campos.len().to_string(), &sub.len().to_string()]);
                            return Patron::Comodin;
                        }
                        let campos: Vec<Tipo> = campos.clone();
                        let subs = sub.iter().zip(&campos).map(|(s, t)| self.patron(s, t)).collect();
                        Patron::Variante { variante: i as u32, campos: subs }
                    }
                    Tipo::Error => Patron::Comodin,
                    _ => {
                        let t = self.mostrar(tipo);
                        self.error("E0308", nombre.tramo, &[&nombre.texto, &t]);
                        Patron::Comodin
                    }
                }
            }
            P::Literal(e) => {
                let objetivo = match tipo {
                    Tipo::Opcional(t) => (**t).clone(),
                    t => t.clone(),
                };
                let v = self.expresion(e, Some(&objetivo));
                let v = self.coercer(v, &objetivo);
                if !self.es_igualable(&objetivo) && !objetivo.es_error() {
                    let t = self.mostrar(&objetivo);
                    self.error("E0433", p.tramo, &[&t]);
                }
                if matches!(tipo, Tipo::Opcional(_)) {
                    return Patron::Algo(Box::new(Patron::Literal(v)));
                }
                Patron::Literal(v)
            }
            P::Rango(a, b, inclusivo) => {
                let x = self.expresion(a, Some(tipo));
                let x = self.coercer(x, tipo);
                let y = self.expresion(b, Some(tipo));
                let y = self.coercer(y, tipo);
                if !self.es_ordenable(tipo) && !tipo.es_error() {
                    let t = self.mostrar(tipo);
                    self.error("E0433", p.tramo, &[&t]);
                }
                Patron::Rango(x, y, *inclusivo)
            }
            P::Alternativas(v) => {
                let antes = self.marco_ref().ambitos.last().map(|a| a.len()).unwrap_or(0);
                let ps: Vec<Patron> = v.iter().map(|x| self.patron(x, tipo)).collect();
                let despues = self.marco_ref().ambitos.last().map(|a| a.len()).unwrap_or(0);
                if despues != antes {
                    self.error("E0434", p.tramo, &[]);
                }
                Patron::Alternativas(ps)
            }
        }
    }

    fn variante_sin_campos(&self, tipo: &Tipo, nombre: &str) -> Option<u32> {
        let Tipo::Definido(id, _) = tipo else { return None };
        let FormaTipo::Eleccion(v) = &self.ctx.programa.tipos[id.0 as usize].forma else { return None };
        let canonico = self.ctx.nombre_canonico(self.modulo, nombre);
        v.iter().position(|v| (v.nombre == nombre || v.nombre == canonico) && v.campos.is_empty()).map(|i| i as u32)
    }

    fn irrefutable(p: &Patron) -> bool {
        match p {
            Patron::Comodin | Patron::Enlace(_) => true,
            Patron::Alternativas(v) => v.iter().any(Self::irrefutable),
            _ => false,
        }
    }

    fn falta_cubrir(&self, tipo: &Tipo, patrones: &[Patron]) -> Option<String> {
        let planos: Vec<&Patron> = patrones
            .iter()
            .flat_map(|p| match p {
                Patron::Alternativas(v) => v.iter().collect::<Vec<_>>(),
                otro => vec![otro],
            })
            .collect();
        if planos.iter().any(|p| Self::irrefutable(p)) {
            return None;
        }
        match tipo {
            Tipo::Logico => {
                let cubre = |b: bool| {
                    planos
                        .iter()
                        .any(|p| matches!(p, Patron::Literal(Expr { clase: ClaseExpr::Logico(x), .. }) if *x == b))
                };
                match (cubre(true), cubre(false)) {
                    (true, true) => None,
                    (false, _) => Some("true".into()),
                    (_, false) => Some("false".into()),
                }
            }
            Tipo::Opcional(t) => {
                let nada = planos.iter().any(|p| matches!(p, Patron::Nada));
                let algos: Vec<Patron> = planos
                    .iter()
                    .filter_map(|p| if let Patron::Algo(x) = p { Some((**x).clone()) } else { None })
                    .collect();
                if !nada {
                    return Some("none".into());
                }
                self.falta_cubrir(t, &algos).map(|f| format!("some({f})"))
            }
            Tipo::Resultado(t, e) => {
                let bien: Vec<Patron> = planos
                    .iter()
                    .filter_map(|p| if let Patron::Bien(x) = p { Some((**x).clone()) } else { None })
                    .collect();
                let mal: Vec<Patron> = planos
                    .iter()
                    .filter_map(|p| if let Patron::Mal(x) = p { Some((**x).clone()) } else { None })
                    .collect();
                if let Some(f) = self.falta_cubrir(t, &bien) {
                    return Some(format!("ok({f})"));
                }
                self.falta_cubrir(e, &mal).map(|f| format!("err({f})"))
            }
            Tipo::Definido(id, args) => {
                let variantes = self.ctx.programa.variantes_de(*id, args);
                if variantes.is_empty() {
                    return Some("_".into());
                }
                for (i, (nombre, campos)) in variantes.iter().enumerate() {
                    let casos: Vec<&Vec<Patron>> = planos
                        .iter()
                        .filter_map(|p| match p {
                            Patron::Variante { variante, campos } if *variante as usize == i => Some(campos),
                            _ => None,
                        })
                        .collect();
                    if casos.is_empty() {
                        return Some(nombre.clone());
                    }
                    if campos.len() == 1 {
                        let sub: Vec<Patron> = casos.iter().map(|c| c[0].clone()).collect();
                        if let Some(f) = self.falta_cubrir(&campos[0], &sub) {
                            return Some(format!("{nombre}({f})"));
                        }
                    } else if !casos.iter().any(|c| c.iter().all(Self::irrefutable)) && !campos.is_empty() {
                        let cubierto = (0..campos.len()).all(|k| {
                            let sub: Vec<Patron> = casos.iter().map(|c| c[k].clone()).collect();
                            self.falta_cubrir(&campos[k], &sub).is_none()
                        }) && casos.len() == 1;
                        if !cubierto {
                            return Some(format!("{nombre}(..)"));
                        }
                    }
                }
                None
            }
            Tipo::Error => None,
            _ => Some("_".into()),
        }
    }
}
