//! Cálculo de la liquidación. Sin interfaz ni archivos.
//!
//! Regla: "desconocido" y "0" son cosas distintas. Un dato que falta nunca vale 0 en silencio.
//! Las tasas y cuotas fijas vienen de la versión web y están POR VALIDAR por un agente aduanal.
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Deserialize;
use std::collections::HashMap;

/// Único año para el que la app tiene la cuota mínima del DTA.
pub const ANIO_DTA: i32 = 2026;
/// $461.61 (LFD art. 49, fracción III), ajustado a pesos según el art. 6o.
pub const DTA_MINIMO: i64 = 462;
/// Prevalidación 310, contraprestación 290 e IVA 96.
const PRV_CNT: i64 = 696;
const LIMITE: i64 = 1_000_000_000;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estado {
    /// Todavía no hay captura: "—".
    Vacio,
    Completo,
    /// Hay un importe, pero le falta algo.
    Parcial,
    /// La app sabe que necesita un dato y no lo tiene.
    Falta,
}

#[derive(Clone, Debug)]
pub struct Renglon {
    pub estado: Estado,
    pub importe: Option<Decimal>,
    pub detalle: String,
    pub capturado: bool,
}

#[derive(Clone, Default)]
pub struct Gasto {
    pub importe: Option<Decimal>,
    /// Vacía si no se eligió.
    pub moneda: String,
    pub tipo_cambio: Option<Decimal>,
}

impl Gasto {
    /// El importe por su tipo de cambio: el propio, o el de la factura si comparten moneda.
    pub fn en_pesos(&self, e: &Entrada) -> Option<Decimal> {
        let importe = self.importe?;
        if importe.is_zero() {
            return Some(importe);
        }
        let tc = match self.moneda.as_str() {
            "" => None,
            "MXN" => Some(Decimal::ONE),
            m if m == e.moneda => e.tipo_cambio,
            _ => self.tipo_cambio,
        };
        importe.checked_mul(tc?)
    }
}

#[derive(Clone, Debug)]
pub enum Igi {
    Tasa(Decimal),
    Especial(String),
    Prohibida,
}

#[derive(Clone, Debug)]
pub struct CuotaPais {
    pub aplica: bool,
    /// `None` cuando la cuota no es un porcentaje del valor.
    pub tasa: Option<Decimal>,
    pub texto: String,
}

/// Lo que el acuerdo dice de una fracción en un año.
#[derive(Clone, PartialEq, Debug)]
pub enum Preferencia {
    Tasa(Decimal),
    /// El acuerdo mantiene la tasa general.
    General,
    /// No hay una sola tasa posible: el texto dice por qué.
    Falta(String),
}

/// Trato preferencial que eligió la persona. La app nunca lo aplica por su cuenta.
#[derive(Clone, Debug)]
pub struct Trato {
    pub tratado: String,
    pub tasa: Preferencia,
    /// Exento del DTA. Si no, paga la cuota fija.
    pub sin_dta: bool,
    pub fuente: String,
}

#[derive(Clone, Debug)]
pub struct Mercancia {
    pub igi: Igi,
    pub trato: Option<Trato>,
    /// La fracción figura en el listado de cuotas compensatorias.
    pub con_cuota: bool,
    pub cuota: Option<CuotaPais>,
}

impl Mercancia {
    /// El porcentaje de IGI que se aplica, si hay uno solo.
    pub fn tasa_igi(&self) -> Option<Decimal> {
        let general = match &self.igi {
            Igi::Tasa(t) => Some(*t),
            _ => None,
        };
        match (&self.igi, self.trato.as_ref().map(|t| &t.tasa)) {
            (Igi::Prohibida, _) | (_, Some(Preferencia::Falta(_))) => None,
            // Nadie paga más por usar el tratado.
            (_, Some(Preferencia::Tasa(p))) => Some(general.map_or(*p, |g| g.min(*p))),
            _ => general,
        }
    }
}

/// Un bien que causa IEPS (LIEPS art. 2o., fracción I). Lo elige la persona: la fracción no basta.
#[derive(Clone, Debug, Deserialize)]
pub struct Bien {
    pub clave: String,
    pub nombre: String,
    inciso: String,
    /// Porcentaje sobre la base del art. 14.
    tasa: Option<Decimal>,
    /// Pesos por unidad, según el año.
    cuota: HashMap<i32, Decimal>,
    /// Qué se cuenta para la cuota. Vacía si solo hay tasa.
    pub unidad: String,
    /// Cuántas unidades equivalen a una cuota.
    divisor: Decimal,
}

