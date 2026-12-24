//! Lee las líneas de una factura: CFDI (XML), Excel (.xlsx) o CSV.
//! El archivo viene de fuera: se limita lo que se lee y no se adivina ningún dato.
use crate::calculo::numero;
use crate::catalogo::normaliza;
use rust_decimal::Decimal;
use std::{io::Read, path::Path};

const ARCHIVO: u64 = 5 << 20;
const PARTE: u64 = 20 << 20;
const LINEAS: usize = 500;
const FILAS: usize = 2_000;
const COLUMNAS: usize = 60;
/// Letras por celda: una cadena enorme repetida en miles de celdas agotaría la memoria.
const LETRAS: usize = 1_000;

#[derive(Debug, Default, PartialEq)]
pub struct Linea {
    pub descripcion: String,
    /// Con punto decimal. Vacía si el archivo no la trae o no se entiende.
    pub cantidad: String,
    pub precio: String,
    /// Como la escribe el archivo.
    pub unidad: String,
    /// Código de tres letras, o como lo escribe el archivo. Vacía si no lo dice.
    pub moneda: String,
    pub descuento: bool,
}

#[derive(Debug, Default)]
pub struct Factura {
    pub lineas: Vec<Linea>,
    pub numero: String,
    /// dd/mm/aaaa.
    pub fecha: String,
    pub incoterm: String,
    /// Filas con datos que no se pudieron leer completas.
    pub dudosas: usize,
}

pub fn leer(ruta: &Path) -> Result<Factura, String> {
    let extension = ruta.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    let archivo = std::fs::File::open(ruta).map_err(|e| format!("No se pudo abrir la factura: {e}"))?;
    let bytes = acotado(archivo, ARCHIVO).ok_or("La factura pesa más de 5 MB o no se pudo leer.")?;
    let factura = match extension.as_str() {
        "xml" => cfdi(&texto(&bytes))?,
        "xlsx" => excel(&bytes)?,
        "csv" => csv(&texto(&bytes))?,
        _ => return Err("Tasaria lee facturas en XML (CFDI), Excel (.xlsx) o CSV.".into()),
    };
    if factura.lineas.is_empty() {
        return Err("No se encontraron líneas con cantidad y precio en el archivo.".into());
    }
    Ok(factura)
}

fn acotado(de: impl Read, limite: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    de.take(limite + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limite).then_some(bytes)
}

/// UTF-8, o Latin-1 como guardan algunas hojas de cálculo.
fn texto(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    std::str::from_utf8(bytes).map_or_else(|_| bytes.iter().map(|&b| b as char).collect(), String::from)
}

/// Rechaza DTD: así no hay entidades que se expandan.
fn xml(texto: &str) -> Result<roxmltree::Document<'_>, String> {
    let opciones = roxmltree::ParsingOptions { nodes_limit: 2_000_000, ..Default::default() };
    roxmltree::Document::parse_with_options(texto, opciones).map_err(|_| "El archivo XML está dañado o no es una factura.".into())
}

/// Texto del archivo que se guarda o se imprime: en una línea y con largo acotado.
fn limpio(t: &str) -> String {
    t.trim().chars().take(LETRAS).map(|c| if c.is_control() { ' ' } else { c }).collect()
}

/// El número si es positivo y se entiende; vacío si no.
fn positivo(t: &str) -> String {
    let limpio = t.replace("US$", "").replace(['$', '€', ' ', '\u{a0}'], "");
    let limpio = ["USD", "EUR", "CAD", "JPY", "MXN"].iter().fold(limpio, |t, m| t.replace(m, ""));
    match numero(&limpio) {
        Ok(Some(n)) if !n.is_zero() => n.to_string(),
        _ => String::new(),
    }
}

