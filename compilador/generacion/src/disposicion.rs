use semantica::Programa;
use semantica::ir::FormaTipo;
use semantica::tipos::{IdTipo, Tipo};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Cómo se representan los tipos de HyperEZ en LLVM: formas, tamaños y nombres.
pub struct Disposicion<'p> {
    pub programa: &'p Programa,
    puntero: u64,
    cajas: HashMap<Tipo, bool>,
    pub declaraciones: BTreeMap<String, String>,
}

pub fn escapar(nombre: &str) -> String {
    let mut s = String::new();
    for b in nombre.bytes() {
        if b.is_ascii_alphanumeric() || b"._-[]<>,:?!".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("\\{b:02X}"));
        }
    }
    s
}

impl<'p> Disposicion<'p> {
    pub fn nueva(programa: &'p Programa, puntero: u64) -> Self {
        Disposicion { programa, puntero, cajas: HashMap::new(), declaraciones: BTreeMap::new() }
    }

    pub fn nombre(&self, t: &Tipo) -> String {
        match t {
            Tipo::Definido(id, args) => {
                let def = self.programa.tipo(*id);
                let base = if def.modulo.is_empty() || def.modulo == "main" {
                    def.nombre.clone()
                } else {
                    format!("{}.{}", def.modulo, def.nombre)
                };
                if args.is_empty() {
                    base
                } else {
                    let a: Vec<String> = args.iter().map(|a| self.nombre(a)).collect();
                    format!("{base}[{}]", a.join(","))
                }
            }
            Tipo::Lista(x) => format!("[{}]", self.nombre(x)),
            Tipo::Opcional(x) => format!("{}?", self.nombre(x)),
            Tipo::Resultado(a, b) => format!("{}!{}", self.nombre(a), self.nombre(b)),
            Tipo::Puntero(x) => format!("Ptr[{}]", self.nombre(x)),
            Tipo::Tupla(v) => format!("({})", v.iter().map(|x| self.nombre(x)).collect::<Vec<_>>().join(",")),
            Tipo::Funcion(p, r) => {
                format!("fn({})->{}", p.iter().map(|x| self.nombre(x)).collect::<Vec<_>>().join(","), self.nombre(r))
            }
            otro => self.programa.mostrar(otro),
        }
    }

    fn contiene(&self, t: &Tipo, objetivo: IdTipo, visitados: &mut HashSet<Tipo>) -> bool {
        match t {
            Tipo::Opcional(x) => self.contiene(x, objetivo, visitados),
            Tipo::Resultado(a, b) => self.contiene(a, objetivo, visitados) || self.contiene(b, objetivo, visitados),
            Tipo::Tupla(v) => v.iter().any(|x| self.contiene(x, objetivo, visitados)),
            Tipo::Definido(id, args) => {
                if *id == objetivo {
                    return true;
                }
                if !visitados.insert(t.clone()) {
                    return false;
                }
                self.componentes(*id, args).iter().any(|x| self.contiene(x, objetivo, visitados))
            }
            _ => false,
        }
    }

    fn componentes(&self, id: IdTipo, args: &[Tipo]) -> Vec<Tipo> {
        match &self.programa.tipo(id).forma {
            FormaTipo::Registro(c) => c.iter().map(|c| c.tipo.sustituir(args)).collect(),
            FormaTipo::Eleccion(v) => v.iter().flat_map(|v| v.campos.iter().map(|c| c.tipo.sustituir(args))).collect(),
        }
    }

    /// Un tipo definido que se contiene a sí mismo por valor se guarda en el montón.
    pub fn es_caja(&mut self, t: &Tipo) -> bool {
        let Tipo::Definido(id, args) = t else { return false };
        if let Some(c) = self.cajas.get(t) {
            return *c;
        }
        let mut visitados = HashSet::new();
        let r = self.componentes(*id, args).iter().any(|x| self.contiene(x, *id, &mut visitados));
        self.cajas.insert(t.clone(), r);
        r
    }

    pub fn trivial(&mut self, t: &Tipo) -> bool {
        match t {
            Tipo::Texto | Tipo::Lista(_) | Tipo::Funcion(..) => false,
            Tipo::Opcional(x) => self.trivial(x),
            Tipo::Resultado(a, b) => self.trivial(a) && self.trivial(b),
            Tipo::Tupla(v) => v.iter().all(|x| self.trivial(x)),
            Tipo::Definido(id, args) => {
                if self.es_caja(t) {
                    return false;
                }
                let c = self.componentes(*id, args);
                c.iter().all(|x| self.trivial(x))
            }
            _ => true,
        }
    }

    pub fn llvm(&mut self, t: &Tipo) -> String {
        match t {
            Tipo::Entero(e) => format!("i{}", e.bits()),
            Tipo::Decimal(32) => "float".into(),
            Tipo::Decimal(_) => "double".into(),
            Tipo::Logico => "i1".into(),
            Tipo::Caracter => "i32".into(),
            Tipo::Texto | Tipo::Lista(_) | Tipo::Puntero(_) => "ptr".into(),
            Tipo::Funcion(..) => "{ ptr, ptr }".into(),
            Tipo::Unidad | Tipo::Nunca | Tipo::Error | Tipo::Parametro(..) => "{}".into(),
            Tipo::Opcional(x) => format!("{{ i1, {} }}", self.llvm(x)),
            Tipo::Resultado(a, b) => format!("{{ i1, {}, {} }}", self.llvm(a), self.llvm(b)),
            Tipo::Tupla(v) => {
                let partes: Vec<String> = v.iter().map(|x| self.llvm(x)).collect();
                format!("{{ {} }}", partes.join(", "))
            }
            Tipo::Definido(..) => {
                if self.es_caja(t) {
                    return "ptr".into();
                }
                self.interior(t)
            }
        }
    }

