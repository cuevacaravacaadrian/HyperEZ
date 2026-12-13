use crate::funcion::{GenFuncion, Valor};
use semantica::ir::{Argumento, ClaseExpr, Expr};
use semantica::tipos::{Entero, Tipo};
use sintaxis::{OpBinario, OpUnario};

pub fn entero_llvm(v: i128, bits: u32) -> String {
    if bits >= 64 {
        return (v as u64 as i64).to_string();
    }
    let m = 1i128 << bits;
    let mut x = v.rem_euclid(m);
    if x >= m / 2 {
        x -= m;
    }
    x.to_string()
}

pub fn decimal_llvm(v: f64, bits: u8) -> String {
    let v = if bits == 32 { v as f32 as f64 } else { v };
    format!("0x{:016X}", v.to_bits())
}

impl GenFuncion<'_, '_> {
    pub fn expr(&mut self, e: &Expr) -> Valor {
        let tipo = self.c(&e.tipo);
        let v = |op: String, propio: bool| Valor { op, tipo: tipo.clone(), propio };
        match &e.clase {
            ClaseExpr::Entero(n) => match &tipo {
                Tipo::Entero(ent) => v(entero_llvm(*n, ent.bits()), false),
                Tipo::Decimal(b) => v(decimal_llvm(*n as f64, *b), false),
                _ => v(n.to_string(), false),
            },
            ClaseExpr::Decimal(x) => {
                let bits = if let Tipo::Decimal(b) = tipo { b } else { 64 };
                v(decimal_llvm(*x, bits), false)
            }
            ClaseExpr::Logico(b) => v(b.to_string(), false),
            ClaseExpr::Caracter(c) => v((*c as u32).to_string(), false),
            ClaseExpr::Texto(s) => {
                let g = self.g.texto(s);
                v(g, false)
            }
            ClaseExpr::Unidad => self.unidad(),
            ClaseExpr::Nada => v("zeroinitializer".into(), false),
            ClaseExpr::Local(l) => {
                let r = self.ranura(*l);
                if matches!(r.tipo, Tipo::Unidad | Tipo::Nunca) {
                    return self.unidad();
                }
                let ty = self.llvm(&r.tipo);
                let op = self.e.valor(format!("load {ty}, ptr {}", r.ptr));
                Valor { op, tipo: r.tipo, propio: false }
            }
            ClaseExpr::Global(g) => {
                let valor = self.g.p.globales[g.0 as usize].valor.clone();
                self.expr(&valor)
            }
            ClaseExpr::Funcion { funcion, genericos } => {
                let genericos: Vec<Tipo> = genericos.iter().map(|t| self.c(t)).collect();
                let adaptador = self.adaptador(*funcion, &genericos);
                let ty = self.llvm(&tipo);
                let a = self.e.valor(format!("insertvalue {ty} undef, ptr {adaptador}, 0"));
                let b = self.e.valor(format!("insertvalue {ty} {a}, ptr null, 1"));
                v(b, true)
            }
            ClaseExpr::Llamada { funcion, genericos, argumentos } => {
                let genericos: Vec<Tipo> = genericos.iter().map(|t| self.c(t)).collect();
                self.llamada(*funcion, &genericos, argumentos, &tipo)
            }
            ClaseExpr::LlamadaInterfaz { metodo, argumentos, .. } => {
                let receptor = self.c(&argumentos[0].valor.tipo);
                let Some(f) = self.g.p.metodo(&receptor, metodo) else {
                    self.e.terminar("unreachable");
                    return v("undef".into(), false);
                };
                let fun = self.g.p.funcion(f);
                let mut deducidos = vec![None; fun.genericos.len()];
                if let Some(r) = &fun.receptor {
                    r.deducir(&receptor, &mut deducidos);
                }
                let genericos: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
                self.llamada(f, &genericos, argumentos, &tipo)
            }
            ClaseExpr::LlamadaValor { funcion, argumentos } => {
                let f = self.expr(funcion);
                let fty = self.llvm(&f.tipo);
                let puntero = self.e.valor(format!("extractvalue {fty} {}, 0", f.op));
                let entorno = self.e.valor(format!("extractvalue {fty} {}, 1", f.op));
                let mut partes = vec![format!("ptr {entorno}")];
                let mut temporales = Vec::new();
                for a in argumentos {
                    let x = self.expr(&a.valor);
                    let ty = self.llvm(&x.tipo);
                    partes.push(format!("{ty} {}", x.op));
                    temporales.push(x);
                }
                let ret = self.g.tipo_retorno(&tipo);
                let r = if ret == "void" {
                    self.e.linea(format!("call void {puntero}({})", partes.join(", ")));
                    "zeroinitializer".to_string()
                } else {
                    self.e.valor(format!("call {ret} {puntero}({})", partes.join(", ")))
                };
                for t in &temporales {
                    self.soltar(t);
                }
                self.soltar(&f);
                if tipo == Tipo::Nunca {
                    self.e.terminar("unreachable");
                }
                v(r, true)
            }
            ClaseExpr::LlamadaNativa { nativa, argumentos } => self.nativa(*nativa, argumentos, &tipo, e.tramo),
            ClaseExpr::Campo(base, i) => {
                let b = self.expr(base);
                let op = if self.g.d.es_caja(&b.tipo) {
                    let celda = self.g.d.celda(&b.tipo);
                    let p = self.e.valor(format!("getelementptr {celda}, ptr {}, i32 0, i32 1, i32 {i}", b.op));
                    let ty = self.llvm(&tipo);
                    self.e.valor(format!("load {ty}, ptr {p}"))
                } else {
                    let bty = self.llvm(&b.tipo);
                    self.e.valor(format!("extractvalue {bty} {}, {i}", b.op))
                };
                let campo = v(op, false);
                if b.propio {
                    let campo = self.propio(campo);
                    self.soltar(&b);
                    return campo;
                }
                campo
            }
            ClaseExpr::Construir(campos) | ClaseExpr::Tupla(campos) => {
                let mut valores = Vec::new();
                for c in campos {
                    let x = self.expr(c);
                    valores.push(self.propio(x));
                }
                let es_caja = self.g.d.es_caja(&tipo);
                let ty = if es_caja { self.g.d.interior(&tipo) } else { self.llvm(&tipo) };
                let mut actual = "undef".to_string();
                for (i, x) in valores.iter().enumerate() {
                    let xty = self.llvm(&x.tipo);
                    actual = self.e.valor(format!("insertvalue {ty} {actual}, {xty} {}, {i}", x.op));
                }
                if valores.is_empty() {
                    actual = "zeroinitializer".into();
                }
                if es_caja {
                    let caja = self.nueva_caja(&tipo);
                    let celda = self.g.d.celda(&tipo);
                    let p = self.e.valor(format!("getelementptr {celda}, ptr {caja}, i32 0, i32 1"));
                    self.e.linea(format!("store {ty} {actual}, ptr {p}"));
                    return v(caja, true);
                }
                v(actual, true)
            }
            ClaseExpr::Variante { variante, campos } => {
                let mut valores = Vec::new();
                for c in campos {
                    let x = self.expr(c);
                    valores.push(self.propio(x));
                }
                let es_caja = self.g.d.es_caja(&tipo);
                let interior = self.g.d.interior(&tipo);
                let (vty, _) = self.g.d.variante(&tipo, *variante);
                let destino = if es_caja {
                    let caja = self.nueva_caja(&tipo);
                    let celda = self.g.d.celda(&tipo);
                    let p = self.e.valor(format!("getelementptr {celda}, ptr {caja}, i32 0, i32 1"));
                    (p, Some(caja))
                } else {
                    let slot = self.e.reservar(&interior);
                    (slot, None)
                };
                let (ptr, caja) = destino;
                let etiqueta = self.e.valor(format!("getelementptr {interior}, ptr {ptr}, i32 0, i32 0"));
                self.e.linea(format!("store i32 {variante}, ptr {etiqueta}"));
                let carga = self.e.valor(format!("getelementptr {interior}, ptr {ptr}, i32 0, i32 1"));
                for (i, x) in valores.iter().enumerate() {
                    let xty = self.llvm(&x.tipo);
                    let p = self.e.valor(format!("getelementptr {vty}, ptr {carga}, i32 0, i32 {i}"));
                    self.e.linea(format!("store {xty} {}, ptr {p}", x.op));
                }
                match caja {
                    Some(c) => v(c, true),
                    None => {
                        let op = self.e.valor(format!("load {interior}, ptr {ptr}"));
                        v(op, true)
                    }
                }
            }
            ClaseExpr::Lista(elementos) => {
                if elementos.is_empty() {
                    return v("null".into(), true);
                }
                let Tipo::Lista(elemento) = tipo.clone() else { return v("null".into(), true) };
                let (tam, _) = self.g.d.tamano(&elemento);
                let ret = self.g.glue_ptr('R', &elemento);
                let sol = self.g.glue_ptr('S', &elemento);
                let lista = self.e.valor(format!(
                    "call ptr @hez_lista_literal(i64 {}, i64 {tam}, ptr {ret}, ptr {sol})",
                    elementos.len()
                ));
                let datos = self.e.valor(format!("call ptr @hez_lista_datos(ptr {lista})"));
                let ety = self.llvm(&elemento);
                for (i, x) in elementos.iter().enumerate() {
                    let x = self.expr(x);
                    let x = self.propio(x);
                    let p = self.e.valor(format!("getelementptr {ety}, ptr {datos}, i64 {i}"));
                    self.e.linea(format!("store {ety} {}, ptr {p}", x.op));
                }
                v(lista, true)
            }
            ClaseExpr::Indice(base, indice) => {
                let b = self.expr(base);
                let i = self.expr(indice);
                let (tam, _) = self.g.d.tamano(&tipo);
                let ubic = self.g.ubicacion(e.tramo);
                let p = self
                    .e
                    .valor(format!("call ptr @hez.lista_elemento(ptr {}, i64 {}, i64 {tam}, ptr {ubic})", b.op, i.op));
                let ty = self.llvm(&tipo);
                let op = self.e.valor(format!("load {ty}, ptr {p}"));
                let x = v(op, false);
                if b.propio {
                    let x = self.propio(x);
                    self.soltar(&b);
                    return x;
                }
                x
            }
            ClaseExpr::Binario(op, a, b) => self.binario(*op, a, b, &tipo, e.tramo),
            ClaseExpr::Unario(op, x) => {
                let x = self.expr(x);
                let ty = self.llvm(&x.tipo);
                let r = match (op, &x.tipo) {
                    (OpUnario::Negativo, Tipo::Decimal(_)) => self.e.valor(format!("fneg {ty} {}", x.op)),
                    (OpUnario::Negativo, _) => self.e.valor(format!("sub {ty} 0, {}", x.op)),
                    (OpUnario::No, _) => self.e.valor(format!("xor i1 {}, true", x.op)),
                    (OpUnario::NoBits, _) => self.e.valor(format!("xor {ty} {}, -1", x.op)),
                };
                v(r, false)
            }
            ClaseExpr::Conversion(x) => {
                let x = self.expr(x);
                self.convertir(x, &tipo)
            }
            ClaseExpr::Envolver(x) => {
                let x = self.expr(x);
                let x = self.propio(x);
                let ty = self.llvm(&tipo);
                let xty = self.llvm(&x.tipo);
                let a = self.e.valor(format!("insertvalue {ty} zeroinitializer, i1 true, 0"));
                let b = self.e.valor(format!("insertvalue {ty} {a}, {xty} {}, 1", x.op));
                v(b, true)
            }
            ClaseExpr::EnvolverBien(x) | ClaseExpr::EnvolverMal(x) => {
                let bien = matches!(e.clase, ClaseExpr::EnvolverBien(_));
                let x = self.expr(x);
                let x = self.propio(x);
                let ty = self.llvm(&tipo);
                let xty = self.llvm(&x.tipo);
                let a = self.e.valor(format!("insertvalue {ty} zeroinitializer, i1 {bien}, 0"));
                let campo = if bien { 1 } else { 2 };
                let b = self.e.valor(format!("insertvalue {ty} {a}, {xty} {}, {campo}", x.op));
                v(b, true)
            }
            ClaseExpr::Propagar(x) => self.propagar(x, &tipo),
            ClaseExpr::Alternativa(a, b) => self.alternativa(a, b, &tipo),
            ClaseExpr::ATexto(x) => {
                let x = self.expr(x);
                let t = self.a_texto(&x);
                self.soltar(&x);
                t
            }
            ClaseExpr::Interpolacion(partes) => {
                if partes.len() == 1 {
                    let x = self.expr(&partes[0]);
                    return self.propio(x);
                }
                let hay_enteros = partes
                    .iter()
                    .any(|p| matches!(&p.clase, ClaseExpr::ATexto(x) if matches!(x.tipo, Tipo::Entero(_))));
                if hay_enteros || partes.len() > 2 {
                    return self.interpolar(partes);
                }
                if partes.len() == 2 {
                    let a = self.expr(&partes[0]);
                    let b = self.expr(&partes[1]);
                    let r = self.e.valor(format!("call ptr @hez_texto_concatenar(ptr {}, ptr {})", a.op, b.op));
                    self.soltar(&a);
                    self.soltar(&b);
                    return v(r, true);
                }
                let c = self.e.valor("call ptr @hez_constructor_nuevo()");
                for p in partes {
                    let x = self.expr(p);
                    self.e.linea(format!("call void @hez_constructor_agregar(ptr {c}, ptr {})", x.op));
                    self.soltar(&x);
                }
                let r = self.e.valor(format!("call ptr @hez_constructor_terminar(ptr {c})"));
                v(r, true)
            }
            ClaseExpr::Si { condicion, entonces, sino } => {
                let c = self.expr(condicion);
                let si = self.e.etiqueta("si");
                let no = self.e.etiqueta("sino");
                let fin = self.e.etiqueta("si_fin");
                let guarda = !matches!(tipo, Tipo::Unidad | Tipo::Nunca);
                let ty = self.llvm(&tipo);
                let slot = if guarda { Some(self.e.reservar(&ty)) } else { None };
                self.e.bifurcar(&c.op, &si, &no);
                self.e.bloque(&si);
                let a = self.bloque(entonces);
                self.guardar_rama(a, slot.as_deref(), &ty);
                self.e.saltar(&fin);
                self.e.bloque(&no);
                if let Some(s) = sino {
                    let b = self.expr(s);
                    let b = self.propio(b);
                    self.guardar_rama(b, slot.as_deref(), &ty);
                }
                self.e.saltar(&fin);
                self.e.bloque(&fin);
                if tipo == Tipo::Nunca {
                    self.e.terminar("unreachable");
                }
                match slot {
                    Some(s) => {
                        let op = self.e.valor(format!("load {ty}, ptr {s}"));
                        v(op, true)
                    }
                    None => self.unidad(),
                }
            }
            ClaseExpr::SiHay { entonces, .. } => {
                let a = self.bloque(entonces);
                self.soltar(&a);
                self.unidad()
            }
            ClaseExpr::Segun { valor, brazos } => self.segun(valor, brazos, &tipo),
            ClaseExpr::Bloque(b) => {
                let x = self.bloque(b);
                if tipo == Tipo::Nunca && !self.e.terminado {
                    self.e.terminar("unreachable");
                }
                x
            }
            ClaseExpr::Cierre { funcion, capturas } => self.cierre(*funcion, capturas, &tipo),
            ClaseExpr::Lugar(l) => self.cargar_lugar(l),
            ClaseExpr::Error => {
                self.e.terminar("unreachable");
                v("undef".into(), false)
            }
        }
    }

