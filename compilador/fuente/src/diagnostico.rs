use crate::{Fuentes, Tramo};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gravedad {
    Error,
    Aviso,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nota {
    pub codigo: &'static str,
    pub tramo: Option<Tramo>,
    pub argumentos: Vec<String>,
}

/// Un mensaje del compilador: no guarda texto, solo un código y sus argumentos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostico {
    pub codigo: &'static str,
    pub gravedad: Gravedad,
    pub tramo: Tramo,
    pub argumentos: Vec<String>,
    pub notas: Vec<Nota>,
}

impl Diagnostico {
    pub fn error(codigo: &'static str, tramo: Tramo) -> Self {
        Diagnostico {
            codigo,
            gravedad: Gravedad::Error,
            tramo,
            argumentos: Vec::new(),
            notas: Vec::new(),
        }
    }

    pub fn aviso(codigo: &'static str, tramo: Tramo) -> Self {
        Diagnostico {
            codigo,
            gravedad: Gravedad::Aviso,
            tramo,
            argumentos: Vec::new(),
            notas: Vec::new(),
        }
    }

    pub fn con(mut self, argumento: impl Into<String>) -> Self {
        self.argumentos.push(argumento.into());
        self
    }

    pub fn nota(
        mut self,
        codigo: &'static str,
        tramo: Option<Tramo>,
        argumentos: Vec<String>,
    ) -> Self {
        self.notas.push(Nota {
            codigo,
            tramo,
            argumentos,
        });
        self
    }
}

/// Fuente de los textos de los mensajes según el idioma elegido.
pub trait Plantillas {
    fn plantilla(&self, codigo: &str) -> Option<&str>;
    fn palabra(&self, clave: &str) -> &str;
}

/// Lista acumulada de diagnósticos de una compilación.
#[derive(Debug, Default, Clone)]
pub struct Diagnosticos {
    pub lista: Vec<Diagnostico>,
}

impl Diagnosticos {
    pub fn agregar(&mut self, d: Diagnostico) {
        self.lista.push(d);
    }

    pub fn hay_errores(&self) -> bool {
        self.lista.iter().any(|d| d.gravedad == Gravedad::Error)
    }

    pub fn numero_errores(&self) -> usize {
        self.lista
            .iter()
            .filter(|d| d.gravedad == Gravedad::Error)
            .count()
    }

    pub fn extender(&mut self, otros: impl IntoIterator<Item = Diagnostico>) {
        self.lista.extend(otros);
    }

    pub fn ordenar(&mut self) {
        self.lista
            .sort_by_key(|d| (d.tramo.archivo, d.tramo.inicio, d.gravedad));
        self.lista.dedup();
    }
}

pub fn formatear_mensaje(
    plantillas: &dyn Plantillas,
    codigo: &str,
    argumentos: &[String],
) -> String {
    let Some(plantilla) = plantillas.plantilla(codigo) else {
        return format!("{codigo} {}", argumentos.join(" "));
    };
    let mut salida = String::new();
    let mut resto = plantilla;
    while let Some(i) = resto.find('{') {
        salida.push_str(&resto[..i]);
        let tras = &resto[i + 1..];
        match tras.find('}') {
            Some(j) => {
                let indice = &tras[..j];
                match indice.parse::<usize>().ok().and_then(|n| argumentos.get(n)) {
                    Some(a) => salida.push_str(a),
                    None => {
                        salida.push('{');
                        salida.push_str(indice);
                        salida.push('}');
                    }
                }
                resto = &tras[j + 1..];
            }
            None => {
                salida.push_str(&resto[i..]);
                resto = "";
            }
        }
    }
    salida.push_str(resto);
    salida
}

impl Diagnostico {
    pub fn mensaje(&self, plantillas: &dyn Plantillas) -> String {
        formatear_mensaje(plantillas, self.codigo, &self.argumentos)
    }

