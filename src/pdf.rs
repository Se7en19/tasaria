//! PDF mínimo en tamaño carta: celdas con título, bandas y párrafos.
//!
//! Usa Helvetica, que todo lector de PDF trae. ponytail: sin fuentes incrustadas, lo que no está en
//! Windows-1252 (chino, cirílico) sale como "?". `legible` lo detecta para avisar.
use std::fmt::Write;

const ANCHO: f32 = 612.0;
const ALTO: f32 = 792.0;
const MARGEN: f32 = 36.0;
/// Espacio para el pie de cada página.
const PIE: f32 = 69.0;
const UTIL: f32 = ANCHO - 2.0 * MARGEN;

/// Anchos de ' ' a '~' en milésimas, de las métricas AFM de Adobe.
const NORMAL: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556,
    556, 556, 556, 278, 278, 584, 584, 584, 556, 1015, 667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 278, 278, 278, 469, 556, 333, 556, 556, 500, 556,
    556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500, 278, 556, 500, 722, 500, 500, 500, 334,
    260, 334, 584,
];
const NEGRITA: [u16; 95] = [
    278, 333, 474, 556, 556, 889, 722, 238, 333, 333, 389, 584, 278, 333, 278, 278, 556, 556, 556, 556, 556, 556, 556,
    556, 556, 556, 333, 333, 584, 584, 584, 611, 975, 722, 722, 722, 722, 667, 611, 778, 722, 278, 556, 722, 611, 833,
    722, 778, 667, 778, 722, 667, 611, 722, 667, 944, 667, 667, 611, 333, 278, 333, 584, 556, 333, 556, 611, 556, 611,
    556, 333, 611, 611, 278, 278, 556, 278, 889, 611, 611, 611, 611, 389, 556, 333, 611, 556, 778, 556, 556, 500, 389,
    280, 389, 584,
];

/// Color del texto.
#[derive(Clone, Copy, PartialEq)]
pub enum Tinta {
    Negra,
    Tenue,
    Aviso,
}

impl Tinta {
    fn rg(self) -> &'static str {
        match self {
            Tinta::Negra => "0.08 0.09 0.1 rg",
            Tinta::Tenue => "0.39 0.4 0.44 rg",
            Tinta::Aviso => "0.66 0.22 0.06 rg",
        }
    }
}

pub struct Celda<'a> {
    pub peso: f32,
    pub titulo: &'a str,
    pub valor: &'a str,
    pub tinta: Tinta,
}

/// El byte de Windows-1252, si existe.
fn byte(c: char) -> Option<u8> {
    Some(match c {
        ' '..='~' | '\u{a0}'..='\u{ff}' => c as u32 as u8,
        '€' => 0x80,
        '…' => 0x85,
        'Š' => 0x8a,
        'Œ' => 0x8c,
        'Ž' => 0x8e,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '™' => 0x99,
        'š' => 0x9a,
        'œ' => 0x9c,
        'ž' => 0x9e,
        'Ÿ' => 0x9f,
        _ => return None,
    })
}

pub fn legible(texto: &str) -> bool {
    texto.chars().all(|c| c.is_whitespace() || byte(c).is_some())
}

/// Cadena de PDF en ASCII: lo demás va en octal, así nada de lo escrito puede cerrar la cadena.
fn cadena(texto: &str) -> String {
    let mut s = String::from("(");
    for c in texto.chars() {
        match byte(c).unwrap_or(b'?') {
            b @ (b'(' | b')' | b'\\') => _ = write!(s, "\\{}", b as char),
            b @ b' '..=b'~' => s.push(b as char),
            b => _ = write!(s, "\\{b:03o}"),
        }
    }
    s + ")"
}