    fn interpolar(&mut self, partes: &[Expr]) -> Valor {
        let n = partes.len();
        let textos = self.e.reservar(&format!("[{n} x ptr]"));
        let enteros = self.e.reservar(&format!("[{n} x i64]"));
        let clases = self.e.reservar(&format!("[{n} x i8]"));
        let mut propios = Vec::new();
        for (i, p) in partes.iter().enumerate() {
            let clase = match &p.clase {
                ClaseExpr::ATexto(x) if matches!(x.tipo, Tipo::Entero(_)) => {
                    let Tipo::Entero(ent) = x.tipo else { unreachable!() };
                    let valor = self.expr(x);
                    let bits = ent.bits();
                    let ancho = if bits < 64 {
                        let extension = if ent.con_signo() { "sext" } else { "zext" };
                        self.e.valor(format!("{extension} i{bits} {} to i64", valor.op))
                    } else {
                        valor.op
                    };
                    let ranura = self.e.valor(format!("getelementptr [{n} x i64], ptr {enteros}, i64 0, i64 {i}"));
                    self.e.linea(format!("store i64 {ancho}, ptr {ranura}"));
                    if ent.con_signo() { 1 } else { 2 }
                }
                _ => {
                    let x = self.expr(p);
                    let ranura = self.e.valor(format!("getelementptr [{n} x ptr], ptr {textos}, i64 0, i64 {i}"));
                    self.e.linea(format!("store ptr {}, ptr {ranura}", x.op));
                    propios.push(x);
                    0
                }
            };
            let ranura = self.e.valor(format!("getelementptr [{n} x i8], ptr {clases}, i64 0, i64 {i}"));
            self.e.linea(format!("store i8 {clase}, ptr {ranura}"));
        }
        let r =
            self.e.valor(format!("call ptr @hez_texto_interpolar(i32 {n}, ptr {textos}, ptr {enteros}, ptr {clases})"));
        for x in &propios {
            self.soltar(x);
        }
        Valor { op: r, tipo: Tipo::Texto, propio: true }
    }

