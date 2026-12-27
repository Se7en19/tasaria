//! Borrador del archivo de validación SAAI M3: un pedimento nuevo, A1, con una partida.
//!
//! Sale de los mismos bloques que el PDF, así no pueden contradecirse. Solo lleva datos completos: lo que
//! falta o hay que revisar queda vacío y se anota. No se firma, no se prevalida y no se transmite: eso
//! les toca al agente aduanal y a su prevalidador.
use crate::calculo::numero;
use crate::pedimento::{Bloque, Dato, Situacion};
use rust_decimal::{Decimal, RoundingStrategy};
use std::collections::BTreeMap;

pub const FUENTE: &str = "Estructura: Lineamientos Técnicos de Registros VOCE-SAAI M3, versión 9.0 (SAT, agosto de 2021), la más reciente que encontró Tasaria. \
Confirma con tu prevalidador si hay cambios. El archivo es un borrador: sin la e.firma y la clave del prevalidador no se puede validar.";

pub struct M3 {
    pub datos: Vec<u8>,
    pub pendientes: Vec<String>,
}

/// Formato de un campo, con su longitud máxima.
#[derive(Clone, Copy)]
enum F {
    Texto(usize),
    /// Texto que además no admite ' " * - _
    Nombre(usize),
    /// Pesos sin centavos.
    Pesos,
    /// Contribución en pesos: hasta 50 centavos baja (CFF art. 20).
    Contribucion,
    /// Enteros y decimales.
    Decimal(usize, u32),
    Fecha,
}

fn formato(valor: &str, f: F) -> Result<String, &'static str> {
    const LARGO: &str = "es más largo de lo que admite el archivo";
    let cifra = || numero(valor).ok().flatten().ok_or("no es un número");
    let texto = |max: usize, prohibidos: &[char]| {
        let limpio: String = valor.chars().map(|c| if prohibidos.contains(&c) { ' ' } else { sin_acento(c) }).collect();
        let limpio = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
        match limpio {
            t if t.contains('\u{fffd}') => Err("tiene letras que el archivo no admite"),
            t if t.chars().count() > max => Err(LARGO),
            t => Ok(t),
        }
    };
    let redondo = |n: Decimal, d, modo| {
        let t = format!("{:.*}", d as usize, n.round_dp_with_strategy(d, modo));
        if t.split('.').next().is_some_and(|e| e.len() > 12) { Err(LARGO) } else { Ok(t) }
    };
    match f {
        F::Texto(max) => texto(max, &['|', '\'', '"', '*']),
        F::Nombre(max) => texto(max, &['|', '\'', '"', '*', '-', '_', '´']),
        F::Pesos => redondo(cifra()?, 0, RoundingStrategy::MidpointAwayFromZero),
        F::Contribucion => redondo(cifra()?, 0, RoundingStrategy::MidpointTowardZero),
        F::Decimal(enteros, decimales) => {
            let t = redondo(cifra()?, decimales, RoundingStrategy::MidpointAwayFromZero)?;
            match t.split('.').next().is_some_and(|e| e.len() > enteros) {
                true => Err(LARGO),
                // Un importe conocido no se convierte en cero por falta de decimales.
                false if t.chars().all(|c| matches!(c, '0' | '.')) => Err("queda en cero con los decimales que admite el archivo"),
                false => Ok(t),
            }
        }
        // dd/mm/aaaa a DDMMAAAA
        F::Fecha => Ok(valor.split('/').map(|p| format!("{p:0>2}")).collect()),
    }
}

/// El archivo es ASCII. La Ñ se conserva: sin ella cambia un RFC o un nombre.
fn sin_acento(c: char) -> char {
    match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'o',
        'ú' | 'ù' | 'ü' | 'û' => 'u',
        'ç' => 'c',
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' => 'A',
        'É' | 'È' | 'Ë' | 'Ê' => 'E',
        'Í' | 'Ì' | 'Ï' | 'Î' => 'I',
        'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' => 'O',
        'Ú' | 'Ù' | 'Ü' | 'Û' => 'U',
        'Ç' => 'C',
        '²' => '2',
        '³' => '3',
        'ñ' | 'Ñ' => c,
        '“' | '”' | '«' | '»' | '‘' | '’' | '–' | '—' => ' ',
        c if c.is_whitespace() || c.is_control() => ' ',
        c if c.is_ascii() => c,
        _ => '\u{fffd}',
    }
}

