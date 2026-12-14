use crate::{
    Analizador, Argumento, Bloque, Brazo, ClaseExpr, ClaseInstr, ClasePatron, Expr, Fallo, OpBinario, OpUnario,
    ParamCierre, ParteTexto, Patron, R,
};
use idiomas::Palabra;
use lexico::Clase;

const NIVEL_ALTERNATIVA: u8 = 1;
const NIVEL_COMPARACION: u8 = 4;
const NIVEL_RANGO: u8 = 5;
const NIVEL_CONVERSION: u8 = 12;

fn operador_binario(c: &Clase) -> Option<(OpBinario, u8)> {
    Some(match c {
        Clase::O => (OpBinario::O, 2),
        Clase::Y => (OpBinario::Y, 3),
        Clase::IgualIgual => (OpBinario::Igual, NIVEL_COMPARACION),
        Clase::Distinto => (OpBinario::Distinto, NIVEL_COMPARACION),
        Clase::Menor => (OpBinario::Menor, NIVEL_COMPARACION),
        Clase::MenorIgual => (OpBinario::MenorIgual, NIVEL_COMPARACION),
        Clase::Mayor => (OpBinario::Mayor, NIVEL_COMPARACION),
        Clase::MayorIgual => (OpBinario::MayorIgual, NIVEL_COMPARACION),
        Clase::Barra => (OpBinario::OBits, 6),
        Clase::OExclusivo => (OpBinario::OExclusivo, 7),
        Clase::YBits => (OpBinario::YBits, 8),
        Clase::DesplazarIzq => (OpBinario::DesplazarIzq, 9),
        Clase::DesplazarDer => (OpBinario::DesplazarDer, 9),
        Clase::Mas => (OpBinario::Suma, 10),
        Clase::Menos => (OpBinario::Resta, 10),
        Clase::Por => (OpBinario::Producto, 11),
        Clase::Entre => (OpBinario::Division, 11),
        Clase::Resto => (OpBinario::Resto, 11),
        _ => return None,
    })
}