    fn guardar_rama(&mut self, x: Valor, slot: Option<&str>, ty: &str) {
        if self.e.terminado {
            return;
        }
        match slot {
            Some(s) => {
                let x = self.propio(x);
                self.e.linea(format!("store {ty} {}, ptr {s}", x.op));
            }
            None => self.soltar(&x),
        }
    }

    pub fn nueva_caja(&mut self, tipo: &Tipo) -> String {
        let celda = self.g.d.celda(tipo);
        let tam = self.e.valor(format!("getelementptr {celda}, ptr null, i32 1"));
        let n = self.e.valor(format!("ptrtoint ptr {tam} to i64"));
        let caja = self.e.valor(format!("call ptr @hez_reservar(i64 {n})"));
        self.e.linea(format!("store i64 1, ptr {caja}"));
        caja
    }

    pub fn llamada(
        &mut self,
        f: semantica::ir::IdFuncion,
        genericos: &[Tipo],
        argumentos: &[Argumento],
        tipo: &Tipo,
    ) -> Valor {
        let destino = self.g.instancia(f, genericos);
        let fun = self.g.p.funcion(f);
        let variadica = fun.externo.as_ref().is_some_and(|e| e.variadica);
        let n_fijos = fun.parametros.len();
        let mut partes = Vec::new();
        let mut temporales = Vec::new();
        let mut tipos_fijos = Vec::new();
        for (i, a) in argumentos.iter().enumerate() {
            if let Some(l) = &a.mutable {
                let (ptr, _) = self.lugar_ptr(l, true);
                partes.push(format!("ptr {ptr}"));
                tipos_fijos.push("ptr".to_string());
                continue;
            }
            let x = self.expr(&a.valor);
            let (ty, op) = if variadica && i >= n_fijos {
                match &x.tipo {
                    Tipo::Decimal(32) => {
                        ("double".to_string(), self.e.valor(format!("fpext float {} to double", x.op)))
                    }
                    Tipo::Entero(e) if e.bits() < 32 => {
                        let instr = if e.con_signo() { "sext" } else { "zext" };
                        ("i32".to_string(), self.e.valor(format!("{instr} i{} {} to i32", e.bits(), x.op)))
                    }
                    Tipo::Logico => ("i32".to_string(), self.e.valor(format!("zext i1 {} to i32", x.op))),
                    t => (self.llvm(t), x.op.clone()),
                }
            } else {
                (self.llvm(&x.tipo), x.op.clone())
            };
            if i < n_fijos {
                tipos_fijos.push(ty.clone());
            }
            partes.push(format!("{ty} {op}"));
            temporales.push(x);
        }
        let ret = self.g.tipo_retorno(tipo);
        let callee = if variadica { format!("({}, ...) {destino}", tipos_fijos.join(", ")) } else { destino };
        let r = if ret == "void" {
            self.e.linea(format!("call {ret} {callee}({})", partes.join(", ")));
            "zeroinitializer".to_string()
        } else {
            self.e.valor(format!("call {ret} {callee}({})", partes.join(", ")))
        };
        for t in &temporales {
            self.soltar(t);
        }
        if *tipo == Tipo::Nunca {
            self.e.terminar("unreachable");
        }
        Valor { op: r, tipo: tipo.clone(), propio: true }
    }

