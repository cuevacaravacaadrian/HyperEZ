//! Metadatos de depuración DWARF: unidad de compilación, archivos, funciones, ubicaciones y variables.

use crate::disposicion::Disposicion;
use fuente::{Fuentes, IdArchivo, Tramo};
use semantica::ir::FormaTipo;
use semantica::tipos::Tipo;
use std::collections::HashMap;
use std::fmt::Write;
use std::path::Path;

const PRIMER_ID: u32 = 100;

pub(crate) struct Depuracion {
    nodos: Vec<String>,
    siguiente: u32,
    unidad: Option<u32>,
    subrutina: Option<u32>,
    archivos: HashMap<IdArchivo, u32>,
    tipos: HashMap<Tipo, u32>,
    ubicaciones: HashMap<(u32, u32, u32), u32>,
}

impl Depuracion {
    pub fn nueva() -> Self {
        Depuracion {
            nodos: Vec::new(),
            siguiente: PRIMER_ID,
            unidad: None,
            subrutina: None,
            archivos: HashMap::new(),
            tipos: HashMap::new(),
            ubicaciones: HashMap::new(),
        }
    }

    fn nodo(&mut self, contenido: String) -> u32 {
        let id = self.siguiente;
        self.siguiente += 1;
        self.nodos.push(format!("!{id} = {contenido}"));
        id
    }

    fn archivo(&mut self, fuentes: &Fuentes, id: IdArchivo) -> u32 {
        if let Some(n) = self.archivos.get(&id) {
            return *n;
        }
        let ruta = &fuentes.archivo(id).ruta;
        let nombre = ruta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let carpeta = ruta.parent().map(Path::to_path_buf).unwrap_or_default();
        let n = self.nodo(format!(
            "!DIFile(filename: \"{}\", directory: \"{}\")",
            escapar(&nombre),
            escapar(&carpeta.to_string_lossy())
        ));
        self.archivos.insert(id, n);
        if self.unidad.is_none() {
            let u = self.nodo(format!(
                "distinct !DICompileUnit(language: DW_LANG_C99, file: !{n}, producer: \"hez {}\", isOptimized: false, runtimeVersion: 0, emissionKind: FullDebug)",
                env!("CARGO_PKG_VERSION")
            ));
            self.unidad = Some(u);
        }
        n
    }

    /// Crea el subprograma de una función definida en `tramo` y devuelve su identificador.
    pub fn subprograma(&mut self, fuentes: &Fuentes, nombre: &str, tramo: Tramo) -> u32 {
        let archivo = self.archivo(fuentes, tramo.archivo);
        let (linea, _) = fuentes.archivo(tramo.archivo).linea_columna(tramo.inicio);
        let subrutina = match self.subrutina {
            Some(s) => s,
            None => {
                let s = self.nodo("!DISubroutineType(types: !{})".into());
                self.subrutina = Some(s);
                s
            }
        };
        let unidad = self.unidad.unwrap_or_default();
        self.nodo(format!(
            "distinct !DISubprogram(name: \"{}\", scope: !{archivo}, file: !{archivo}, line: {linea}, type: !{subrutina}, scopeLine: {linea}, spFlags: DISPFlagDefinition, unit: !{unidad})",
            escapar(nombre)
        ))
    }

    /// Ubicación de `tramo` dentro del subprograma `alcance`.
    pub fn ubicacion(&mut self, fuentes: &Fuentes, alcance: u32, tramo: Tramo) -> u32 {
        let (linea, columna) = fuentes.archivo(tramo.archivo).linea_columna(tramo.inicio);
        let clave = (alcance, linea, columna);
        if let Some(n) = self.ubicaciones.get(&clave) {
            return *n;
        }
        let n = self.nodo(format!("!DILocation(line: {linea}, column: {columna}, scope: !{alcance})"));
        self.ubicaciones.insert(clave, n);
        n
    }

    fn reservar(&mut self) -> u32 {
        let id = self.siguiente;
        self.siguiente += 1;
        id
    }

    fn definir(&mut self, id: u32, contenido: String) {
        self.nodos.push(format!("!{id} = {contenido}"));
    }

