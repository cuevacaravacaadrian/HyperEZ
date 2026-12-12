use crate::funcion::{GenFuncion, Valor};
use semantica::ir::{Argumento, Nativa};
use semantica::tipos::Tipo;

impl GenFuncion<'_, '_> {
    fn valores(&mut self, argumentos: &[Argumento]) -> Vec<Valor> {
        argumentos.iter().map(|a| self.expr(&a.valor)).collect()
    }

    fn lugar_de(&mut self, a: &Argumento) -> (String, Tipo) {
        match &a.mutable {
            Some(l) => self.lugar_ptr(l, true),
            None => ("null".into(), Tipo::Error),
        }
    }

    fn temporal(&mut self, v: &Valor) -> String {
        let ty = self.llvm(&v.tipo);
        let slot = self.e.reservar(&ty);
        self.e.linea(format!("store {ty} {}, ptr {slot}", v.op));
        slot
    }

    pub fn nativa(&mut self, n: Nativa, argumentos: &[Argumento], tipo: &Tipo, tramo: fuente::Tramo) -> Valor {
        let propio = |op: String| Valor { op, tipo: tipo.clone(), propio: true };
        let prestado = |op: String| Valor { op, tipo: tipo.clone(), propio: false };
        match n {
            Nativa::Escribir | Nativa::EscribirSinSalto => {
                let salto = i32::from(n == Nativa::Escribir);
                if argumentos.is_empty() {
                    let vacio = self.g.texto("");
                    self.e.linea(format!("call void @hez_escribir(ptr {vacio}, i32 {salto})"));
                    return self.unidad();
                }
                let total = argumentos.len();
                for (i, a) in argumentos.iter().enumerate() {
                    if i > 0 {
                        let espacio = self.g.texto(" ");
                        self.e.linea(format!("call void @hez_escribir(ptr {espacio}, i32 0)"));
                    }
                    let x = self.expr(&a.valor);
                    let ultimo = if i + 1 == total { salto } else { 0 };
                    self.e.linea(format!("call void @hez_escribir(ptr {}, i32 {ultimo})", x.op));
                    self.soltar(&x);
                }
                self.unidad()
            }
            Nativa::Afirmar => {
                let v = self.valores(argumentos);
                let mal = self.e.etiqueta("afirmacion_falla");
                let bien = self.e.etiqueta("afirmacion_bien");
                self.e.bifurcar(&v[0].op, &bien, &mal);
                self.e.bloque(&mal);
                let mensaje = v.get(1).map(|m| m.op.clone()).unwrap_or_else(|| "null".into());
                let u = self.g.ubicacion(tramo);
                self.e.linea(format!("call void @hez_afirmacion(ptr {mensaje}, ptr {u})"));
                self.e.terminar("unreachable");
                self.e.bloque(&bien);
                for x in &v {
                    self.soltar(x);
                }
                self.unidad()
            }
            Nativa::Detener => {
                let v = self.valores(argumentos);
                let u = self.g.ubicacion(tramo);
                self.e.linea(format!("call void @hez_detener(ptr {}, ptr {u})", v[0].op));
                self.e.terminar("unreachable");
                prestado("undef".into())
            }
            Nativa::Largo => {
                let v = self.valores(argumentos);
                let r = self.e.valor(format!("call i64 @hez_lista_largo(ptr {})", v[0].op));
                self.soltar(&v[0]);
                prestado(r)
            }
            Nativa::Agregar | Nativa::Insertar => {
                let (ptr, lista) = self.lugar_de(&argumentos[0]);
                let Tipo::Lista(elemento) = lista else { return self.unidad() };
                let indice = if n == Nativa::Insertar { Some(self.expr(&argumentos[1].valor)) } else { None };
                let x = self.expr(&argumentos[argumentos.len() - 1].valor);
                let x = self.propio(x);
                let tmp = self.temporal(&x);
                let (tam, _) = self.g.d.tamano(&elemento);
                let ret = self.g.glue_ptr('R', &elemento);
                let sol = self.g.glue_ptr('S', &elemento);
                match indice {
                    Some(i) => {
                        let u = self.g.ubicacion(tramo);
                        self.e.linea(format!(
                            "call void @hez_lista_insertar(ptr {ptr}, i64 {}, ptr {tmp}, i64 {tam}, ptr {ret}, ptr {sol}, ptr {u})",
                            i.op
                        ));
                    }
                    None => self.e.linea(format!(
                        "call void @hez_lista_agregar(ptr {ptr}, ptr {tmp}, i64 {tam}, ptr {ret}, ptr {sol})"
                    )),
                }
                self.unidad()
            }
            Nativa::Quitar => {
                let (ptr, lista) = self.lugar_de(&argumentos[0]);
                let Tipo::Lista(elemento) = lista else { return self.unidad() };
                let ety = self.llvm(&elemento);
                let salida = self.e.reservar(&ety);
                self.e.linea(format!("store {ety} zeroinitializer, ptr {salida}"));
                let ok = self.e.valor(format!("call i32 @hez_lista_quitar(ptr {ptr}, ptr {salida})"));
                let b = self.e.valor(format!("icmp ne i32 {ok}, 0"));
                let x = self.e.valor(format!("load {ety}, ptr {salida}"));
                let ty = self.llvm(tipo);
                let a = self.e.valor(format!("insertvalue {ty} zeroinitializer, i1 {b}, 0"));
                let r = self.e.valor(format!("insertvalue {ty} {a}, {ety} {x}, 1"));
                propio(r)
            }
            Nativa::Eliminar => {
                let (ptr, lista) = self.lugar_de(&argumentos[0]);
                let Tipo::Lista(elemento) = lista else { return self.unidad() };
                let i = self.expr(&argumentos[1].valor);
                let ety = self.llvm(&elemento);
                let salida = self.e.reservar(&ety);
                let u = self.g.ubicacion(tramo);
                self.e.linea(format!("call void @hez_lista_eliminar(ptr {ptr}, i64 {}, ptr {salida}, ptr {u})", i.op));
                let x = self.e.valor(format!("load {ety}, ptr {salida}"));
                propio(x)
            }
            Nativa::Vaciar => {
                let (ptr, _) = self.lugar_de(&argumentos[0]);
                self.e.linea(format!("call void @hez_lista_vaciar(ptr {ptr})"));
                self.unidad()
            }
            Nativa::ListaConCapacidad => {
                let v = self.valores(argumentos);
                let Tipo::Lista(elemento) = tipo.clone() else { return prestado("null".into()) };
                let (tam, _) = self.g.d.tamano(&elemento);
                let ret = self.g.glue_ptr('R', &elemento);
                let sol = self.g.glue_ptr('S', &elemento);
                let r = self.e.valor(format!(
                    "call ptr @hez_lista_con_capacidad(i64 {}, i64 {tam}, ptr {ret}, ptr {sol})",
                    v[0].op
                ));
                propio(r)
            }
            Nativa::TextoLargo
            | Nativa::TextoBytes
            | Nativa::TextoCaracteres
            | Nativa::TextoDesdeBytes
            | Nativa::PunteroDeTexto
            | Nativa::PunteroDeLista => {
                let v = self.valores(argumentos);
                let (funcion, ret, es_propio) = match n {
                    Nativa::TextoLargo => ("hez_texto_largo", "i64", false),
                    Nativa::TextoBytes => ("hez_texto_bytes", "ptr", true),
                    Nativa::TextoCaracteres => ("hez_texto_caracteres", "ptr", true),
                    Nativa::TextoDesdeBytes => ("hez_texto_desde_bytes", "ptr", true),
                    Nativa::PunteroDeTexto => ("hez_texto_datos", "ptr", false),
                    _ => ("hez_lista_datos", "ptr", false),
                };
                let r = self.e.valor(format!("call {ret} @{funcion}(ptr {})", v[0].op));
                self.soltar(&v[0]);
                Valor { op: r, tipo: tipo.clone(), propio: es_propio }
            }
            Nativa::TextoByte => {
                let v = self.valores(argumentos);
                let u = self.g.ubicacion(tramo);
                let r = self.e.valor(format!("call i8 @hez_texto_byte(ptr {}, i64 {}, ptr {u})", v[0].op, v[1].op));
                self.soltar(&v[0]);
                prestado(r)
            }
            Nativa::TextoSubtexto => {
                let v = self.valores(argumentos);
                let u = self.g.ubicacion(tramo);
                let r = self.e.valor(format!(
                    "call ptr @hez_texto_subtexto(ptr {}, i64 {}, i64 {}, ptr {u})",
                    v[0].op, v[1].op, v[2].op
                ));
                self.soltar(&v[0]);
                propio(r)
            }
            Nativa::Hash => {
                let v = self.valores(argumentos);
                let t = v[0].tipo.clone();
                let r = crate::glue::hash(self.g, &mut self.e, &v[0].op, &t);
                self.soltar(&v[0]);
                prestado(r)
            }
            Nativa::Depurar => {
                let v = self.valores(argumentos);
                let ty = self.llvm(&v[0].tipo);
                let f = self.g.glue('q', &v[0].tipo);
                let r = self.e.valor(format!("call ptr {f}({ty} {})", v[0].op));
                self.soltar(&v[0]);
                propio(r)
            }
            Nativa::SumaEnvolvente | Nativa::RestaEnvolvente | Nativa::ProductoEnvolvente => {
                let v = self.valores(argumentos);
                let ty = self.llvm(&v[0].tipo);
                let op = match n {
                    Nativa::SumaEnvolvente => "add",
                    Nativa::RestaEnvolvente => "sub",
                    _ => "mul",
                };
                let r = self.e.valor(format!("{op} {ty} {}, {}", v[0].op, v[1].op));
                prestado(r)
            }
            Nativa::ATexto => {
                let v = self.valores(argumentos);
                let r = self.a_texto(&v[0]);
                self.soltar(&v[0]);
                r
            }
            Nativa::TextoComparar => {
                let v = self.valores(argumentos);
                let r = self.e.valor(format!("call i32 @hez_texto_comparar(ptr {}, ptr {})", v[0].op, v[1].op));
                let x = self.e.valor(format!("sext i32 {r} to i64"));
                self.soltar(&v[0]);
                self.soltar(&v[1]);
                prestado(x)
            }
            Nativa::TextoDesdeCaracter => {
                let v = self.valores(argumentos);
                let r = self.e.valor(format!("call ptr @hez_caracter_a_texto(i32 {})", v[0].op));
                propio(r)
            }
            Nativa::TextoAEntero | Nativa::TextoADecimal => {
                let v = self.valores(argumentos);
                let (ety, funcion) = if n == Nativa::TextoAEntero {
                    ("i64", "hez_texto_a_entero")
                } else {
                    ("double", "hez_texto_a_decimal")
                };
                let salida = self.e.reservar(ety);
                self.e.linea(format!("store {ety} zeroinitializer, ptr {salida}"));
                let ok = self.e.valor(format!("call i32 @{funcion}(ptr {}, ptr {salida})", v[0].op));
                let b = self.e.valor(format!("icmp ne i32 {ok}, 0"));
                let x = self.e.valor(format!("load {ety}, ptr {salida}"));
                let ty = self.llvm(tipo);
                let a = self.e.valor(format!("insertvalue {ty} zeroinitializer, i1 {b}, 0"));
                let r = self.e.valor(format!("insertvalue {ty} {a}, {ety} {x}, 1"));
                self.soltar(&v[0]);
                prestado(r)
            }
            Nativa::Leer => {
                let salida = self.e.reservar("ptr");
                self.e.linea(format!("store ptr null, ptr {salida}"));
                let ok = self.e.valor(format!("call i32 @hez_leer_linea(ptr {salida})"));
                let b = self.e.valor(format!("icmp ne i32 {ok}, 0"));
                let x = self.e.valor(format!("load ptr, ptr {salida}"));
                let a = self.e.valor(format!("insertvalue {{ i1, ptr }} zeroinitializer, i1 {b}, 0"));
                let r = self.e.valor(format!("insertvalue {{ i1, ptr }} {a}, ptr {x}, 1"));
                propio(r)
            }
            Nativa::Argumentos => {
                let r = self.e.valor("call ptr @hez_argumentos()");
                propio(r)
            }
            Nativa::Salir => {
                let v = self.valores(argumentos);
                self.e.linea(format!("call void @hez_salir(i32 {})", v[0].op));
                self.e.terminar("unreachable");
                prestado("undef".into())
            }
            Nativa::Reloj => {
                let r = self.e.valor("call i64 @hez_reloj_ns()");
                prestado(r)
            }
            Nativa::TamanoDe => {
                let t = self.c(&argumentos[0].valor.tipo);
                let (tam, _) = self.g.d.tamano(&t);
                prestado(tam.to_string())
            }
            Nativa::PunteroNulo => prestado("null".into()),
            Nativa::Reservar => {
                let v = self.valores(argumentos);
                let Tipo::Puntero(t) = tipo.clone() else { return prestado("null".into()) };
                let (tam, _) = self.g.d.tamano(&t);
                let bytes = self.e.valor(format!("mul i64 {}, {}", v[0].op, tam.max(1)));
                let r = self.e.valor(format!("call ptr @hez_reservar_cero(i64 {bytes})"));
                prestado(r)
            }
            Nativa::Liberar => {
                let v = self.valores(argumentos);
                self.e.linea(format!("call void @hez_liberar_memoria(ptr {})", v[0].op));
                self.unidad()
            }
            Nativa::PunteroDesplazar => {
                let v = self.valores(argumentos);
                let Tipo::Puntero(t) = tipo.clone() else { return prestado("null".into()) };
                let ty = self.llvm(&t);
                let r = self.e.valor(format!("getelementptr {ty}, ptr {}, i64 {}", v[0].op, v[1].op));
                prestado(r)
            }
            Nativa::PunteroLeer => {
                let v = self.valores(argumentos);
                let ty = self.llvm(tipo);
                let r = self.e.valor(format!("load {ty}, ptr {}", v[0].op));
                prestado(r)
            }
            Nativa::PunteroEscribir => {
                let v = self.valores(argumentos);
                let ty = self.llvm(&v[1].tipo);
                self.e.linea(format!("store {ty} {}, ptr {}", v[1].op, v[0].op));
                self.unidad()
            }
            Nativa::PunteroEsNulo => {
                let v = self.valores(argumentos);
                let r = self.e.valor(format!("icmp eq ptr {}, null", v[0].op));
                prestado(r)
            }
            Nativa::PunteroAEntero => {
                let v = self.valores(argumentos);
                let r = self.e.valor(format!("ptrtoint ptr {} to i64", v[0].op));
                prestado(r)
            }
            Nativa::DecimalATexto | Nativa::EnteroATexto => {
                let v = self.valores(argumentos);
                let t = self.a_texto(&v[0]);
                self.soltar(&v[0]);
                t
            }
        }
    }
}