#[derive(Default)]
pub struct Entrada {
    pub mercancia: Option<Mercancia>,
    pub hay_pais: bool,
    pub anio: Option<i32>,
    /// En la unidad de la factura, igual que el precio.
    pub cantidad: Option<Decimal>,
    /// Esa unidad, en plural. Vacía si no se sabe.
    pub unidad: String,
    pub precio: Option<Decimal>,
    pub moneda: String,
    pub tipo_cambio: Option<Decimal>,
    pub incoterm: String,
    /// Qué gastos suma el Incoterm: flete, seguro, otros.
    pub suma: [bool; 3],
    pub gastos: [Gasto; 3],
    pub bien: Option<Bien>,
    /// Cantidad para la cuota del IEPS, en la unidad del bien.
    pub cantidad_ieps: Option<Decimal>,
    /// Importes en pesos que escribió la persona: IGI, cuota, IEPS, DTA.
    pub capturas: [Option<Decimal>; 4],
}

pub struct Total {
    pub titulo: &'static str,
    pub importe: Option<Decimal>,
    pub nota: String,
}

pub struct Liquidacion {
    /// Los nueve renglones, en orden.
    pub renglones: [Renglon; 9],
    pub total: Total,
}

/// Número escrito con punto decimal. La coma solo separa miles: "28,50" es un error, no 2850.
pub fn numero(texto: &str) -> Result<Option<Decimal>, &'static str> {
    let t = texto.trim().trim_start_matches('$').trim();
    if t.is_empty() {
        return Ok(None);
    }
    let (entero, decimales) = t.split_once('.').unwrap_or((t, ""));
    let cifras = |s: &str| s.chars().all(|c| c.is_ascii_digit());
    let miles = entero.split(',').enumerate().all(|(i, g)| {
        cifras(g) && (!entero.contains(',') || if i == 0 { (1..=3).contains(&g.len()) } else { g.len() == 3 })
    });
    if !miles || !cifras(decimales) || (entero.is_empty() && decimales.is_empty()) {
        return Err("Escribe un número. Usa punto para decimales.");
    }
    match t.replace(',', "").parse::<Decimal>() {
        Ok(n) if n <= Decimal::from(LIMITE) => Ok(Some(n.normalize())),
        _ => Err("El número es demasiado grande."),
    }
}

/// Fecha dd/mm/aaaa. Devuelve el año.
pub fn anio(texto: &str) -> Result<Option<i32>, &'static str> {
    let t = texto.trim();
    if t.is_empty() {
        return Ok(None);
    }
    let partes: Vec<&str> = t.split('/').collect();
    let leida = match partes[..] {
        [d, m, a] if a.len() == 4 => d.parse::<u32>().ok().zip(m.parse::<u32>().ok()).zip(a.parse::<i32>().ok()),
        _ => None,
    };
    let Some(((d, m), a)) = leida else {
        return Err("Usa dd/mm/aaaa.");
    };
    let bisiesto = a % 4 == 0 && (a % 100 != 0 || a % 400 == 0);
    let dias = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if bisiesto => 29,
        2 => 28,
        _ => 0,
    };
    if d == 0 || d > dias {
        return Err("Esa fecha no existe.");
    }
    Ok(Some(a))
}

/// "$1,234.50".
pub fn pesos(n: Decimal) -> String {
    format!("${}", miles(n, 2))
}

pub fn miles(n: Decimal, decimales: u32) -> String {
    let n = n.round_dp_with_strategy(decimales, RoundingStrategy::MidpointAwayFromZero);
    let texto = format!("{n:.*}", decimales as usize);
    let (entero, resto) = texto.split_once('.').unwrap_or((&texto, ""));
    let mut grupos = String::new();
    for (i, c) in entero.chars().enumerate() {
        if i > 0 && (entero.len() - i) % 3 == 0 {
            grupos.push(',');
        }
        grupos.push(c);
    }
    if resto.is_empty() {
        grupos
    } else {
        format!("{grupos}.{resto}")
    }
}

/// Cuántos decimales se escribieron, hasta 20. `Decimal` da formato en 32 caracteres: con `LIMITE`, más no caben y falla.
pub fn decimales(texto: &str) -> u32 {
    texto.trim().split_once('.').map_or(0, |(_, d)| d.len().min(20) as u32)
}

