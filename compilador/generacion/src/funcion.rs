use crate::Generador;
use crate::emisor::Emisor;
use semantica::ir::{self, ClaseLugar, IdFuncion, IdLocal, Instr, Iterable, Lugar};
use semantica::tipos::Tipo;

/// Valor calculado: operando LLVM, tipo concreto y si se posee una referencia que hay que soltar.
#[derive(Clone, Debug)]
pub(crate) struct Valor {
    pub op: String,
    pub tipo: Tipo,
    pub propio: bool,
}

#[derive(Clone)]
pub(crate) struct Ranura {
    pub ptr: String,
    pub tipo: Tipo,
}

pub(crate) struct GenFuncion<'g, 'p> {
    pub g: &'g mut Generador<'p>,
    pub e: Emisor,
    pub args: Vec<Tipo>,
    pub locales: Vec<Option<Ranura>>,
    pub ambitos: Vec<Vec<Ranura>>,
    pub bucles: Vec<(String, String, usize)>,
    pub retorno: Tipo,
    pub funcion: IdFuncion,
    pub alcance: Option<u32>,
    pub perfil: Option<usize>,
}

pub(crate) fn generar_funcion(g: &mut Generador<'_>, id: IdFuncion, args: &[Tipo], nombre: &str) -> String {
    let p = g.p;
    let f = p.funcion(id);
    let mut gf = GenFuncion {
        g,
        e: Emisor::default(),
        args: args.to_vec(),
        locales: vec![None; f.locales.len()],
        ambitos: vec![Vec::new()],
        bucles: Vec::new(),
        retorno: f.retorno.sustituir(args),
        funcion: id,
        alcance: None,
        perfil: None,
    };
    let fuentes = gf.g.fuentes;
    if let Some(d) = gf.g.dbg.as_mut() {
        gf.alcance = Some(d.subprograma(fuentes, &f.nombre, f.tramo));
    }
    let mut params = Vec::new();
    let n_capturas = f.capturas.len();
    if f.es_cierre {
        params.push("ptr %entorno".to_string());
    }
    for (i, pid) in f.parametros.iter().enumerate() {
        let local = &f.locales[pid.0 as usize];
        let tipo = local.tipo.sustituir(args);
        if f.es_cierre && i < n_capturas {
            continue;
        }
        let llvm = gf.g.d.llvm(&tipo);
        if local.referencia {
            params.push(format!("ptr %p{}", pid.0));
            gf.locales[pid.0 as usize] = Some(Ranura { ptr: format!("%p{}", pid.0), tipo });
        } else {
            params.push(format!("{llvm} %p{}", pid.0));
            let slot = gf.e.reservar(&llvm);
            gf.e.linea(format!("store {llvm} %p{}, ptr {slot}", pid.0));
            gf.depurar_local(*pid, &slot, Some(i + 1));
            gf.locales[pid.0 as usize] = Some(Ranura { ptr: slot, tipo });
        }
    }
    if f.es_cierre && n_capturas > 0 {
        let tipos: Vec<Tipo> = f.capturas.iter().map(|t| t.sustituir(args)).collect();
        let entorno = gf.tipo_entorno(&tipos);
        for (i, pid) in f.parametros.iter().take(n_capturas).enumerate() {
            let tipo = tipos[i].clone();
            let llvm = gf.g.d.llvm(&tipo);
            let campo = gf.e.valor(format!("getelementptr {entorno}, ptr %entorno, i32 0, i32 {}", i + 2));
            if f.locales[pid.0 as usize].mutable {
                gf.locales[pid.0 as usize] = Some(Ranura { ptr: campo, tipo });
                continue;
            }
            let v = gf.e.valor(format!("load {llvm}, ptr {campo}"));
            let slot = gf.e.reservar(&llvm);
            gf.e.linea(format!("store {llvm} {v}, ptr {slot}"));
            gf.locales[pid.0 as usize] = Some(Ranura { ptr: slot, tipo });
        }
    }
    if gf.g.opciones.perfil {
        let id = gf.g.perfilados.len();
        let mut nombre_perfil = format!("{}.{}", f.modulo, f.nombre);
        if !args.is_empty() {
            let tipos: Vec<String> = args.iter().map(|t| gf.g.d.nombre(t)).collect();
            nombre_perfil.push_str(&format!("[{}]", tipos.join(", ")));
        }
        gf.g.perfilados.push(nombre_perfil);
        gf.e.linea(format!("call void @hez_perfil_entrar(i32 {id})"));
        gf.perfil = Some(id);
    }
    let ret = gf.g.tipo_retorno(&gf.retorno);
    let dbg = gf.alcance.map(|a| format!(" !dbg !{a}")).unwrap_or_default();
    let cuerpo = f.cuerpo.as_ref().unwrap_or_else(|| unreachable!());
    if let (Some(alcance), Some(d)) = (gf.alcance, gf.g.dbg.as_mut()) {
        gf.e.ubicacion = Some(d.ubicacion(fuentes, alcance, cuerpo.tramo));
    }
    let v = gf.bloque(cuerpo);
    if !gf.e.terminado {
        let retorno = gf.retorno.clone();
        gf.devolver(Some(v), &retorno);
    }
    if !gf.e.terminado {
        gf.e.terminar("unreachable");
    }
    gf.e.ensamblar(&format!("define internal {ret} {nombre}({}){dbg}", params.join(", ")))
}