fn cfdi(texto: &str) -> Result<Factura, String> {
    let documento = xml(texto)?;
    let raiz = documento.root_element();
    if raiz.tag_name().name() != "Comprobante" {
        return Err("De XML solo se leen facturas CFDI.".into());
    }
    let de = |n: roxmltree::Node, a: &str| limpio(n.attribute(a).unwrap_or_default());
    let moneda = de(raiz, "Moneda");
    // XXX es "sin moneda".
    let moneda = if moneda == "XXX" { String::new() } else { moneda };
    let fecha = de(raiz, "Fecha");
    let fecha = match fecha.get(..10).map(|f| f.split('-').collect::<Vec<_>>()).as_deref() {
        Some([a, m, d]) => format!("{d}/{m}/{a}"),
        _ => String::new(),
    };
    let mut f = Factura {
        numero: format!("{}{}", de(raiz, "Serie"), de(raiz, "Folio")),
        fecha,
        incoterm: limpio(raiz.descendants().find_map(|n| n.attribute("Incoterm")).unwrap_or_default()),
        ..Default::default()
    };
    let conceptos = raiz.children().filter(|n| n.tag_name().name() == "Conceptos").flat_map(|n| n.children());
    for n in conceptos.filter(|n| n.tag_name().name() == "Concepto").take(LINEAS) {
        let linea = Linea {
            descripcion: de(n, "Descripcion"),
            cantidad: positivo(&de(n, "Cantidad")),
            precio: positivo(&de(n, "ValorUnitario")),
            unidad: Some(de(n, "ClaveUnidad")).filter(|u| !u.is_empty()).unwrap_or_else(|| de(n, "Unidad")),
            moneda: moneda.clone(),
            descuento: !positivo(&de(n, "Descuento")).is_empty(),
        };
        f.dudosas += usize::from(linea.cantidad.is_empty() || linea.precio.is_empty());
        f.lineas.push(linea);
    }
    Ok(f)
}

