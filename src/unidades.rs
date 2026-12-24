//! Unidades de medida: clave del Apéndice 7 del Anexo 22, nombre, y equivalencia cuando es exacta.
use rust_decimal::Decimal;

/// Clave, singular, plural. El orden es el del Apéndice 7.
const NOMBRES: [(&str, &str, &str); 22] = [
    ("1", "kilo", "kilos"),
    ("2", "gramo", "gramos"),
    ("3", "metro lineal", "metros lineales"),
    ("4", "metro cuadrado", "metros cuadrados"),
    ("5", "metro cúbico", "metros cúbicos"),
    ("6", "pieza", "piezas"),
    ("7", "cabeza", "cabezas"),
    ("8", "litro", "litros"),
    ("9", "par", "pares"),
    ("10", "kilowatt", "kilowatts"),
    ("11", "millar", "millares"),
    ("12", "juego", "juegos"),
    ("13", "kilowatt/hora", "kilowatts/hora"),
    ("14", "tonelada", "toneladas"),
    ("15", "barril", "barriles"),
    ("16", "gramo neto", "gramos netos"),
    ("17", "decena", "decenas"),
    ("18", "ciento", "cientos"),
    ("19", "docena", "docenas"),
    ("20", "caja", "cajas"),
    ("21", "botella", "botellas"),
    ("22", "carat", "carats"),
];

pub fn singular(clave: &str) -> &'static str {
    NOMBRES.iter().find(|n| n.0 == clave).map_or("", |n| n.1)
}

pub fn plural(clave: &str) -> &'static str {
    NOMBRES.iter().find(|n| n.0 == clave).map_or("", |n| n.2)
}

/// Unidad como la escribe la LIGIE a clave del Apéndice 7.
pub fn clave(ligie: &str) -> Option<&'static str> {
    Some(match ligie {
        "Kg" => "1",
        "G" => "2",
        "M" => "3",
        "M²" | "M2" => "4",
        "M³" => "5",
        "Pza" => "6",
        "Cbza" => "7",
        "L" => "8",
        "Par" => "9",
        "Mll" => "11",
        "KWH" => "13",
        "Barr" => "15",
        "CARAT" => "22",
        _ => return None,
    })
}

/// Qué mide la unidad y cuántas unidades base contiene. Solo equivalencias exactas:
/// el peso de una pieza o el contenido de una caja los sabe la persona, no la app.
fn base(clave: &str) -> Option<(char, Decimal)> {
    let (mide, milesimas) = match clave {
        "2" => ('p', 1),
        "1" => ('p', 1_000),
        "14" => ('p', 1_000_000),
        "6" => ('n', 1_000),
        "17" => ('n', 10_000),
        "19" => ('n', 12_000),
        "18" => ('n', 100_000),
        "11" => ('n', 1_000_000),
        _ => return None,
    };
    Some((mide, Decimal::new(milesimas, 3)))
}

/// La cantidad en otra unidad, si la equivalencia es exacta.
pub fn convertir(cantidad: Decimal, de: &str, a: &str) -> Option<Decimal> {
    if de == a {
        return Some(cantidad);
    }
    let ((mide, uno), (otro, dos)) = (base(de)?, base(a)?);
    (mide == otro).then(|| cantidad.checked_mul(uno)?.checked_div(dos).map(|n| n.normalize())).flatten()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::catalogo::Catalogo;

    #[test]
    fn solo_convierte_lo_exacto() {
        let n = |t: &str| t.parse::<Decimal>().unwrap();
        assert_eq!(convertir(n("2.5"), "14", "1"), Some(n("2500")));
        assert_eq!(convertir(n("750"), "2", "1"), Some(n("0.75")));
        assert_eq!(convertir(n("3"), "19", "6"), Some(n("36")));
        assert_eq!(convertir(n("20000"), "6", "11"), Some(n("20")));
        // Cuánto pesa un cigarrillo no se inventa.
        assert_eq!(convertir(n("1000"), "6", "1"), None);
        assert_eq!(convertir(n("7"), "20", "20"), Some(n("7")));
    }

    #[test]
    fn son_las_del_anexo_22_y_las_de_la_tarifa() {
        let c = Catalogo::cargar();
        let anexo: Vec<&str> = c.anexo22.unidades.iter().map(|u| u.0.as_str()).collect();
        assert_eq!(anexo, NOMBRES.map(|n| n.0));
        // Solo quedan sin clave las que no son una unidad.
        let sin: std::collections::BTreeSet<_> =
            c.registros.iter().map(|r| r.fila.unidad.as_str()).filter(|u| clave(u).is_none()).collect();
        assert!(sin.iter().all(|u| ["", "Prohibida"].contains(u)), "{sin:?}");
        // En la tarifa, los puros van por pieza y los cigarrillos por kilo.
        let unidad = |f: &str| c.registros.iter().find(|r| r.fila.fraccion == f).unwrap().fila.unidad.to_string();
        assert_eq!((unidad("2402.10.01"), unidad("2402.20.01"), unidad("1806.31.01")), ("Pza".into(), "Kg".into(), "Kg".into()));
    }
}
