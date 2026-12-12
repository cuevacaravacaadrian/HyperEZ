//! Árbol sintáctico y analizador sintáctico de HyperEZ.

mod arbol;
mod expresiones;
mod instrucciones;
mod tipos;

pub use arbol::*;

use fuente::{Diagnostico, IdArchivo, Plantillas, Tramo};
use idiomas::{Idioma, Palabra};
use lexico::{Clase, Lexico, Token};

/// Resultado del análisis de un archivo completo.
#[derive(Debug)]
pub struct Analisis {
    pub modulo: Modulo,
    pub idioma: &'static Idioma,
    pub diagnosticos: Vec<Diagnostico>,
    pub lexico: Lexico,
}

/// Analiza un archivo: detecta su idioma, lo divide en tokens y construye el árbol.
pub fn analizar_archivo(texto: &str, archivo: IdArchivo, idioma_por_defecto: &'static Idioma) -> Analisis {
    let mut diagnosticos = Vec::new();
    let (idioma, inicio) = match idiomas::directiva(texto) {
        Some((codigo, pos)) => {
            let fin = pos + 1 + codigo.len();
            match idiomas::incluido(codigo) {
                Some(i) => (i, fin),
                None => {
                    diagnosticos
                        .push(Diagnostico::error("E0106", Tramo::nuevo(archivo, pos as u32, fin as u32)).con(codigo));
                    (idioma_por_defecto, fin)
                }
            }
        }
        None => (idioma_por_defecto, 0),
    };
    let lexico = lexico::analizar(texto, archivo, idioma, inicio);
    diagnosticos.extend(lexico.diagnosticos.iter().cloned());
    let mut p = Analizador::nuevo(&lexico.tokens, &lexico.documentacion, idioma);
    p.texto = texto;
    let modulo = p.modulo();
    diagnosticos.extend(p.diagnosticos);
    Analisis { modulo, idioma, diagnosticos, lexico }
}

pub(crate) struct Analizador<'a> {
    tokens: &'a [Token],
    documentacion: &'a [(Tramo, String)],
    texto: &'a str,
    pos: usize,
    idioma: &'a Idioma,
    pub(crate) diagnosticos: Vec<Diagnostico>,
}

pub(crate) struct Fallo;

pub(crate) type R<T> = Result<T, Fallo>;

impl<'a> Analizador<'a> {
    fn nuevo(tokens: &'a [Token], documentacion: &'a [(Tramo, String)], idioma: &'a Idioma) -> Self {
        Analizador { tokens, documentacion, texto: "", pos: 0, idioma, diagnosticos: Vec::new() }
    }

    pub(crate) fn actual(&self) -> &Clase {
        &self.tokens[self.pos].clase
    }

    pub(crate) fn mirar(&self, n: usize) -> &Clase {
        let i = (self.pos + n).min(self.tokens.len() - 1);
        &self.tokens[i].clase
    }

    pub(crate) fn tramo_actual(&self) -> Tramo {
        self.tokens[self.pos].tramo
    }

    pub(crate) fn tramo_anterior(&self) -> Tramo {
        if self.pos == 0 { self.tokens[0].tramo } else { self.tokens[self.pos - 1].tramo }
    }

    pub(crate) fn desde(&self, inicio: Tramo) -> Tramo {
        inicio.unir(self.tramo_anterior())
    }

    pub(crate) fn avanzar(&mut self) -> Token {
        let t = self.tokens[self.pos].clone();
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        t
    }

    pub(crate) fn es(&self, clase: &Clase) -> bool {
        self.actual() == clase
    }

    pub(crate) fn es_palabra(&self, p: Palabra) -> bool {
        matches!(self.actual(), Clase::Palabra(q) if *q == p)
    }

    pub(crate) fn tomar(&mut self, clase: &Clase) -> bool {
        if self.es(clase) {
            self.avanzar();
            true
        } else {
            false
        }
    }

    pub(crate) fn tomar_palabra(&mut self, p: Palabra) -> bool {
        if self.es_palabra(p) {
            self.avanzar();
            true
        } else {
            false
        }
    }