    /// Representación para la terminal, con la línea de código señalada.
    pub fn representar(
        &self,
        fuentes: &Fuentes,
        plantillas: &dyn Plantillas,
        color: bool,
    ) -> String {
        let (rojo, amarillo, azul, negrita, fin) = if color {
            (
                "\x1b[31;1m",
                "\x1b[33;1m",
                "\x1b[36;1m",
                "\x1b[1m",
                "\x1b[0m",
            )
        } else {
            ("", "", "", "", "")
        };
        let (tono, nombre) = match self.gravedad {
            Gravedad::Error => (rojo, plantillas.palabra("error")),
            Gravedad::Aviso => (amarillo, plantillas.palabra("aviso")),
        };
        let mut s = String::new();
        let _ = writeln!(
            s,
            "{tono}{nombre} {}{fin}{negrita}: {}{fin}",
            self.codigo,
            self.mensaje(plantillas)
        );
        escribir_fragmento(&mut s, fuentes, self.tramo, tono, azul, fin);
        for nota in &self.notas {
            let texto = formatear_mensaje(plantillas, nota.codigo, &nota.argumentos);
            let _ = writeln!(s, "{azul}{}{fin}: {texto}", plantillas.palabra("nota"));
            if let Some(t) = nota.tramo {
                escribir_fragmento(&mut s, fuentes, t, azul, azul, fin);
            }
        }
        s
    }
}

fn escribir_fragmento(
    s: &mut String,
    fuentes: &Fuentes,
    tramo: Tramo,
    tono: &str,
    azul: &str,
    fin: &str,
) {
    let archivo = fuentes.archivo(tramo.archivo);
    let (linea, columna) = archivo.linea_columna(tramo.inicio);
    let ancho = linea.to_string().len();
    let _ = writeln!(
        s,
        "{:ancho$}{azul}-->{fin} {}:{linea}:{columna}",
        "",
        archivo.ruta.display()
    );
    let texto = archivo.texto_linea(linea);
    let _ = writeln!(s, "{azul}{linea:>ancho$} │{fin} {texto}");
    let (linea_fin, columna_fin) = archivo.linea_columna(tramo.fin);
    let largo = if linea_fin == linea {
        (columna_fin.saturating_sub(columna)).max(1) as usize
    } else {
        texto
            .chars()
            .count()
            .saturating_sub(columna as usize - 1)
            .max(1)
    };
    let sangria: String = texto
        .chars()
        .take(columna as usize - 1)
        .map(|c| if c == '\t' { '\t' } else { ' ' })
        .collect();
    let _ = writeln!(
        s,
        "{:ancho$} {azul}│{fin} {sangria}{tono}{}{fin}",
        "",
        "^".repeat(largo)
    );
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::IdArchivo;

    struct Fijas;
    impl Plantillas for Fijas {
        fn plantilla(&self, codigo: &str) -> Option<&str> {
            (codigo == "E0001").then_some("se esperaba `{0}`, se encontró `{1}`")
        }
        fn palabra(&self, clave: &str) -> &str {
            match clave {
                "error" => "error",
                "aviso" => "aviso",
                _ => "nota",
            }
        }
    }

    #[test]
    fn representa_con_fragmento() {
        let mut f = Fuentes::nueva();
        let id = f.agregar("prueba.hez", "x = 1\ny = \"hola\"\n");
        let d = Diagnostico::error("E0001", Tramo::nuevo(id, 10, 16))
            .con("Int")
            .con("Text");
        let r = d.representar(&f, &Fijas, false);
        assert!(r.starts_with("error E0001: se esperaba `Int`, se encontró `Text`\n"));
        assert!(r.contains("prueba.hez:2:5"));
        assert!(r.contains("2 │ y = \"hola\""));
        assert!(r.contains("    ^^^^^^"));
        assert_eq!(IdArchivo(0), id);
    }

    #[test]
    fn plantilla_desconocida() {
        assert_eq!(formatear_mensaje(&Fijas, "E9999", &["a".into()]), "E9999 a");
    }
}