    fn basico(&mut self, nombre: &str, bits: u64, codificacion: &str) -> u32 {
        self.nodo(format!("!DIBasicType(name: \"{}\", size: {bits}, encoding: {codificacion})", escapar(nombre)))
    }

    fn puntero(&mut self, base: u32) -> u32 {
        self.nodo(format!("!DIDerivedType(tag: DW_TAG_pointer_type, baseType: !{base}, size: 64)"))
    }

    fn estructura(&mut self, d: &mut Disposicion, nombre: &str, campos: &[(String, Tipo)]) -> String {
        let mut miembros = Vec::new();
        let mut desplazamiento = 0u64;
        let mut alineacion = 1u64;
        for (n, t) in campos {
            let (tam, alin) = d.tamano(t);
            desplazamiento = desplazamiento.div_ceil(alin) * alin;
            let base = self.tipo(d, t);
            miembros.push(self.nodo(format!(
                "!DIDerivedType(tag: DW_TAG_member, name: \"{}\", baseType: !{base}, size: {}, offset: {})",
                escapar(n),
                tam * 8,
                desplazamiento * 8
            )));
            desplazamiento += tam;
            alineacion = alineacion.max(alin);
        }
        let total = desplazamiento.div_ceil(alineacion) * alineacion;
        self.compuesta(nombre, total, &miembros)
    }

    fn compuesta(&self, nombre: &str, bytes: u64, miembros: &[u32]) -> String {
        let elementos: Vec<String> = miembros.iter().map(|m| format!("!{m}")).collect();
        format!(
            "!DICompositeType(tag: DW_TAG_structure_type, name: \"{}\", size: {}, elements: !{{{}}})",
            escapar(nombre),
            bytes * 8,
            elementos.join(", ")
        )
    }

    fn miembro(&mut self, nombre: &str, base: u32, bits: u64, bytes_desde: u64) -> u32 {
        self.nodo(format!(
            "!DIDerivedType(tag: DW_TAG_member, name: \"{nombre}\", baseType: !{base}, size: {bits}, offset: {})",
            bytes_desde * 8
        ))
    }

