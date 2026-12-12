use crate::{Analizador, Bloque, ClaseExpr, ClaseInstr, Expr, Fallo, Instr, OpBinario, R};
use idiomas::Palabra;
use lexico::Clase;

impl Analizador<'_> {
    pub(crate) fn bloque(&mut self) -> R<Bloque> {
        let inicio = self.esperar(Clase::AbreLlave)?;
        let mut instrucciones = Vec::new();
        loop {
            self.saltar_lineas();
            if self.es(&Clase::CierraLlave) {
                self.avanzar();
                break;
            }
            if self.es(&Clase::Fin) {
                return Err(self.error_esperado("`}`"));
            }
            if self.parece_elemento() {
                self.error_esperado("`}`");
                let tramo = self.tramo_anterior();
                let error = Expr { clase: ClaseExpr::Error, tramo };
                instrucciones.push(Instr { clase: ClaseInstr::Expresion(error), tramo });
                break;
            }
            let comienzo = self.tramo_actual();
            match self.instruccion() {
                Ok(i) => {
                    instrucciones.push(i);
                    if self.fin_de_instruccion().is_err() {
                        self.recuperar_instruccion();
                    }
                }
                Err(Fallo) => {
                    self.recuperar_instruccion();
                    let tramo = self.desde(comienzo);
                    let error = Expr { clase: ClaseExpr::Error, tramo };
                    instrucciones.push(Instr { clase: ClaseInstr::Expresion(error), tramo });
                }
            }
        }
        Ok(Bloque { instrucciones, tramo: self.desde(inicio) })
    }

    fn recuperar_instruccion(&mut self) {
        let mut profundidad = 0i32;
        loop {
            match self.actual() {
                Clase::Fin => return,
                Clase::CierraLlave if profundidad == 0 => return,
                Clase::AbreLlave | Clase::AbreParentesis | Clase::AbreCorchete => profundidad += 1,
                Clase::CierraLlave | Clase::CierraParentesis | Clase::CierraCorchete => profundidad -= 1,
                Clase::NuevaLinea if profundidad <= 0 => {
                    self.avanzar();
                    return;
                }
                _ => {}
            }
            self.avanzar();
        }
    }

    fn termina_instruccion(&self) -> bool {
        matches!(self.actual(), Clase::NuevaLinea | Clase::PuntoYComa | Clase::CierraLlave | Clase::Fin)
    }

    pub(crate) fn instruccion(&mut self) -> R<Instr> {
        let inicio = self.tramo_actual();
        let clase = match self.actual().clone() {
            Clase::Palabra(Palabra::Var) => {
                self.avanzar();
                let nombre = self.nombre()?;
                let tipo = if self.tomar(&Clase::DosPuntos) { Some(self.tipo()?) } else { None };
                self.esperar(Clase::Igual)?;
                let valor = self.expresion()?;
                ClaseInstr::Declaracion { mutable: true, nombre, tipo, valor }
            }
            Clase::Identificador(_) if self.mirar(1) == &Clase::DosPuntos => {
                let nombre = self.nombre()?;
                self.avanzar();
                let tipo = Some(self.tipo()?);
                self.esperar(Clase::Igual)?;
                let valor = self.expresion()?;
                ClaseInstr::Declaracion { mutable: false, nombre, tipo, valor }
            }
            Clase::Palabra(Palabra::Each) => {
                self.avanzar();
                let primero = self.nombre()?;
                let (indice, variable) =
                    if self.tomar(&Clase::Coma) { (Some(primero), self.nombre()?) } else { (None, primero) };
                if !self.tomar_palabra(Palabra::In) {
                    let esperado = format!("`{}`", self.idioma.escribir(Palabra::In));
                    return Err(self.error_esperado(&esperado));
                }
                let iterable = self.expresion()?;
                let cuerpo = self.bloque()?;
                ClaseInstr::Cada { indice, variable, iterable, cuerpo }
            }
            Clase::Palabra(Palabra::While) => {
                self.avanzar();
                let condicion = self.expresion()?;
                let cuerpo = self.bloque()?;
                ClaseInstr::Mientras { condicion, cuerpo }
            }
            Clase::Palabra(Palabra::Loop) => {
                self.avanzar();
                let cuerpo = self.bloque()?;
                ClaseInstr::Repetir { cuerpo }
            }
            Clase::Palabra(Palabra::Break) => {
                self.avanzar();
                ClaseInstr::Salir
            }
            Clase::Palabra(Palabra::Next) => {
                self.avanzar();
                ClaseInstr::Siguiente
            }
            Clase::Palabra(Palabra::Return) => {
                self.avanzar();
                if self.termina_instruccion() {
                    ClaseInstr::Devolver(None)
                } else {
                    ClaseInstr::Devolver(Some(self.expresion()?))
                }
            }
            Clase::Palabra(Palabra::Fail) => {
                self.avanzar();
                ClaseInstr::Fallar(self.expresion()?)
            }
            _ => {
                let expr = self.expresion()?;
                let operador = match self.actual() {
                    Clase::Igual => Some(None),
                    Clase::MasIgual => Some(Some(OpBinario::Suma)),
                    Clase::MenosIgual => Some(Some(OpBinario::Resta)),
                    Clase::PorIgual => Some(Some(OpBinario::Producto)),
                    Clase::EntreIgual => Some(Some(OpBinario::Division)),
                    Clase::RestoIgual => Some(Some(OpBinario::Resto)),
                    Clase::YBitsIgual => Some(Some(OpBinario::YBits)),
                    Clase::OBitsIgual => Some(Some(OpBinario::OBits)),
                    Clase::OExclusivoIgual => Some(Some(OpBinario::OExclusivo)),
                    Clase::DesplazarIzqIgual => Some(Some(OpBinario::DesplazarIzq)),
                    Clase::DesplazarDerIgual => Some(Some(OpBinario::DesplazarDer)),
                    _ => None,
                };
                match operador {
                    Some(operador) => {
                        self.avanzar();
                        if !matches!(
                            expr.clase,
                            ClaseExpr::Nombre(_) | ClaseExpr::Yo | ClaseExpr::Miembro(..) | ClaseExpr::Indice(..)
                        ) {
                            self.error_en("E0206", expr.tramo, &[]);
                        }
                        let valor = self.expresion()?;
                        ClaseInstr::Asignacion { destino: expr, operador, valor }
                    }
                    None => ClaseInstr::Expresion(expr),
                }
            }
        };
        Ok(Instr { clase, tramo: self.desde(inicio) })
    }
}