/// Lo escrito con separador de miles y sus mismos decimales. Lo que no es un número queda igual.
pub fn con_miles(texto: &str) -> String {
    match numero(texto) {
        Ok(Some(n)) => miles(n, decimales(texto)),
        _ => texto.to_string(),
    }
}

fn renglon(estado: Estado, importe: Option<Decimal>, detalle: impl Into<String>) -> Renglon {
    Renglon {
        estado,
        importe,
        detalle: detalle.into(),
        capturado: false,
    }
}

fn vacio(detalle: impl Into<String>) -> Renglon {
    renglon(Estado::Vacio, None, detalle)
}

fn falta(detalle: impl Into<String>) -> Renglon {
    renglon(Estado::Falta, None, detalle)
}

fn valor_comercial(e: &Entrada) -> Renglon {
    let tc = if e.moneda == "MXN" { Some(Decimal::ONE) } else { e.tipo_cambio };
    match (e.cantidad, e.precio, tc) {
        (Some(c), Some(p), Some(tc)) if !e.moneda.is_empty() => {
            match c.checked_mul(p).and_then(|v| v.checked_mul(tc)) {
                Some(v) => renglon(
                    Estado::Completo,
                    Some(v),
                    format!(
                        "{}{}{} × {} {}{}",
                        miles(c, c.scale()),
                        if e.unidad.is_empty() { "" } else { " " },
                        e.unidad,
                        miles(p, p.scale().max(2)),
                        e.moneda,
                        if e.moneda == "MXN" { String::new() } else { format!(" × {tc} MXN/{}", e.moneda) },
                    ),
                ),
                None => falta("El resultado es demasiado grande."),
            }
        }
        _ => vacio("Cantidad × precio × tipo de cambio"),
    }
}

/// Suma los gastos que el Incoterm manda sumar y anota lo que falta.
fn incrementables(e: &Entrada, faltan: &mut Vec<String>) -> Renglon {
    const NOMBRES: [&str; 3] = ["el flete", "el seguro", "los otros gastos"];
    const DE: [&str; 3] = ["del flete", "del seguro", "de los otros gastos"];
    let sin_incoterm = e.incoterm.is_empty();
    let mut suma = Decimal::ZERO;
    let mut pendientes: Vec<String> = Vec::new();
    let mut fuera = Vec::new();
    if sin_incoterm {
        pendientes.push("el Incoterm".into());
    }
    for (i, g) in e.gastos.iter().enumerate() {
        if !sin_incoterm && !e.suma[i] {
            if g.importe.is_some_and(|x| !x.is_zero()) {
                fuera.push(NOMBRES[i]);
            }
            continue;
        }
        let Some(importe) = g.importe else {
            // Flete y seguro: vacío es desconocido. Otros gastos son opcionales.
            if !sin_incoterm && i < 2 {
                pendientes.push(NOMBRES[i].into());
            }
            continue;
        };
        if importe.is_zero() {
            continue;
        }
        match g.en_pesos(e) {
            Some(v) => suma += v,
            None if g.moneda.is_empty() => pendientes.push(format!("la moneda {}", DE[i])),
            None => pendientes.push(format!("el tipo de cambio {}", DE[i])),
        }
    }
    let mut detalle = String::from("Cada gasto × su tipo de cambio.");
    if !fuera.is_empty() {
        detalle += &format!(" No se suma {}: ya va en el precio {}.", fuera.join(", "), e.incoterm);
    }
    if !pendientes.is_empty() {
        detalle += &format!(" Falta {}. Escribe 0 si no hay.", pendientes.join(", "));
    }
    let estado = match (pendientes.is_empty(), suma.is_zero()) {
        (true, _) => Estado::Completo,
        (false, false) => Estado::Parcial,
        (false, true) => Estado::Falta,
    };
    faltan.extend(pendientes);
    renglon(estado, (estado != Estado::Falta).then_some(suma), detalle)
}