/// Encabezado sin acentos, sin lo que va entre paréntesis y sin puntos.
fn encabezado(t: &str) -> String {
    let t = normaliza(t.split('(').next().unwrap_or_default());
    t.replace(['.', ':', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// La columna con el primer nombre de la lista que aparezca.
fn columna(fila: &[String], nombres: &[&str]) -> Option<usize> {
    nombres.iter().find_map(|n| fila.iter().position(|c| encabezado(c) == *n))
}

/// Busca la fila de encabezados y lee las que siguen. `None` si no hay columnas de cantidad y precio.
fn tabla(filas: &[Vec<String>]) -> Option<Factura> {
    let (i, cantidad, precio) = filas.iter().take(40).enumerate().find_map(|(i, f)| {
        let cantidad = columna(f, &["cantidad", "quantity", "qty", "cant"])?;
        let precio = columna(f, &[
            "precio unitario", "unit price", "precio unit", "valor unitario", "unit value", "unitprice", "p u", "price/unit",
            "precio", "price",
        ])?;
        Some((i, cantidad, precio))
    })?;
    let titulos = &filas[i];
    let descripcion = columna(titulos, &[
        "descripcion", "description", "descripcion de la mercancia", "description of goods", "item description", "mercancia",
        "producto", "product", "goods", "articulo", "concepto",
    ]);
    let unidad = columna(titulos, &["unidad", "unidad de medida", "u m", "um", "uom", "unit"]);
    let moneda = columna(titulos, &["moneda", "currency"]);
    // "Unit price (USD)" también dice la moneda.
    let en_titulo = ["USD", "EUR", "CAD", "JPY", "MXN"].iter().find(|m| titulos[precio].to_uppercase().contains(**m));
    // Si el archivo usa coma decimal, "1,500" es 1.5 y no mil quinientos: no se lee ninguno con coma.
    let coma_decimal = filas[i + 1..].iter().any(|f| {
        [cantidad, precio].iter().any(|&c| {
            let t = f.get(c).map_or("", |t| t.trim());
            t.rsplit_once(',').is_some_and(|(_, d)| {
                let cifras = d.chars().take_while(char::is_ascii_digit).count();
                cifras != 3 && cifras > 0 && !d.contains('.')
            })
        })
    });
    let mut f = Factura::default();
    for fila in &filas[i + 1..] {
        let celda = |c: Option<usize>| c.and_then(|c| fila.get(c)).map_or("", |t| t.trim());
        let primera = fila.iter().map(|t| normaliza(t.trim())).find(|t| !t.is_empty()).unwrap_or_default();
        if primera.starts_with("total") || primera.starts_with("subtotal") {
            continue;
        }
        let (c, p) = (celda(Some(cantidad)), celda(Some(precio)));
        let leer = |t: &str| if coma_decimal && t.contains(',') { String::new() } else { positivo(t) };
        let (cantidad_leida, precio_leido) = (leer(c), leer(p));
        // Sin ningún número no es una línea de mercancía.
        if cantidad_leida.is_empty() && precio_leido.is_empty() {
            f.dudosas += usize::from(!c.is_empty() && !p.is_empty());
            continue;
        }
        f.dudosas += usize::from(cantidad_leida.is_empty() || precio_leido.is_empty());
        let dicha = celda(moneda).to_uppercase();
        f.lineas.push(Linea {
            descripcion: limpio(celda(descripcion)),
            cantidad: cantidad_leida,
            precio: precio_leido,
            unidad: limpio(celda(unidad)),
            moneda: if dicha.is_empty() { en_titulo.map_or_else(String::new, |m| m.to_string()) } else { limpio(&dicha) },
            descuento: false,
        });
        if f.lineas.len() == LINEAS {
            break;
        }
    }
    Some(f)
}

const SIN_COLUMNAS: &str = "No se encontraron las columnas de cantidad y precio unitario.";

fn csv(texto: &str) -> Result<Factura, String> {
    [',', ';', '\t'].iter().find_map(|&s| tabla(&separar(texto, s))).ok_or_else(|| SIN_COLUMNAS.into())
}

/// CSV con comillas, como lo escribe Excel.
fn separar(texto: &str, separador: char) -> Vec<Vec<String>> {
    let (mut filas, mut fila, mut celda, mut comillas) = (Vec::new(), Vec::new(), String::new(), false);
    let mut letras = texto.chars().peekable();
    while let Some(c) = letras.next() {
        match c {
            '"' if comillas && letras.peek() == Some(&'"') => celda.extend(letras.next()),
            '"' if comillas || celda.is_empty() => comillas = !comillas,
            c if c == separador && !comillas => fila.push(std::mem::take(&mut celda)),
            '\n' if !comillas => {
                fila.push(std::mem::take(&mut celda));
                filas.push(std::mem::take(&mut fila));
                if filas.len() == FILAS {
                    return filas;
                }
            }
            '\r' if !comillas => {}
            c => celda.push(c),
        }
    }
    if !celda.is_empty() || !fila.is_empty() {
        fila.push(celda);
        filas.push(fila);
    }
    filas
}

fn excel(bytes: &[u8]) -> Result<Factura, String> {
    let danado = || "El archivo de Excel está dañado o es demasiado grande.".to_string();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| danado())?;
    // El límite es sobre lo que se lee, no sobre el tamaño que declara el archivo.
    let mut parte = |nombre: &str| -> Result<Option<String>, String> {
        let Ok(f) = zip.by_name(nombre) else { return Ok(None) };
        Ok(Some(texto(&acotado(f, PARTE).ok_or_else(danado)?)))
    };
    let compartidas = parte("xl/sharedStrings.xml")?.unwrap_or_default();
    let compartidas: Vec<String> = if compartidas.is_empty() {
        Vec::new()
    } else {
        let documento = xml(&compartidas)?;
        documento.root_element().children().filter(|n| n.tag_name().name() == "si").map(escrito).collect()
    };
    // La primera hoja que tenga las columnas.
    for n in 1..=5 {
        let Some(hoja) = parte(&format!("xl/worksheets/sheet{n}.xml"))? else { continue };
        if let Some(f) = tabla(&celdas(&hoja, &compartidas)?) {
            return Ok(f);
        }
    }
    Err(SIN_COLUMNAS.into())
}

/// El texto de una celda, sin las guías fonéticas.
fn escrito(n: roxmltree::Node) -> String {
    let t = n.descendants().filter(|t| t.tag_name().name() == "t");
    let t = t.filter(|t| t.parent().is_none_or(|p| p.tag_name().name() != "rPh"));
    t.filter_map(|t| t.text()).flat_map(str::chars).take(LETRAS).collect()
}

fn celdas(hoja: &str, compartidas: &[String]) -> Result<Vec<Vec<String>>, String> {
    let documento = xml(hoja)?;
    let filas = documento.descendants().filter(|n| n.tag_name().name() == "row").take(FILAS);
    Ok(filas
        .map(|fila| {
            let mut salida: Vec<String> = Vec::new();
            for c in fila.children().filter(|n| n.tag_name().name() == "c") {
                // "B7" es la columna 1. Sin referencia, la que sigue.
                let letras = c.attribute("r").unwrap_or_default().bytes().take_while(u8::is_ascii_uppercase);
                let columna = letras.fold(0usize, |n, l| n.saturating_mul(26).saturating_add(usize::from(l - b'A') + 1));
                let columna = columna.checked_sub(1).unwrap_or(salida.len());
                if columna >= COLUMNAS {
                    continue;
                }
                let v = c.children().find(|n| n.tag_name().name() == "v").and_then(|n| n.text()).unwrap_or_default();
                let valor = match c.attribute("t") {
                    Some("s") => v.parse::<usize>().ok().and_then(|i| compartidas.get(i)).cloned().unwrap_or_default(),
                    Some("inlineStr") => escrito(c),
                    Some("str") => v.to_string(),
                    Some("b") | Some("e") => String::new(),
                    _ => de_excel(v),
                };
                salida.resize(salida.len().max(columna + 1), String::new());
                salida[columna] = valor;
            }
            salida
        })
        .collect())
}

/// Excel guarda los números en binario: 28.5 puede venir como 28.499999999999996.
fn de_excel(v: &str) -> String {
    let n = v.parse::<f64>().ok().filter(|n| n.is_finite());
    let n = n.and_then(|n| n.to_string().parse::<Decimal>().ok());
    n.map_or_else(|| v.to_string(), |n| n.round_dp(10).normalize().to_string())
}

/// Clave del Apéndice 7 de la unidad que escribe la factura. Solo nombres sin doble sentido.
pub fn unidad(texto: &str) -> Option<&'static str> {
    let t = normaliza(&texto.trim().replace('.', ""));
    Some(match t.as_str() {
        "kg" | "kgs" | "kgm" | "kilo" | "kilos" | "kilogramo" | "kilogramos" | "kilogram" | "kilograms" => "1",
        "g" | "gr" | "grm" | "gramo" | "gramos" | "gram" | "grams" => "2",
        "m" | "mtr" | "metro" | "metros" | "metro lineal" | "meter" | "meters" => "3",
        "m2" | "mtk" | "metro cuadrado" | "metros cuadrados" => "4",
        "m3" | "mtq" | "metro cubico" | "metros cubicos" => "5",
        "pza" | "pzas" | "pz" | "pieza" | "piezas" | "pc" | "pcs" | "piece" | "pieces" | "h87" => "6",
        "l" | "lt" | "lts" | "ltr" | "litro" | "litros" | "liter" | "liters" => "8",
        "par" | "pares" | "pr" | "pair" | "pairs" => "9",
        "mil" | "millar" | "millares" => "11",
        "set" | "sets" | "juego" | "juegos" => "12",
        "tne" | "tonelada" | "toneladas" | "tonne" | "tonnes" => "14",
        "cen" | "ciento" | "cientos" => "18",
        "dzn" | "doc" | "docena" | "docenas" | "dozen" => "19",
        "xbx" | "caja" | "cajas" | "box" | "boxes" => "20",
        _ => return None,
    })
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use crate::almacen::pruebas::Carpeta;
    use std::io::Write;

    fn con(c: &Carpeta, nombre: &str, bytes: &[u8]) -> Result<Factura, String> {
        let ruta = c.0.join(nombre);
        std::fs::write(&ruta, bytes).unwrap();
        leer(&ruta)
    }

    fn numeros(f: &Factura) -> Vec<(&str, &str, &str, &str)> {
        f.lineas.iter().map(|l| (l.cantidad.as_str(), l.precio.as_str(), l.unidad.as_str(), l.moneda.as_str())).collect()
    }

    pub const CFDI: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<cfdi:Comprobante xmlns:cfdi="http://www.sat.gob.mx/cfd/4" Serie="A" Folio="15" Fecha="2026-12-01T10:00:00" Moneda="USD">
  <cfdi:Conceptos>
    <cfdi:Concepto Descripcion="Tubo de acero" Cantidad="1000.000000" ClaveUnidad="H87" ValorUnitario="28.500000"/>
    <cfdi:Concepto Descripcion="Brida" Cantidad="5" ClaveUnidad="E48" ValorUnitario="10" Descuento="1.00"/>
  </cfdi:Conceptos>
  <cfdi:Complemento><cce:ComercioExterior xmlns:cce="http://www.sat.gob.mx/ComercioExterior20" Incoterm="FOB"/></cfdi:Complemento>
</cfdi:Comprobante>"#;

    #[test]
    fn lee_un_cfdi() {
        let c = Carpeta::nueva("cfdi");
        let f = con(&c, "f.XML", CFDI.as_bytes()).unwrap();
        assert_eq!((f.numero.as_str(), f.fecha.as_str(), f.incoterm.as_str()), ("A15", "01/12/2026", "FOB"));
        assert_eq!(numeros(&f), [("1000", "28.5", "H87", "USD"), ("5", "10", "E48", "USD")]);
        assert_eq!((f.lineas[0].descripcion.as_str(), f.lineas[1].descuento), ("Tubo de acero", true));
        assert_eq!((unidad("H87"), unidad("Pzas."), unidad("E48"), unidad("units")), (Some("6"), Some("6"), None, None));
    }

    #[test]
    fn lee_csv_sin_adivinar_los_decimales() {
        let c = Carpeta::nueva("csv");
        let f = con(&c, "f.csv", b"Proveedor X\n\nDescription,Qty,UOM,Unit Price (USD),Amount\n\"Tube, steel\",\"1,000\",pcs,$28.50,28500\nTotal,1000,,,28500\n").unwrap();
        assert_eq!(numeros(&f), [("1000", "28.5", "pcs", "USD")]);
        assert_eq!((f.lineas[0].descripcion.as_str(), f.dudosas), ("Tube, steel", 0));
        // Con coma decimal no se convierte 28,50 en 2850 ni 1,500 en mil quinientos.
        let f = con(&c, "e.csv", "Descripción;Cantidad;Precio unitario\nTubo;1,500;28,50\nBrida;4;2.50\n".as_bytes()).unwrap();
        assert_eq!(numeros(&f), [("4", "2.5", "", "")]);
        assert_eq!(f.dudosas, 1);
        assert!(con(&c, "n.csv", b"a,b\n1,2\n").is_err());
        assert!(con(&c, "f.pdf", b"%PDF").is_err());
    }

    pub fn xlsx(hoja: &str, compartidas: &str) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opciones = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (nombre, texto) in [("xl/sharedStrings.xml", compartidas), ("xl/worksheets/sheet1.xml", hoja)] {
            z.start_file(nombre, opciones).unwrap();
            z.write_all(texto.as_bytes()).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn lee_excel() {
        let c = Carpeta::nueva("excel");
        let compartidas = "<sst><si><t>Cantidad</t></si><si><t>Precio unitario</t></si><si><r><t>Des</t></r><r><t>cripción</t></r></si></sst>";
        let hoja = r#"<worksheet><sheetData>
            <row r="2"><c r="A2" t="s"><v>2</v></c><c r="C2" t="s"><v>0</v></c><c r="D2" t="s"><v>1</v></c></row>
            <row r="3"><c r="A3" t="inlineStr"><is><t>Tubo</t></is></c><c r="C3"><v>1000</v></c><c r="D3"><v>28.499999999999996</v></c><c r="XFD3"><v>1</v></c></row>
        </sheetData></worksheet>"#;
        let f = con(&c, "f.xlsx", &xlsx(hoja, compartidas)).unwrap();
        assert_eq!(numeros(&f), [("1000", "28.5", "", "")]);
        assert_eq!(f.lineas[0].descripcion, "Tubo");
    }

    #[test]
    fn rechaza_archivos_hostiles() {
        let c = Carpeta::nueva("hostiles");
        let bomba = r#"<?xml version="1.0"?><!DOCTYPE a [<!ENTITY b "bbbbbbbb">]><Comprobante>&b;</Comprobante>"#;
        assert!(con(&c, "a.xml", bomba.as_bytes()).is_err());
        let hondo = format!("<Comprobante>{}{}</Comprobante>", "<a>".repeat(100_000), "</a>".repeat(100_000));
        assert!(con(&c, "b.xml", hondo.as_bytes()).is_err());
        assert!(con(&c, "c.csv", &vec![b'a'; ARCHIVO as usize + 1]).unwrap_err().contains("5 MB"));
        // Pocos KB comprimidos que se vuelven más de 20 MB.
        let zip = xlsx(&" ".repeat(PARTE as usize + 1), "<sst/>");
        assert!(zip.len() < 100_000);
        assert!(con(&c, "d.xlsx", &zip).unwrap_err().contains("demasiado grande"));
        assert!(con(&c, "e.xlsx", b"no es zip").is_err());
        // Una cadena enorme usada en muchas celdas no se copia entera.
        let compartidas = format!("<sst><si><t>Cantidad</t></si><si><t>Precio</t></si><si><t>Descripcion</t></si><si><t>{}</t></si></sst>", "a".repeat(1 << 20));
        let cabecera = r#"<row><c t="s"><v>0</v></c><c t="s"><v>1</v></c><c t="s"><v>2</v></c></row>"#;
        let fila = r#"<row><c><v>1</v></c><c><v>2</v></c><c t="s"><v>3</v></c></row>"#;
        let hoja = format!("<worksheet><sheetData>{cabecera}{}</sheetData></worksheet>", fila.repeat(1_999));
        let f = con(&c, "g.xlsx", &xlsx(&hoja, &compartidas)).unwrap();
        assert_eq!((f.lineas.len(), f.lineas[0].descripcion.len()), (LINEAS, LETRAS));
    }
}