/// Clave numérica del Apéndice 12 para cada abreviatura.
fn contribucion(abreviatura: &str) -> Option<&'static str> {
    Some(match abreviatura {
        "DTA" => "1",
        "C.C." => "2",
        "IVA" => "3",
        "IGI/IGE" => "6",
        "2IB" => "24",
        "2IC" => "27",
        "2IF" => "28",
        "2IG" => "29",
        "2IJ" => "30",
        "2II" => "31",
        _ => return None,
    })
}

struct Armado<'a> {
    bloques: &'a [Bloque],
    escritos: &'a BTreeMap<String, String>,
    lineas: Vec<String>,
    pendientes: Vec<String>,
}

impl<'a> Armado<'a> {
    fn dato(&self, bloque: &str, campo: &str) -> Option<&'a Dato> {
        self.bloques.iter().find(|b| b.titulo == bloque)?.filas.iter().flatten().find(|d| d.campo == campo)
    }

    /// El valor de un dato del pedimento, solo si está completo.
    fn listo(&self, bloque: &str, campo: &str) -> Option<&'a str> {
        self.dato(bloque, campo).filter(|d| d.situacion == Situacion::Listo).map(|d| d.valor.as_str())
    }

    /// Escribe el valor con su formato. Si falta y es obligatorio, o no cabe, lo anota.
    fn poner(&mut self, valor: Option<&str>, f: F, registro: &str, nombre: &str, obligatorio: bool) -> String {
        match valor.map(str::trim).filter(|v| !v.is_empty()).map(|v| formato(v, f)) {
            Some(Ok(t)) => return t,
            Some(Err(motivo)) => self.pendientes.push(format!("Registro {registro}: {nombre} {motivo}.")),
            None if obligatorio => self.pendientes.push(format!("Registro {registro}: falta {nombre}.")),
            None => {}
        }
        String::new()
    }

    /// Un dato del pedimento. Lo incompleto cuenta como faltante.
    fn de(&mut self, (bloque, campo): (&str, &str), f: F, registro: &str, nombre: &str) -> String {
        self.poner(self.listo(bloque, campo), f, registro, nombre, true)
    }

    /// Un dato de la pantalla.
    fn escrito(&mut self, clave: &str, f: F, registro: &str, nombre: &str, obligatorio: bool) -> String {
        let escritos = self.escritos;
        self.poner(escritos.get(clave).map(String::as_str), f, registro, nombre, obligatorio)
    }

    fn linea(&mut self, campos: &[&str]) {
        self.lineas.push(campos.join("|"));
    }
}

const P: &str = "PEDIMENTO";
const IMP: &str = "DATOS DEL IMPORTADOR/EXPORTADOR";
const PROV: &str = "DATOS DEL PROVEEDOR O COMPRADOR";
const PART: &str = "PARTIDAS";

pub fn armar(bloques: &[Bloque], escritos: &BTreeMap<String, String>) -> M3 {
    let mut a = Armado { bloques, escritos, lineas: Vec::new(), pendientes: Vec::new() };
    let [patente, num, despacho] = registro_500(&mut a);
    registro_501(&mut a, &patente, &num, &despacho);
    registro_502(&mut a, &num);
    registros_503_y_504(&mut a, &num);
    registros_505_y_506(&mut a, &num);
    registros_509_y_510(&mut a, &num);
    registro_511(&mut a, &num);
    let fraccion = registro_551(&mut a, &num);
    registros_556_y_557(&mut a, &num, &fraccion);
    cerrar(a, &num)
}

