//! Generación de código: traduce la representación tipada de HyperEZ a IR de LLVM.

mod depuracion;
mod disposicion;
mod emisor;
mod expresiones;
mod funcion;
mod glue;
mod nativas;
mod patrones;

pub use disposicion::escapar;

use disposicion::Disposicion;
use emisor::Emisor;
use fuente::{Fuentes, Tramo};
use semantica::Programa;
use semantica::ir::IdFuncion;
use semantica::tipos::Tipo;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

#[derive(Clone, Debug)]
pub struct Opciones {
    pub comprobar_desbordamiento: bool,
    pub pruebas: bool,
    pub triple: Option<String>,
    pub nombre_pruebas: Vec<String>,
    pub idioma: String,
    pub raiz: Option<std::path::PathBuf>,
    pub depuracion: bool,
    pub perfil: bool,
    pub aislado: bool,
}

/// Resultado de la generación: el módulo LLVM y las bibliotecas nativas que necesita.
pub struct Modulo {
    pub ir: String,
    pub bibliotecas: Vec<String>,
}

pub(crate) struct Generador<'p> {
    pub d: Disposicion<'p>,
    pub p: &'p Programa,
    pub fuentes: &'p Fuentes,
    pub opciones: Opciones,
    globales: Vec<String>,
    textos: HashMap<String, String>,
    ubicaciones: HashMap<Tramo, String>,
    instancias: HashMap<(IdFuncion, Vec<Tipo>), String>,
    cola: Vec<(IdFuncion, Vec<Tipo>, String)>,
    pub funciones: Vec<String>,
    pub glue: HashMap<(char, Tipo), String>,
    pub cola_glue: Vec<(char, Tipo, String)>,
    externos: BTreeMap<String, String>,
    bibliotecas: BTreeSet<String>,
    pub adaptadores: HashMap<(IdFuncion, Vec<Tipo>), String>,
    pub dbg: Option<depuracion::Depuracion>,
    pub perfilados: Vec<String>,
}

const DECLARACIONES: &str = r#"declare ptr @hez_reservar(i64)
declare ptr @hez_reservar_cero(i64)
declare void @hez_liberar_memoria(ptr)
declare void @hez_retener(ptr)
declare i32 @hez_soltar_cuenta(ptr)
declare i32 @hez_es_unico(ptr)
declare void @hez_texto_soltar(ptr)
declare ptr @hez_texto_concatenar(ptr, ptr)
declare i32 @hez_texto_comparar(ptr, ptr)
declare i32 @hez_texto_igual(ptr, ptr)
declare i64 @hez_hash_mezclar(i64)
declare i64 @hez_hash_combinar(i64, i64)
declare i64 @hez_texto_hash(ptr)
declare i64 @hez_lista_hash(ptr, ptr)
declare ptr @hez_texto_subtexto(ptr, i64, i64, ptr)
declare i8 @hez_texto_byte(ptr, i64, ptr)
declare i32 @hez_texto_caracter_en(ptr, ptr)
declare i64 @hez_texto_largo(ptr)
declare ptr @hez_texto_datos(ptr)
declare ptr @hez_texto_bytes(ptr)
declare ptr @hez_texto_desde_bytes(ptr)
declare ptr @hez_texto_caracteres(ptr)
declare i32 @hez_texto_a_entero(ptr, ptr)
declare i32 @hez_texto_a_decimal(ptr, ptr)
declare ptr @hez_caracter_a_texto(i32)
declare ptr @hez_entero_a_texto(i64, i32)
declare ptr @hez_decimal_a_texto(double)
declare ptr @hez_logico_a_texto(i32)
declare ptr @hez_constructor_nuevo()
declare ptr @hez_texto_interpolar(i32, ptr, ptr, ptr)
declare void @hez_constructor_agregar(ptr, ptr)
declare void @hez_constructor_c(ptr, ptr)
declare ptr @hez_constructor_terminar(ptr)
declare i64 @hez_lista_largo(ptr)
declare ptr @hez_lista_literal(i64, i64, ptr, ptr)
declare ptr @hez_lista_con_capacidad(i64, i64, ptr, ptr)
declare ptr @hez_lista_datos(ptr)
declare void @hez_lista_soltar(ptr)
declare ptr @hez_lista_elemento(ptr, i64, i64, ptr)
declare void @hez_lista_unica(ptr)
declare void @hez_lista_agregar(ptr, ptr, i64, ptr, ptr)
declare i32 @hez_lista_quitar(ptr, ptr)
declare void @hez_lista_insertar(ptr, i64, ptr, i64, ptr, ptr, ptr)
declare void @hez_lista_eliminar(ptr, i64, ptr, ptr)
declare void @hez_lista_vaciar(ptr)
declare i32 @hez_lista_igual(ptr, ptr, ptr)
declare ptr @hez_lista_a_texto(ptr, ptr)
declare ptr @hez_entorno_nuevo(i64, ptr)
declare void @hez_entorno_soltar(ptr)
declare void @hez_escribir(ptr, i32)
declare i32 @hez_leer_linea(ptr)
declare ptr @hez_argumentos()
declare i64 @hez_reloj_ns()
declare void @hez_salir(i32)
declare void @hez_detener(ptr, ptr)
declare void @hez_detener_c(ptr, ptr)
declare void @hez_desbordamiento(ptr)
declare void @hez_division_por_cero(ptr)
declare void @hez_afirmacion(ptr, ptr)
declare void @hez_iniciar(i32, ptr, i32)
declare void @hez_aislar()
declare void @hez_perfil_iniciar(ptr, i32, i32)
declare void @hez_perfil_entrar(i32)
declare void @hez_perfil_salir(i32)
declare void @hez_terminar()
declare i32 @hez_ejecutar_prueba(ptr, ptr)
declare void @hez_resumen_pruebas(i32, i32)
declare void @llvm.trap()
declare void @llvm.dbg.declare(metadata, metadata, metadata)