    fn binario(&mut self, op: OpBinario, a: &Expr, b: &Expr, tipo: &Tipo, tramo: fuente::Tramo) -> Valor {
        if matches!(op, OpBinario::Y | OpBinario::O) {
            let x = self.expr(a);
            let slot = self.e.reservar("i1");
            self.e.linea(format!("store i1 {}, ptr {slot}", x.op));
            let evaluar = self.e.etiqueta("logico");
            let fin = self.e.etiqueta("logico_fin");
            if op == OpBinario::Y {
                self.e.bifurcar(&x.op, &evaluar, &fin);
            } else {
                self.e.bifurcar(&x.op, &fin, &evaluar);
            }
            self.e.bloque(&evaluar);
            let y = self.expr(b);
            self.e.linea(format!("store i1 {}, ptr {slot}", y.op));
            self.e.saltar(&fin);
            self.e.bloque(&fin);
            let r = self.e.valor(format!("load i1, ptr {slot}"));
            return Valor { op: r, tipo: Tipo::Logico, propio: false };
        }
        let x = self.expr(a);
        let y = self.expr(b);
        let r = self.operar(op, &x, &y, tramo);
        self.soltar(&x);
        self.soltar(&y);
        Valor { op: r, tipo: tipo.clone(), propio: *tipo == Tipo::Texto }
    }