/// Devuelve patente, número de pedimento y aduana de despacho: los repiten otros registros.
fn registro_500(a: &mut Armado) -> [String; 3] {
    use F::*;
    let patente = a.escrito("patente", Texto(4), "500", "la patente o autorización", true);
    let num = a.escrito("num_pedimento", Texto(7), "500", "el número de pedimento", true);
    let despacho = a.de(("VALOR DECREMENTABLES", "CLAVE DE LA SECCION ADUANERA DE DESPACHO"), Texto(3), "500", "la aduana de despacho");
    a.linea(&["500", "1", &patente, &num, &despacho, ""]);
    [patente, num, despacho]
}

fn registro_501(a: &mut Armado, patente: &str, num: &str, despacho: &str) {
    use F::*;
    let entrada = a.de((P, "ADUANA E/S"), Texto(3), "501", "la aduana de entrada");
    let curp = a.escrito("curp", Texto(18), "501", "la CURP del importador", false).to_uppercase();
    let rfc = a.de((IMP, "CLAVE EN EL RFC"), Texto(13), "501", "el RFC del importador");
    let agente = a.escrito("agente_curp", Texto(18), "501", "la CURP del agente o representante", true).to_uppercase();
    let tc = a.de((P, "TIPO CAMBIO"), Decimal(4, 5), "501", "el tipo de cambio del dólar");
    let fletes = a.de((IMP, "FLETES"), Pesos, "501", "el importe de fletes");
    let seguros = a.de((IMP, "SEGUROS"), Pesos, "501", "el importe de seguros");
    let otros = a.poner(a.listo(IMP, "OTROS INCREMENTABLES"), Pesos, "501", "el importe de otros incrementables", false);
    let peso = a.de((P, "PESO BRUTO"), Decimal(11, 3), "501", "el peso bruto");
    let salida = a.de((P, "MEDIO DE TRANSPORTE SALIDA"), Texto(2), "501", "el transporte de salida");
    let arribo = a.de((P, "MEDIO DE TRANSPORTE ARRIBO"), Texto(2), "501", "el transporte de arribo");
    let llegada = a.de((P, "MEDIO DE TRANSPORTE ENTRADA/SALIDA"), Texto(2), "501", "el transporte de entrada");
    let destino = a.de((P, "DESTINO"), Texto(2), "501", "el destino de la mercancía");
    let nombre = a.de((IMP, "NOMBRE, DENOMINACION O RAZON SOCIAL"), Nombre(120), "501", "el nombre del importador");
    let calle = a.escrito("calle", Texto(80), "501", "la calle del importador", true);
    let interior = a.escrito("num_interior", Texto(10), "501", "el número interior", false);
    let exterior = a.escrito("num_exterior", Texto(10), "501", "el número exterior", true);
    let cp = a.escrito("codigo_postal", Texto(10), "501", "el código postal", true);
    let municipio = a.escrito("municipio", Texto(80), "501", "el municipio", true);
    let factura_rfc = a.escrito("agente_rfc", Texto(13), "501", "el RFC de quien factura el despacho", true).to_uppercase();
    // La entidad pide una clave de 3 letras que el Anexo 22 no enlista: es opcional y va vacía.
    a.linea(&[
        "501", patente, num, despacho, "1", "A1", &entrada, &curp, &rfc, &agente, &tc, &fletes, &seguros, "", &otros, "", &peso,
        &salida, &arribo, &llegada, &destino, &nombre, &calle, &interior, &exterior, &cp, &municipio, "", "MEX", &factura_rfc, "", "", "",
        "", "",
    ]);
    a.pendientes.push("Registro 501: embalajes y decrementables. La app no los pide y van vacíos; escribe 0 o su importe.".into());
}