define internal i64 @hez.lista_largo(ptr %l) alwaysinline {
inicio:
  %nula = icmp eq ptr %l, null
  br i1 %nula, label %cero, label %leer
cero:
  ret i64 0
leer:
  %p = getelementptr inbounds i8, ptr %l, i64 8
  %n = load i64, ptr %p
  ret i64 %n
}

define internal ptr @hez.lista_elemento(ptr %l, i64 %i, i64 %tam, ptr %u) alwaysinline {
inicio:
  %n = call i64 @hez.lista_largo(ptr %l)
  %dentro = icmp ult i64 %i, %n
  br i1 %dentro, label %bien, label %mal, !prof !0
mal:
  %x = call ptr @hez_lista_elemento(ptr %l, i64 %i, i64 %tam, ptr %u)
  unreachable
bien:
  %d = getelementptr inbounds i8, ptr %l, i64 {DATOS}
  %datos = load ptr, ptr %d
  %desplazamiento = mul i64 %i, %tam
  %e = getelementptr inbounds i8, ptr %datos, i64 %desplazamiento
  ret ptr %e
}

define internal void @hez.lista_unica(ptr %lugar) alwaysinline {
inicio:
  %l = load ptr, ptr %lugar
  %nula = icmp eq ptr %l, null
  br i1 %nula, label %fin, label %mirar
mirar:
  %rc = load i64, ptr %l
  %sola = icmp eq i64 %rc, 1
  br i1 %sola, label %fin, label %copiar, !prof !0
copiar:
  call void @hez_lista_unica(ptr %lugar)
  br label %fin
fin:
  ret void
}

define internal void @hez.lista_agregar(ptr %lugar, ptr %e, i64 %tam, ptr %ret, ptr %sol) alwaysinline {
inicio:
  %l = load ptr, ptr %lugar
  %nula = icmp eq ptr %l, null
  br i1 %nula, label %lento, label %mirar
mirar:
  %rc = load i64, ptr %l
  %sola = icmp eq i64 %rc, 1
  br i1 %sola, label %capacidad, label %lento
capacidad:
  %pl = getelementptr inbounds i8, ptr %l, i64 8
  %n = load i64, ptr %pl
  %pc = getelementptr inbounds i8, ptr %l, i64 16
  %c = load i64, ptr %pc
  %cabe = icmp slt i64 %n, %c
  br i1 %cabe, label %rapido, label %lento, !prof !0
rapido:
  %pd = getelementptr inbounds i8, ptr %l, i64 {DATOS}
  %datos = load ptr, ptr %pd
  %desplazamiento = mul i64 %n, %tam
  %destino = getelementptr inbounds i8, ptr %datos, i64 %desplazamiento
  call void @llvm.memcpy.p0.p0.i64(ptr %destino, ptr %e, i64 %tam, i1 false)
  %n1 = add i64 %n, 1
  store i64 %n1, ptr %pl
  ret void
lento:
  call void @hez_lista_agregar(ptr %lugar, ptr %e, i64 %tam, ptr %ret, ptr %sol)
  ret void
}

declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)

!0 = !{!"branch_weights", i32 2000, i32 1}
"#;

/// Bytes que ocupa un puntero en el objetivo: 4 en WebAssembly de 32 bits y 8 en los demás.
fn ancho_puntero(triple: Option<&str>) -> u64 {
    if triple.is_some_and(|t| t.starts_with("wasm32")) { 4 } else { 8 }
}

/// Genera el módulo LLVM de un programa ya comprobado.
pub fn generar(programa: &Programa, fuentes: &Fuentes, opciones: Opciones) -> Modulo {
    let dbg = opciones.depuracion.then(depuracion::Depuracion::nueva);
    let puntero = ancho_puntero(opciones.triple.as_deref());
    let mut g = Generador {
        d: Disposicion::nueva(programa, puntero),
        p: programa,
        fuentes,
        opciones,
        globales: Vec::new(),
        textos: HashMap::new(),
        ubicaciones: HashMap::new(),
        instancias: HashMap::new(),
        cola: Vec::new(),
        funciones: Vec::new(),
        glue: HashMap::new(),
        cola_glue: Vec::new(),
        externos: BTreeMap::new(),
        bibliotecas: BTreeSet::new(),
        adaptadores: HashMap::new(),
        dbg,
        perfilados: Vec::new(),
    };
    let principal = g.funcion_principal();
    g.funciones.push(principal);
    g.vaciar_colas();
    if g.opciones.perfil {
        let nombres = std::mem::take(&mut g.perfilados);
        let punteros: Vec<String> = nombres.iter().map(|n| format!("ptr {}", g.cadena_c(n))).collect();
        g.globales.push(format!(
            "@hez.perfil.nombres = private constant [{} x ptr] [{}]",
            punteros.len(),
            punteros.join(", ")
        ));
        g.globales.push(format!("@hez.perfil.cantidad = private constant i32 {}", punteros.len()));
    }
    let mut ir = String::new();
    let _ = writeln!(ir, "; HyperEZ");
    if let Some(t) = &g.opciones.triple {
        let _ = writeln!(ir, "target triple = \"{t}\"");
    }
    ir.push('\n');
    for (nombre, cuerpo) in &g.d.declaraciones {
        let _ = writeln!(ir, "{nombre} = type {cuerpo}");
    }
    ir.push('\n');
    for gl in &g.globales {
        ir.push_str(gl);
        ir.push('\n');
    }
    ir.push('\n');
    ir.push_str(&DECLARACIONES.replace("{DATOS}", &(32 + 2 * puntero).to_string()));
    for (nombre, decl) in &g.externos {
        if !DECLARACIONES.contains(&format!("@{nombre}(")) {
            ir.push_str(decl);
            ir.push('\n');
        }
    }
    ir.push('\n');
    for f in &g.funciones {
        ir.push_str(f);
        ir.push('\n');
    }
    if let Some(d) = &g.dbg {
        d.terminar(&mut ir);
    }
    Modulo { ir, bibliotecas: g.bibliotecas.into_iter().collect() }
}

impl<'p> Generador<'p> {
    fn vaciar_colas(&mut self) {
        loop {
            if let Some((id, args, nombre)) = self.cola.pop() {
                let f = funcion::generar_funcion(self, id, &args, &nombre);
                self.funciones.push(f);
                continue;
            }
            if let Some((clase, tipo, nombre)) = self.cola_glue.pop() {
                let f = glue::generar(self, clase, &tipo, &nombre);
                self.funciones.push(f);
                continue;
            }
            break;
        }
    }