    /// Aplica un operador binario a dos valores ya calculados del mismo tipo.
    pub fn operar(&mut self, op: OpBinario, x: &Valor, y: &Valor, tramo: fuente::Tramo) -> String {
        let t = x.tipo.clone();
        let ty = self.llvm(&t);
        match &t {
            Tipo::Entero(e) => self.operar_entero(op, *e, &x.op, &y.op, tramo),
            Tipo::Decimal(_) => {
                let instr = match op {
                    OpBinario::Suma => "fadd",
                    OpBinario::Resta => "fsub",
                    OpBinario::Producto => "fmul",
                    OpBinario::Division => "fdiv",
                    OpBinario::Resto => "frem",
                    OpBinario::Igual => "fcmp oeq",
                    OpBinario::Distinto => "fcmp une",
                    OpBinario::Menor => "fcmp olt",
                    OpBinario::MenorIgual => "fcmp ole",
                    OpBinario::Mayor => "fcmp ogt",
                    OpBinario::MayorIgual => "fcmp oge",
                    _ => "fadd",
                };
                self.e.valor(format!("{instr} {ty} {}, {}", x.op, y.op))
            }
            Tipo::Logico | Tipo::Caracter | Tipo::Puntero(_) => {
                let instr = match op {
                    OpBinario::Igual => "icmp eq",
                    OpBinario::Distinto => "icmp ne",
                    OpBinario::Menor => "icmp ult",
                    OpBinario::MenorIgual => "icmp ule",
                    OpBinario::Mayor => "icmp ugt",
                    OpBinario::MayorIgual => "icmp uge",
                    _ => "icmp eq",
                };
                self.e.valor(format!("{instr} {ty} {}, {}", x.op, y.op))
            }
            Tipo::Texto => match op {
                OpBinario::Suma => self.e.valor(format!("call ptr @hez_texto_concatenar(ptr {}, ptr {})", x.op, y.op)),
                OpBinario::Igual | OpBinario::Distinto => {
                    let r = self.e.valor(format!("call i32 @hez_texto_igual(ptr {}, ptr {})", x.op, y.op));
                    let pred = if op == OpBinario::Igual { "ne" } else { "eq" };
                    self.e.valor(format!("icmp {pred} i32 {r}, 0"))
                }
                _ => {
                    let r = self.e.valor(format!("call i32 @hez_texto_comparar(ptr {}, ptr {})", x.op, y.op));
                    let pred = predicado_orden(op);
                    self.e.valor(format!("icmp {pred} i32 {r}, 0"))
                }
            },
            _ => match op {
                OpBinario::Igual | OpBinario::Distinto => {
                    let f = self.g.glue('e', &t);
                    let r = self.e.valor(format!("call i1 {f}({ty} {}, {ty} {})", x.op, y.op));
                    if op == OpBinario::Distinto { self.e.valor(format!("xor i1 {r}, true")) } else { r }
                }
                _ => {
                    let Some(f) = self.g.p.metodo(&t, "compare") else { return "false".into() };
                    let fun = self.g.p.funcion(f);
                    let mut deducidos = vec![None; fun.genericos.len()];
                    if let Some(r) = &fun.receptor {
                        r.deducir(&t, &mut deducidos);
                    }
                    let genericos: Vec<Tipo> = deducidos.into_iter().map(|d| d.unwrap_or(Tipo::Error)).collect();
                    let destino = self.g.instancia(f, &genericos);
                    let ret = self.llvm(&self.g.p.funcion(f).retorno.sustituir(&genericos));
                    let r = self.e.valor(format!("call {ret} {destino}({ty} {}, {ty} {})", x.op, y.op));
                    let pred = predicado_orden(op);
                    self.e.valor(format!("icmp {pred} {ret} {r}, 0"))
                }
            },
        }
    }