impl GenFuncion<'_, '_> {
    pub fn c(&self, t: &Tipo) -> Tipo {
        t.sustituir(&self.args)
    }

    pub fn llvm(&mut self, t: &Tipo) -> String {
        self.g.d.llvm(t)
    }

    pub fn tipo_entorno(&mut self, capturas: &[Tipo]) -> String {
        let mut partes = vec!["i64".to_string(), "ptr".to_string()];
        for t in capturas {
            partes.push(self.g.d.llvm(t));
        }
        format!("{{ {} }}", partes.join(", "))
    }

    pub fn unidad(&self) -> Valor {
        Valor { op: "zeroinitializer".into(), tipo: Tipo::Unidad, propio: false }
    }

    pub fn retener(&mut self, op: &str, t: &Tipo) {
        if self.g.d.trivial(t) {
            return;
        }
        let ty = self.llvm(t);
        let f = self.g.glue('r', t);
        self.e.linea(format!("call void {f}({ty} {op})"));
    }

    pub fn soltar_op(&mut self, op: &str, t: &Tipo) {
        if self.g.d.trivial(t) {
            return;
        }
        let ty = self.llvm(t);
        let f = self.g.glue('s', t);
        self.e.linea(format!("call void {f}({ty} {op})"));
    }

    pub fn propio(&mut self, v: Valor) -> Valor {
        if v.propio || self.g.d.trivial(&v.tipo) {
            return Valor { propio: true, ..v };
        }
        self.retener(&v.op, &v.tipo);
        Valor { propio: true, ..v }
    }

    pub fn soltar(&mut self, v: &Valor) {
        if v.propio {
            self.soltar_op(&v.op, &v.tipo);
        }
    }

    pub fn soltar_ambito(&mut self, indice: usize) {
        let ranuras = self.ambitos[indice].clone();
        for r in ranuras.iter().rev() {
            let ty = self.llvm(&r.tipo);
            let v = self.e.valor(format!("load {ty}, ptr {}", r.ptr));
            self.soltar_op(&v, &r.tipo);
        }
    }