fn registro_502(a: &mut Armado, num: &str) {
    use F::*;
    if ["transporte_id", "transportista", "transporte_pais", "transportista_rfc"].iter().any(|k| a.escritos.contains_key(*k)) {
        let rfc = a.escrito("transportista_rfc", Texto(13), "502", "el RFC del transportista", false).to_uppercase();
        let nombre = a.escrito("transportista", Nombre(120), "502", "el nombre del transportista", true);
        let pais = a.escrito("transporte_pais", Texto(3), "502", "el país del transporte", true);
        let id = a.escrito("transporte_id", Nombre(30), "502", "la identificación del transporte", true);
        a.linea(&["502", num, &rfc, "", &nombre, &pais, &id, "", ""]);
    } else {
        a.pendientes.push("Registro 502: transporte. Es obligatorio por carretera, tren o mar.".into());
    }
}

/// Guía y contenedores.
fn registros_503_y_504(a: &mut Armado, num: &str) {
    use F::*;
    let guia = a.escrito("guia", Nombre(20), "503", "la guía o conocimiento de embarque", true).replace(' ', "");
    let tipo = a.escrito("guia_tipo", Texto(1), "503", "el tipo de guía", true);
    if !guia.is_empty() {
        a.linea(&["503", num, &guia, &tipo]);
    }

    let contenedores = a.escritos.get("contenedor").map(String::as_str).unwrap_or_default();
    for c in contenedores.split([',', ';']).map(str::trim).filter(|c| !c.is_empty()) {
        let partes: Vec<&str> = c.split_whitespace().collect();
        match partes[..] {
            [numero, tipo] if tipo.len() <= 2 && tipo.bytes().all(|b| b.is_ascii_digit()) => {
                let numero = a.poner(Some(numero), Nombre(12), "504", "el número del contenedor", true).replace(' ', "");
                a.linea(&["504", num, &numero, tipo]);
            }
            _ => a.pendientes.push(format!("Registro 504: escribe «{c}» como número y clave de tipo, por ejemplo MSCU1234567 1.")),
        }
    }
}

/// Factura y fechas.
fn registros_505_y_506(a: &mut Armado, num: &str) {
    use F::*;
    // Con acuse de valor, los demás datos de la factura van vacíos: ya se transmitieron.
    let acuse = a.de((PROV, "NÚMERO DE ACUSE DE VALOR"), Texto(40), "505", "el acuse de valor");
    let incoterm = a.de((PROV, "INCOTERM"), Texto(3), "505", "el Incoterm");
    let proveedor = a.de((PROV, "NOMBRE, DENOMINACION O RAZON SOCIAL"), Texto(120), "505", "el nombre del proveedor");
    a.linea(&["505", num, "", &acuse, &incoterm, "", "", "", "", "", "S/N", &proveedor, "", "", "", "", ""]);

    for (tipo, campo, nombre) in [("1", "ENTRADA", "la fecha de entrada"), ("2", "PAGO", "la fecha de pago")] {
        let fecha = a.de(("FECHAS", campo), Fecha, "506", nombre);
        if !fecha.is_empty() {
            a.linea(&["506", num, tipo, &fecha]);
        }
    }
}

fn registros_509_y_510(a: &mut Armado, num: &str) {
    use F::*;
    // DTA: el único renglón a nivel pedimento que la app conoce con su clave.
    let bloques = a.bloques;
    let dta = |campo: &str| {
        let filas = bloques.iter().find(|b| b.titulo == "CUADRO DE LIQUIDACION").map(|b| &b.filas)?;
        let fila = filas.iter().find(|f| f[0].campo == "CONCEPTO" && f[0].valor == "DTA")?;
        fila.iter().find(|d| d.campo == campo).filter(|d| d.situacion == Situacion::Listo).map(|d| d.valor.as_str())
    };
    let causa_dta = bloques.iter().any(|b| b.titulo == "CUADRO DE LIQUIDACION" && b.filas.iter().any(|f| f[0].valor == "DTA"));
    if causa_dta {
        let tasa = a.de(("TASAS A NIVEL PEDIMENTO", "TASA"), Decimal(5, 10), "509", "la tasa del DTA");
        let tipo = a.de(("TASAS A NIVEL PEDIMENTO", "CVE. T. TASA"), Texto(2), "509", "el tipo de tasa del DTA");
        a.linea(&["509", num, "1", &tasa, &tipo]);
        let pago = a.poner(dta("F.P."), Texto(3), "510", "la forma de pago del DTA", true);
        let importe = a.poner(dta("IMPORTE"), Contribucion, "510", "el importe del DTA", true);
        a.linea(&["510", num, "1", &pago, &importe]);
    }
    a.pendientes.push("Registros 509 y 510: prevalidación (clave 15) e IVA de prevalidación (clave 23). Los pone tu agente aduanal.".into());
}

