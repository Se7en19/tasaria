//! Cálculo de la liquidación. Sin interfaz ni archivos.
//!
//! Regla: "desconocido" y "0" son cosas distintas. Un dato que falta nunca vale 0 en silencio.
//! Las tasas y cuotas fijas vienen de la versión web y están POR VALIDAR por un agente aduanal.
use rust_decimal::{Decimal, RoundingStrategy};

/// Único año para el que la app tiene la cuota mínima del DTA.
pub const ANIO_DTA: i32 = 2026;
const DTA_MINIMO: i64 = 462;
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

#[derive(Clone)]
pub enum Igi {
    Tasa(Decimal),
    Especial(String),
    Prohibida,
}

#[derive(Clone)]
pub struct CuotaPais {
    pub aplica: bool,
    /// `None` cuando la cuota no es un porcentaje del valor.
    pub tasa: Option<Decimal>,
    pub texto: String,
}

#[derive(Clone)]
pub struct Mercancia {
    pub igi: Igi,
    /// La fracción figura en el listado de cuotas compensatorias.
    pub con_cuota: bool,
    pub cuota: Option<CuotaPais>,
    /// Texto de la ley cuando la fracción causa IEPS.
    pub ieps: Option<String>,
}

#[derive(Default)]
pub struct Entrada {
    pub mercancia: Option<Mercancia>,
    pub hay_pais: bool,
    pub anio: Option<i32>,
    pub cantidad: Option<Decimal>,
    pub precio: Option<Decimal>,
    pub moneda: String,
    pub tipo_cambio: Option<Decimal>,
    pub incoterm: String,
    /// Qué gastos suma el Incoterm: flete, seguro, otros.
    pub suma: [bool; 3],
    pub gastos: [Gasto; 3],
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
                    format!("{} × {} {} × {}", c, miles(p, 2), e.moneda, tc),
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
        let tc = if g.moneda == "MXN" {
            Some(Decimal::ONE)
        } else if g.moneda == e.moneda {
            e.tipo_cambio
        } else {
            g.tipo_cambio
        };
        match tc.filter(|_| !g.moneda.is_empty()).and_then(|tc| importe.checked_mul(tc)) {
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
    match &m.igi {
        Igi::Tasa(t) => renglon(
            Estado::Completo,
            Some(aduana * (*t / Decimal::ONE_HUNDRED)),
            format!("{t} % × (3). Tasa general de la LIGIE, corte 20/04/2026. Con trato preferencial, captura el importe."),
        ),
        Igi::Especial(texto) => falta(format!("Arancel especial: {texto}. Captura el importe.")),
        Igi::Prohibida => falta("La importación de esta fracción está prohibida."),
    }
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
    match e.anio {
        None => falta("Falta la fecha de la operación."),
        Some(a) if a != ANIO_DTA => falta(format!(
            "La app solo tiene la cuota mínima de {ANIO_DTA}. Captura el importe."
        )),
        Some(_) => {
            let ocho_al_millar = (aduana * Decimal::new(8, 3)).ceil();
            renglon(
                Estado::Completo,
                Some(ocho_al_millar.max(Decimal::from(DTA_MINIMO))),
                format!("8 al millar de (3), mínimo ${DTA_MINIMO} ({ANIO_DTA}). Art. 49 LFD, por validar. Si está exenta, escribe 0."),
            )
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
            (1, Some(m)) => cuota(e, m, v),
            (_, Some(m)) => falta(match &m.ieps {
                Some(ley) => format!("Causa IEPS: {ley}. La app no conoce el número de piezas. Captura el importe."),
                None => "La app no tiene datos de IEPS de esta fracción. Escribe 0 si no aplica.".into(),
            }),
        };
        let prohibida = i == 0 && matches!(e.mercancia, Some(Mercancia { igi: Igi::Prohibida, .. }));
        if let Some(c) = e.capturas[i].filter(|_| !prohibida) {
            r = Renglon {
                estado: Estado::Completo,
                importe: Some(c),
                detalle: format!("Importe que escribiste. {}", r.detalle),
                capturado: true,
            };
        }
        if estado_aduana == Estado::Parcial && r.estado == Estado::Completo && !r.capturado {
            r.estado = Estado::Parcial;
        }
        r
    };
    let [igi, cuota, ieps, dta] = [0, 1, 2, 3].map(calculado);

    let base = [&en_aduana, &igi, &cuota, &ieps, &dta];
    let iva = if aduana.is_none() || e.mercancia.is_none() {
        vacio("16 % × (3 a 7)")
    } else {
        let suma: Decimal = base.iter().filter_map(|r| r.importe).sum();
        let completo = base.iter().all(|r| r.estado == Estado::Completo);
        renglon(
            if completo { Estado::Completo } else { Estado::Parcial },
            Some(suma * Decimal::new(16, 2)),
            "16 % × (3 a 7). Art. 27 LIVA, por validar. Sin estímulo fronterizo.",
        )
    };
    let prv = match aduana {
        Some(_) => renglon(
            Estado::Completo,
            Some(Decimal::from(PRV_CNT)),
            "Prevalidación $310, contraprestación $290 e IVA $96. Sin fuente citada, por validar.",
        ),
        None => vacio("Cuota fija, por validar"),
    };

    for (r, nombre) in [(&igi, "IGI"), (&cuota, "cuota compensatoria"), (&ieps, "IEPS"), (&dta, "DTA")] {
        if r.estado == Estado::Falta {
            faltan.push(nombre.into());
        }
    }

    let prohibida = matches!(e.mercancia, Some(Mercancia { igi: Igi::Prohibida, .. }));
    let total = if prohibida {
        Total { titulo: "Sin total", importe: None, nota: "La importación está prohibida".into() }
    } else if e.mercancia.is_none() || aduana.is_none() {
        let nota = match (e.mercancia.is_none(), aduana.is_none()) {
            (true, true) => "Faltan la mercancía y el valor",
            (true, false) => "Falta la mercancía",
            _ => "Falta el valor",
        };
        Total { titulo: "Sin total", importe: None, nota: nota.into() }
    } else {
        let suma: Decimal = [&igi, &cuota, &ieps, &dta, &iva, &prv].iter().filter_map(|r| r.importe).sum();
        let completo = faltan.is_empty() && estado_aduana == Estado::Completo;
        Total {
            titulo: if completo { "Total" } else { "Total parcial" },
            importe: Some(suma.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero)),
            nota: if completo { String::new() } else { format!("Falta: {}", faltan.join(", ")) },
        }
    };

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