    /// Tipo de depuración de `t`, con sus campos cuando se conocen.
    pub fn tipo(&mut self, d: &mut Disposicion, t: &Tipo) -> u32 {
        if let Some(n) = self.tipos.get(t) {
            return *n;
        }
        let id = self.reservar();
        self.tipos.insert(t.clone(), id);
        let nombre = d.nombre(t);
        let entero = Tipo::Entero(semantica::tipos::Entero::I64);
        let contenido = match t {
            Tipo::Entero(e) => {
                let codificacion = if e.con_signo() { "DW_ATE_signed" } else { "DW_ATE_unsigned" };
                format!("!DIBasicType(name: \"{}\", size: {}, encoding: {codificacion})", e.nombre(), e.bits())
            }
            Tipo::Decimal(b) => format!("!DIBasicType(name: \"F{b}\", size: {b}, encoding: DW_ATE_float)"),
            Tipo::Logico => "!DIBasicType(name: \"Bool\", size: 8, encoding: DW_ATE_boolean)".into(),
            Tipo::Caracter => "!DIBasicType(name: \"Char\", size: 32, encoding: DW_ATE_UTF)".into(),
            Tipo::Texto => {
                let i = self.tipo(d, &entero);
                let byte = self.basico("byte", 8, "DW_ATE_unsigned_char");
                let rc = self.miembro("rc", i, 64, 0);
                let largo = self.miembro("len", i, 64, 8);
                let datos = self.miembro("data", byte, 8, 16);
                let cuerpo = self.compuesta("HezText", 16, &[rc, largo, datos]);
                let s = self.nodo(cuerpo);
                let ptr = self.puntero(s);
                format!("!DIDerivedType(tag: DW_TAG_typedef, name: \"Text\", baseType: !{ptr})")
            }
            Tipo::Lista(x) => {
                let i = self.tipo(d, &entero);
                let elemento = self.tipo(d, x);
                let ptr_elemento = self.puntero(elemento);
                let rc = self.miembro("rc", i, 64, 0);
                let largo = self.miembro("len", i, 64, 8);
                let capacidad = self.miembro("capacity", i, 64, 16);
                let datos = self.miembro("data", ptr_elemento, 64, 48);
                let cuerpo = self.compuesta("HezList", 56, &[rc, largo, capacidad, datos]);
                let s = self.nodo(cuerpo);
                let ptr = self.puntero(s);
                format!("!DIDerivedType(tag: DW_TAG_typedef, name: \"{}\", baseType: !{ptr})", escapar(&nombre))
            }
            Tipo::Opcional(x) => {
                self.estructura(d, &nombre, &[("some".into(), Tipo::Logico), ("value".into(), (**x).clone())])
            }
            Tipo::Resultado(a, b) => self.estructura(
                d,
                &nombre,
                &[("ok".into(), Tipo::Logico), ("value".into(), (**a).clone()), ("error".into(), (**b).clone())],
            ),
            Tipo::Tupla(v) => {
                let campos: Vec<(String, Tipo)> =
                    v.iter().enumerate().map(|(i, t)| (i.to_string(), t.clone())).collect();
                self.estructura(d, &nombre, &campos)
            }
            Tipo::Definido(tid, args) if !d.es_caja(t) => match d.programa.tipo(*tid).forma.clone() {
                FormaTipo::Registro(_) => {
                    let campos = d.programa.campos_de(*tid, args);
                    self.estructura(d, &nombre, &campos)
                }
                FormaTipo::Eleccion(variantes) => {
                    let enumeradores: Vec<String> = variantes
                        .iter()
                        .enumerate()
                        .map(|(i, v)| {
                            let n = self.nodo(format!("!DIEnumerator(name: \"{}\", value: {i})", escapar(&v.nombre)));
                            format!("!{n}")
                        })
                        .collect();
                    let enumeracion = self.nodo(format!(
                        "!DICompositeType(tag: DW_TAG_enumeration_type, name: \"{}.variant\", size: 32, elements: !{{{}}})",
                        escapar(&nombre),
                        enumeradores.join(", ")
                    ));
                    let (bytes, _) = d.tamano(t);
                    let variante = self.miembro("variant", enumeracion, 32, 0);
                    self.compuesta(&nombre, bytes, &[variante])
                }
            },
            _ => {
                let (bytes, _) = d.tamano(t);
                format!(
                    "!DIBasicType(name: \"{}\", size: {}, encoding: DW_ATE_address)",
                    escapar(&nombre),
                    bytes.max(1) * 8
                )
            }
        };
        self.definir(id, contenido);
        id
    }

    /// Variable local o parámetro (`argumento` empieza en 1) visible en `alcance`.
    pub fn variable(
        &mut self,
        fuentes: &Fuentes,
        alcance: u32,
        nombre: &str,
        tramo: Tramo,
        tipo: u32,
        argumento: Option<usize>,
    ) -> u32 {
        let archivo = self.archivo(fuentes, tramo.archivo);
        let (linea, _) = fuentes.archivo(tramo.archivo).linea_columna(tramo.inicio);
        let arg = argumento.map(|a| format!("arg: {a}, ")).unwrap_or_default();
        self.nodo(format!(
            "!DILocalVariable(name: \"{}\", {arg}scope: !{alcance}, file: !{archivo}, line: {linea}, type: !{tipo})",
            escapar(nombre)
        ))
    }

    /// Metadatos del módulo; vacío si no se generó nada.
    pub fn terminar(&self, ir: &mut String) {
        let Some(unidad) = self.unidad else { return };
        let _ = writeln!(ir, "!llvm.dbg.cu = !{{!{unidad}}}");
        let _ = writeln!(ir, "!llvm.module.flags = !{{!{}, !{}}}", self.siguiente, self.siguiente + 1);
        for n in &self.nodos {
            let _ = writeln!(ir, "{n}");
        }
        let _ = writeln!(ir, "!{} = !{{i32 2, !\"Debug Info Version\", i32 3}}", self.siguiente);
        let _ = writeln!(ir, "!{} = !{{i32 7, !\"Dwarf Version\", i32 4}}", self.siguiente + 1);
    }
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\5C").replace('"', "\\22")
}