impl Analizador<'_> {
    pub(crate) fn expresion(&mut self) -> R<Expr> {
        self.expresion_nivel(0)
    }

    fn expresion_nivel(&mut self, minimo: u8) -> R<Expr> {
        let mut izq = self.unaria()?;
        loop {
            let actual = self.actual().clone();
            if actual == Clase::Palabra(Palabra::Else) && minimo < NIVEL_ALTERNATIVA {
                self.avanzar();
                let der = self.expresion_nivel(NIVEL_ALTERNATIVA)?;
                let tramo = izq.tramo.unir(der.tramo);
                izq = Expr { clase: ClaseExpr::Alternativa(Box::new(izq), Box::new(der)), tramo };
                continue;
            }
            if matches!(actual, Clase::Rango | Clase::RangoAbierto) && minimo < NIVEL_RANGO {
                self.avanzar();
                let der = self.expresion_nivel(NIVEL_RANGO)?;
                let tramo = izq.tramo.unir(der.tramo);
                izq = Expr {
                    clase: ClaseExpr::Rango {
                        desde: Box::new(izq),
                        hasta: Box::new(der),
                        inclusivo: actual == Clase::Rango,
                    },
                    tramo,
                };
                continue;
            }
            if actual == Clase::Palabra(Palabra::As) && minimo < NIVEL_CONVERSION {
                self.avanzar();
                let tipo = self.tipo()?;
                let tramo = izq.tramo.unir(tipo.tramo);
                izq = Expr { clase: ClaseExpr::Conversion(Box::new(izq), tipo), tramo };
                continue;
            }
            let Some((op, nivel)) = operador_binario(&actual) else {
                break;
            };
            if nivel <= minimo {
                break;
            }
            self.avanzar();
            let der = self.expresion_nivel(nivel)?;
            if op.es_comparacion()
                && let ClaseExpr::Binario(previo, ..) = &izq.clase
                && previo.es_comparacion()
            {
                self.error_en("E0207", izq.tramo, &[]);
            }
            let tramo = izq.tramo.unir(der.tramo);
            izq = Expr { clase: ClaseExpr::Binario(op, Box::new(izq), Box::new(der)), tramo };
        }
        Ok(izq)
    }

    fn unaria(&mut self) -> R<Expr> {
        let inicio = self.tramo_actual();
        let op = match self.actual() {
            Clase::Menos => Some(OpUnario::Negativo),
            Clase::Exclamacion => Some(OpUnario::No),
            Clase::Virgulilla => Some(OpUnario::NoBits),
            _ => None,
        };
        if let Some(op) = op {
            self.avanzar();
            let e = self.unaria()?;
            let tramo = inicio.unir(e.tramo);
            return Ok(Expr { clase: ClaseExpr::Unario(op, Box::new(e)), tramo });
        }
        let base = self.primaria()?;
        self.postfijos(base)
    }

    fn postfijos(&mut self, mut e: Expr) -> R<Expr> {
        loop {
            let explicitos = self.es(&Clase::AbreCorchete)
                && matches!(e.clase, ClaseExpr::Nombre(_) | ClaseExpr::Miembro(..))
                && self.tipos_explicitos_adelante();
            match self.actual() {
                Clase::Punto => {
                    self.avanzar();
                    let nombre = match self.actual().clone() {
                        Clase::Entero(n) => {
                            let tramo = self.avanzar().tramo;
                            crate::Nombre { texto: n.to_string(), tramo }
                        }
                        _ => self.nombre()?,
                    };
                    let tramo = e.tramo.unir(nombre.tramo);
                    e = Expr { clase: ClaseExpr::Miembro(Box::new(e), nombre), tramo };
                }
                Clase::Exclamacion if self.mirar(1) == &Clase::AbreParentesis => {
                    self.avanzar();
                    e = self.llamada(e, true)?;
                }
                Clase::AbreParentesis => e = self.llamada(e, false)?,
                Clase::AbreCorchete if explicitos => {
                    self.avanzar();
                    let mut tipos = Vec::new();
                    while !self.es(&Clase::CierraCorchete) {
                        tipos.push(self.tipo()?);
                        if !self.tomar(&Clase::Coma) {
                            break;
                        }
                    }
                    self.esperar(Clase::CierraCorchete)?;
                    let tramo = self.desde(e.tramo);
                    e = Expr { clase: ClaseExpr::ConTipos(Box::new(e), tipos), tramo };
                }
                Clase::AbreCorchete => {
                    self.avanzar();
                    let indice = self.expresion()?;
                    self.esperar(Clase::CierraCorchete)?;
                    let tramo = self.desde(e.tramo);
                    e = Expr { clase: ClaseExpr::Indice(Box::new(e), Box::new(indice)), tramo };
                }
                Clase::Interrogacion => {
                    self.avanzar();
                    let tramo = self.desde(e.tramo);
                    e = Expr { clase: ClaseExpr::Propagar(Box::new(e)), tramo };
                }
                _ => return Ok(e),
            }
        }
    }

    fn tipos_explicitos_adelante(&mut self) -> bool {
        let pos = self.pos;
        let n = self.diagnosticos.len();
        self.avanzar();
        let mut valido = !self.es(&Clase::CierraCorchete);
        while valido && !self.es(&Clase::CierraCorchete) {
            valido = self.tipo().is_ok();
            if !self.tomar(&Clase::Coma) {
                break;
            }
        }
        valido = valido && self.tomar(&Clase::CierraCorchete) && self.es(&Clase::AbreParentesis);
        self.pos = pos;
        self.diagnosticos.truncate(n);
        valido
    }

    fn llamada(&mut self, funcion: Expr, muta: bool) -> R<Expr> {
        self.esperar(Clase::AbreParentesis)?;
        let mut argumentos = Vec::new();
        while !self.es(&Clase::CierraParentesis) {
            let mutable = self.tomar_palabra(Palabra::Var);
            let nombre = if matches!(self.actual(), Clase::Identificador(_)) && self.mirar(1) == &Clase::DosPuntos {
                let n = self.nombre()?;
                self.avanzar();
                Some(n)
            } else {
                None
            };
            let valor = self.expresion()?;
            argumentos.push(Argumento { nombre, valor, mutable });
            if !self.tomar(&Clase::Coma) {
                break;
            }
        }
        self.esperar(Clase::CierraParentesis)?;
        let tramo = self.desde(funcion.tramo);
        Ok(Expr { clase: ClaseExpr::Llamada { funcion: Box::new(funcion), argumentos, muta }, tramo })
    }

    fn es_cierre(&self) -> bool {
        let mut profundidad = 0usize;
        let mut i = 0;
        loop {
            match self.mirar(i) {
                Clase::AbreParentesis | Clase::AbreCorchete => profundidad += 1,
                Clase::CierraParentesis | Clase::CierraCorchete => {
                    profundidad -= 1;
                    if profundidad == 0 {
                        return matches!(self.mirar(i + 1), Clase::FlechaDoble | Clase::Flecha);
                    }
                }
                Clase::Fin | Clase::NuevaLinea | Clase::AbreLlave | Clase::CierraLlave => {
                    return false;
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn primaria(&mut self) -> R<Expr> {
        let inicio = self.tramo_actual();
        let clase = match self.actual().clone() {
            Clase::Entero(v) => {
                self.avanzar();
                ClaseExpr::Entero(v)
            }
            Clase::Decimal(v) => {
                self.avanzar();
                ClaseExpr::Decimal(v)
            }
            Clase::Caracter(c) => {
                self.avanzar();
                ClaseExpr::Caracter(c)
            }
            Clase::Texto(t) => {
                self.avanzar();
                ClaseExpr::Texto(t)
            }
            Clase::TextoInicio(t) => return self.interpolacion(t),
            Clase::Palabra(Palabra::True) => {
                self.avanzar();
                ClaseExpr::Logico(true)
            }
            Clase::Palabra(Palabra::False) => {
                self.avanzar();
                ClaseExpr::Logico(false)
            }
            Clase::Palabra(Palabra::None) => {
                self.avanzar();
                ClaseExpr::Nada
            }
            Clase::Palabra(Palabra::SelfValue) => {
                self.avanzar();
                ClaseExpr::Yo
            }
            Clase::Identificador(_) => ClaseExpr::Nombre(self.nombre()?),
            Clase::Punto => {
                self.avanzar();
                ClaseExpr::MiembroImplicito(self.nombre()?)
            }
            Clase::AbreParentesis if self.es_cierre() => return self.cierre(),
            Clase::AbreParentesis => {
                self.avanzar();
                let mut elementos = Vec::new();
                let mut coma = false;
                while !self.es(&Clase::CierraParentesis) {
                    elementos.push(self.expresion()?);
                    if !self.tomar(&Clase::Coma) {
                        break;
                    }
                    coma = true;
                }
                self.esperar(Clase::CierraParentesis)?;
                if elementos.len() == 1 && !coma {
                    let mut e = elementos.pop().ok_or(Fallo)?;
                    e.tramo = self.desde(inicio);
                    return Ok(e);
                }
                ClaseExpr::Tupla(elementos)
            }
            Clase::AbreCorchete => {
                self.avanzar();
                let mut elementos = Vec::new();
                while !self.es(&Clase::CierraCorchete) {
                    elementos.push(self.expresion()?);
                    if !self.tomar(&Clase::Coma) {
                        break;
                    }
                }
                self.esperar(Clase::CierraCorchete)?;
                ClaseExpr::Lista(elementos)
            }
            Clase::AbreLlave => ClaseExpr::Bloque(self.bloque()?),
            Clase::Palabra(Palabra::Break | Palabra::Next | Palabra::Return | Palabra::Fail) => {
                let instruccion = self.instruccion()?;
                let tramo = instruccion.tramo;
                ClaseExpr::Bloque(Bloque { instrucciones: vec![instruccion], tramo })
            }
            Clase::Palabra(Palabra::Unsafe) => {
                self.avanzar();
                ClaseExpr::Inseguro(self.bloque()?)
            }
            Clase::Palabra(Palabra::If) => return self.si(),
            Clase::Palabra(Palabra::When) => return self.segun(),
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0202", t, &[d]);
                return Err(Fallo);
            }
        };
        Ok(Expr { clase, tramo: self.desde(inicio) })
    }

    fn interpolacion(&mut self, primero: String) -> R<Expr> {
        let inicio = self.avanzar().tramo;
        let mut partes = Vec::new();
        if !primero.is_empty() {
            partes.push(ParteTexto::Literal(primero));
        }
        loop {
            let e = self.expresion()?;
            partes.push(ParteTexto::Expresion(e));
            match self.actual().clone() {
                Clase::TextoMedio(t) => {
                    self.avanzar();
                    if !t.is_empty() {
                        partes.push(ParteTexto::Literal(t));
                    }
                }
                Clase::TextoFin(t) => {
                    self.avanzar();
                    if !t.is_empty() {
                        partes.push(ParteTexto::Literal(t));
                    }
                    break;
                }
                _ => return Err(self.error_esperado("`}`")),
            }
        }
        Ok(Expr { clase: ClaseExpr::Interpolacion(partes), tramo: self.desde(inicio) })
    }

    fn cierre(&mut self) -> R<Expr> {
        let inicio = self.esperar(Clase::AbreParentesis)?;
        let mut parametros = Vec::new();
        while !self.es(&Clase::CierraParentesis) {
            let nombre = self.nombre()?;
            let tipo = if self.tomar(&Clase::DosPuntos) { Some(self.tipo()?) } else { None };
            parametros.push(ParamCierre { nombre, tipo });
            if !self.tomar(&Clase::Coma) {
                break;
            }
        }
        self.esperar(Clase::CierraParentesis)?;
        let retorno = if self.tomar(&Clase::Flecha) { Some(self.tipo()?) } else { None };
        self.esperar(Clase::FlechaDoble)?;
        let cuerpo = self.expresion()?;
        let tramo = inicio.unir(cuerpo.tramo);
        Ok(Expr { clase: ClaseExpr::Cierre { parametros, retorno, cuerpo: Box::new(cuerpo) }, tramo })
    }

    fn si(&mut self) -> R<Expr> {
        let inicio = self.avanzar().tramo;
        let condicion = self.expresion()?;
        let entonces = self.bloque()?;
        let sino = if self.tomar_palabra(Palabra::Else) {
            if self.es_palabra(Palabra::If) {
                Some(Box::new(self.si()?))
            } else {
                let b = self.bloque()?;
                let tramo = b.tramo;
                Some(Box::new(Expr { clase: ClaseExpr::Bloque(b), tramo }))
            }
        } else {
            None
        };
        Ok(Expr { clase: ClaseExpr::Si { condicion: Box::new(condicion), entonces, sino }, tramo: self.desde(inicio) })
    }

    fn segun(&mut self) -> R<Expr> {
        let inicio = self.avanzar().tramo;
        let valor = self.expresion()?;
        self.esperar(Clase::AbreLlave)?;
        let mut brazos = Vec::new();
        loop {
            self.saltar_lineas();
            while self.tomar(&Clase::Coma) {
                self.saltar_lineas();
            }
            if self.tomar(&Clase::CierraLlave) {
                break;
            }
            if self.es(&Clase::Fin) {
                return Err(self.error_esperado("`}`"));
            }
            let patron = if self.es_palabra(Palabra::Else) {
                let t = self.avanzar().tramo;
                Patron { clase: ClasePatron::Comodin, tramo: t }
            } else {
                self.patron()?
            };
            let guarda = if self.tomar_palabra(Palabra::If) { Some(self.expresion()?) } else { None };
            self.esperar(Clase::FlechaDoble)?;
            let instruccion = self.instruccion()?;
            let cuerpo = match instruccion.clase {
                ClaseInstr::Expresion(e) => e,
                _ => {
                    let tramo = instruccion.tramo;
                    Expr { clase: ClaseExpr::Bloque(Bloque { instrucciones: vec![instruccion], tramo }), tramo }
                }
            };
            brazos.push(Brazo { patron, guarda, cuerpo });
            if !matches!(self.actual(), Clase::CierraLlave | Clase::Coma) {
                self.fin_de_instruccion()?;
            }
        }
        Ok(Expr { clase: ClaseExpr::Segun { valor: Box::new(valor), brazos }, tramo: self.desde(inicio) })
    }

    pub(crate) fn patron(&mut self) -> R<Patron> {
        let primero = self.patron_simple()?;
        if !self.es(&Clase::Barra) {
            return Ok(primero);
        }
        let mut alternativas = vec![primero];
        while self.tomar(&Clase::Barra) {
            alternativas.push(self.patron_simple()?);
        }
        let tramo = alternativas[0].tramo.unir(alternativas[alternativas.len() - 1].tramo);
        Ok(Patron { clase: ClasePatron::Alternativas(alternativas), tramo })
    }

    fn literal_de_patron(&mut self) -> R<Expr> {
        let inicio = self.tramo_actual();
        let negativo = self.tomar(&Clase::Menos);
        let clase = match self.actual().clone() {
            Clase::Entero(v) => ClaseExpr::Entero(v),
            Clase::Decimal(v) => ClaseExpr::Decimal(v),
            Clase::Caracter(c) if !negativo => ClaseExpr::Caracter(c),
            Clase::Texto(t) if !negativo => ClaseExpr::Texto(t),
            Clase::Palabra(Palabra::True) if !negativo => ClaseExpr::Logico(true),
            Clase::Palabra(Palabra::False) if !negativo => ClaseExpr::Logico(false),
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0205", t, &[d]);
                return Err(Fallo);
            }
        };
        self.avanzar();
        let tramo = self.desde(inicio);
        let e = Expr { clase, tramo };
        if negativo {
            return Ok(Expr { clase: ClaseExpr::Unario(OpUnario::Negativo, Box::new(e)), tramo });
        }
        Ok(e)
    }

    fn patron_simple(&mut self) -> R<Patron> {
        let inicio = self.tramo_actual();
        let clase = match self.actual().clone() {
            Clase::Identificador(n) if n == "_" => {
                self.avanzar();
                ClasePatron::Comodin
            }
            Clase::Palabra(Palabra::None) => {
                self.avanzar();
                ClasePatron::Nada
            }
            Clase::Identificador(_) | Clase::Punto => {
                self.tomar(&Clase::Punto);
                let mut ruta = vec![self.nombre()?];
                while self.tomar(&Clase::Punto) {
                    ruta.push(self.nombre()?);
                }
                if self.tomar(&Clase::AbreParentesis) {
                    let mut sub = Vec::new();
                    while !self.es(&Clase::CierraParentesis) {
                        sub.push(self.patron()?);
                        if !self.tomar(&Clase::Coma) {
                            break;
                        }
                    }
                    self.esperar(Clase::CierraParentesis)?;
                    ClasePatron::Variante(ruta, sub)
                } else if ruta.len() == 1 {
                    ClasePatron::Nombre(ruta.remove(0))
                } else {
                    ClasePatron::Variante(ruta, Vec::new())
                }
            }
            _ => {
                let desde = self.literal_de_patron()?;
                if matches!(self.actual(), Clase::Rango | Clase::RangoAbierto) {
                    let inclusivo = self.avanzar().clase == Clase::Rango;
                    let hasta = self.literal_de_patron()?;
                    ClasePatron::Rango(Box::new(desde), Box::new(hasta), inclusivo)
                } else {
                    ClasePatron::Literal(Box::new(desde))
                }
            }
        };
        Ok(Patron { clase, tramo: self.desde(inicio) })
    }
}