    /// Tipo LLVM con nombre de la representación en línea de un tipo definido.
    pub fn interior(&mut self, t: &Tipo) -> String {
        let nombre = format!("%\"{}\"", escapar(&self.nombre(t)));
        if !self.declaraciones.contains_key(&nombre) {
            self.declaraciones.insert(nombre.clone(), "opaque".into());
            let cuerpo = self.cuerpo(t);
            self.declaraciones.insert(nombre.clone(), cuerpo);
        }
        nombre
    }

    /// Tipo LLVM de la celda del montón de un tipo en caja: contador y valor.
    pub fn celda(&mut self, t: &Tipo) -> String {
        let interior = self.interior(t);
        format!("{{ i64, {interior} }}")
    }

    fn cuerpo(&mut self, t: &Tipo) -> String {
        let Tipo::Definido(id, args) = t else { return "{}".into() };
        match self.programa.tipo(*id).forma.clone() {
            FormaTipo::Registro(c) => {
                let partes: Vec<String> = c.iter().map(|c| self.llvm(&c.tipo.sustituir(args))).collect();
                format!("{{ {} }}", partes.join(", "))
            }
            FormaTipo::Eleccion(_) => {
                let palabras = self.palabras_carga(t);
                format!("{{ i32, [{palabras} x i64] }}")
            }
        }
    }

    pub fn palabras_carga(&mut self, t: &Tipo) -> u64 {
        let Tipo::Definido(id, args) = t else { return 0 };
        let FormaTipo::Eleccion(v) = self.programa.tipo(*id).forma.clone() else { return 0 };
        let mut maximo = 0;
        for var in &v {
            let tipos: Vec<Tipo> = var.campos.iter().map(|c| c.tipo.sustituir(args)).collect();
            let (tam, _) = self.tamano(&Tipo::Tupla(tipos));
            maximo = maximo.max(tam);
        }
        maximo.div_ceil(8)
    }

    pub fn variante(&mut self, t: &Tipo, i: u32) -> (String, Vec<Tipo>) {
        let Tipo::Definido(id, args) = t else { return ("{}".into(), Vec::new()) };
        let FormaTipo::Eleccion(v) = self.programa.tipo(*id).forma.clone() else { return ("{}".into(), Vec::new()) };
        let tipos: Vec<Tipo> = v[i as usize].campos.iter().map(|c| c.tipo.sustituir(args)).collect();
        let llvm = self.llvm(&Tipo::Tupla(tipos.clone()));
        (llvm, tipos)
    }

    pub fn campos(&self, t: &Tipo) -> Vec<Tipo> {
        match t {
            Tipo::Definido(id, args) => self.programa.campos_de(*id, args).into_iter().map(|(_, t)| t).collect(),
            Tipo::Tupla(v) => v.clone(),
            _ => Vec::new(),
        }
    }

    pub fn tamano(&mut self, t: &Tipo) -> (u64, u64) {
        fn agregado(d: &mut Disposicion, v: &[Tipo]) -> (u64, u64) {
            let mut tam = 0u64;
            let mut alin = 1u64;
            for x in v {
                let (t, a) = d.tamano(x);
                tam = tam.div_ceil(a) * a + t;
                alin = alin.max(a);
            }
            (tam.div_ceil(alin) * alin, alin)
        }
        match t {
            Tipo::Entero(e) => {
                let b = (e.bits() / 8) as u64;
                (b, b)
            }
            Tipo::Decimal(32) => (4, 4),
            Tipo::Decimal(_) => (8, 8),
            Tipo::Logico => (1, 1),
            Tipo::Caracter => (4, 4),
            Tipo::Texto | Tipo::Lista(_) | Tipo::Puntero(_) => (self.puntero, self.puntero),
            Tipo::Funcion(..) => (self.puntero * 2, self.puntero),
            Tipo::Unidad | Tipo::Nunca | Tipo::Error | Tipo::Parametro(..) => (0, 1),
            Tipo::Opcional(x) => agregado(self, &[Tipo::Logico, (**x).clone()]),
            Tipo::Resultado(a, b) => agregado(self, &[Tipo::Logico, (**a).clone(), (**b).clone()]),
            Tipo::Tupla(v) => agregado(self, v),
            Tipo::Definido(id, args) => {
                if self.es_caja(t) {
                    return (self.puntero, self.puntero);
                }
                match self.programa.tipo(*id).forma.clone() {
                    FormaTipo::Registro(c) => {
                        let v: Vec<Tipo> = c.iter().map(|c| c.tipo.sustituir(args)).collect();
                        agregado(self, &v)
                    }
                    FormaTipo::Eleccion(_) => {
                        let palabras = self.palabras_carga(t);
                        (8 + palabras * 8, 8)
                    }
                }
            }
        }
    }
}