    fn operar_entero(&mut self, op: OpBinario, e: Entero, a: &str, b: &str, tramo: fuente::Tramo) -> String {
        let ty = format!("i{}", e.bits());
        let s = e.con_signo();
        let comprobar = self.g.opciones.comprobar_desbordamiento;
        match op {
            OpBinario::Suma | OpBinario::Resta | OpBinario::Producto if comprobar => {
                let nombre = match op {
                    OpBinario::Suma => "add",
                    OpBinario::Resta => "sub",
                    _ => "mul",
                };
                let signo = if s { 's' } else { 'u' };
                let intrinseca = format!("@llvm.{signo}{nombre}.with.overflow.{ty}");
                self.g.declarar_intrinseca(&format!("declare {{ {ty}, i1 }} {intrinseca}({ty}, {ty})"));
                let r = self.e.valor(format!("call {{ {ty}, i1 }} {intrinseca}({ty} {a}, {ty} {b})"));
                let valor = self.e.valor(format!("extractvalue {{ {ty}, i1 }} {r}, 0"));
                let desborda = self.e.valor(format!("extractvalue {{ {ty}, i1 }} {r}, 1"));
                let mal = self.e.etiqueta("desborde");
                let bien = self.e.etiqueta("sigue");
                self.e.bifurcar(&desborda, &mal, &bien);
                self.e.bloque(&mal);
                let u = self.g.ubicacion(tramo);
                self.e.linea(format!("call void @hez_desbordamiento(ptr {u})"));
                self.e.terminar("unreachable");
                self.e.bloque(&bien);
                valor
            }
            OpBinario::Suma => self.e.valor(format!("add {ty} {a}, {b}")),
            OpBinario::Resta => self.e.valor(format!("sub {ty} {a}, {b}")),
            OpBinario::Producto => self.e.valor(format!("mul {ty} {a}, {b}")),
            OpBinario::Division | OpBinario::Resto => {
                let cero = self.e.valor(format!("icmp eq {ty} {b}, 0"));
                let mal = self.e.etiqueta("div_cero");
                let bien = self.e.etiqueta("div");
                self.e.bifurcar(&cero, &mal, &bien);
                self.e.bloque(&mal);
                let u = self.g.ubicacion(tramo);
                self.e.linea(format!("call void @hez_division_por_cero(ptr {u})"));
                self.e.terminar("unreachable");
                self.e.bloque(&bien);
                let instr = match (op, s) {
                    (OpBinario::Division, true) => "sdiv",
                    (OpBinario::Division, false) => "udiv",
                    (_, true) => "srem",
                    (_, false) => "urem",
                };
                self.e.valor(format!("{instr} {ty} {a}, {b}"))
            }
            OpBinario::YBits => self.e.valor(format!("and {ty} {a}, {b}")),
            OpBinario::OBits => self.e.valor(format!("or {ty} {a}, {b}")),
            OpBinario::OExclusivo => self.e.valor(format!("xor {ty} {a}, {b}")),
            OpBinario::DesplazarIzq => self.e.valor(format!("shl {ty} {a}, {b}")),
            OpBinario::DesplazarDer => {
                let instr = if s { "ashr" } else { "lshr" };
                self.e.valor(format!("{instr} {ty} {a}, {b}"))
            }
            OpBinario::Igual => self.e.valor(format!("icmp eq {ty} {a}, {b}")),
            OpBinario::Distinto => self.e.valor(format!("icmp ne {ty} {a}, {b}")),
            _ => {
                let pred = match (op, s) {
                    (OpBinario::Menor, true) => "slt",
                    (OpBinario::Menor, false) => "ult",
                    (OpBinario::MenorIgual, true) => "sle",
                    (OpBinario::MenorIgual, false) => "ule",
                    (OpBinario::Mayor, true) => "sgt",
                    (OpBinario::Mayor, false) => "ugt",
                    (_, true) => "sge",
                    (_, false) => "uge",
                };
                self.e.valor(format!("icmp {pred} {ty} {a}, {b}"))
            }
        }
    }