    pub fn devolver(&mut self, v: Option<Valor>, tipo: &Tipo) {
        let v = v.map(|v| self.propio(v));
        for i in (0..self.ambitos.len()).rev() {
            self.soltar_ambito(i);
        }
        if let Some(id) = self.perfil {
            self.e.linea(format!("call void @hez_perfil_salir(i32 {id})"));
        }
        match tipo {
            Tipo::Unidad | Tipo::Nunca => {
                if let Some(v) = &v {
                    self.soltar(v);
                }
                self.e.terminar("ret void");
            }
            t => {
                let ty = self.llvm(t);
                let op = v.map(|v| v.op).unwrap_or_else(|| "zeroinitializer".into());
                self.e.terminar(format!("ret {ty} {op}"));
            }
        }
    }

    pub fn bloque(&mut self, b: &ir::Bloque) -> Valor {
        self.ambitos.push(Vec::new());
        for i in &b.instrucciones {
            self.instruccion(i);
        }
        let v = match &b.valor {
            Some(e) => {
                let v = self.expr(e);
                self.propio(v)
            }
            None => self.unidad(),
        };
        let n = self.ambitos.len() - 1;
        if !self.e.terminado {
            self.soltar_ambito(n);
        }
        self.ambitos.pop();
        v
    }

    pub fn declarar(&mut self, local: IdLocal, v: Valor) {
        let tipo = v.tipo.clone();
        let ty = self.llvm(&tipo);
        let slot = self.e.reservar(&ty);
        let v = self.propio(v);
        self.e.linea(format!("store {ty} {}, ptr {slot}", v.op));
        self.depurar_local(local, &slot, None);
        let r = Ranura { ptr: slot, tipo: tipo.clone() };
        self.locales[local.0 as usize] = Some(r.clone());
        if !self.g.d.trivial(&tipo)
            && let Some(a) = self.ambitos.last_mut()
        {
            a.push(r);
        }
    }

    /// Enlaza un local a un valor prestado (sin soltarlo al salir del ámbito).
    pub fn enlazar(&mut self, local: IdLocal, op: &str, tipo: &Tipo) {
        let ty = self.llvm(tipo);
        let slot = self.e.reservar(&ty);
        self.e.linea(format!("store {ty} {op}, ptr {slot}"));
        self.depurar_local(local, &slot, None);
        self.locales[local.0 as usize] = Some(Ranura { ptr: slot, tipo: tipo.clone() });
    }

    /// Declara al depurador la variable `local`, guardada en `slot`.
    pub fn depurar_local(&mut self, local: IdLocal, slot: &str, argumento: Option<usize>) {
        let Some(alcance) = self.alcance else { return };
        let info = &self.g.p.funcion(self.funcion).locales[local.0 as usize];
        let valido = info.nombre.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_');
        if !valido || info.nombre == "_" {
            return;
        }
        let (nombre, tramo) = (info.nombre.clone(), info.tramo);
        let tipo = self.c(&info.tipo);
        let g = &mut *self.g;
        let fuentes = g.fuentes;
        let Some(d) = g.dbg.as_mut() else { return };
        let tipo_dbg = d.tipo(&mut g.d, &tipo);
        let variable = d.variable(fuentes, alcance, &nombre, tramo, tipo_dbg, argumento);
        let ubicacion = d.ubicacion(fuentes, alcance, tramo);
        self.e.linea_sin_ubicacion(format!(
            "call void @llvm.dbg.declare(metadata ptr {slot}, metadata !{variable}, metadata !DIExpression()), !dbg !{ubicacion}"
        ));
    }

    fn situar(&mut self, i: &Instr) {
        let Some(alcance) = self.alcance else { return };
        let tramo = match i {
            Instr::Declarar { valor, .. } | Instr::Expresion(valor) | Instr::MientrasHay { valor, .. } => valor.tramo,
            Instr::Asignar { destino, .. } => destino.tramo,
            Instr::Mientras { condicion, .. } => condicion.tramo,
            Instr::Cada { local, .. } => self.g.p.funcion(self.funcion).locales[local.0 as usize].tramo,
            Instr::Salir(t) | Instr::Siguiente(t) | Instr::Devolver(_, t) => *t,
            Instr::Repetir { .. } => return,
        };
        let fuentes = self.g.fuentes;
        if let Some(d) = self.g.dbg.as_mut() {
            self.e.ubicacion = Some(d.ubicacion(fuentes, alcance, tramo));
        }
    }