    /// Caso de regresión de CLAUDE.md: reproduce la web, no es un cálculo validado.
    fn regresion() -> Entrada {
        Entrada {
            mercancia: Some(Mercancia {
                igi: Igi::Tasa(Decimal::from(35)),
                con_cuota: true,
                cuota: Some(CuotaPais { aplica: true, tasa: None, texto: "USD por tonelada.".into() }),
                ieps: None,
            }),
            hay_pais: true,
            anio: Some(2026),
            cantidad: n("1000"),
            precio: n("28.50"),
            moneda: "USD".into(),
            tipo_cambio: n("17.2450"),
            incoterm: "FOB".into(),
            suma: [true; 3],
            gastos: [gasto("1500"), gasto("220"), gasto("80")],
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
            ["$491,482.50", "$31,041.00", "$522,523.50", "$182,883.23", "", "", "$4,181.00", "$113,534.04", "$696.00"]
        );
        assert_eq!(l.total.titulo, "Total parcial");
        assert_eq!(l.total.importe, Some(Decimal::from(301294)));
        assert_eq!(l.total.nota, "Falta: cuota compensatoria, IEPS");
    }

    #[test]
    fn capturar_cero_completa_el_total() {
        let mut e = regresion();
        e.capturas = [None, Some(Decimal::ZERO), Some(Decimal::ZERO), None];
        let l = liquidar(&e);
        assert_eq!(l.total.titulo, "Total");
        assert_eq!(l.total.importe, Some(Decimal::from(301294)));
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
        e.anio = Some(2027);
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