fn igi(m: &Mercancia, aduana: Decimal) -> Renglon {
    const GENERAL: &str = "Tasa general de la LIGIE, corte 14/10/2026.";
    const ORIGEN: &str = "Exige una certificación de origen válida.";
    let detalle = match (&m.igi, &m.trato) {
        (Igi::Prohibida, _) => return falta("La importación de esta fracción está prohibida."),
        (_, Some(Trato { tratado, tasa: Preferencia::Falta(motivo), .. })) => {
            return falta(format!("{tratado}: {motivo} Captura el importe."));
        }
        (Igi::Especial(texto), None | Some(Trato { tasa: Preferencia::General, .. })) => {
            return falta(format!("Arancel especial: {texto}. Captura el importe."));
        }
        (Igi::Tasa(_), None) => format!("{GENERAL} Con trato preferencial, elígelo aquí o captura el importe."),
        (Igi::Tasa(_), Some(Trato { tratado, tasa: Preferencia::General, .. })) => {
            format!("{GENERAL} El {tratado} no la reduce.")
        }
        (Igi::Tasa(g), Some(Trato { tratado, tasa: Preferencia::Tasa(p), .. })) if g < p => {
            format!("{GENERAL} Es menor que la del {tratado}, de {p} %.")
        }
        (_, Some(t)) => format!("{}. {ORIGEN}", t.fuente),
    };
    let tasa = m.tasa_igi().expect("los casos sin tasa ya salieron");
    renglon(
        Estado::Completo,
        Some(aduana * (tasa / Decimal::ONE_HUNDRED)),
        format!("{} % × (3). {detalle}", tasa.normalize()),
    )
}

fn cuota(e: &Entrada, m: &Mercancia, aduana: Decimal) -> Renglon {
    const LISTADO: &str = "Listado de la SE del 06/01/2026.";
    if !m.con_cuota {
        return renglon(
            Estado::Completo,
            Some(Decimal::ZERO),
            format!("La fracción no figura en el listado. {LISTADO} La cuota depende de la mercancía: confírmalo en el DOF."),
        );
    }
    if !e.hay_pais {
        return falta(format!("La fracción figura en el listado. Elige el país de origen. {LISTADO}"));
    }
    // Los textos del catálogo no siempre terminan en punto.
    let frase = |t: &str| match t.trim_end().trim_end_matches('.') {
        "" => String::new(),
        t => format!("{t}. "),
    };
    match &m.cuota {
        Some(c) if !c.aplica => renglon(Estado::Completo, Some(Decimal::ZERO), format!("{}{LISTADO}", frase(&c.texto))),
        Some(CuotaPais { tasa: Some(t), texto, .. }) => renglon(
            Estado::Completo,
            Some(aduana * (*t / Decimal::ONE_HUNDRED)),
            format!("{t} % × (3). {}{LISTADO} Por validar.", frase(texto)),
        ),
        Some(c) => falta(format!("{}{LISTADO} Captura el importe.", frase(&c.texto))),
        None => falta(format!(
            "La fracción figura en el listado y la app no tiene la cuota de este país. {LISTADO} Captura el importe, o 0 si no aplica."
        )),
    }
}

fn dta(e: &Entrada, aduana: Decimal) -> Renglon {
    // LFD art. 6o.: hasta 50 centavos baja al peso anterior; más de 50, sube al siguiente.
    let ocho_al_millar =
        (aduana * Decimal::new(8, 3)).round_dp_with_strategy(0, RoundingStrategy::MidpointTowardZero);
    let minimo = Decimal::from(DTA_MINIMO);
    match e.mercancia.as_ref().and_then(|m| m.trato.as_ref()) {
        Some(t) if t.sin_dta => {
            return renglon(
                Estado::Completo,
                Some(Decimal::ZERO),
                format!("Exento con el {}: regla 5.1.4 de las RGCE 2026. Exige una certificación de origen válida.", t.tratado),
            );
        }
        Some(t) if e.anio == Some(ANIO_DTA) => {
            return renglon(
                Estado::Completo,
                Some(minimo),
                format!("Cuota fija de {ANIO_DTA} con el {}: art. 49, fracción IV, LFD y regla 5.1.5 de las RGCE 2026.", t.tratado),
            );
        }
        Some(_) if e.anio.is_some() => {
            return falta("La app solo tiene la cuota fija de 2026. Captura el importe.");
        }
        _ => {}
    }
    match e.anio {
        None => falta("Falta la fecha de la operación."),
        Some(ANIO_DTA) => renglon(
            Estado::Completo,
            Some(ocho_al_millar.max(minimo)),
            format!("8 al millar de (3), mínimo ${DTA_MINIMO} ({ANIO_DTA}). Arts. 6o. y 49 LFD, por validar. Si está exenta, escribe 0."),
        ),
        // El mínimo solo se actualiza con la inflación: no llega al doble de un año a otro.
        Some(a) if a == ANIO_DTA + 1 && ocho_al_millar >= minimo * Decimal::TWO => renglon(
            Estado::Completo,
            Some(ocho_al_millar),
            format!("8 al millar de (3). Arts. 6o. y 49 LFD, por validar. La cuota mínima de {a} no influye en este importe. Si está exenta, escribe 0."),
        ),
        Some(a) => falta(format!(
            "La app no tiene la cuota mínima de {a} y puede influir en este importe. Captura el importe."
        )),
    }
}