    pub fn texto(&mut self, s: &str) -> String {
        if let Some(n) = self.textos.get(s) {
            return n.clone();
        }
        let nombre = format!("@.texto.{}", self.textos.len());
        let bytes = s.as_bytes();
        let largo = bytes.len();
        let datos = bytes_llvm(bytes);
        self.globales.push(format!(
            "{nombre} = private unnamed_addr constant {{ i64, i64, [{} x i8] }} {{ i64 -9223372036854775808, i64 {largo}, [{} x i8] c\"{datos}\\00\" }}, align 8",
            largo + 1,
            largo + 1
        ));
        self.textos.insert(s.to_string(), nombre.clone());
        nombre
    }

    pub fn cadena_c(&mut self, s: &str) -> String {
        let clave = format!("\u{0}c{s}");
        if let Some(n) = self.textos.get(&clave) {
            return n.clone();
        }
        let nombre = format!("@.cadena.{}", self.textos.len());
        let bytes = s.as_bytes();
        self.globales.push(format!(
            "{nombre} = private unnamed_addr constant [{} x i8] c\"{}\\00\"",
            bytes.len() + 1,
            bytes_llvm(bytes)
        ));
        self.textos.insert(clave, nombre.clone());
        nombre
    }

    pub fn ubicacion(&mut self, tramo: Tramo) -> String {
        if let Some(u) = self.ubicaciones.get(&tramo) {
            return u.clone();
        }
        let archivo = self.fuentes.archivo(tramo.archivo);
        let (linea, columna) = archivo.linea_columna(tramo.inicio);
        let ruta = match &self.opciones.raiz {
            Some(r) => archivo.ruta.strip_prefix(r).unwrap_or(&archivo.ruta),
            None => &archivo.ruta,
        };
        let texto = format!("{}:{linea}:{columna}", ruta.display()).replace('\\', "/");
        let u = self.cadena_c(&texto);
        self.ubicaciones.insert(tramo, u.clone());
        u
    }

    /// Nombre LLVM de la instancia de una función con argumentos genéricos concretos (la encola si es nueva).
    pub fn instancia(&mut self, id: IdFuncion, args: &[Tipo]) -> String {
        let clave = (id, args.to_vec());
        if let Some(n) = self.instancias.get(&clave) {
            return n.clone();
        }
        let f = self.p.funcion(id);
        if let Some(ext) = &f.externo {
            let nombre = format!("@{}", ext.simbolo);
            self.declarar_externo(id);
            self.instancias.insert(clave, nombre.clone());
            return nombre;
        }
        let mut base = if f.modulo == "main" || f.modulo.is_empty() { String::new() } else { format!("{}.", f.modulo) };
        if let Some(r) = &f.receptor {
            let r = r.sustituir(args);
            let _ = write!(base, "{}.", self.d.nombre(&r));
        }
        base.push_str(&f.nombre);
        if !args.is_empty() && f.receptor.is_none() {
            let a: Vec<String> = args.iter().map(|t| self.d.nombre(t)).collect();
            let _ = write!(base, "[{}]", a.join(","));
        }
        let mut nombre = format!("@\"hez.{}\"", escapar(&base));
        if self.instancias.values().any(|v| *v == nombre) {
            nombre = format!("@\"hez.{}.{}\"", escapar(&base), self.instancias.len());
        }
        self.instancias.insert(clave, nombre.clone());
        self.cola.push((id, args.to_vec(), nombre.clone()));
        nombre
    }

    fn declarar_externo(&mut self, id: IdFuncion) {
        let f = self.p.funcion(id);
        let Some(ext) = &f.externo else { return };
        if let Some(b) = &ext.biblioteca
            && b != "c"
        {
            self.bibliotecas.insert(b.clone());
        }
        let mut params: Vec<String> = f
            .parametros
            .iter()
            .map(|p| {
                let l = &f.locales[p.0 as usize];
                if l.referencia { "ptr".to_string() } else { self.d.llvm(&l.tipo) }
            })
            .collect();
        if ext.variadica {
            params.push("...".into());
        }
        let ret = self.tipo_retorno(&f.retorno);
        self.externos.insert(ext.simbolo.clone(), format!("declare {ret} @{}({})", ext.simbolo, params.join(", ")));
    }

    pub fn declarar_intrinseca(&mut self, declaracion: &str) {
        self.externos.insert(declaracion.to_string(), declaracion.to_string());
    }

    pub fn tipo_retorno(&mut self, t: &Tipo) -> String {
        match t {
            Tipo::Unidad | Tipo::Nunca => "void".into(),
            otro => self.d.llvm(otro),
        }
    }