fn ancho_letra(c: char, negrita: bool) -> f32 {
    let base = match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'I',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ñ' => 'n',
        'ç' => 'c',
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Å' => 'A',
        'É' | 'È' | 'Ë' | 'Ê' => 'E',
        'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
        'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
        'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
        'Ñ' => 'N',
        c => c,
    };
    let tabla = if negrita { &NEGRITA } else { &NORMAL };
    match base {
        ' '..='~' => tabla[base as usize - 32] as f32,
        '—' | '…' | '™' | 'Œ' | 'Æ' => 1000.0,
        // Lo raro se mide de más: así nunca se sale de su celda.
        _ => 780.0,
    }
}

fn medir(texto: &str, tam: f32, negrita: bool) -> f32 {
    texto.chars().map(|c| ancho_letra(c, negrita)).sum::<f32>() * tam / 1000.0
}

/// Parte el texto en renglones que caben en el ancho. Una palabra más larga que el renglón se corta.
fn renglones(texto: &str, tam: f32, negrita: bool, ancho: f32) -> Vec<String> {
    let mut salida = Vec::new();
    let mut actual = String::new();
    for palabra in texto.split_whitespace() {
        let junta = if actual.is_empty() { palabra.to_string() } else { format!("{actual} {palabra}") };
        if medir(&junta, tam, negrita) <= ancho {
            actual = junta;
            continue;
        }
        if !actual.is_empty() {
            salida.push(std::mem::take(&mut actual));
        }
        for c in palabra.chars() {
            if !actual.is_empty() && medir(&actual, tam, negrita) + ancho_letra(c, negrita) * tam / 1000.0 > ancho {
                salida.push(std::mem::take(&mut actual));
            }
            actual.push(c);
        }
    }
    if !actual.is_empty() || salida.is_empty() {
        salida.push(actual);
    }
    salida
}

pub struct Pdf {
    titulo: String,
    /// Se repite arriba de cada página, después de la primera.
    encabezado: String,
    /// Marca de agua de cada página. Vacía: sin marca.
    marca: &'static str,
    paginas: Vec<String>,
    /// Altura libre, medida desde abajo.
    y: f32,
}

impl Pdf {
    pub fn nuevo(titulo: &str, encabezado: &str) -> Self {
        Self::con_marca(titulo, encabezado, "BORRADOR SIN VALIDEZ")
    }

    pub fn sin_marca(titulo: &str) -> Self {
        Self::con_marca(titulo, titulo, "")
    }

    fn con_marca(titulo: &str, encabezado: &str, marca: &'static str) -> Self {
        let mut p = Pdf { titulo: titulo.into(), encabezado: encabezado.into(), marca, paginas: Vec::new(), y: 0.0 };
        p.pagina();
        p.texto(MARGEN, p.y - 14.0, 15.0, true, Tinta::Negra, titulo);
        p.y -= 26.0;
        p
    }

    fn hoja(&mut self) -> &mut String {
        self.paginas.last_mut().expect("siempre hay una página")
    }

    fn pagina(&mut self) {
        // Marca de agua: va primero para quedar detrás.
        let (seno, coseno) = 52f32.to_radians().sin_cos();
        let marca = self.marca;
        let largo = medir(marca, 58.0, true);
        let (x, y) = (ANCHO / 2.0 - coseno * largo / 2.0 + 20.0, ALTO / 2.0 - seno * largo / 2.0);
        self.paginas.push(format!(
            "0.93 g BT /F2 58 Tf {coseno:.4} {seno:.4} {:.4} {coseno:.4} {x:.1} {y:.1} Tm {} Tj ET\n",
            -seno,
            cadena(marca)
        ));
        self.y = ALTO - MARGEN;
        if self.paginas.len() > 1 {
            let e = self.encabezado.clone();
            self.texto(MARGEN, self.y - 9.0, 8.0, true, Tinta::Negra, &e);
            self.y -= 18.0;
        }
    }

    /// Cambia de página si no cabe.
    fn reservar(&mut self, alto: f32) {
        if self.y - alto < PIE {
            self.pagina();
        }
    }

