use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdTipo(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IdInterfaz(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Entero {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
}

impl Entero {
    pub fn bits(self) -> u32 {
        match self {
            Entero::I8 | Entero::U8 => 8,
            Entero::I16 | Entero::U16 => 16,
            Entero::I32 | Entero::U32 => 32,
            Entero::I64 | Entero::U64 => 64,
        }
    }

    pub fn con_signo(self) -> bool {
        matches!(self, Entero::I8 | Entero::I16 | Entero::I32 | Entero::I64)
    }

    pub fn nombre(self) -> &'static str {
        match self {
            Entero::I8 => "I8",
            Entero::I16 => "I16",
            Entero::I32 => "I32",
            Entero::I64 => "Int",
            Entero::U8 => "U8",
            Entero::U16 => "U16",
            Entero::U32 => "U32",
            Entero::U64 => "U64",
        }
    }

    pub fn admite(self, valor: i128) -> bool {
        let bits = self.bits();
        if self.con_signo() {
            let max = (1i128 << (bits - 1)) - 1;
            valor >= -max - 1 && valor <= max
        } else {
            valor >= 0 && valor < (1i128 << bits)
        }
    }
}

/// Tipo de un valor después de la resolución de nombres.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Tipo {
    Entero(Entero),
    Decimal(u8),
    Logico,
    Caracter,
    Texto,
    Unidad,
    Nunca,
    Lista(Box<Tipo>),
    Opcional(Box<Tipo>),
    Resultado(Box<Tipo>, Box<Tipo>),
    Tupla(Vec<Tipo>),
    Funcion(Vec<Tipo>, Box<Tipo>),
    Puntero(Box<Tipo>),
    Definido(IdTipo, Vec<Tipo>),
    Parametro(u32, String),
    Error,
}

impl Tipo {
    pub const INT: Tipo = Tipo::Entero(Entero::I64);
    pub const F64: Tipo = Tipo::Decimal(64);

    pub fn es_error(&self) -> bool {
        match self {
            Tipo::Error => true,
            Tipo::Lista(t) | Tipo::Opcional(t) | Tipo::Puntero(t) => t.es_error(),
            Tipo::Resultado(a, b) => a.es_error() || b.es_error(),
            Tipo::Tupla(v) | Tipo::Definido(_, v) => v.iter().any(Tipo::es_error),
            Tipo::Funcion(p, r) => r.es_error() || p.iter().any(Tipo::es_error),
            _ => false,
        }
    }

    pub fn es_numerico(&self) -> bool {
        matches!(self, Tipo::Entero(_) | Tipo::Decimal(_))
    }

    pub fn es_entero(&self) -> bool {
        matches!(self, Tipo::Entero(_))
    }

    pub fn tiene_parametros(&self) -> bool {
        match self {
            Tipo::Parametro(..) => true,
            Tipo::Lista(t) | Tipo::Opcional(t) | Tipo::Puntero(t) => t.tiene_parametros(),
            Tipo::Resultado(a, b) => a.tiene_parametros() || b.tiene_parametros(),
            Tipo::Tupla(v) | Tipo::Definido(_, v) => v.iter().any(Tipo::tiene_parametros),
            Tipo::Funcion(p, r) => r.tiene_parametros() || p.iter().any(Tipo::tiene_parametros),
            _ => false,
        }
    }