/// Observaciones, en renglones de 120 letras.
fn registro_511(a: &mut Armado, num: &str) {
    use F::*;
    if let Some(texto) = a.escritos.get("observaciones") {
        match formato(texto, Nombre(500)) {
            Ok(t) => {
                for (i, trozo) in t.chars().collect::<Vec<_>>().chunks(120).enumerate() {
                    let trozo: String = trozo.iter().collect();
                    a.linea(&["511", num, &(i + 1).to_string(), trozo.trim()]);
                }
            }
            Err(motivo) => a.pendientes.push(format!("Registro 511: observaciones {motivo}.")),
        }
    }
}

/// La partida. Devuelve la fracción: la repiten sus contribuciones.
fn registro_551(a: &mut Armado, num: &str) -> String {
    use F::*;
    let fraccion = a.de((PART, "FRACCION"), Texto(8), "551", "la fracción");
    let nico = a.de((PART, "SUBD. / NÚM. IDENTIFICACIÓN COMERCIAL"), Texto(2), "551", "el NICO");
    let descripcion = a.de((PART, "DESCRIPCION"), Texto(250), "551", "la descripción");
    let unitario = a.de((PART, "PRECIO UNIT."), Decimal(10, 5), "551", "el precio unitario");
    let aduana = a.de((PART, "VAL. ADU/USD"), Pesos, "551", "el valor en aduana completo");
    let pagado = a.de((PART, "IMP. PRECIO PAG."), Pesos, "551", "el precio pagado");
    let cifra = |b, c| a.listo(b, c).and_then(|v| numero(v).ok().flatten());
    let dolares = cifra(PART, "IMP. PRECIO PAG.").zip(cifra(P, "TIPO CAMBIO")).and_then(|(v, tc)| v.checked_div(tc)).map(|n| n.round_dp(6).to_string());
    let dolares = a.poner(dolares.as_deref(), Decimal(12, 2), "551", "el valor en dólares", true);
    let umc_n = a.de((PART, "CANTIDAD UMC"), Decimal(12, 3), "551", "la cantidad de la factura");
    let umc = a.de((PART, "UMC"), Texto(2), "551", "la unidad de la factura");
    let umt_n = a.de((PART, "CANTIDAD UMT"), Decimal(13, 5), "551", "la cantidad en la unidad de la tarifa");
    let umt = a.de((PART, "UMT"), Texto(2), "551", "la unidad de la tarifa");
    let vinculo = a.de((PART, "VINC."), Texto(1), "551", "la vinculación");
    let metodo = a.de((PART, "MET. VAL."), Texto(2), "551", "el método de valoración");
    let marca = a.escrito("marca", Texto(80), "551", "la marca", false);
    let modelo = a.escrito("modelo", Texto(80), "551", "el modelo", false);
    let origen = a.de((PART, "P. O/D"), Texto(3), "551", "el país de origen");
    let vendedor = a.de((PART, "P. V/C"), Texto(3), "551", "el país vendedor");
    a.linea(&[
        "551", num, &fraccion, "1", &nico, &descripcion, &unitario, &aduana, &pagado, &dolares, &umc_n, &umc, &umt_n, &umt, "", &vinculo,
        &metodo, "", &marca, &modelo, &origen, &vendedor, "", "", "", "",
    ]);
    fraccion
}

