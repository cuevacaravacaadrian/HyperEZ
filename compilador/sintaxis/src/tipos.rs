use crate::{Analizador, ClaseTipo, ExprTipo, Fallo, R};
use lexico::Clase;

impl Analizador<'_> {
    pub(crate) fn tipo(&mut self) -> R<ExprTipo> {
        let base = self.tipo_postfijo()?;
        if self.es(&Clase::Exclamacion) {
            self.avanzar();
            let error = self.tipo_postfijo()?;
            let tramo = base.tramo.unir(error.tramo);
            return Ok(ExprTipo {
                clase: ClaseTipo::Resultado(Box::new(base), Box::new(error)),
                tramo,
            });
        }
        Ok(base)
    }

    fn tipo_postfijo(&mut self) -> R<ExprTipo> {
        let mut t = self.tipo_primario()?;
        while self.es(&Clase::Interrogacion) {
            let fin = self.avanzar().tramo;
            let tramo = t.tramo.unir(fin);
            t = ExprTipo {
                clase: ClaseTipo::Opcional(Box::new(t)),
                tramo,
            };
        }
        Ok(t)
    }

    fn tipo_primario(&mut self) -> R<ExprTipo> {
        let inicio = self.tramo_actual();
        match self.actual() {
            Clase::Identificador(_) => {
                let mut ruta = vec![self.nombre()?];
                while self.es(&Clase::Punto) && matches!(self.mirar(1), Clase::Identificador(_)) {
                    self.avanzar();
                    ruta.push(self.nombre()?);
                }
                let mut argumentos = Vec::new();
                if self.tomar(&Clase::AbreCorchete) {
                    while !self.es(&Clase::CierraCorchete) {
                        argumentos.push(self.tipo()?);
                        if !self.tomar(&Clase::Coma) {
                            break;
                        }
                    }
                    self.esperar(Clase::CierraCorchete)?;
                }
                Ok(ExprTipo {
                    clase: ClaseTipo::Nombre(ruta, argumentos),
                    tramo: self.desde(inicio),
                })
            }
            Clase::AbreCorchete => {
                self.avanzar();
                let elemento = self.tipo()?;
                self.esperar(Clase::CierraCorchete)?;
                Ok(ExprTipo {
                    clase: ClaseTipo::Lista(Box::new(elemento)),
                    tramo: self.desde(inicio),
                })
            }
            Clase::AbreParentesis => {
                self.avanzar();
                let mut elementos = Vec::new();
                while !self.es(&Clase::CierraParentesis) {
                    elementos.push(self.tipo()?);
                    if !self.tomar(&Clase::Coma) {
                        break;
                    }
                }
                self.esperar(Clase::CierraParentesis)?;
                if self.tomar(&Clase::Flecha) {
                    let retorno = self.tipo()?;
                    return Ok(ExprTipo {
                        clase: ClaseTipo::Funcion(elementos, Some(Box::new(retorno))),
                        tramo: self.desde(inicio),
                    });
                }
                if elementos.len() == 1 {
                    let mut unico = elementos.pop().unwrap_or(ExprTipo {
                        clase: ClaseTipo::Error,
                        tramo: inicio,
                    });
                    unico.tramo = self.desde(inicio);
                    return Ok(unico);
                }
                Ok(ExprTipo {
                    clase: ClaseTipo::Tupla(elementos),
                    tramo: self.desde(inicio),
                })
            }
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0204", t, &[d]);
                Err(Fallo)
            }
        }
    }
}
