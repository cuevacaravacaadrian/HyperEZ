use crate::funcion::{GenFuncion, Valor};
use semantica::ir::{Brazo, Expr, Patron};
use semantica::tipos::Tipo;
use sintaxis::OpBinario;

impl GenFuncion<'_, '_> {
    pub fn segun(&mut self, valor: &Expr, brazos: &[Brazo], tipo: &Tipo) -> Valor {
        let v = self.expr(valor);
        let vty = self.llvm(&v.tipo);
        let objeto = self.e.reservar(&vty);
        self.e.linea(format!("store {vty} {}, ptr {objeto}", v.op));
        let guarda = !matches!(tipo, Tipo::Unidad | Tipo::Nunca);
        let ty = self.llvm(tipo);
        let resultado = if guarda { Some(self.e.reservar(&ty)) } else { None };
        let fin = self.e.etiqueta("segun_fin");
        for b in brazos {
            let siguiente = self.e.etiqueta("brazo_siguiente");
            self.probar(&b.patron, &objeto, &v.tipo, &siguiente);
            if let Some(g) = &b.guarda {
                let c = self.expr(g);
                let cuerpo = self.e.etiqueta("brazo");
                self.e.bifurcar(&c.op, &cuerpo, &siguiente);
                self.e.bloque(&cuerpo);
            }
            let x = self.expr(&b.cuerpo);
            if !self.e.terminado {
                match &resultado {
                    Some(r) => {
                        let x = self.propio(x);
                        self.e.linea(format!("store {ty} {}, ptr {r}", x.op));
                    }
                    None => self.soltar(&x),
                }
            }
            self.e.saltar(&fin);
            self.e.bloque(&siguiente);
        }
        self.e.terminar("unreachable");
        self.e.bloque(&fin);
        self.soltar(&v);
        if *tipo == Tipo::Nunca {
            self.e.terminar("unreachable");
        }
        match resultado {
            Some(r) => {
                let op = self.e.valor(format!("load {ty}, ptr {r}"));
                Valor { op, tipo: tipo.clone(), propio: true }
            }
            None => self.unidad(),
        }
    }

    fn continuar_si(&mut self, condicion: &str, fallo: &str) {
        let sigue = self.e.etiqueta("coincide");
        self.e.bifurcar(condicion, &sigue, fallo);
        self.e.bloque(&sigue);
    }

    fn probar(&mut self, p: &Patron, ptr: &str, tipo: &Tipo, fallo: &str) {
        let ty = self.llvm(tipo);
        match p {
            Patron::Comodin => {}
            Patron::Enlace(l) => {
                let x = self.e.valor(format!("load {ty}, ptr {ptr}"));
                self.enlazar(*l, &x, tipo);
            }
            Patron::Literal(e) => {
                let x = self.e.valor(format!("load {ty}, ptr {ptr}"));
                let actual = Valor { op: x, tipo: tipo.clone(), propio: false };
                let lit = self.expr(e);
                let c = self.operar(OpBinario::Igual, &actual, &lit, e.tramo);
                self.continuar_si(&c, fallo);
            }
            Patron::Rango(a, b, inclusivo) => {
                let x = self.e.valor(format!("load {ty}, ptr {ptr}"));
                let actual = Valor { op: x, tipo: tipo.clone(), propio: false };
                let desde = self.expr(a);
                let hasta = self.expr(b);
                let c1 = self.operar(OpBinario::MayorIgual, &actual, &desde, a.tramo);
                let op = if *inclusivo { OpBinario::MenorIgual } else { OpBinario::Menor };
                let c2 = self.operar(op, &actual, &hasta, b.tramo);
                let c = self.e.valor(format!("and i1 {c1}, {c2}"));
                self.continuar_si(&c, fallo);
            }
            Patron::Nada => {
                let et = self.e.valor(format!("getelementptr {ty}, ptr {ptr}, i32 0, i32 0"));
                let hay = self.e.valor(format!("load i1, ptr {et}"));
                let no = self.e.valor(format!("xor i1 {hay}, true"));
                self.continuar_si(&no, fallo);
            }
            Patron::Algo(sub) | Patron::Bien(sub) | Patron::Mal(sub) => {
                let et = self.e.valor(format!("getelementptr {ty}, ptr {ptr}, i32 0, i32 0"));
                let hay = self.e.valor(format!("load i1, ptr {et}"));
                let (condicion, campo, interior) = match (p, tipo) {
                    (Patron::Mal(_), Tipo::Resultado(_, e)) => {
                        (self.e.valor(format!("xor i1 {hay}, true")), 2, (**e).clone())
                    }
                    (_, Tipo::Resultado(a, _)) | (_, Tipo::Opcional(a)) => (hay, 1, (**a).clone()),
                    _ => (hay, 1, Tipo::Error),
                };
                self.continuar_si(&condicion, fallo);
                let sub_ptr = self.e.valor(format!("getelementptr {ty}, ptr {ptr}, i32 0, i32 {campo}"));
                self.probar(sub, &sub_ptr, &interior, fallo);
            }
            Patron::Variante { variante, campos } => {
                let interior = self.g.d.interior(tipo);
                let base = if self.g.d.es_caja(tipo) {
                    let celda = self.g.d.celda(tipo);
                    let caja = self.e.valor(format!("load ptr, ptr {ptr}"));
                    self.e.valor(format!("getelementptr {celda}, ptr {caja}, i32 0, i32 1"))
                } else {
                    ptr.to_string()
                };
                let et = self.e.valor(format!("getelementptr {interior}, ptr {base}, i32 0, i32 0"));
                let etiqueta = self.e.valor(format!("load i32, ptr {et}"));
                let c = self.e.valor(format!("icmp eq i32 {etiqueta}, {variante}"));
                self.continuar_si(&c, fallo);
                if campos.is_empty() {
                    return;
                }
                let (vty, tipos) = self.g.d.variante(tipo, *variante);
                let carga = self.e.valor(format!("getelementptr {interior}, ptr {base}, i32 0, i32 1"));
                for (k, sub) in campos.iter().enumerate() {
                    let sub_ptr = self.e.valor(format!("getelementptr {vty}, ptr {carga}, i32 0, i32 {k}"));
                    self.probar(sub, &sub_ptr, &tipos[k], fallo);
                }
            }
            Patron::Alternativas(alternativas) => {
                let exito = self.e.etiqueta("alternativa_bien");
                for (i, alt) in alternativas.iter().enumerate() {
                    let otra =
                        if i + 1 == alternativas.len() { fallo.to_string() } else { self.e.etiqueta("alternativa") };
                    self.probar(alt, ptr, tipo, &otra);
                    self.e.saltar(&exito);
                    if i + 1 < alternativas.len() {
                        self.e.bloque(&otra);
                    }
                }
                self.e.bloque(&exito);
            }
        }
    }
}