/// `base`: valor en aduana, IGI, cuota compensatoria y DTA (LIEPS art. 14).
fn ieps(e: &Entrada, base: &[&Renglon]) -> Renglon {
    let Some(b) = &e.bien else {
        return falta("Depende del producto, no solo de la fracción. Elige el bien, o escribe 0 si no causa. Gasolinas y diésel: captura el importe.");
    };
    let anio = match e.anio {
        None => return falta("Falta la fecha de la operación."),
        Some(a @ (2026 | 2027)) => a,
        Some(_) => return falta("La app tiene las tasas y cuotas de 2026 y 2027. Captura el importe."),
    };
    let mut importe = Decimal::ZERO;
    let mut cuenta = Vec::new();
    let mut estado = Estado::Completo;
    if let Some(t) = b.tasa {
        importe += base.iter().filter_map(|r| r.importe).sum::<Decimal>() * (t / Decimal::ONE_HUNDRED);
        cuenta.push(format!("{t} % × (3 + 4 + 5 + 7)"));
        if base.iter().any(|r| r.estado != Estado::Completo) {
            estado = Estado::Parcial;
        }
    }
    if let Some(cuota) = b.cuota.get(&anio) {
        let Some(cantidad) = e.cantidad_ieps else {
            return falta(format!("Falta la cantidad: {}.", b.unidad));
        };
        importe += cantidad / b.divisor * cuota;
        let entre = if b.divisor == Decimal::ONE { String::new() } else { format!(" ÷ {}", b.divisor) };
        cuenta.push(format!("${cuota} × {} {}{entre}", miles(cantidad, cantidad.scale()), b.unidad));
    }
    renglon(
        estado,
        Some(importe),
        format!("{}. {}, {anio}. LIEPS arts. 2o., fr. I, inciso {}, y 14. Por validar.", cuenta.join(" + "), b.nombre, b.inciso),
    )
}

fn prohibida(e: &Entrada) -> bool {
    matches!(e.mercancia, Some(Mercancia { igi: Igi::Prohibida, .. }))
}

/// El importe que escribió la persona gana al calculado. No revive una importación prohibida.
fn o_captura(e: &Entrada, i: usize, r: Renglon) -> Renglon {
    match e.capturas[i].filter(|_| !(i == 0 && prohibida(e))) {
        Some(c) => Renglon {
            estado: Estado::Completo,
            importe: Some(c),
            detalle: format!("Importe que escribiste. {}", r.detalle),
            capturado: true,
        },
        None => r,
    }
}

/// `base`: valor en aduana, IGI, cuota compensatoria, IEPS y DTA.
fn iva(base: &[&Renglon]) -> Renglon {
    let suma: Decimal = base.iter().filter_map(|r| r.importe).sum();
    let completo = base.iter().all(|r| r.estado == Estado::Completo);
    renglon(
        if completo { Estado::Completo } else { Estado::Parcial },
        Some(suma * Decimal::new(16, 2)),
        "16 % × (3 a 7). Art. 27 LIVA, por validar. Sin estímulo fronterizo.",
    )
}

fn prv(aduana: Option<Decimal>) -> Renglon {
    match aduana {
        Some(_) => renglon(
            Estado::Completo,
            Some(Decimal::from(PRV_CNT)),
            "Prevalidación $310, contraprestación $290 e IVA $96. Sin fuente citada, por validar.",
        ),
        None => vacio("Cuota fija, por validar"),
    }
}

/// `contribuciones`: IGI, cuota, IEPS, DTA, IVA y PRV.
fn total(e: &Entrada, contribuciones: &[&Renglon], estado_aduana: Estado, faltan: &[String]) -> Total {
    if prohibida(e) {
        Total { titulo: "Sin total", importe: None, nota: "La importación está prohibida".into() }
    } else if e.mercancia.is_none() || estado_aduana == Estado::Vacio {
        let nota = match (e.mercancia.is_none(), estado_aduana == Estado::Vacio) {
            (true, true) => "Faltan la mercancía y el valor",
            (true, false) => "Falta la mercancía",
            _ => "Falta el valor",
        };
        Total { titulo: "Sin total", importe: None, nota: nota.into() }
    } else {
        let suma: Decimal = contribuciones.iter().filter_map(|r| r.importe).sum();
        let completo = faltan.is_empty() && estado_aduana == Estado::Completo;
        Total {
            titulo: if completo { "Total" } else { "Total parcial" },
            importe: Some(suma.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)),
            nota: if completo { String::new() } else { format!("Falta: {}", faltan.join(", ")) },
        }
    }
}