    /// Reemplaza los parámetros genéricos por los tipos dados.
    pub fn sustituir(&self, args: &[Tipo]) -> Tipo {
        if args.is_empty() {
            return self.clone();
        }
        match self {
            Tipo::Parametro(i, _) => args.get(*i as usize).cloned().unwrap_or(Tipo::Error),
            Tipo::Lista(t) => Tipo::Lista(Box::new(t.sustituir(args))),
            Tipo::Opcional(t) => Tipo::Opcional(Box::new(t.sustituir(args))),
            Tipo::Puntero(t) => Tipo::Puntero(Box::new(t.sustituir(args))),
            Tipo::Resultado(a, b) => Tipo::Resultado(Box::new(a.sustituir(args)), Box::new(b.sustituir(args))),
            Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(|t| t.sustituir(args)).collect()),
            Tipo::Definido(id, v) => Tipo::Definido(*id, v.iter().map(|t| t.sustituir(args)).collect()),
            Tipo::Funcion(p, r) => {
                Tipo::Funcion(p.iter().map(|t| t.sustituir(args)).collect(), Box::new(r.sustituir(args)))
            }
            otro => otro.clone(),
        }
    }

    /// Intenta deducir los parámetros genéricos de `self` (que puede contenerlos) a partir de `real`.
    pub fn deducir(&self, real: &Tipo, deducidos: &mut [Option<Tipo>]) -> bool {
        match (self, real) {
            (Tipo::Parametro(i, _), r) => {
                let i = *i as usize;
                if i >= deducidos.len() {
                    return false;
                }
                match &deducidos[i] {
                    Some(previo) => previo == r || r == &Tipo::Nunca || r.es_error(),
                    None => {
                        if r != &Tipo::Nunca {
                            deducidos[i] = Some(r.clone());
                        }
                        true
                    }
                }
            }
            (Tipo::Lista(a), Tipo::Lista(b)) | (Tipo::Opcional(a), Tipo::Opcional(b)) => a.deducir(b, deducidos),
            (Tipo::Puntero(a), Tipo::Puntero(b)) => a.deducir(b, deducidos),
            (Tipo::Opcional(a), b) => a.deducir(b, deducidos),
            (Tipo::Resultado(a, e), Tipo::Resultado(b, f)) => a.deducir(b, deducidos) && e.deducir(f, deducidos),
            (Tipo::Tupla(a), Tipo::Tupla(b)) if a.len() == b.len() => {
                a.iter().zip(b).all(|(x, y)| x.deducir(y, deducidos))
            }
            (Tipo::Definido(i, a), Tipo::Definido(j, b)) if i == j && a.len() == b.len() => {
                a.iter().zip(b).all(|(x, y)| x.deducir(y, deducidos))
            }
            (Tipo::Funcion(p, r), Tipo::Funcion(q, s)) if p.len() == q.len() => {
                p.iter().zip(q).all(|(x, y)| x.deducir(y, deducidos)) && r.deducir(s, deducidos)
            }
            _ => true,
        }
    }

    /// Indica si el tipo necesita gestión de memoria (contadores de referencias).
    pub fn es_trivial(&self) -> bool {
        matches!(
            self,
            Tipo::Entero(_)
                | Tipo::Decimal(_)
                | Tipo::Logico
                | Tipo::Caracter
                | Tipo::Unidad
                | Tipo::Nunca
                | Tipo::Puntero(_)
                | Tipo::Error
        )
    }
}

/// Nombres de los tipos definidos, necesarios para mostrar tipos en los mensajes.
pub trait NombresTipos {
    fn nombre_tipo(&self, id: IdTipo) -> &str;
}

pub struct Mostrar<'a> {
    pub tipo: &'a Tipo,
    pub nombres: &'a dyn NombresTipos,
}

impl fmt::Display for Mostrar<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn lista(f: &mut fmt::Formatter<'_>, v: &[Tipo], n: &dyn NombresTipos) -> fmt::Result {
            for (i, t) in v.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", Mostrar { tipo: t, nombres: n })?;
            }
            Ok(())
        }
        match self.tipo {
            Tipo::Entero(e) => write!(f, "{}", e.nombre()),
            Tipo::Decimal(b) => write!(f, "F{b}"),
            Tipo::Logico => write!(f, "Bool"),
            Tipo::Caracter => write!(f, "Char"),
            Tipo::Texto => write!(f, "Text"),
            Tipo::Unidad => write!(f, "()"),
            Tipo::Nunca => write!(f, "Never"),
            Tipo::Lista(t) => write!(f, "[{}]", Mostrar { tipo: t, nombres: self.nombres }),
            Tipo::Opcional(t) => write!(f, "{}?", Mostrar { tipo: t, nombres: self.nombres }),
            Tipo::Resultado(a, b) => write!(
                f,
                "{} ! {}",
                Mostrar { tipo: a, nombres: self.nombres },
                Mostrar { tipo: b, nombres: self.nombres }
            ),
            Tipo::Puntero(t) => write!(f, "Ptr[{}]", Mostrar { tipo: t, nombres: self.nombres }),
            Tipo::Tupla(v) => {
                write!(f, "(")?;
                lista(f, v, self.nombres)?;
                write!(f, ")")
            }
            Tipo::Funcion(p, r) => {
                write!(f, "(")?;
                lista(f, p, self.nombres)?;
                write!(f, ") -> {}", Mostrar { tipo: r, nombres: self.nombres })
            }
            Tipo::Definido(id, args) => {
                write!(f, "{}", self.nombres.nombre_tipo(*id))?;
                if !args.is_empty() {
                    write!(f, "[")?;
                    lista(f, args, self.nombres)?;
                    write!(f, "]")?;
                }
                Ok(())
            }
            Tipo::Parametro(_, n) => write!(f, "{n}"),
            Tipo::Error => write!(f, "?"),
        }
    }
}
