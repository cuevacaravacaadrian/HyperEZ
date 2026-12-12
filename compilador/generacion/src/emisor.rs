use std::fmt::Write;

/// Acumula instrucciones LLVM de una función con nombres temporales únicos.
#[derive(Default)]
pub struct Emisor {
    pub reservas: String,
    pub cuerpo: String,
    temporales: u32,
    etiquetas: u32,
    pub terminado: bool,
    pub ubicacion: Option<u32>,
}

impl Emisor {
    pub fn tmp(&mut self) -> String {
        self.temporales += 1;
        format!("%t{}", self.temporales)
    }

    pub fn etiqueta(&mut self, pista: &str) -> String {
        self.etiquetas += 1;
        format!("{pista}{}", self.etiquetas)
    }

    pub fn linea(&mut self, s: impl AsRef<str>) {
        if self.terminado {
            return;
        }
        match self.ubicacion {
            Some(u) => {
                let _ = writeln!(self.cuerpo, "  {}, !dbg !{u}", s.as_ref());
            }
            None => {
                let _ = writeln!(self.cuerpo, "  {}", s.as_ref());
            }
        }
    }

    pub fn linea_sin_ubicacion(&mut self, s: impl AsRef<str>) {
        if !self.terminado {
            let _ = writeln!(self.cuerpo, "  {}", s.as_ref());
        }
    }

    pub fn valor(&mut self, s: impl AsRef<str>) -> String {
        let t = self.tmp();
        self.linea(format!("{t} = {}", s.as_ref()));
        t
    }

    pub fn bloque(&mut self, nombre: &str) {
        let _ = writeln!(self.cuerpo, "{nombre}:");
        self.terminado = false;
    }

    pub fn saltar(&mut self, destino: &str) {
        self.linea(format!("br label %{destino}"));
        self.terminado = true;
    }

    pub fn bifurcar(&mut self, condicion: &str, si: &str, no: &str) {
        self.linea(format!("br i1 {condicion}, label %{si}, label %{no}"));
        self.terminado = true;
    }

    pub fn terminar(&mut self, s: impl AsRef<str>) {
        self.linea(s);
        self.terminado = true;
    }

    pub fn reservar(&mut self, tipo: &str) -> String {
        self.temporales += 1;
        let nombre = format!("%r{}", self.temporales);
        let _ = writeln!(self.reservas, "  {nombre} = alloca {tipo}");
        nombre
    }

    pub fn ensamblar(&self, cabecera: &str) -> String {
        format!("{cabecera} {{\ninicio:\n{}{}}}\n", self.reservas, self.cuerpo)
    }
}