    pub fn glue(&mut self, clase: char, t: &Tipo) -> String {
        let clave = (clase, t.clone());
        if let Some(n) = self.glue.get(&clave) {
            return n.clone();
        }
        let nombre = format!("@\"hez.{clase}.{}\"", escapar(&self.d.nombre(t)));
        self.glue.insert(clave, nombre.clone());
        self.cola_glue.push((clase, t.clone(), nombre.clone()));
        nombre
    }

    /// Puntero a la función de liberación de elementos (o `null` si el tipo es trivial).
    pub fn glue_ptr(&mut self, clase: char, t: &Tipo) -> String {
        if self.d.trivial(t) && matches!(clase, 'R' | 'S') {
            return "null".into();
        }
        self.glue(clase, t)
    }

    fn funcion_principal(&mut self) -> String {
        let mut e = Emisor::default();
        let idioma = idiomas::indice(&self.opciones.idioma);
        e.linea(format!("call void @hez_iniciar(i32 %argc, ptr %argv, i32 {idioma})"));
        if self.opciones.aislado {
            e.linea("call void @hez_aislar()");
        }
        if self.opciones.perfil {
            let n = e.valor("load i32, ptr @hez.perfil.cantidad");
            e.linea(format!("call void @hez_perfil_iniciar(ptr @hez.perfil.nombres, i32 {n}, i32 {idioma})"));
        }
        if self.opciones.pruebas {
            let mut total = 0;
            let mut contador = String::from("0");
            for (i, id) in self.p.pruebas.clone().into_iter().enumerate() {
                let nombre_prueba = self.p.funcion(id).prueba.clone().unwrap_or_default();
                if !self.opciones.nombre_pruebas.is_empty()
                    && !self.opciones.nombre_pruebas.iter().any(|f| nombre_prueba.contains(f.as_str()))
                {
                    continue;
                }
                total += 1;
                let modulo = self.p.funcion(id).modulo.clone();
                let f = self.instancia(id, &[]);
                let n = self.cadena_c(&format!("{modulo}: {nombre_prueba}"));
                let r = e.valor(format!("call i32 @hez_ejecutar_prueba(ptr {f}, ptr {n})"));
                let s = e.valor(format!("add i32 {contador}, {r}"));
                contador = s;
                let _ = i;
            }
            e.linea(format!("call void @hez_resumen_pruebas(i32 {contador}, i32 {total})"));
            let fallos = e.valor(format!("icmp ne i32 {contador}, {total}"));
            let codigo = e.valor(format!("zext i1 {fallos} to i32"));
            e.linea("call void @hez_terminar()");
            e.terminar(format!("ret i32 {codigo}"));
            return e.ensamblar("define i32 @main(i32 %argc, ptr %argv)");
        }
        let Some(principal) = self.p.principal else {
            e.linea("call void @hez_terminar()");
            e.terminar("ret i32 0");
            return e.ensamblar("define i32 @main(i32 %argc, ptr %argv)");
        };
        let f = self.instancia(principal, &[]);
        let retorno = self.p.funcion(principal).retorno.clone();
        match &retorno {
            Tipo::Entero(ent) => {
                let ty = format!("i{}", ent.bits());
                let r = e.valor(format!("call {ty} {f}()"));
                let c = if ent.bits() == 32 {
                    r
                } else if ent.bits() > 32 {
                    e.valor(format!("trunc {ty} {r} to i32"))
                } else {
                    e.valor(format!("sext {ty} {r} to i32"))
                };
                e.linea("call void @hez_terminar()");
                e.terminar(format!("ret i32 {c}"));
            }
            _ => {
                e.linea(format!("call void {f}()"));
                e.linea("call void @hez_terminar()");
                e.terminar("ret i32 0");
            }
        }
        e.ensamblar("define i32 @main(i32 %argc, ptr %argv)")
    }
}

pub fn bytes_llvm(bytes: &[u8]) -> String {
    let mut s = String::new();
    for &b in bytes {
        if b.is_ascii_graphic() && b != b'"' && b != b'\\' || b == b' ' {
            s.push(b as char);
        } else {
            let _ = write!(s, "\\{b:02X}");
        }
    }
    s
}