    fn convertir(&mut self, x: Valor, destino: &Tipo) -> Valor {
        let origen = x.tipo.clone();
        let de = self.llvm(&origen);
        let a = self.llvm(destino);
        let ancho = |t: &Tipo| match t {
            Tipo::Entero(e) => e.bits(),
            Tipo::Caracter => 32,
            Tipo::Logico => 1,
            _ => 64,
        };
        let con_signo = |t: &Tipo| matches!(t, Tipo::Entero(e) if e.con_signo());
        let op = match (&origen, destino) {
            (o, d) if o == d => x.op.clone(),
            (Tipo::Entero(_) | Tipo::Caracter | Tipo::Logico, Tipo::Entero(_) | Tipo::Caracter) => {
                let (wo, wd) = (ancho(&origen), ancho(destino));
                if wo == wd {
                    x.op.clone()
                } else if wo > wd {
                    self.e.valor(format!("trunc {de} {} to {a}", x.op))
                } else if con_signo(&origen) {
                    self.e.valor(format!("sext {de} {} to {a}", x.op))
                } else {
                    self.e.valor(format!("zext {de} {} to {a}", x.op))
                }
            }
            (Tipo::Entero(_), Tipo::Decimal(_)) => {
                let instr = if con_signo(&origen) { "sitofp" } else { "uitofp" };
                self.e.valor(format!("{instr} {de} {} to {a}", x.op))
            }
            (Tipo::Decimal(_), Tipo::Entero(e)) => {
                let s = if e.con_signo() { 's' } else { 'u' };
                let intr = format!("@llvm.fpto{s}i.sat.{a}.{de}");
                self.g.declarar_intrinseca(&format!("declare {a} {intr}({de})"));
                self.e.valor(format!("call {a} {intr}({de} {})", x.op))
            }
            (Tipo::Decimal(o), Tipo::Decimal(d)) => {
                let instr = if o < d { "fpext" } else { "fptrunc" };
                self.e.valor(format!("{instr} {de} {} to {a}", x.op))
            }
            (Tipo::Puntero(_), Tipo::Entero(_)) => self.e.valor(format!("ptrtoint ptr {} to {a}", x.op)),
            (Tipo::Entero(_), Tipo::Puntero(_)) => self.e.valor(format!("inttoptr {de} {} to ptr", x.op)),
            _ => x.op.clone(),
        };
        Valor { op, tipo: destino.clone(), propio: false }
    }

    fn propagar(&mut self, x: &Expr, tipo: &Tipo) -> Valor {
        let v = self.expr(x);
        let v = self.propio(v);
        let ty = self.llvm(&v.tipo);
        let etiqueta = self.e.valor(format!("extractvalue {ty} {}, 0", v.op));
        let bien = self.e.etiqueta("propaga_bien");
        let mal = self.e.etiqueta("propaga_mal");
        self.e.bifurcar(&etiqueta, &bien, &mal);
        self.e.bloque(&mal);
        let retorno = self.retorno.clone();
        let rty = self.llvm(&retorno);
        let devuelto = match (&v.tipo, &retorno) {
            (Tipo::Resultado(_, e), Tipo::Resultado(..)) => {
                let ety = self.llvm(e);
                let err = self.e.valor(format!("extractvalue {ty} {}, 2", v.op));
                self.e.valor(format!("insertvalue {rty} zeroinitializer, {ety} {err}, 2"))
            }
            _ => "zeroinitializer".to_string(),
        };
        let r = Valor { op: devuelto, tipo: retorno.clone(), propio: true };
        self.devolver(Some(r), &retorno);
        self.e.bloque(&bien);
        let interior = self.e.valor(format!("extractvalue {ty} {}, 1", v.op));
        Valor { op: interior, tipo: tipo.clone(), propio: true }
    }