    pub fn ranura(&self, l: IdLocal) -> Ranura {
        self.locales[l.0 as usize].clone().unwrap_or_else(|| Ranura { ptr: "null".into(), tipo: Tipo::Unidad })
    }

    pub fn lugar_ptr(&mut self, l: &Lugar, escribir: bool) -> (String, Tipo) {
        match &l.clase {
            ClaseLugar::Local(id) => {
                let r = self.ranura(*id);
                (r.ptr, r.tipo)
            }
            ClaseLugar::Global(_) | ClaseLugar::Desreferencia(_) => ("null".into(), self.c(&l.tipo)),
            ClaseLugar::Campo(base, i) => {
                let (ptr, tipo) = self.lugar_ptr(base, escribir);
                let campo_tipo = self.g.d.campos(&tipo).get(*i as usize).cloned().unwrap_or(Tipo::Error);
                if self.g.d.es_caja(&tipo) {
                    if escribir {
                        let unico = self.g.glue('u', &tipo);
                        self.e.linea(format!("call void {unico}(ptr {ptr})"));
                    }
                    let celda = self.g.d.celda(&tipo);
                    let caja = self.e.valor(format!("load ptr, ptr {ptr}"));
                    let p = self.e.valor(format!("getelementptr {celda}, ptr {caja}, i32 0, i32 1, i32 {i}"));
                    return (p, campo_tipo);
                }
                let ty = self.llvm(&tipo);
                let p = self.e.valor(format!("getelementptr {ty}, ptr {ptr}, i32 0, i32 {i}"));
                (p, campo_tipo)
            }
            ClaseLugar::Indice(base, indice) => {
                let (ptr, tipo) = self.lugar_ptr(base, escribir);
                let Tipo::Lista(elemento) = tipo else { return ("null".into(), Tipo::Error) };
                let i = self.expr(indice);
                if escribir {
                    self.e.linea(format!("call void @hez.lista_unica(ptr {ptr})"));
                }
                let lista = self.e.valor(format!("load ptr, ptr {ptr}"));
                let (tam, _) = self.g.d.tamano(&elemento);
                let ubic = self.g.ubicacion(l.tramo);
                let p = self
                    .e
                    .valor(format!("call ptr @hez.lista_elemento(ptr {lista}, i64 {}, i64 {tam}, ptr {ubic})", i.op));
                (p, *elemento)
            }
        }
    }

    pub fn cargar_lugar(&mut self, l: &Lugar) -> Valor {
        let (ptr, tipo) = self.lugar_ptr(l, false);
        if matches!(tipo, Tipo::Unidad) {
            return self.unidad();
        }
        let ty = self.llvm(&tipo);
        let op = self.e.valor(format!("load {ty}, ptr {ptr}"));
        Valor { op, tipo, propio: false }
    }

