//! Lo que cambió entre dos versiones de una operación, dato por dato.
use crate::almacen::Operacion;
use crate::calculo::{con_miles, decimales, miles, numero, pesos};
use crate::catalogo::Catalogo;
use crate::exportar::{CONCEPTOS, nombre_tratado};
use crate::pedimento::{self, Tipo};
use rust_decimal::Decimal;

#[derive(Clone, Debug)]
pub struct Cambio {
    pub concepto: String,
    pub antes: String,
    pub despues: String,
    /// Qué pasó, en palabras: "Sube $1.00", "Cambió", "Igual".
    pub nota: String,
    pub cambio: bool,
    /// Un importe de la cuenta, no un dato capturado.
    pub calculado: bool,
}

/// Datos capturados que son cantidades. Los demás con cifras son claves: no suben ni bajan.
const CIFRAS: [&str; 13] = [
    "Cantidad", "Cantidad para la tarifa", "Precio unitario", "Tipo de cambio", "Flete", "Seguro", "Otros incrementables",
    "IGI escrito", "Cuota escrita", "IEPS escrito", "DTA escrito", "Cantidad para el IEPS", "Peso bruto en kilogramos",
];

/// "Sube 0.50 USD", con los decimales de lo comparado. `None` si el dato no es una cantidad o las dos no van en la misma moneda o unidad.
fn cuanto(concepto: &str, antes: &str, despues: &str) -> Option<String> {
    let partes = |v: &str| {
        let (n, resto) = v.split_once(' ').unwrap_or((v, ""));
        Some((numero(n).ok()??, decimales(n), resto.to_string()))
    };
    let ((a, da, unidad), (d, dd, otra)) = (partes(antes)?, partes(despues)?);
    let dif = d.checked_sub(a).filter(|dif| !dif.is_zero())?;
    let verbo = if dif.is_sign_negative() { "Baja" } else { "Sube" };
    let dif = miles(dif.abs(), da.max(dd));
    (CIFRAS.contains(&concepto) && unidad == otra).then(|| format!("{verbo} {dif} {unidad}").trim_end().to_string())
}

/// Qué le pasó a un dato. `diferencia` solo viene en importes que existen en las dos versiones.
fn nota(antes: &str, despues: &str, diferencia: &str) -> String {
    let falta = |v: &str| v.is_empty() || v == "Falta";
    if antes == despues {
        "Igual".into()
    } else if let Some(d) = diferencia.strip_prefix('+') {
        format!("Sube {d}")
    } else if let Some(d) = diferencia.strip_prefix('−') {
        format!("Baja {d}")
    } else if falta(antes) {
        "Se agregó".into()
    } else if despues.is_empty() {
        "Se quitó".into()
    } else if despues == "Falta" {
        "Ahora falta".into()
    } else {
        "Cambió".into()
    }
}

/// "+$1.00", "−$1.00" o vacío si falta uno o son iguales.
pub fn diferencia(antes: Option<Decimal>, despues: Option<Decimal>) -> String {
    match antes.zip(despues).map(|(a, d)| d.saturating_sub(a)) {
        Some(d) if d.is_zero() => String::new(),
        Some(d) if d.is_sign_negative() => format!("−{}", pesos(d.abs())),
        Some(d) => format!("+{}", pesos(d)),
        None => String::new(),
    }
}

/// Un importe guardado. Con total, un renglón vacío es un dato que falta, nunca cero.
pub fn importe(o: &Operacion, n: Option<Decimal>) -> String {
    match n {
        Some(n) => pesos(n),
        None if o.total.is_some() => "Falta".into(),
        None => String::new(),
    }
}