    pub(crate) fn describir_actual(&self) -> String {
        self.actual().describir(self.idioma)
    }

    pub(crate) fn error_esperado(&mut self, esperado: &str) -> Fallo {
        let encontrado = self.describir_actual();
        let d = Diagnostico::error("E0201", self.tramo_actual()).con(esperado).con(encontrado);
        self.diagnosticos.push(d);
        Fallo
    }

    pub(crate) fn error_en(&mut self, codigo: &'static str, tramo: Tramo, argumentos: &[String]) {
        let mut d = Diagnostico::error(codigo, tramo);
        for a in argumentos {
            d = d.con(a.clone());
        }
        self.diagnosticos.push(d);
    }

    pub(crate) fn esperar(&mut self, clase: Clase) -> R<Tramo> {
        if self.es(&clase) {
            Ok(self.avanzar().tramo)
        } else {
            Err(self.error_esperado(&format!("`{}`", clase.simbolo())))
        }
    }

    pub(crate) fn palabra_texto(&self, clave: &str) -> String {
        self.idioma.palabra(clave).to_string()
    }

    pub(crate) fn nombre(&mut self) -> R<Nombre> {
        if let Clase::Identificador(texto) = self.actual() {
            let texto = texto.clone();
            let tramo = self.avanzar().tramo;
            Ok(Nombre { texto, tramo })
        } else {
            let esperado = self.palabra_texto("un_nombre");
            Err(self.error_esperado(&esperado))
        }
    }

    /// Indica si el símbolo actual empieza en la columna 0 y tiene forma de declaración de
    /// nivel superior. Sirve para cerrar un bloque al que le falta `}`.
    pub(crate) fn parece_elemento(&self) -> bool {
        let i = self.tramo_actual().inicio as usize;
        if self.texto.is_empty() || (i > 0 && self.texto.as_bytes().get(i - 1) != Some(&b'\n')) {
            return false;
        }
        let mayuscula = match self.actual() {
            Clase::Palabra(Palabra::Pub | Palabra::Use | Palabra::Extern | Palabra::Test) => return true,
            Clase::Identificador(n) => n.chars().next().is_some_and(char::is_uppercase),
            _ => return false,
        };
        let mut profundidad = 0i32;
        for n in 1.. {
            match self.mirar(n) {
                Clase::NuevaLinea | Clase::Fin => return false,
                Clase::AbreParentesis | Clase::AbreCorchete => profundidad += 1,
                Clase::CierraParentesis | Clase::CierraCorchete => profundidad -= 1,
                Clase::Flecha if profundidad == 0 => return true,
                Clase::AbreLlave | Clase::Igual if profundidad == 0 => {
                    return matches!(self.mirar(n - 1), Clase::CierraParentesis)
                        || (n == 1 && mayuscula && matches!(self.mirar(n), Clase::AbreLlave));
                }
                _ => {}
            }
        }
        false
    }

    pub(crate) fn saltar_lineas(&mut self) {
        while matches!(self.actual(), Clase::NuevaLinea | Clase::PuntoYComa) {
            self.avanzar();
        }
    }

    fn documentacion_antes(&self, tramo: Tramo) -> Option<String> {
        let mut lineas: Vec<&str> = Vec::new();
        let mut limite = tramo.inicio;
        for (t, texto) in self.documentacion.iter().rev() {
            if t.fin > limite {
                continue;
            }
            if !self.contiguo(t.fin, limite) {
                break;
            }
            lineas.push(texto);
            limite = t.inicio;
        }
        if lineas.is_empty() {
            return None;
        }
        lineas.reverse();
        Some(lineas.join("\n"))
    }

    fn contiguo(&self, desde: u32, hasta: u32) -> bool {
        match self.texto.get(desde as usize..hasta as usize) {
            Some(hueco) => hueco.chars().all(char::is_whitespace) && hueco.matches('\n').count() <= 1,
            None => hasta - desde <= 64,
        }
    }

