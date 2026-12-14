//! Análisis semántico de HyperEZ: nombres, tipos, mutabilidad y representación intermedia tipada.

mod comprobador;
mod contexto;
pub mod ir;
mod nativas;
mod programa;
mod recoleccion;
pub mod tipos;

pub use contexto::ModuloEntrada;
pub use nativas::{GLOBALES, metodos_nativos};
pub use programa::{ClaveTipo, Programa};

use comprobador::Comprobador;
use contexto::{Contexto, CuerpoPendiente, Simbolo};
use fuente::Diagnostico;
use ir::{ClaseExpr, Expr};
use sintaxis::{OpBinario, OpUnario};
use tipos::Tipo;

/// Módulos de la biblioteca estándar cuyos elementos públicos están disponibles sin `use`.
pub const PRELUDIO: &[&str] = &["std.core", "std.text", "std.list", "std.map"];

/// Módulos que el código del usuario no puede usar en modo aislado: tocan archivos, procesos o ventanas.
pub const AISLADOS: &[&str] = &["std.fs", "std.os", "std.window"];

/// Analiza un programa completo. El primer módulo es la raíz, donde se busca `main`.
pub fn analizar(entradas: &[ModuloEntrada<'_>]) -> (Programa, Vec<Diagnostico>) {
    analizar_con(entradas, false)
}

/// Como `analizar`; con `aislado`, el código del usuario no puede usar `extern`, `unsafe` ni los módulos de `AISLADOS`.
pub fn analizar_con(entradas: &[ModuloEntrada<'_>], aislado: bool) -> (Programa, Vec<Diagnostico>) {
    let mut ctx = Contexto::nuevo(entradas);
    ctx.aislado = aislado;
    let recoleccion = ctx.recolectar();
    ctx.resolver_usos();
    let nucleos: Vec<usize> = PRELUDIO.iter().filter_map(|r| ctx.modulo_por_ruta(r)).collect();
    for nucleo in nucleos {
        let exportados: Vec<(String, Simbolo)> = ctx.modulos[nucleo]
            .ambito
            .iter()
            .filter(|(_, e)| e.publico)
            .map(|(n, e)| (n.clone(), e.simbolo.clone()))
            .collect();
        for (n, s) in exportados {
            ctx.preludio.entry(n).or_insert(s);
        }
    }
    ctx.resolver_firmas(&recoleccion);
    comprobar_constantes(&mut ctx, &recoleccion.constantes);
    let pendientes = std::mem::take(&mut ctx.pendientes);
    for p in &pendientes {
        let cotas = ctx.programa.funcion(p.funcion).genericos.iter().map(|g| g.1.clone()).collect();
        let mut c = Comprobador::nuevo(&mut ctx, p.modulo, p.genericos.clone(), cotas);
        match &p.cuerpo {
            CuerpoPendiente::Funcion(f) => {
                if let Some(cuerpo) = &f.cuerpo {
                    c.comprobar_funcion(p.funcion, cuerpo);
                }
            }
            CuerpoPendiente::Prueba(b) => {
                let cuerpo = sintaxis::Expr { clase: sintaxis::ClaseExpr::Bloque((*b).clone()), tramo: b.tramo };
                c.comprobar_funcion(p.funcion, &cuerpo);
            }
        }
    }
    if !entradas.is_empty() {
        let raiz = &ctx.modulos[0];
        let principal = raiz.ambito.iter().find_map(|(n, e)| {
            let canonico = raiz.idioma.canonico(n).unwrap_or(n);
            match (&e.simbolo, canonico) {
                (Simbolo::Funcion(f), "main") => Some(*f),
                _ => None,
            }
        });
        if let Some(f) = principal {
            let fun = ctx.programa.funcion(f);
            if !fun.parametros.is_empty() || !matches!(fun.retorno, Tipo::Unidad | Tipo::Entero(_)) {
                let t = fun.tramo;
                ctx.error("E0435", t, &[]);
            }
        }
        ctx.programa.principal = principal;
    }
    let mut diagnosticos = ctx.diagnosticos;
    diagnosticos.sort_by_key(|d| (d.tramo.archivo, d.tramo.inicio));
    diagnosticos.dedup();
    (ctx.programa, diagnosticos)
}

fn comprobar_constantes(ctx: &mut Contexto<'_>, constantes: &[recoleccion::ConstantePendiente<'_>]) {
    let mut restantes: Vec<usize> = (0..constantes.len()).collect();
    let mut tipos: Vec<Option<(Tipo, Expr)>> = vec![None; constantes.len()];
    for (i, c) in constantes.iter().enumerate() {
        let tipo = c.ast.tipo.as_ref().map(|t| ctx.resolver_tipo(c.modulo, t, &[]));
        let mut comp = Comprobador::nuevo(ctx, c.modulo, Vec::new(), Vec::new());
        let v = comp.expresion(&c.ast.valor, tipo.as_ref());
        let v = match &tipo {
            Some(t) => comp.coercer(v, t),
            None => v,
        };
        let t = tipo.unwrap_or_else(|| v.tipo.clone());
        ctx.programa.globales[c.global.0 as usize].tipo = t.clone();
        tipos[i] = Some((t, v));
    }
    loop {
        let mut avance = false;
        restantes.retain(|&i| {
            let Some((_, v)) = &tipos[i] else { return false };
            match plegar(v, &ctx.programa) {
                Some(valor) => {
                    ctx.programa.globales[constantes[i].global.0 as usize].valor = valor;
                    avance = true;
                    false
                }
                None => true,
            }
        });
        if !avance || restantes.is_empty() {
            break;
        }
    }
    for i in restantes {
        if let Some((_, v)) = &tipos[i]
            && !v.tipo.es_error()
        {
            ctx.error("E0420", constantes[i].ast.valor.tramo, &[]);
        }
    }
}

/// Evalúa en tiempo de compilación una expresión constante.
pub fn plegar(e: &Expr, programa: &Programa) -> Option<Expr> {
    let tramo = e.tramo;
    let hecho = |clase| Some(Expr { clase, tipo: e.tipo.clone(), tramo });
    match &e.clase {
        ClaseExpr::Entero(_)
        | ClaseExpr::Decimal(_)
        | ClaseExpr::Logico(_)
        | ClaseExpr::Caracter(_)
        | ClaseExpr::Texto(_) => Some(e.clone()),
        ClaseExpr::Global(g) => {
            let v = &programa.globales[g.0 as usize].valor;
            if matches!(v.clase, ClaseExpr::Error) { None } else { Some(v.clone()) }
        }
        ClaseExpr::Unario(op, x) => {
            let x = plegar(x, programa)?;
            match (op, &x.clase) {
                (OpUnario::Negativo, ClaseExpr::Entero(v)) => hecho(ClaseExpr::Entero(-v)),
                (OpUnario::Negativo, ClaseExpr::Decimal(v)) => hecho(ClaseExpr::Decimal(-v)),
                (OpUnario::No, ClaseExpr::Logico(b)) => hecho(ClaseExpr::Logico(!b)),
                (OpUnario::NoBits, ClaseExpr::Entero(v)) => hecho(ClaseExpr::Entero(!v)),
                _ => None,
            }
        }
        ClaseExpr::Conversion(x) => {
            let x = plegar(x, programa)?;
            match (&x.clase, &e.tipo) {
                (ClaseExpr::Entero(v), Tipo::Decimal(_)) => hecho(ClaseExpr::Decimal(*v as f64)),
                (ClaseExpr::Entero(v), Tipo::Entero(_)) => hecho(ClaseExpr::Entero(*v)),
                (ClaseExpr::Decimal(v), Tipo::Entero(_)) => hecho(ClaseExpr::Entero(*v as i128)),
                (ClaseExpr::Decimal(v), Tipo::Decimal(_)) => hecho(ClaseExpr::Decimal(*v)),
                _ => None,
            }
        }
        ClaseExpr::Binario(op, a, b) => {
            let a = plegar(a, programa)?;
            let b = plegar(b, programa)?;
            match (&a.clase, &b.clase) {
                (ClaseExpr::Entero(x), ClaseExpr::Entero(y)) => {
                    let (x, y) = (*x, *y);
                    let r = match op {
                        OpBinario::Suma => ClaseExpr::Entero(x.checked_add(y)?),
                        OpBinario::Resta => ClaseExpr::Entero(x.checked_sub(y)?),
                        OpBinario::Producto => ClaseExpr::Entero(x.checked_mul(y)?),
                        OpBinario::Division if y != 0 => ClaseExpr::Entero(x / y),
                        OpBinario::Resto if y != 0 => ClaseExpr::Entero(x % y),
                        OpBinario::YBits => ClaseExpr::Entero(x & y),
                        OpBinario::OBits => ClaseExpr::Entero(x | y),
                        OpBinario::OExclusivo => ClaseExpr::Entero(x ^ y),
                        OpBinario::DesplazarIzq if (0..64).contains(&y) => ClaseExpr::Entero(x << y),
                        OpBinario::DesplazarDer if (0..64).contains(&y) => ClaseExpr::Entero(x >> y),
                        OpBinario::Igual => ClaseExpr::Logico(x == y),
                        OpBinario::Distinto => ClaseExpr::Logico(x != y),
                        OpBinario::Menor => ClaseExpr::Logico(x < y),
                        OpBinario::MenorIgual => ClaseExpr::Logico(x <= y),
                        OpBinario::Mayor => ClaseExpr::Logico(x > y),
                        OpBinario::MayorIgual => ClaseExpr::Logico(x >= y),
                        _ => return None,
                    };
                    if let (ClaseExpr::Entero(v), Tipo::Entero(t)) = (&r, &e.tipo)
                        && !t.admite(*v)
                    {
                        return None;
                    }
                    hecho(r)
                }
                (ClaseExpr::Decimal(x), ClaseExpr::Decimal(y)) => {
                    let (x, y) = (*x, *y);
                    hecho(match op {
                        OpBinario::Suma => ClaseExpr::Decimal(x + y),
                        OpBinario::Resta => ClaseExpr::Decimal(x - y),
                        OpBinario::Producto => ClaseExpr::Decimal(x * y),
                        OpBinario::Division => ClaseExpr::Decimal(x / y),
                        OpBinario::Igual => ClaseExpr::Logico(x == y),
                        OpBinario::Menor => ClaseExpr::Logico(x < y),
                        OpBinario::Mayor => ClaseExpr::Logico(x > y),
                        OpBinario::Distinto => ClaseExpr::Logico(x != y),
                        OpBinario::MenorIgual => ClaseExpr::Logico(x <= y),
                        OpBinario::MayorIgual => ClaseExpr::Logico(x >= y),
                        _ => return None,
                    })
                }
                (ClaseExpr::Logico(x), ClaseExpr::Logico(y)) => hecho(match op {
                    OpBinario::Y => ClaseExpr::Logico(*x && *y),
                    OpBinario::O => ClaseExpr::Logico(*x || *y),
                    OpBinario::Igual => ClaseExpr::Logico(x == y),
                    OpBinario::Distinto => ClaseExpr::Logico(x != y),
                    _ => return None,
                }),
                (ClaseExpr::Texto(x), ClaseExpr::Texto(y)) if *op == OpBinario::Suma => {
                    hecho(ClaseExpr::Texto(format!("{x}{y}")))
                }
                _ => None,
            }
        }
        ClaseExpr::Construir(campos) => {
            let campos = campos.iter().map(|c| plegar(c, programa)).collect::<Option<Vec<_>>>()?;
            hecho(ClaseExpr::Construir(campos))
        }
        ClaseExpr::Tupla(campos) => {
            let campos = campos.iter().map(|c| plegar(c, programa)).collect::<Option<Vec<_>>>()?;
            hecho(ClaseExpr::Tupla(campos))
        }
        ClaseExpr::Lista(elementos) => {
            let elementos = elementos.iter().map(|c| plegar(c, programa)).collect::<Option<Vec<_>>>()?;
            hecho(ClaseExpr::Lista(elementos))
        }
        ClaseExpr::Variante { variante, campos } => {
            let campos = campos.iter().map(|c| plegar(c, programa)).collect::<Option<Vec<_>>>()?;
            hecho(ClaseExpr::Variante { variante: *variante, campos })
        }
        _ => None,
    }
}

#[cfg(test)]
mod pruebas;