    fn instruccion(&mut self, i: &Instr) {
        if self.e.terminado {
            return;
        }
        self.situar(i);
        match i {
            Instr::Declarar { local, valor } => {
                let v = self.expr(valor);
                if self.e.terminado {
                    return;
                }
                self.declarar(*local, v);
            }
            Instr::Asignar { destino, valor } => {
                let v = self.expr(valor);
                let v = self.propio(v);
                let (ptr, tipo) = self.lugar_ptr(destino, true);
                let ty = self.llvm(&tipo);
                if self.g.d.trivial(&tipo) {
                    self.e.linea(format!("store {ty} {}, ptr {ptr}", v.op));
                } else {
                    let viejo = self.e.valor(format!("load {ty}, ptr {ptr}"));
                    self.e.linea(format!("store {ty} {}, ptr {ptr}", v.op));
                    self.soltar_op(&viejo, &tipo);
                }
            }
            Instr::Expresion(e) => {
                let v = self.expr(e);
                self.soltar(&v);
            }
            Instr::Cada { local, indice, iterable, cuerpo } => self.cada(*local, *indice, iterable, cuerpo),
            Instr::Mientras { condicion, cuerpo } => {
                let cabeza = self.e.etiqueta("mientras");
                let dentro = self.e.etiqueta("mientras_cuerpo");
                let fin = self.e.etiqueta("mientras_fin");
                self.e.saltar(&cabeza);
                self.e.bloque(&cabeza);
                let c = self.expr(condicion);
                self.e.bifurcar(&c.op, &dentro, &fin);
                self.e.bloque(&dentro);
                self.bucles.push((cabeza.clone(), fin.clone(), self.ambitos.len()));
                let v = self.bloque(cuerpo);
                self.soltar(&v);
                self.bucles.pop();
                self.e.saltar(&cabeza);
                self.e.bloque(&fin);
            }
            Instr::MientrasHay { cuerpo, .. } => {
                let v = self.bloque(cuerpo);
                self.soltar(&v);
            }
            Instr::Repetir { cuerpo } => {
                let cabeza = self.e.etiqueta("repetir");
                let fin = self.e.etiqueta("repetir_fin");
                self.e.saltar(&cabeza);
                self.e.bloque(&cabeza);
                self.bucles.push((cabeza.clone(), fin.clone(), self.ambitos.len()));
                let v = self.bloque(cuerpo);
                self.soltar(&v);
                self.bucles.pop();
                self.e.saltar(&cabeza);
                self.e.bloque(&fin);
            }
            Instr::Salir(_) | Instr::Siguiente(_) => {
                let Some((continuar, salir, profundidad)) = self.bucles.last().cloned() else { return };
                for k in (profundidad..self.ambitos.len()).rev() {
                    self.soltar_ambito(k);
                }
                let destino = if matches!(i, Instr::Salir(_)) { salir } else { continuar };
                self.e.saltar(&destino);
            }
            Instr::Devolver(v, _) => {
                let v = v.as_ref().map(|e| self.expr(e));
                let retorno = self.retorno.clone();
                self.devolver(v, &retorno);
            }
        }
    }