fn registros_556_y_557(a: &mut Armado, num: &str, fraccion: &str) {
    use F::*;
    // Una fila por contribución: CON., TASA, T.T., F.P. e IMPORTE.
    let bloques = a.bloques;
    let filas = bloques.iter().filter(|b| b.titulo == PART).flat_map(|b| b.filas.iter().filter(|f| f[0].campo == "CON."));
    let mut importes = Vec::new();
    for fila in filas {
        let nombre = &fila[0].valor;
        let valor = |i: usize| Some(&fila[i]).filter(|d| d.situacion == Situacion::Listo).map(|d| d.valor.as_str());
        let cero = |i: usize| valor(i).and_then(|v| numero(v).ok().flatten()).is_some_and(|n| n.is_zero());
        // Con tasa o importe 0 no se declara el registro.
        if cero(1) || cero(4) {
            continue;
        }
        let Some(clave) = contribucion(nombre) else {
            a.pendientes.push(format!("Registros 556 y 557: {nombre}. Falta su clave del Apéndice 12."));
            continue;
        };
        let tasa = a.poner(valor(1), Decimal(5, 10), "556", &format!("la tasa de {nombre}"), true);
        let tipo = a.poner(valor(2), Texto(2), "556", &format!("el tipo de tasa de {nombre}"), true);
        a.linea(&["556", num, fraccion, "1", clave, &tasa, &tipo]);
        let pago = a.poner(valor(3), Texto(3), "557", &format!("la forma de pago de {nombre}"), true);
        let importe = a.poner(valor(4), Contribucion, "557", &format!("el importe de {nombre}"), true);
        importes.push(["557", num, fraccion, "1", clave, &pago, &importe].join("|"));
    }
    a.lineas.append(&mut importes);
}

/// Firma, fin de archivo y paso a bytes.
fn cerrar(mut a: Armado, num: &str) -> M3 {
    use F::*;
    a.pendientes.push("Registros 507, 553 y 554: identificadores del Apéndice 8, permisos y NOM. La app no los llena.".into());

    let figura = a.escrito("agente_figura", Texto(1), "800", "quién firma", true);
    a.linea(&["800", num, &figura, "", ""]);
    let registros = a.lineas.len().to_string();
    a.linea(&["801", "", "1", &registros, ""]);
    a.pendientes.push("Registro 800: la e.firma y el número de serie de su certificado. Los pone quien firma.".into());
    a.pendientes.push("Registro 801: el nombre del archivo (mppppnnn.ddd) y la clave del prevalidador. Los pone quien transmite.".into());

    let texto = a.lineas.join("\n") + "\n";
    if texto.contains(['ñ', 'Ñ']) {
        a.pendientes.push("El archivo lleva la letra Ñ en ISO-8859-1. Confirma con tu prevalidador que la acepta.".into());
    }
    // Todo es ASCII salvo la Ñ, que en ISO-8859-1 ocupa un byte.
    M3 { datos: texto.chars().map(|c| c as u8).collect(), pendientes: a.pendientes }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn formatos() {
        let f = |v, t| formato(v, t).unwrap_or_else(|e| e.into());
        assert_eq!(f("Cía. Ñandú, S.A. | \"X\"", F::Texto(120)), "Cia. Ñandu, S.A. X");
        assert_eq!(f("Placas AB-12_3", F::Nombre(30)), "Placas AB 12 3");
        assert_eq!(f("522,523.50", F::Pesos), "522524");
        assert_eq!((f("100.50", F::Contribucion), f("100.51", F::Contribucion)), ("100".into(), "101".into()));
        assert_eq!(f("17.245", F::Decimal(4, 5)), "17.24500");
        assert_eq!(f("5/1/2026", F::Fecha), "05012026");
        assert!(formato("12345", F::Texto(4)).is_err() && formato("深圳", F::Texto(9)).is_err());
        assert!(formato("0.001", F::Decimal(12, 2)).is_err(), "un importe conocido no se vuelve cero");
        assert!(formato("12345.6", F::Decimal(4, 5)).is_err());
    }
}