    fn alternativa(&mut self, a: &Expr, b: &Expr, tipo: &Tipo) -> Valor {
        let v = self.expr(a);
        let v = self.propio(v);
        let ty = self.llvm(&v.tipo);
        let rty = self.llvm(tipo);
        let slot = self.e.reservar(&rty);
        let etiqueta = self.e.valor(format!("extractvalue {ty} {}, 0", v.op));
        let si = self.e.etiqueta("hay");
        let no = self.e.etiqueta("no_hay");
        let fin = self.e.etiqueta("hay_fin");
        self.e.bifurcar(&etiqueta, &si, &no);
        self.e.bloque(&si);
        let interior = self.e.valor(format!("extractvalue {ty} {}, 1", v.op));
        self.e.linea(format!("store {rty} {interior}, ptr {slot}"));
        self.e.saltar(&fin);
        self.e.bloque(&no);
        if let Tipo::Resultado(_, err) = &v.tipo {
            let err = (**err).clone();
            let e = self.e.valor(format!("extractvalue {ty} {}, 2", v.op));
            self.soltar_op(&e, &err);
        }
        let otro = self.expr(b);
        let otro = self.propio(otro);
        if !self.e.terminado {
            self.e.linea(format!("store {rty} {}, ptr {slot}", otro.op));
        }
        self.e.saltar(&fin);
        self.e.bloque(&fin);
        let op = self.e.valor(format!("load {rty}, ptr {slot}"));
        Valor { op, tipo: tipo.clone(), propio: true }
    }

    pub fn a_texto(&mut self, x: &Valor) -> Valor {
        if x.tipo == Tipo::Texto {
            let r = Valor { propio: false, ..x.clone() };
            return self.propio(r);
        }
        let ty = self.llvm(&x.tipo);
        let f = self.g.glue('t', &x.tipo);
        let op = self.e.valor(format!("call ptr {f}({ty} {})", x.op));
        Valor { op, tipo: Tipo::Texto, propio: true }
    }

    fn adaptador(&mut self, f: semantica::ir::IdFuncion, genericos: &[Tipo]) -> String {
        let clave = (f, genericos.to_vec());
        if let Some(a) = self.g.adaptadores.get(&clave) {
            return a.clone();
        }
        let destino = self.g.instancia(f, genericos);
        let fun = self.g.p.funcion(f);
        let nombre = format!("@\"hez.adaptador.{}\"", self.g.adaptadores.len());
        self.g.adaptadores.insert(clave, nombre.clone());
        let tipos: Vec<Tipo> =
            fun.parametros.iter().map(|p| fun.locales[p.0 as usize].tipo.sustituir(genericos)).collect();
        let retorno = fun.retorno.sustituir(genericos);
        let mut params = vec!["ptr %entorno".to_string()];
        let mut args = Vec::new();
        for (i, t) in tipos.iter().enumerate() {
            let ty = self.g.d.llvm(t);
            params.push(format!("{ty} %a{i}"));
            args.push(format!("{ty} %a{i}"));
        }
        let ret = self.g.tipo_retorno(&retorno);
        let cuerpo = if ret == "void" {
            format!("  call void {destino}({})\n  ret void\n", args.join(", "))
        } else {
            format!("  %r = call {ret} {destino}({})\n  ret {ret} %r\n", args.join(", "))
        };
        self.g.funciones.push(format!("define internal {ret} {nombre}({}) {{\n{cuerpo}}}\n", params.join(", ")));
        nombre
    }

    fn cierre(&mut self, f: semantica::ir::IdFuncion, capturas: &[semantica::ir::IdLocal], tipo: &Tipo) -> Valor {
        let destino = self.g.instancia(f, &self.args.clone());
        let ty = self.llvm(tipo);
        let tipos: Vec<Tipo> = capturas.iter().map(|l| self.ranura(*l).tipo).collect();
        let entorno = if capturas.is_empty() {
            "null".to_string()
        } else {
            let ety = self.tipo_entorno(&tipos);
            let tam = self.e.valor(format!("getelementptr {ety}, ptr null, i32 1"));
            let n = self.e.valor(format!("ptrtoint ptr {tam} to i64"));
            let liberar = self.g.glue('x', &Tipo::Tupla(tipos.clone()));
            let env = self.e.valor(format!("call ptr @hez_entorno_nuevo(i64 {n}, ptr {liberar})"));
            for (i, l) in capturas.iter().enumerate() {
                let r = self.ranura(*l);
                let lty = self.llvm(&r.tipo);
                let x = self.e.valor(format!("load {lty}, ptr {}", r.ptr));
                self.retener(&x, &r.tipo);
                let p = self.e.valor(format!("getelementptr {ety}, ptr {env}, i32 0, i32 {}", i + 2));
                self.e.linea(format!("store {lty} {x}, ptr {p}"));
            }
            env
        };
        let a = self.e.valor(format!("insertvalue {ty} undef, ptr {destino}, 0"));
        let b = self.e.valor(format!("insertvalue {ty} {a}, ptr {entorno}, 1"));
        Valor { op: b, tipo: tipo.clone(), propio: true }
    }
}

fn predicado_orden(op: OpBinario) -> &'static str {
    match op {
        OpBinario::Menor => "slt",
        OpBinario::MenorIgual => "sle",
        OpBinario::Mayor => "sgt",
        _ => "sge",
    }
}