    fn cada(&mut self, local: IdLocal, indice: Option<IdLocal>, iterable: &Iterable, cuerpo: &ir::Bloque) {
        let cabeza = self.e.etiqueta("cada");
        let dentro = self.e.etiqueta("cada_cuerpo");
        let paso = self.e.etiqueta("cada_paso");
        let fin = self.e.etiqueta("cada_fin");
        let contador = self.e.reservar("i64");
        self.e.linea(format!("store i64 0, ptr {contador}"));
        match iterable {
            Iterable::Rango { desde, hasta, inclusivo } => {
                let d = self.expr(desde);
                let h = self.expr(hasta);
                let tipo = d.tipo.clone();
                let ty = self.llvm(&tipo);
                let con_signo = matches!(tipo, Tipo::Entero(e) if e.con_signo());
                let actual = self.e.reservar(&ty);
                self.e.linea(format!("store {ty} {}, ptr {actual}", d.op));
                self.e.saltar(&cabeza);
                self.e.bloque(&cabeza);
                let x = self.e.valor(format!("load {ty}, ptr {actual}"));
                let pred = match (inclusivo, con_signo) {
                    (true, true) => "sle",
                    (true, false) => "ule",
                    (false, true) => "slt",
                    (false, false) => "ult",
                };
                let c = self.e.valor(format!("icmp {pred} {ty} {x}, {}", h.op));
                self.e.bifurcar(&c, &dentro, &fin);
                self.e.bloque(&dentro);
                self.enlazar(local, &x, &tipo);
                if let Some(ix) = indice {
                    let n = self.e.valor(format!("load i64, ptr {contador}"));
                    self.enlazar(ix, &n, &Tipo::INT);
                }
                self.cuerpo_bucle(cuerpo, &paso, &fin);
                self.e.bloque(&paso);
                let x = self.e.valor(format!("load {ty}, ptr {actual}"));
                let siguiente = self.e.valor(format!("add {ty} {x}, 1"));
                self.e.linea(format!("store {ty} {siguiente}, ptr {actual}"));
                if *inclusivo {
                    let ultimo = self.e.valor(format!("icmp eq {ty} {x}, {}", h.op));
                    self.incrementar(&contador);
                    self.e.bifurcar(&ultimo, &fin, &cabeza);
                } else {
                    self.incrementar(&contador);
                    self.e.saltar(&cabeza);
                }
                self.e.bloque(&fin);
            }
            Iterable::Lista(e) => {
                let lista = self.expr(e);
                let lista = self.propio(lista);
                let Tipo::Lista(elemento) = lista.tipo.clone() else { return };
                let ty = self.llvm(&elemento);
                let largo = self.e.valor(format!("call i64 @hez.lista_largo(ptr {})", lista.op));
                self.e.saltar(&cabeza);
                self.e.bloque(&cabeza);
                let n = self.e.valor(format!("load i64, ptr {contador}"));
                let c = self.e.valor(format!("icmp slt i64 {n}, {largo}"));
                self.e.bifurcar(&c, &dentro, &fin);
                self.e.bloque(&dentro);
                let datos = self.e.valor(format!("call ptr @hez_lista_datos(ptr {})", lista.op));
                let p = self.e.valor(format!("getelementptr {ty}, ptr {datos}, i64 {n}"));
                let x = self.e.valor(format!("load {ty}, ptr {p}"));
                self.enlazar(local, &x, &elemento);
                if let Some(ix) = indice {
                    self.enlazar(ix, &n, &Tipo::INT);
                }
                self.cuerpo_bucle(cuerpo, &paso, &fin);
                self.e.bloque(&paso);
                self.incrementar(&contador);
                self.e.saltar(&cabeza);
                self.e.bloque(&fin);
                self.soltar(&lista);
            }
            Iterable::Texto(e) => {
                let texto = self.expr(e);
                let texto = self.propio(texto);
                let posicion = self.e.reservar("i64");
                self.e.linea(format!("store i64 0, ptr {posicion}"));
                let largo = self.e.valor(format!("call i64 @hez_texto_largo(ptr {})", texto.op));
                self.e.saltar(&cabeza);
                self.e.bloque(&cabeza);
                let pos = self.e.valor(format!("load i64, ptr {posicion}"));
                let c = self.e.valor(format!("icmp slt i64 {pos}, {largo}"));
                self.e.bifurcar(&c, &dentro, &fin);
                self.e.bloque(&dentro);
                let car = self.e.valor(format!("call i32 @hez_texto_caracter_en(ptr {}, ptr {posicion})", texto.op));
                self.enlazar(local, &car, &Tipo::Caracter);
                if let Some(ix) = indice {
                    let n = self.e.valor(format!("load i64, ptr {contador}"));
                    self.enlazar(ix, &n, &Tipo::INT);
                }
                self.cuerpo_bucle(cuerpo, &paso, &fin);
                self.e.bloque(&paso);
                self.incrementar(&contador);
                self.e.saltar(&cabeza);
                self.e.bloque(&fin);
                self.soltar(&texto);
            }
        }
    }

    fn incrementar(&mut self, contador: &str) {
        let n = self.e.valor(format!("load i64, ptr {contador}"));
        let m = self.e.valor(format!("add i64 {n}, 1"));
        self.e.linea(format!("store i64 {m}, ptr {contador}"));
    }

    fn cuerpo_bucle(&mut self, cuerpo: &ir::Bloque, paso: &str, fin: &str) {
        self.bucles.push((paso.to_string(), fin.to_string(), self.ambitos.len()));
        let v = self.bloque(cuerpo);
        self.soltar(&v);
        self.bucles.pop();
        self.e.saltar(paso);
    }
}