    fn recuperar_elemento(&mut self) {
        let mut profundidad = 0i32;
        loop {
            match self.actual() {
                Clase::Fin => return,
                Clase::AbreLlave | Clase::AbreParentesis | Clase::AbreCorchete => profundidad += 1,
                Clase::CierraLlave | Clase::CierraParentesis | Clase::CierraCorchete => profundidad -= 1,
                Clase::NuevaLinea if profundidad <= 0 => {
                    self.avanzar();
                    return;
                }
                _ => {}
            }
            self.avanzar();
        }
    }

    fn modulo(&mut self) -> Modulo {
        let mut elementos = Vec::new();
        loop {
            self.saltar_lineas();
            if self.es(&Clase::Fin) {
                break;
            }
            if self.es(&Clase::CierraLlave) {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0203", t, &[d]);
                self.avanzar();
                continue;
            }
            match self.elemento() {
                Ok(e) => elementos.push(e),
                Err(Fallo) => self.recuperar_elemento(),
            }
        }
        Modulo { elementos }
    }

    fn atributos(&mut self) -> R<Vec<Atributo>> {
        let mut atributos = Vec::new();
        while self.tomar(&Clase::Arroba) {
            let nombre = self.nombre()?;
            let mut argumentos = Vec::new();
            if self.tomar(&Clase::AbreParentesis) {
                while !self.es(&Clase::CierraParentesis) {
                    argumentos.push(self.expresion()?);
                    if !self.tomar(&Clase::Coma) {
                        break;
                    }
                }
                self.esperar(Clase::CierraParentesis)?;
            }
            atributos.push(Atributo { nombre, argumentos });
            self.saltar_lineas();
        }
        Ok(atributos)
    }