    fn texto(&mut self, x: f32, y: f32, tam: f32, negrita: bool, tinta: Tinta, texto: &str) {
        let fuente = if negrita { "F2" } else { "F1" };
        let s = cadena(texto);
        _ = writeln!(self.hoja(), "{} BT /{fuente} {tam} Tf {x:.2} {y:.2} Td {s} Tj ET", tinta.rg());
    }

    /// Título de bloque con el sombreado de 15 % que pide el Anexo 1. No se separa de lo que sigue.
    pub fn banda(&mut self, titulo: &str) {
        self.reservar(48.0);
        self.y -= 6.0;
        let y = self.y - 14.0;
        _ = writeln!(self.hoja(), "0.85 g {MARGEN} {y:.2} {UTIL} 14 re f");
        let x = (ANCHO - medir(titulo, 9.0, true)) / 2.0;
        self.texto(x, y + 4.0, 9.0, true, Tinta::Negra, titulo);
        self.y = y;
    }

    pub fn fila(&mut self, celdas: &[Celda]) {
        let total: f32 = celdas.iter().map(|c| c.peso).sum();
        let partes: Vec<(f32, Vec<String>, Vec<String>)> = celdas
            .iter()
            .map(|c| {
                let ancho = UTIL * c.peso / total;
                (ancho, renglones(c.titulo, 6.5, true, ancho - 8.0), renglones(c.valor, 9.0, false, ancho - 8.0))
            })
            .collect();
        let titulos = partes.iter().map(|p| p.1.len()).max().unwrap_or(1) as f32;
        let valores = partes.iter().map(|p| p.2.len()).max().unwrap_or(1) as f32;
        let alto = 7.0 + titulos * 7.5 + valores * 10.5;
        self.reservar(alto);
        let (arriba, mut x) = (self.y, MARGEN);
        for (c, (ancho, titulo, valor)) in celdas.iter().zip(&partes) {
            _ = writeln!(self.hoja(), "0.55 G 0.5 w {x:.2} {:.2} {ancho:.2} {alto:.2} re S", arriba - alto);
            for (i, t) in titulo.iter().enumerate() {
                self.texto(x + 4.0, arriba - 8.0 - i as f32 * 7.5, 6.5, true, Tinta::Tenue, t);
            }
            for (i, t) in valor.iter().enumerate() {
                let y = arriba - 10.5 - titulos * 7.5 - i as f32 * 10.5;
                self.texto(x + 4.0, y, 9.0, false, c.tinta, t);
            }
            x += ancho;
        }
        self.y -= alto;
    }

    pub fn subtitulo(&mut self, texto: &str) {
        self.reservar(44.0);
        self.y -= 24.0;
        self.texto(MARGEN, self.y, 11.0, true, Tinta::Negra, texto);
        self.y -= 4.0;
    }

    pub fn parrafo(&mut self, texto: &str, tinta: Tinta) {
        self.lista(texto, tinta, false);
    }

    /// Un punto por revisar, con su casilla para marcarlo en papel.
    pub fn casilla(&mut self, texto: &str) {
        self.lista(texto, Tinta::Negra, true);
    }

    fn lista(&mut self, texto: &str, tinta: Tinta, casilla: bool) {
        let sangria = if casilla { 16.0 } else { 0.0 };
        self.y -= 4.0;
        for (i, t) in renglones(texto, 9.0, false, UTIL - sangria).iter().enumerate() {
            self.reservar(12.0);
            self.y -= 12.0;
            if casilla && i == 0 {
                let y = self.y - 1.0;
                _ = writeln!(self.hoja(), "0.3 G 0.7 w {MARGEN} {y:.2} 8 8 re S");
            }
            self.texto(MARGEN + sangria, self.y, 9.0, false, tinta, t);
        }
    }