pub fn liquidar(e: &Entrada) -> Liquidacion {
    let mut faltan = Vec::new();
    let comercial = valor_comercial(e);
    let hay_gastos = e.gastos.iter().any(|g| g.importe.is_some());
    let gastos = if comercial.importe.is_none() && !hay_gastos {
        vacio("Cada gasto × su tipo de cambio")
    } else {
        incrementables(e, &mut faltan)
    };

    let aduana = comercial.importe.map(|v| v + gastos.importe.unwrap_or_default());
    let estado_aduana = match (aduana, gastos.estado) {
        (None, _) => Estado::Vacio,
        (_, Estado::Completo) => Estado::Completo,
        _ => Estado::Parcial,
    };
    let en_aduana = renglon(estado_aduana, aduana, "(1) + (2)");

    // Renglones 4 a 7: se calculan o se capturan.
    let calculado = |i: usize| -> Renglon {
        let Some(v) = aduana else {
            return vacio("");
        };
        let mut r = match (i, &e.mercancia) {
            (3, _) => dta(e, v),
            (_, None) => return vacio(""),
            (0, Some(m)) => igi(m, v),
            (_, Some(m)) => cuota(e, m, v),
        };
        if estado_aduana == Estado::Parcial && r.estado == Estado::Completo {
            r.estado = Estado::Parcial;
        }
        o_captura(e, i, r)
    };
    let [igi, cuota, dta] = [0, 1, 3].map(calculado);
    let ieps = if aduana.is_none() || e.mercancia.is_none() {
        vacio("")
    } else {
        o_captura(e, 2, ieps(e, &[&en_aduana, &igi, &cuota, &dta]))
    };

    let iva = if aduana.is_none() || e.mercancia.is_none() {
        vacio("16 % × (3 a 7)")
    } else {
        iva(&[&en_aduana, &igi, &cuota, &ieps, &dta])
    };
    let prv = prv(aduana);

    for (r, nombre) in [(&igi, "IGI"), (&cuota, "cuota compensatoria"), (&ieps, "IEPS"), (&dta, "DTA")] {
        if r.estado == Estado::Falta {
            faltan.push(nombre.into());
        }
    }

    let total = total(e, &[&igi, &cuota, &ieps, &dta, &iva, &prv], estado_aduana, &faltan);

    Liquidacion {
        renglones: [comercial, gastos, en_aduana, igi, cuota, ieps, dta, iva, prv],
        total,
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn n(s: &str) -> Option<Decimal> {
        numero(s).unwrap()
    }

    fn gasto(importe: &str) -> Gasto {
        Gasto { importe: n(importe), moneda: "USD".into(), tipo_cambio: None }
    }

    /// Caso de regresión de CLAUDE.md. No es un cálculo validado.
    fn regresion() -> Entrada {
        Entrada {
            mercancia: Some(Mercancia {
                igi: Igi::Tasa(Decimal::from(35)),
                trato: None,
                con_cuota: true,
                cuota: Some(CuotaPais { aplica: true, tasa: None, texto: "USD por tonelada.".into() }),
            }),
            hay_pais: true,
            anio: Some(2026),
            cantidad: n("1000"),
            unidad: "kilos".into(),
            precio: n("28.50"),
            moneda: "USD".into(),
            tipo_cambio: n("17.2450"),
            incoterm: "FOB".into(),
            suma: [true; 3],
            gastos: [gasto("1500"), gasto("220"), gasto("80")],
            bien: None,
            cantidad_ieps: None,
            capturas: [None; 4],
        }
    }

    fn importes(l: &Liquidacion) -> Vec<String> {
        l.renglones.iter().map(|r| r.importe.map(pesos).unwrap_or_default()).collect()
    }

    #[test]
    fn caso_de_regresion() {
        let l = liquidar(&regresion());
        assert_eq!(
            importes(&l),
            ["$491,482.50", "$31,041.00", "$522,523.50", "$182,883.23", "", "", "$4,180.00", "$113,533.88", "$696.00"]
        );
        assert_eq!(l.total.titulo, "Total parcial");
        assert_eq!(l.total.importe, Some(Decimal::from(301293)));
        assert_eq!(l.total.nota, "Falta: cuota compensatoria, IEPS");
    }

    #[test]
    fn capturar_cero_completa_el_total() {
        let mut e = regresion();
        e.capturas = [None, Some(Decimal::ZERO), Some(Decimal::ZERO), None];
        let l = liquidar(&e);
        assert_eq!(l.total.titulo, "Total");
        assert_eq!(l.total.importe, Some(Decimal::from(301293)));
    }

    #[test]
    fn flete_vacio_no_vale_cero() {
        let mut e = regresion();
        e.gastos[0].importe = None;
        e.capturas = [None, Some(Decimal::ZERO), Some(Decimal::ZERO), None];
        let l = liquidar(&e);
        assert_eq!(l.renglones[1].estado, Estado::Parcial);
        assert_eq!(l.renglones[3].estado, Estado::Parcial);
        assert_eq!(l.total.titulo, "Total parcial");
        assert!(l.total.nota.contains("el flete"), "{}", l.total.nota);
        e.gastos[0].importe = n("0");
        assert_eq!(liquidar(&e).total.titulo, "Total");
    }

    #[test]
    fn el_incoterm_decide_que_se_suma() {
        let mut e = regresion();
        e.incoterm = "CIF".into();
        e.suma = [false; 3];
        let l = liquidar(&e);
        assert_eq!(l.renglones[2].importe.map(pesos).unwrap(), "$491,482.50");
        assert!(l.renglones[1].detalle.contains("No se suma el flete"));
        e.incoterm = String::new();
        assert_eq!(liquidar(&e).total.titulo, "Total parcial");
    }

    #[test]
    fn otra_moneda_pide_su_tipo_de_cambio() {
        let mut e = regresion();
        e.gastos[0].moneda = "EUR".into();
        let l = liquidar(&e);
        assert!(l.total.nota.contains("el tipo de cambio del flete"), "{}", l.total.nota);
        e.gastos[0].tipo_cambio = n("20");
        assert_eq!(liquidar(&e).renglones[1].importe.map(pesos).unwrap(), "$35,173.50");
    }

    #[test]
    fn huecos_que_no_se_rellenan() {
        let mut e = regresion();
        e.anio = Some(2028);
        assert_eq!(liquidar(&e).renglones[6].estado, Estado::Falta);
        e.hay_pais = false;
        assert_eq!(liquidar(&e).renglones[4].estado, Estado::Falta);
        e.mercancia.as_mut().unwrap().igi = Igi::Especial("AMX".into());
        assert_eq!(liquidar(&e).renglones[3].estado, Estado::Falta);
        e.mercancia.as_mut().unwrap().igi = Igi::Prohibida;
        e.capturas = [Some(Decimal::ZERO); 4];
        let l = liquidar(&e);
        assert_eq!((l.total.titulo, l.total.importe), ("Sin total", None));
    }

    #[test]
    fn dta_minimo_y_ajuste_a_pesos() {
        let dta = |valor: &str, anio| {
            let r = dta(&Entrada { anio: Some(anio), ..Default::default() }, n(valor).unwrap());
            (r.estado, r.importe.map(pesos).unwrap_or_default())
        };
        assert_eq!(dta("1000", 2026), (Estado::Completo, "$462.00".into()));
        // 1,000.50 baja y 1,000.504 sube.
        assert_eq!(dta("125062.50", 2026).1, "$1,000.00");
        assert_eq!(dta("125063", 2026).1, "$1,001.00");
        // Sin la cuota de 2027, solo se calcula si el mínimo no puede influir.
        assert_eq!(dta("125062.50", 2027), (Estado::Completo, "$1,000.00".into()));
        assert_eq!(dta("100000", 2027).0, Estado::Falta);
        assert_eq!(dta("125062.50", 2025).0, Estado::Falta);
    }

    #[test]
    fn el_trato_cambia_igi_y_dta() {
        let mut e = regresion();
        let calcula = |e: &mut Entrada, tasa, sin_dta| {
            e.mercancia.as_mut().unwrap().trato =
                Some(Trato { tratado: "T-MEC".into(), tasa, sin_dta, fuente: "Fuente".into() });
            let l = liquidar(e);
            [3, 6].map(|i| (l.renglones[i].estado, l.renglones[i].importe.map(pesos).unwrap_or_default()))
        };
        let igual = |importe: &str| (Estado::Completo, importe.to_string());
        assert_eq!(calcula(&mut e, Preferencia::Tasa(Decimal::ZERO), true), [igual("$0.00"), igual("$0.00")]);
        assert_eq!(calcula(&mut e, Preferencia::Tasa(Decimal::from(10)), false), [igual("$52,252.35"), igual("$462.00")]);
        // Nunca más que la tasa general.
        assert_eq!(calcula(&mut e, Preferencia::Tasa(Decimal::from(40)), false)[0], igual("$182,883.23"));
        assert_eq!(calcula(&mut e, Preferencia::General, false)[0], igual("$182,883.23"));
        // Varias tasas posibles: falta, nunca 0.
        assert_eq!(calcula(&mut e, Preferencia::Falta("Hay varias.".into()), true)[0], (Estado::Falta, String::new()));
        // Un arancel especial se queda sin dato, salvo que el tratado fije la tasa.
        e.mercancia.as_mut().unwrap().igi = Igi::Especial("AMX".into());
        assert_eq!(calcula(&mut e, Preferencia::General, false)[0].0, Estado::Falta);
        assert_eq!(calcula(&mut e, Preferencia::Tasa(Decimal::ZERO), false)[0], igual("$0.00"));
        e.mercancia.as_mut().unwrap().igi = Igi::Prohibida;
        assert_eq!(calcula(&mut e, Preferencia::Tasa(Decimal::ZERO), true)[0].0, Estado::Falta);
        e.anio = Some(2027);
        assert_eq!(calcula(&mut e, Preferencia::General, false)[1].0, Estado::Falta);
    }

    #[test]
    fn ieps_por_tasa_por_cuota_y_ambas() {
        let bien = |tasa, cuota: &str, divisor: &str| {
            Some(Bien {
                clave: "X".into(),
                nombre: "Bien".into(),
                inciso: "X".into(),
                tasa: n(tasa),
                cuota: n(cuota).map(|c| (2026, c)).into_iter().collect(),
                unidad: "gramos".into(),
                divisor: n(divisor).unwrap(),
            })
        };
        let mut e = regresion();
        e.capturas[1] = Some(Decimal::ZERO);
        let ieps = |e: &Entrada| {
            let r = &liquidar(e).renglones[5];
            (r.estado, r.importe.map(pesos).unwrap_or_default())
        };
        // 53 % × (522,523.50 + 182,883.225 + 0 + 4,180)
        e.bien = bien("53", "", "1");
        assert_eq!(ieps(&e), (Estado::Completo, "$376,080.96".into()));
        assert_eq!(liquidar(&e).total.titulo, "Total");
        // Sin la cuota compensatoria, la base está incompleta.
        e.capturas[1] = None;
        assert_eq!(ieps(&e).0, Estado::Parcial);
        // Solo cuota: no depende de la base.
        e.bien = bien("", "3.0818", "1");
        assert_eq!(ieps(&e).0, Estado::Falta);
        e.cantidad_ieps = n("1000");
        assert_eq!(ieps(&e), (Estado::Completo, "$3,081.80".into()));
        // Ambas, con el peso del tabaco entre 0.75.
        e.capturas[1] = Some(Decimal::ZERO);
        e.bien = bien("200", "0.8516", "0.75");
        assert_eq!(ieps(&e), (Estado::Completo, "$1,420,308.92".into()));
        e.anio = Some(2025);
        assert_eq!(ieps(&e).0, Estado::Falta);
    }

    #[test]
    fn vacio_no_muestra_importes() {
        let l = liquidar(&Entrada::default());
        assert!(l.renglones.iter().all(|r| r.importe.is_none() && r.estado == Estado::Vacio));
        assert_eq!(l.total.nota, "Faltan la mercancía y el valor");
    }

    #[test]
    fn numeros_y_fechas() {
        assert_eq!(n("$1,234.50"), Some(Decimal::new(12345, 1)));
        assert!(numero("28,50").is_err(), "no debe leerse como 2850");
        assert!(numero("-1").is_err());
        assert!(numero("10000000000").is_err());
        assert_eq!(anio("29/02/2028"), Ok(Some(2028)));
        assert!(anio("29/02/2026").is_err());
        assert!(anio("1/1/26").is_err());
        assert_eq!(miles(Decimal::new(123456785, 2), 2), "1,234,567.85");
    }
}