    fn elemento(&mut self) -> R<Elemento> {
        let inicio = self.tramo_actual();
        let documentacion = self.documentacion_antes(inicio);
        let atributos = self.atributos()?;
        let publico = self.tomar_palabra(Palabra::Pub);
        let clase = match self.actual().clone() {
            Clase::Palabra(Palabra::Use) => ClaseElemento::Uso(self.uso()?),
            Clase::Palabra(Palabra::Extern) => ClaseElemento::Externo(self.externo()?),
            Clase::Palabra(Palabra::Test) => ClaseElemento::Prueba(self.prueba()?),
            Clase::Identificador(_) => self.declaracion_con_nombre()?,
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0203", t, &[d]);
                return Err(Fallo);
            }
        };
        let tramo = self.desde(inicio);
        self.fin_de_instruccion()?;
        Ok(Elemento { clase, publico, documentacion, atributos, tramo })
    }

    pub(crate) fn fin_de_instruccion(&mut self) -> R<()> {
        match self.actual() {
            Clase::NuevaLinea | Clase::PuntoYComa => {
                self.avanzar();
                Ok(())
            }
            Clase::CierraLlave | Clase::Fin => Ok(()),
            _ if self.parece_elemento() => Ok(()),
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0209", t, &[d]);
                Err(Fallo)
            }
        }
    }

    fn uso(&mut self) -> R<Uso> {
        self.avanzar();
        let mut ruta = vec![self.nombre()?];
        let mut seleccion = None;
        while self.tomar(&Clase::Punto) {
            if self.tomar(&Clase::AbreLlave) {
                let mut lista = Vec::new();
                self.saltar_lineas();
                while !self.es(&Clase::CierraLlave) {
                    let n = self.nombre()?;
                    let alias = if self.tomar_palabra(Palabra::As) { Some(self.nombre()?) } else { None };
                    lista.push((n, alias));
                    self.saltar_lineas();
                    if !self.tomar(&Clase::Coma) {
                        break;
                    }
                    self.saltar_lineas();
                }
                self.saltar_lineas();
                self.esperar(Clase::CierraLlave)?;
                seleccion = Some(lista);
                break;
            }
            ruta.push(self.nombre()?);
        }
        let alias = if seleccion.is_none() && self.tomar_palabra(Palabra::As) { Some(self.nombre()?) } else { None };
        Ok(Uso { ruta, seleccion, alias })
    }

    fn externo(&mut self) -> R<Externo> {
        self.avanzar();
        let biblioteca = match self.actual().clone() {
            Clase::Texto(t) => {
                self.avanzar();
                Some(t)
            }
            _ => None,
        };
        self.esperar(Clase::AbreLlave)?;
        let mut funciones = Vec::new();
        loop {
            self.saltar_lineas();
            if self.tomar(&Clase::CierraLlave) {
                break;
            }
            if self.es(&Clase::Fin) {
                return Err(self.error_esperado("`}`"));
            }
            let inicio = self.tramo_actual();
            let atributos = self.atributos()?;
            let nombre = self.nombre()?;
            let mut f = self.firma(None, nombre, false, Vec::new(), true)?;
            if self.tomar(&Clase::Igual) {
                f.cuerpo = Some(self.expresion()?);
            }
            let tramo = self.desde(inicio);
            funciones.push((f, tramo, atributos));
            self.fin_de_instruccion()?;
        }
        Ok(Externo { biblioteca, funciones })
    }

    fn prueba(&mut self) -> R<Prueba> {
        self.avanzar();
        let nombre = match self.actual().clone() {
            Clase::Texto(t) => {
                self.avanzar();
                t
            }
            _ => {
                let esperado = self.palabra_texto("un_texto");
                return Err(self.error_esperado(&esperado));
            }
        };
        let cuerpo = self.bloque()?;
        Ok(Prueba { nombre, cuerpo })
    }

    fn parametros_genericos(&mut self) -> R<Vec<ParamGenerico>> {
        let mut genericos = Vec::new();
        if !self.tomar(&Clase::AbreCorchete) {
            return Ok(genericos);
        }
        while !self.es(&Clase::CierraCorchete) {
            let nombre = self.nombre()?;
            let mut cotas = Vec::new();
            if self.tomar(&Clase::DosPuntos) {
                cotas.push(self.tipo()?);
                while self.tomar(&Clase::Mas) {
                    cotas.push(self.tipo()?);
                }
            }
            genericos.push(ParamGenerico { nombre, cotas });
            if !self.tomar(&Clase::Coma) {
                break;
            }
        }
        self.esperar(Clase::CierraCorchete)?;
        Ok(genericos)
    }

    fn declaracion_con_nombre(&mut self) -> R<ClaseElemento> {
        let nombre = self.nombre()?;
        let genericos = self.parametros_genericos()?;
        match self.actual() {
            Clase::Punto => {
                self.avanzar();
                let receptor = Receptor { tipo: nombre, genericos };
                let metodo = self.nombre()?;
                let muta = self.tomar(&Clase::Exclamacion);
                let genericos_metodo = self.parametros_genericos()?;
                let mut f = self.firma(Some(receptor), metodo, muta, genericos_metodo, false)?;
                f.cuerpo = Some(self.cuerpo_funcion()?);
                Ok(ClaseElemento::Funcion(f))
            }
            Clase::AbreParentesis => {
                let mut f = self.firma(None, nombre, false, genericos, false)?;
                f.cuerpo = Some(self.cuerpo_funcion()?);
                Ok(ClaseElemento::Funcion(f))
            }
            Clase::AbreLlave => {
                let cuerpo = self.cuerpo_tipo()?;
                Ok(ClaseElemento::Tipo(DefTipo { nombre, genericos, cuerpo }))
            }
            Clase::Igual | Clase::DosPuntos if genericos.is_empty() => {
                let tipo = if self.tomar(&Clase::DosPuntos) { Some(self.tipo()?) } else { None };
                self.esperar(Clase::Igual)?;
                let valor = self.expresion()?;
                Ok(ClaseElemento::Constante(Constante { nombre, tipo, valor }))
            }
            _ => {
                let t = self.tramo_actual();
                let d = self.describir_actual();
                self.error_en("E0203", t, &[d]);
                Err(Fallo)
            }
        }
    }

    fn firma(
        &mut self,
        receptor: Option<Receptor>,
        nombre: Nombre,
        muta: bool,
        genericos: Vec<ParamGenerico>,
        permite_variadica: bool,
    ) -> R<Funcion> {
        self.esperar(Clase::AbreParentesis)?;
        let mut parametros = Vec::new();
        let mut variadica = false;
        while !self.es(&Clase::CierraParentesis) {
            if permite_variadica && self.es(&Clase::Rango) && self.mirar(1) == &Clase::Punto {
                self.avanzar();
                self.avanzar();
                variadica = true;
                break;
            }
            let antes = self.tomar_palabra(Palabra::Var);
            let nombre = self.nombre()?;
            self.esperar(Clase::DosPuntos)?;
            let mutable = self.tomar_palabra(Palabra::Var) || antes;
            let tipo = self.tipo()?;
            parametros.push(Parametro { nombre, tipo, mutable });
            if !self.tomar(&Clase::Coma) {
                break;
            }
        }
        self.esperar(Clase::CierraParentesis)?;
        let retorno = if self.tomar(&Clase::Flecha) { Some(self.tipo()?) } else { None };
        Ok(Funcion { receptor, nombre, muta, genericos, parametros, retorno, cuerpo: None, variadica })
    }

    fn cuerpo_funcion(&mut self) -> R<Expr> {
        if self.tomar(&Clase::Igual) {
            return self.expresion();
        }
        let b = self.bloque()?;
        let tramo = b.tramo;
        Ok(Expr { clase: ClaseExpr::Bloque(b), tramo })
    }

    fn cuerpo_tipo(&mut self) -> R<CuerpoTipo> {
        let inicio = self.esperar(Clase::AbreLlave)?;
        let mut campos = Vec::new();
        let mut variantes = Vec::new();
        let mut firmas = Vec::new();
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
            if self.tomar(&Clase::Barra) {
                let nombre = self.nombre()?;
                let mut campos_variante = Vec::new();
                if self.tomar(&Clase::AbreParentesis) {
                    let mut posicion = 0;
                    while !self.es(&Clase::CierraParentesis) {
                        campos_variante.push(self.campo_variante(posicion)?);
                        posicion += 1;
                        if !self.tomar(&Clase::Coma) {
                            break;
                        }
                    }
                    self.esperar(Clase::CierraParentesis)?;
                }
                variantes.push(Variante { nombre, campos: campos_variante });
                continue;
            }
            let publico = self.tomar_palabra(Palabra::Pub);
            let nombre = self.nombre()?;
            if self.es(&Clase::AbreParentesis) {
                let f = self.firma(None, nombre, false, Vec::new(), false)?;
                firmas.push(f);
            } else if self.es(&Clase::Exclamacion) {
                self.avanzar();
                let f = self.firma(None, nombre, true, Vec::new(), false)?;
                firmas.push(f);
            } else {
                self.esperar(Clase::DosPuntos)?;
                let tipo = self.tipo()?;
                let valor = if self.tomar(&Clase::Igual) { Some(self.expresion()?) } else { None };
                campos.push(Campo { nombre, tipo, valor, publico });
            }
            if !matches!(self.actual(), Clase::CierraLlave | Clase::Coma) {
                self.fin_de_instruccion()?;
            }
        }
        let clases = [!campos.is_empty(), !variantes.is_empty(), !firmas.is_empty()].iter().filter(|x| **x).count();
        if clases > 1 {
            let t = self.desde(inicio);
            self.error_en("E0208", t, &[]);
        }
        if !variantes.is_empty() {
            Ok(CuerpoTipo::Eleccion(variantes))
        } else if !firmas.is_empty() {
            Ok(CuerpoTipo::Interfaz(firmas))
        } else {
            Ok(CuerpoTipo::Registro(campos))
        }
    }

    fn campo_variante(&mut self, posicion: usize) -> R<Campo> {
        if matches!(self.actual(), Clase::Identificador(_)) && self.mirar(1) == &Clase::DosPuntos {
            let nombre = self.nombre()?;
            self.avanzar();
            let tipo = self.tipo()?;
            return Ok(Campo { nombre, tipo, valor: None, publico: true });
        }
        let tipo = self.tipo()?;
        let nombre = Nombre { texto: posicion.to_string(), tramo: tipo.tramo };
        Ok(Campo { nombre, tipo, valor: None, publico: true })
    }
}

#[cfg(test)]
mod pruebas;