    /// Cierra el documento con el mismo aviso al pie de todas las páginas.
    pub fn terminar(mut self, aviso: &str) -> Vec<u8> {
        let n = self.paginas.len();
        let aviso = renglones(aviso, 7.0, false, UTIL);
        for (i, pagina) in self.paginas.iter_mut().enumerate() {
            let mut pie = format!("0.7 G 0.5 w {MARGEN} 66 m {} 66 l S\n", ANCHO - MARGEN);
            let mut linea = |x: f32, y: f32, t: &str| {
                _ = writeln!(pie, "{} BT /F1 7 Tf {x:.2} {y:.2} Td {} Tj ET", Tinta::Tenue.rg(), cadena(t));
            };
            for (k, t) in aviso.iter().enumerate() {
                linea(MARGEN, 56.0 - k as f32 * 8.5, t);
            }
            let numero = format!("Página {} de {n}", i + 1);
            linea(ANCHO - MARGEN - medir(&numero, 7.0, false), 20.0, &numero);
            linea(MARGEN, 20.0, "Hecho con Tasaria");
            *pagina += &pie;
        }

        // Objetos: 1 catálogo, 2 páginas, 3 y 4 fuentes, 5 información; después, página y contenido.
        let hijos: String = (0..n).map(|i| format!("{} 0 R ", 6 + i * 2)).collect();
        let fuente = |nombre| format!("<< /Type /Font /Subtype /Type1 /BaseFont /{nombre} /Encoding /WinAnsiEncoding >>");
        let mut objetos = vec![
            "<< /Type /Catalog /Pages 2 0 R /Lang (es-MX) /ViewerPreferences << /DisplayDocTitle true >> >>".into(),
            format!("<< /Type /Pages /Kids [{hijos}] /Count {n} >>"),
            fuente("Helvetica"),
            fuente("Helvetica-Bold"),
            format!("<< /Title {} /Producer (Tasaria) >>", cadena(&self.titulo)),
        ];
        for (i, p) in self.paginas.iter().enumerate() {
            objetos.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {ANCHO} {ALTO}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                7 + i * 2
            ));
            objetos.push(format!("<< /Length {} >>\nstream\n{p}\nendstream", p.len() + 1));
        }
        let mut s = String::from("%PDF-1.4\n");
        let mut tabla = format!("xref\n0 {}\n0000000000 65535 f \n", objetos.len() + 1);
        for (i, o) in objetos.iter().enumerate() {
            _ = writeln!(tabla, "{:010} 00000 n ", s.len());
            _ = write!(s, "{} 0 obj\n{o}\nendobj\n", i + 1);
        }
        let inicio = s.len();
        _ = write!(s, "{tabla}trailer\n<< /Size {} /Root 1 0 R /Info 5 0 R >>\nstartxref\n{inicio}\n%%EOF\n", objetos.len() + 1);
        debug_assert!(s.is_ascii());
        s.into_bytes()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_texto_no_rompe_el_pdf_ni_su_celda() {
        assert_eq!(cadena("a) Tj (ñ\\"), "(a\\) Tj \\(\\361\\\\)");
        assert_eq!(cadena("寿"), "(?)");
        assert!(legible("Ñandú – “ok” €") && !legible("寿司"));
        for r in renglones(&"W".repeat(300), 9.0, false, 100.0) {
            assert!(medir(&r, 9.0, false) <= 100.0);
        }
        assert_eq!(renglones("  ", 9.0, false, 100.0), [""]);
    }

    #[test]
    fn las_posiciones_de_los_objetos_son_exactas() {
        let mut p = Pdf::nuevo("Prueba", "Prueba");
        for i in 0..90 {
            p.fila(&[Celda { peso: 1.0, titulo: "CAMPO", valor: &i.to_string(), tinta: Tinta::Negra }]);
        }
        let s = String::from_utf8(p.terminar("Aviso")).unwrap();
        assert!(s.contains("P\\341gina 1 de ") && s.contains("P\\341gina 4 de "));
        let xref: usize = s.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
        for (i, l) in s[xref..].lines().skip(3).take_while(|l| l.ends_with(" n ")).enumerate() {
            let pos: usize = l[..10].parse().unwrap();
            assert!(s[pos..].starts_with(&format!("{} 0 obj", i + 1)));
        }
    }
}