/// Todo lo capturado, siempre en el mismo orden y con el mismo número de datos.
fn datos(c: &Catalogo, o: &Operacion) -> Vec<(String, String, Option<Decimal>)> {
    let k = &o.captura;
    let junto = |a: &str, b: &str| if a.is_empty() { String::new() } else { format!("{a} {b}").trim_end().to_string() };
    let gasto = |[importe, moneda, tc]: &[String; 3]| {
        let base = junto(&con_miles(importe), moneda);
        if base.is_empty() || tc.is_empty() { base } else { format!("{base}, a {tc} MXN") }
    };
    let bien = c.bienes.iter().find(|b| b.clave == k.ieps[0]).map_or(k.ieps[0].clone(), |b| b.nombre.clone());
    let mut d: Vec<(String, String, Option<Decimal>)> = [
        ("Fracción", k.fraccion.clone()),
        ("NICO", k.nico.clone()),
        ("País de origen", k.pais.clone()),
        ("Trato preferencial", nombre_tratado(&k.tratado).to_string()),
        ("Fecha", k.fecha.clone()),
        ("Cantidad", junto(&con_miles(&k.cantidad), c.unidad_de(k))),
        ("Cantidad para la tarifa", con_miles(&k.cantidad_tarifa)),
        ("Precio unitario", junto(&con_miles(&k.precio), &k.moneda)),
        ("Tipo de cambio", junto(&k.tipo_cambio, &format!("MXN/{}", k.moneda))),
        ("Incoterm", k.incoterm.clone()),
        ("Flete", gasto(&k.gastos[0])),
        ("Seguro", gasto(&k.gastos[1])),
        ("Otros incrementables", gasto(&k.gastos[2])),
        ("IGI escrito", con_miles(&k.importes[0])),
        ("Cuota escrita", con_miles(&k.importes[1])),
        ("IEPS escrito", con_miles(&k.importes[2])),
        ("DTA escrito", con_miles(&k.importes[3])),
        ("Bien gravado con IEPS", bien),
        ("Cantidad para el IEPS", con_miles(&k.ieps[1])),
    ]
    .map(|(n, v)| (n.to_string(), v, None))
    .into();
    for campo in pedimento::campos() {
        let mut valor = k.pedimento.get(campo.clave).cloned().unwrap_or_default();
        if let Tipo::De(lista) = campo.tipo {
            let todas = pedimento::opciones(&c.anexo22, lista);
            if let Some((clave, nombre)) = todas.iter().find(|(clave, _)| *clave == valor) {
                valor = format!("{clave}  {nombre}");
            }
        }
        d.push((campo.etiqueta.to_string(), valor, None));
    }
    for (i, concepto) in CONCEPTOS.iter().enumerate() {
        d.push((concepto.to_string(), importe(o, o.renglones[i]), o.renglones[i]));
    }
    d.push(("Total".to_string(), importe(o, o.total), o.total));
    d
}

pub fn comparar(c: &Catalogo, antes: &Operacion, despues: &Operacion) -> Vec<Cambio> {
    let (a, d) = (datos(c, antes), datos(c, despues));
    // Los últimos son los renglones de la cuenta y el total.
    let capturados = a.len() - CONCEPTOS.len() - 1;
    a.into_iter()
        .zip(d)
        .enumerate()
        .filter(|(_, ((_, a, _), (_, d, _)))| !a.is_empty() || !d.is_empty())
        .map(|(i, ((concepto, antes, a), (_, despues, d)))| Cambio {
            concepto: concepto.clone(),
            cambio: antes != despues,
            calculado: i >= capturados,
            nota: cuanto(&concepto, &antes, &despues).unwrap_or_else(|| nota(&antes, &despues, &diferencia(a, d))),
            antes: if antes.is_empty() { "Sin dato".into() } else { antes },
            despues: if despues.is_empty() { "Sin dato".into() } else { despues },
        })
        .collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn marca_solo_lo_que_cambio() {
        let c = Catalogo::cargar();
        let mut a = Operacion { total: Some(100.into()), ..Default::default() };
        a.captura.fraccion = "7304.19.01".into();
        a.captura.cantidad = "1000".into();
        a.renglones[3] = Some(100.into());
        let mut b = a.clone();
        b.captura.cantidad = "900".into();
        b.captura.pedimento.insert("factura".into(), "A-2".into());
        (b.renglones[3], b.total) = (Some(90.into()), Some(90.into()));
        let filas = comparar(&c, &a, &b);
        let cambiadas: Vec<_> = filas.iter().filter(|f| f.cambio).map(|f| (f.concepto.as_str(), f.nota.as_str(), f.calculado)).collect();
        assert_eq!(cambiadas, [
            ("Cantidad", "Baja 100", false),
            ("Número de factura", "Se agregó", false),
            ("IGI", "Baja $10.00", true),
            ("Total", "Baja $10.00", true),
        ]);
        let factura = filas.iter().find(|f| f.concepto == "Número de factura").unwrap();
        assert_eq!((factura.antes.as_str(), factura.despues.as_str()), ("Sin dato", "A-2"));
        // Lo que ninguna tiene no ocupa renglón; lo que falta se dice, no vale cero.
        assert!(!filas.iter().any(|f| f.concepto == "Incoterm"));
        assert_eq!(filas.iter().find(|f| f.concepto == "IEPS").unwrap().antes, "Falta");
        assert!(comparar(&c, &a, &a).iter().all(|f| !f.cambio));
        // Solo se restan cifras de la misma moneda o unidad. Un número de factura no sube ni baja.
        assert_eq!(cuanto("Precio unitario", "28.50 USD", "29.00 USD").as_deref(), Some("Sube 0.50 USD"));
        assert_eq!(cuanto("Precio unitario", "29.00 USD", "28.00 USD").as_deref(), Some("Baja 1.00 USD"));
        assert_eq!(cuanto("Cantidad", "1,000 kilos", "2,500.5 kilos").as_deref(), Some("Sube 1,500.5 kilos"));
        // Una factura ajena puede traer cualquier cantidad de decimales.
        assert_eq!(con_miles(&format!("1000000000.{}", "0".repeat(70_000))).len(), "1,000,000,000.".len() + 20);
        assert_eq!(cuanto("Precio unitario", "28.50 USD", "29.00 EUR"), None);
        assert_eq!(cuanto("Número de factura", "123", "124"), None);
    }
}
