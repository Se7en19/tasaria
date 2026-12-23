//! Borrador del pedimento de importación definitiva, con los campos del Anexo 22 de las RGCE 2026.
//!
//! Lo que la app no sabe se marca "Falta". Lo que solo pone el agente aduanal o la aduana, también se dice.
//! Un solo armado (`Pedimento`) alimenta los cuatro archivos: así no pueden contradecirse.
use crate::almacen::Captura;
use crate::calculo::{ANIO_DTA, DTA_MINIMO, Entrada, Estado, Liquidacion, Renglon, anio, miles, numero};
use crate::catalogo::{Anexo22, Catalogo};
use crate::exportar::{CONCEPTOS, celda, crear_carpeta, escribir};
use crate::pdf::{Celda, Pdf, Tinta, legible};
use rust_decimal::{Decimal, RoundingStrategy};
use std::path::{Path, PathBuf};

pub const AVISO: &str = "Tasaria no se hace responsable de los errores de estos archivos, en lo que la ley permite. \
Es tu obligación revisar cada dato y que el pedimento se genere de manera adecuada. \
Es un borrador sin validez ante la aduana: no está validado, firmado ni pagado, y no sustituye al agente aduanal.";

const FUENTES: &str = "Campos: Anexo 22 de las RGCE 2026 (DOF 23/11/2026) y formato M1.1 del Anexo 1 (DOF 08/01/2026). \
Tarifa: corte 14/10/2026. Cuotas compensatorias: 06/01/2026.";

#[derive(Clone, Copy, PartialEq)]
pub enum Lista {
    Aduana,
    Transporte,
    Pais,
    Destino,
    Vinculacion,
    Valoracion,
    Unidad,
    Pago,
    Guia,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tipo {
    Texto,
    Numero,
    Fecha,
    Rfc,
    Curp,
    De(Lista),
}

pub struct Campo {
    pub clave: &'static str,
    pub etiqueta: &'static str,
    pub tipo: Tipo,
    pub obligatorio: bool,
    /// Ocupa más ancho: nombres, domicilios, descripciones.
    pub largo: bool,
}

const fn campo(clave: &'static str, etiqueta: &'static str, tipo: Tipo) -> Campo {
    Campo { clave, etiqueta, tipo, obligatorio: true, largo: false }
}
const fn largo(clave: &'static str, etiqueta: &'static str) -> Campo {
    Campo { clave, etiqueta, tipo: Tipo::Texto, obligatorio: true, largo: true }
}
const fn opcional(c: Campo) -> Campo {
    Campo { obligatorio: false, ..c }
}

/// Lo que pide la pantalla, en orden. Las claves se guardan en el archivo de operaciones: no las cambies.
pub const GRUPOS: [(&str, &[Campo]); 4] = [
    (
        "Importador y proveedor",
        &[
            largo("importador", "Importador: nombre o razón social"),
            campo("rfc", "RFC del importador", Tipo::Rfc),
            opcional(campo("curp", "CURP del importador", Tipo::Curp)),
            largo("domicilio", "Domicilio fiscal del importador"),
            largo("proveedor", "Proveedor: nombre o razón social"),
            campo("proveedor_id", "Identificación fiscal del proveedor", Tipo::Texto),
            largo("proveedor_domicilio", "Domicilio del proveedor"),
            campo("factura", "Número de factura", Tipo::Texto),
            campo("factura_fecha", "Fecha de la factura", Tipo::Fecha),
            campo("acuse", "Acuse de valor", Tipo::Texto),
            campo("vinculacion", "Vinculación con el proveedor", Tipo::De(Lista::Vinculacion)),
            campo("pais_vendedor", "País vendedor", Tipo::De(Lista::Pais)),
        ],
    ),
    (
        "Mercancía en la factura",
        &[
            largo("descripcion", "Descripción comercial"),
            campo("valoracion", "Método de valoración", Tipo::De(Lista::Valoracion)),
            opcional(campo("umc", "Unidad de la factura, si no es la de la tarifa", Tipo::De(Lista::Unidad))),
            opcional(campo("umc_cantidad", "Cantidad en esa unidad", Tipo::Numero)),
            opcional(campo("marca", "Marca", Tipo::Texto)),
            opcional(campo("modelo", "Modelo", Tipo::Texto)),
            opcional(campo("codigo", "Código de producto", Tipo::Texto)),
            opcional(largo("permisos", "Permisos y NOM: clave y número")),
        ],
    ),
    (
        "Transporte y despacho",
        &[
            campo("aduana_entrada", "Aduana de entrada", Tipo::De(Lista::Aduana)),
            campo("aduana_despacho", "Aduana de despacho", Tipo::De(Lista::Aduana)),
            campo("destino", "Destino de la mercancía", Tipo::De(Lista::Destino)),
            campo("transporte_entrada", "Transporte de entrada al país", Tipo::De(Lista::Transporte)),
            campo("transporte_arribo", "Transporte de arribo a la aduana", Tipo::De(Lista::Transporte)),
            campo("transporte_salida", "Transporte de salida de la aduana", Tipo::De(Lista::Transporte)),
            opcional(campo("transporte_id", "Placas, furgón o embarcación", Tipo::Texto)),
            opcional(campo("transporte_pais", "País del transporte", Tipo::De(Lista::Pais))),
            campo("guia", "Guía o conocimiento de embarque", Tipo::Texto),
            campo("guia_tipo", "Tipo de guía", Tipo::De(Lista::Guia)),
            opcional(campo("contenedor", "Contenedores: número y tipo", Tipo::Texto)),
            largo("bultos", "Marcas, números y total de bultos"),
            campo("peso", "Peso bruto en kilogramos", Tipo::Numero),
        ],
    ),
    (
        "Fechas y pago",
        &[
            campo("fecha_entrada", "Fecha de entrada", Tipo::Fecha),
            campo("fecha_pago", "Fecha de pago", Tipo::Fecha),
            opcional(campo("tc_dolar", "Tipo de cambio del dólar, si la factura usa otra moneda", Tipo::Numero)),
            campo("seguro_valor", "Valor asegurado en pesos", Tipo::Numero),
            campo("pago", "Forma de pago", Tipo::De(Lista::Pago)),
            opcional(largo("observaciones", "Observaciones")),
        ],
    ),
];

pub fn campos() -> impl Iterator<Item = &'static Campo> {
    GRUPOS.iter().flat_map(|(_, c)| c.iter())
}

/// Clave y descripción de cada opción.
pub fn opciones(a: &Anexo22, lista: Lista) -> Vec<(String, String)> {
    let fijas = |f: &[(&str, &str)]| f.iter().map(|(c, d)| (c.to_string(), d.to_string())).collect();
    match lista {
        Lista::Aduana => a.aduanas.clone(),
        Lista::Transporte => a.transportes.clone(),
        Lista::Pais => a.paises.clone(),
        Lista::Destino => a.destinos.clone(),
        Lista::Valoracion => a.valoracion.clone(),
        Lista::Unidad => a.unidades.clone(),
        Lista::Pago => a.pagos.clone(),
        // Anexo 22, partidas, campo 4.
        Lista::Vinculacion => fijas(&[
            ("0", "No existe vinculación"),
            ("1", "Sí existe y no afecta el valor en aduana"),
            ("2", "Sí existe y afecta el valor en aduana"),
        ]),
        Lista::Guia => fijas(&[("M", "Master"), ("H", "House")]),
    }
}

fn es_rfc(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    if !matches!(c.len(), 12 | 13) {
        return false;
    }
    let (letras, resto) = c.split_at(c.len() - 9);
    let (fecha, homoclave) = resto.split_at(6);
    letras.iter().all(|c| c.is_ascii_alphabetic() || matches!(c, 'Ñ' | '&'))
        && es_fecha_corta(fecha)
        && homoclave.iter().all(char::is_ascii_alphanumeric)
}

fn es_curp(t: &str) -> bool {
    let c: Vec<char> = t.chars().collect();
    c.len() == 18
        && c[..4].iter().all(|c| c.is_ascii_alphabetic() || *c == 'Ñ')
        && es_fecha_corta(&c[4..10])
        && matches!(c[10], 'H' | 'M' | 'X')
        && c[11..16].iter().all(|c| c.is_ascii_alphabetic() || *c == 'Ñ')
        && c[16].is_ascii_alphanumeric()
        && c[17].is_ascii_digit()
}

/// aammdd
fn es_fecha_corta(c: &[char]) -> bool {
    let t: String = c.iter().collect();
    c.iter().all(char::is_ascii_digit) && (1..=12).contains(&t[2..4].parse().unwrap_or(0)) && (1..=31).contains(&t[4..].parse().unwrap_or(0))
}

/// Qué está mal en lo escrito, si algo lo está.
pub fn error(tipo: Tipo, texto: &str) -> Option<&'static str> {
    let texto = texto.trim();
    if texto.is_empty() {
        return None;
    }
    match tipo {
        _ if texto.chars().count() > 500 => Some("Usa 500 caracteres o menos."),
        Tipo::Numero => match numero(texto) {
            Ok(Some(n)) if n.is_zero() => Some("Debe ser mayor que cero."),
            r => r.err(),
        },
        Tipo::Fecha => anio(texto).err(),
        Tipo::Rfc if !es_rfc(&texto.to_uppercase()) => Some("Son 12 o 13 caracteres, sin espacios ni guiones."),
        Tipo::Curp if !es_curp(&texto.to_uppercase()) => Some("Son 18 caracteres, sin espacios."),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Situacion {
    Listo,
    Falta,
    Revisar,
    /// Lo pone el agente aduanal, la aduana o el sistema.
    Agente,
    /// Opcional y sin dato.
    Vacio,
}

#[derive(Clone)]
pub struct Dato {
    peso: f32,
    pub campo: &'static str,
    pub valor: String,
    pub situacion: Situacion,
}

impl Dato {
    fn peso(self, peso: f32) -> Self {
        Dato { peso, ..self }
    }
    /// Lo que se imprime: el estado va escrito, no solo en color.
    fn impreso(&self) -> String {
        match self.situacion {
            Situacion::Listo => self.valor.clone(),
            Situacion::Falta => "Falta".into(),
            Situacion::Revisar => format!("{} (revisar)", self.valor),
            Situacion::Agente => "Agente o aduana".into(),
            Situacion::Vacio => "—".into(),
        }
    }
}

fn dato(campo: &'static str, situacion: Situacion, valor: impl Into<String>) -> Dato {
    Dato { peso: 1.0, campo, valor: valor.into(), situacion }
}
fn listo(campo: &'static str, valor: impl Into<String>) -> Dato {
    dato(campo, Situacion::Listo, valor)
}
fn agente(campo: &'static str) -> Dato {
    dato(campo, Situacion::Agente, "")
}
fn si_hay(campo: &'static str, valor: Option<String>) -> Dato {
    match valor {
        Some(v) => listo(campo, v),
        None => dato(campo, Situacion::Falta, ""),
    }
}

pub struct Bloque {
    pub titulo: &'static str,
    pub filas: Vec<Vec<Dato>>,
}

pub struct Pedimento {
    /// Los bloques del formato M1.1, en su orden.
    pub bloques: Vec<Bloque>,
    /// Los datos con los que se determina el valor en aduana.
    pub valor: Vec<Bloque>,
    /// Lo que falta o está mal, con los nombres de la pantalla.
    pub pendientes: Vec<String>,
    /// Lo que hay que comprobar aunque no falte ningún dato.
    pub revisar: Vec<String>,
}

pub struct Origen<'a> {
    pub captura: &'a Captura,
    pub entrada: &'a Entrada,
    pub liquidacion: &'a Liquidacion,
    pub catalogo: &'a Catalogo,
    /// Unidad de la tarifa, como la escribe la LIGIE.
    pub unidad: &'a str,
}

/// Unidad de la LIGIE a clave del Apéndice 7.
fn clave_unidad(unidad: &str) -> Option<&'static str> {
    Some(match unidad {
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

/// Abreviatura del Apéndice 12. `None` si el inciso de la LIEPS no basta para saberla.
fn clave_ieps(bien: &str) -> Option<&'static str> {
    Some(match bien.chars().next()? {
        'B' => "2IB",
        'C' => "2IC",
        'F' if !bien.starts_with("FG") => "2IF",
        'G' => "2IG",
        'I' => "2II",
        'J' => "2IJ",
        _ => return None,
    })
}

fn importe(campo: &'static str, r: &Renglon) -> Dato {
    match (r.estado, r.importe) {
        (Estado::Completo, Some(n)) => listo(campo, miles(n, 2)),
        (Estado::Parcial, Some(n)) => dato(campo, Situacion::Revisar, miles(n, 2)),
        _ => dato(campo, Situacion::Falta, ""),
    }
}

pub fn armar(o: &Origen) -> Pedimento {
    let (c, e) = (o.captura, o.entrada);
    let [comercial, _, aduana, igi, cuota, ieps, dta, iva, prv] = &o.liquidacion.renglones;
    let mut revisar: Vec<String> = Vec::new();

    // Lo escrito en la pantalla, con su validación.
    let escrito = |clave: &str| c.pedimento.get(clave).map(|t| t.trim()).unwrap_or_default();
    let ficha = |clave: &str, nombre: &'static str| -> Dato {
        let campo = campos().find(|c| c.clave == clave).expect("la clave está en GRUPOS");
        let texto = escrito(clave);
        let valor = match campo.tipo {
            Tipo::Rfc | Tipo::Curp => texto.to_uppercase(),
            _ => texto.to_string(),
        };
        let situacion = match (valor.is_empty(), campo.obligatorio, error(campo.tipo, &valor)) {
            (true, true, _) => Situacion::Falta,
            (true, false, _) => Situacion::Vacio,
            (_, _, Some(_)) => Situacion::Revisar,
            _ => Situacion::Listo,
        };
        dato(nombre, situacion, valor)
    };
    let cifra = |clave: &str| numero(escrito(clave)).ok().flatten().filter(|n| !n.is_zero());

    let dolar = if e.moneda == "USD" { e.tipo_cambio } else { cifra("tc_dolar") };
    let en_dolares = match (dolar.and_then(|tc| aduana.importe?.checked_div(tc)), aduana.estado) {
        (Some(n), Estado::Completo) => listo("VALOR DOLARES", miles(n, 2)),
        (Some(n), _) => dato("VALOR DOLARES", Situacion::Revisar, miles(n, 2)),
        _ => dato("VALOR DOLARES", Situacion::Falta, ""),
    };

    // Un gasto que ya va en el precio no se declara aparte.
    let gasto = |i: usize, campo: &'static str| -> Dato {
        if e.incoterm.is_empty() {
            return dato(campo, Situacion::Falta, "");
        }
        match e.gastos[i].en_pesos(e) {
            _ if !e.suma[i] => listo(campo, "0.00"),
            Some(n) => listo(campo, miles(n, 2)),
            None if i == 2 && e.gastos[i].importe.is_none() => dato(campo, Situacion::Vacio, ""),
            None => dato(campo, Situacion::Falta, ""),
        }
    };

    let trato = e.mercancia.as_ref().and_then(|m| m.trato.as_ref());
    // La tasa del DTA depende de cuál de las reglas ganó.
    let (dta_tipo, dta_tasa) = match dta.importe {
        Some(_) if !dta.capturado && trato.is_some_and(|t| t.sin_dta) => {
            (dato("CVE. T. TASA", Situacion::Vacio, ""), dato("TASA", Situacion::Vacio, ""))
        }
        Some(n) if !dta.capturado && trato.is_some() => (listo("CVE. T. TASA", "4"), listo("TASA", miles(n, 2))),
        Some(_) if dta.capturado => (dato("CVE. T. TASA", Situacion::Falta, ""), dato("TASA", Situacion::Falta, "")),
        Some(n) if e.anio == Some(ANIO_DTA) && n == Decimal::from(DTA_MINIMO) => {
            (listo("CVE. T. TASA", "3"), listo("TASA", miles(n, 2)))
        }
        Some(_) => (listo("CVE. T. TASA", "7"), listo("TASA", "8")),
        None => (dato("CVE. T. TASA", Situacion::Falta, ""), dato("TASA", Situacion::Falta, "")),
    };

    let abreviatura_ieps = e.bien.as_ref().and_then(|b| clave_ieps(&b.clave));
    // Un cero conocido no se declara; un dato que falta sí se muestra.
    let causa = |r: &Renglon| !(r.estado == Estado::Completo && r.importe.is_some_and(|n| n.is_zero()));
    let pago = |campo| ficha("pago", campo);
    let mut cuadro = Vec::new();
    if causa(dta) {
        cuadro.push(("DTA", dta));
    }
    if causa(cuota) {
        cuadro.push(("C.C.", cuota));
    }
    cuadro.push(("IVA", iva));
    if causa(ieps) {
        cuadro.push((abreviatura_ieps.unwrap_or("IEPS"), ieps));
    }
    cuadro.push(("IGI/IGE", igi));
    cuadro.push(("PRV y CNT", prv));
    let mut liquidacion: Vec<Vec<Dato>> = cuadro
        .iter()
        .map(|(concepto, r)| vec![listo("CONCEPTO", *concepto), pago("F.P."), importe("IMPORTE", r).peso(2.0)])
        .collect();
    let completo = o.liquidacion.total.titulo == "Total";
    let total = |campo, aplica: Option<bool>| match (o.liquidacion.total.importe, aplica) {
        (Some(_), Some(false)) => listo(campo, "0.00"),
        (Some(n), Some(true)) if completo => listo(campo, miles(n, 2)),
        (Some(n), Some(true)) => dato(campo, Situacion::Revisar, miles(n, 2)),
        _ => dato(campo, Situacion::Falta, ""),
    };
    let efectivo = match escrito("pago") {
        "" => None,
        p => Some(p == "0"),
    };
    liquidacion.push(vec![
        total("EFECTIVO", efectivo),
        total("OTROS", efectivo.map(|e| !e)),
        total("TOTAL", Some(true)),
    ]);

    // Partida
    let umt = clave_unidad(o.unidad);
    let cantidad = |n: Decimal| miles(n, n.scale());
    let otra_unidad = !escrito("umc").is_empty() || !escrito("umc_cantidad").is_empty();
    let (umc, umc_cantidad) = if otra_unidad {
        ((!escrito("umc").is_empty()).then(|| escrito("umc").to_string()), cifra("umc_cantidad"))
    } else {
        (umt.map(String::from), e.cantidad)
    };
    let unitario = comercial.importe.zip(umc_cantidad).and_then(|(v, n)| v.checked_div(n)).map(|n| {
        let n = n.round_dp_with_strategy(5, RoundingStrategy::MidpointAwayFromZero).normalize();
        miles(n, n.scale().max(2))
    });
    let contribucion = |concepto: &'static str, r: &Renglon, tasa: Option<(String, &str)>| -> Vec<Dato> {
        let (tasa, tipo) = match tasa.filter(|_| !r.capturado) {
            Some((t, k)) => (listo("TASA", t), listo("T.T.", k)),
            None => (dato("TASA", Situacion::Falta, ""), dato("T.T.", Situacion::Falta, "")),
        };
        vec![listo("CON.", concepto), tasa, tipo, pago("F.P."), importe("IMPORTE", r).peso(2.0)]
    };
    let mercancia = e.mercancia.as_ref();
    let tasa_igi = mercancia.and_then(|m| m.tasa_igi()).map(|t| (t.to_string(), "1"));
    let tasa_cuota = mercancia.and_then(|m| m.cuota.as_ref()?.tasa).map(|t| (t.to_string(), "1"));
    let mut partida = vec![
        vec![
            listo("SEC.", "1").peso(0.6),
            si_hay("FRACCION", (!c.fraccion.is_empty()).then(|| c.fraccion.replace('.', ""))).peso(1.3),
            si_hay("SUBD. / NÚM. IDENTIFICACIÓN COMERCIAL", (!c.nico.is_empty()).then(|| c.nico.clone())).peso(1.7),
            ficha("vinculacion", "VINC."),
            ficha("valoracion", "MET. VAL."),
            si_hay("P. V/C", (!escrito("pais_vendedor").is_empty()).then(|| escrito("pais_vendedor").into())),
            si_hay("P. O/D", o.catalogo.clave_pais(&c.pais).map(String::from)),
        ],
        vec![
            si_hay("UMC", umc),
            si_hay("CANTIDAD UMC", umc_cantidad.map(cantidad)).peso(2.0),
            si_hay("UMT", umt.map(String::from)),
            si_hay("CANTIDAD UMT", e.cantidad.map(cantidad)).peso(2.0),
        ],
        vec![ficha("descripcion", "DESCRIPCION")],
        vec![
            importe("VAL. ADU/USD", aduana),
            importe("IMP. PRECIO PAG.", comercial),
            si_hay("PRECIO UNIT.", unitario),
            dato("VAL. AGREG.", Situacion::Vacio, ""),
        ],
        vec![ficha("marca", "MARCA"), ficha("modelo", "MODELO"), ficha("codigo", "CÓDIGO PRODUCTO")],
        contribucion("IGI/IGE", igi, tasa_igi),
    ];
    if causa(cuota) {
        partida.push(contribucion("C.C.", cuota, tasa_cuota));
    }
    if causa(ieps) {
        partida.push(contribucion(abreviatura_ieps.unwrap_or("IEPS"), ieps, None));
    }
    partida.push(contribucion("IVA", iva, Some(("16".into(), "1"))));

    let vinculacion = |campo| match escrito("vinculacion") {
        "" => dato(campo, Situacion::Falta, ""),
        "0" => listo(campo, "NO"),
        _ => listo(campo, "SI"),
    };
    let incoterm = |campo| si_hay(campo, (!c.incoterm.is_empty()).then(|| c.incoterm.clone()));
    let bloque = |titulo, filas| Bloque { titulo, filas };
    let bloques = vec![
        bloque(
            "PEDIMENTO",
            vec![
                vec![
                    agente("NUM. PEDIMENTO").peso(2.0),
                    listo("T. OPER", "IMP"),
                    listo("CVE. PEDIMENTO", "A1"),
                    listo("REGIMEN", "IMD"),
                    agente("CERTIFICACIONES").peso(1.6),
                ],
                vec![
                    ficha("destino", "DESTINO"),
                    si_hay("TIPO CAMBIO", dolar.map(|n| miles(n, n.scale().max(4)))),
                    ficha("peso", "PESO BRUTO"),
                    ficha("aduana_entrada", "ADUANA E/S"),
                ],
                vec![
                    ficha("transporte_entrada", "MEDIO DE TRANSPORTE ENTRADA/SALIDA"),
                    ficha("transporte_arribo", "MEDIO DE TRANSPORTE ARRIBO"),
                    ficha("transporte_salida", "MEDIO DE TRANSPORTE SALIDA"),
                ],
                vec![en_dolares, importe("VALOR ADUANA", aduana), importe("PRECIO PAGADO/VALOR COMERCIAL", comercial)],
            ],
        ),
        bloque(
            "DATOS DEL IMPORTADOR/EXPORTADOR",
            vec![
                vec![ficha("rfc", "CLAVE EN EL RFC"), ficha("curp", "CURP")],
                vec![ficha("importador", "NOMBRE, DENOMINACION O RAZON SOCIAL")],
                vec![ficha("domicilio", "DOMICILIO")],
                vec![
                    ficha("seguro_valor", "VAL. SEGUROS"),
                    gasto(1, "SEGUROS"),
                    gasto(0, "FLETES"),
                    dato("EMBALAJES", Situacion::Vacio, ""),
                    gasto(2, "OTROS INCREMENTABLES"),
                ],
            ],
        ),
        bloque(
            "VALOR DECREMENTABLES",
            vec![
                ["TRANSPORTE", "SEGURO", "CARGA", "DESCARGA", "OTROS"].map(|n| dato(n, Situacion::Vacio, "")).to_vec(),
                vec![
                    agente("CODIGO DE ACEPTACION"),
                    agente("CODIGO DE BARRAS"),
                    ficha("aduana_despacho", "CLAVE DE LA SECCION ADUANERA DE DESPACHO"),
                ],
                vec![ficha("bultos", "MARCAS, NÚMEROS Y TOTAL DE BULTOS")],
            ],
        ),
        bloque("FECHAS", vec![vec![ficha("fecha_entrada", "ENTRADA"), ficha("fecha_pago", "PAGO")]]),
        bloque("TASAS A NIVEL PEDIMENTO", vec![vec![listo("CONTRIB.", "DTA"), dta_tipo, dta_tasa]]),
        bloque("CUADRO DE LIQUIDACION", liquidacion),
        bloque(
            "DATOS DEL PROVEEDOR O COMPRADOR",
            vec![
                vec![ficha("proveedor_id", "ID. FISCAL"), ficha("proveedor", "NOMBRE, DENOMINACION O RAZON SOCIAL").peso(2.0)],
                vec![
                    ficha("factura", "NUM. CFDI O DOCUMENTO EQUIVALENTE"),
                    ficha("acuse", "NÚMERO DE ACUSE DE VALOR"),
                    vinculacion("VINCULACIÓN"),
                    incoterm("INCOTERM"),
                ],
            ],
        ),
        bloque(
            "DATOS DEL TRANSPORTE Y TRANSPORTISTA",
            vec![vec![ficha("transporte_id", "IDENTIFICACION").peso(3.0), ficha("transporte_pais", "PAÍS")]],
        ),
        bloque(
            "GUIAS, MANIFIESTOS O CONOCIMIENTOS DE EMBARQUE",
            vec![vec![
                ficha("guia", "NÚMERO (GUIA/ORDEN EMBARQUE)").peso(3.0),
                ficha("guia_tipo", "ID"),
                ficha("contenedor", "CONTENEDORES: NÚMERO/TIPO").peso(3.0),
            ]],
        ),
        bloque("OBSERVACIONES", vec![vec![ficha("observaciones", "OBSERVACIONES")]]),
        bloque("PARTIDAS", partida),
        bloque(
            "REGULACIONES, RESTRICCIONES NO ARANCELARIAS Y NOM",
            vec![vec![ficha("permisos", "CLAVE Y NUM. PERMISO O NOM")]],
        ),
        bloque(
            "AGENTE ADUANAL, AGENCIA ADUANAL, APODERADO ADUANAL O DE ALMACÉN",
            vec![
                vec![agente("NOMBRE O RAZ. SOC."), agente("PATENTE O AUTORIZACIÓN")],
                vec![agente("NÚMERO DE SERIE DEL CERTIFICADO"), agente("E.FIRMA")],
            ],
        ),
    ];

    // Apoyo para la manifestación de valor: cada gasto con su cuenta.
    let mut gastos = Vec::new();
    for (i, nombre) in ["Flete", "Seguro", "Otros gastos"].into_iter().enumerate() {
        let g = &e.gastos[i];
        gastos.push(vec![
            listo("Concepto", nombre),
            match g.importe {
                Some(n) => listo("Importe y moneda", format!("{} {}", miles(n, 2), g.moneda)),
                None => dato("Importe y moneda", Situacion::Vacio, ""),
            },
            gasto(i, "Se suma, en pesos"),
        ]);
    }
    let factura = e.cantidad.zip(e.precio).and_then(|(n, p)| n.checked_mul(p)).filter(|_| !e.moneda.is_empty());
    let valor = vec![
        bloque(
            "IMPORTADOR",
            vec![
                vec![ficha("importador", "Nombre o razón social").peso(2.0), ficha("rfc", "RFC")],
                vec![ficha("domicilio", "Domicilio fiscal")],
            ],
        ),
        bloque(
            "PROVEEDOR",
            vec![
                vec![ficha("proveedor", "Nombre o razón social").peso(2.0), ficha("proveedor_id", "Identificación fiscal")],
                vec![ficha("proveedor_domicilio", "Domicilio")],
                vec![vinculacion("Existe vinculación"), ficha("valoracion", "Método de valoración (Apéndice 11)")],
            ],
        ),
        bloque(
            "FACTURA",
            vec![
                vec![ficha("factura", "Número"), ficha("factura_fecha", "Fecha"), ficha("acuse", "Acuse de valor"), incoterm("Incoterm")],
                vec![ficha("descripcion", "Descripción comercial")],
                vec![
                    si_hay("Cantidad", e.cantidad.map(|n| format!("{} {}", cantidad(n), o.unidad))),
                    si_hay("Precio unitario", e.precio.map(|n| format!("{} {}", miles(n, n.scale().max(2)), e.moneda))),
                    si_hay("Valor en su moneda", factura.map(|n| format!("{} {}", miles(n, 2), e.moneda))),
                    si_hay("Tipo de cambio", if e.moneda == "MXN" { Some("1".into()) } else { e.tipo_cambio.map(|n| n.to_string()) }),
                ],
            ],
        ),
        bloque("INCREMENTABLES", gastos),
        bloque(
            "VALOR EN ADUANA, EN PESOS",
            vec![vec![
                importe("Precio pagado", comercial),
                importe("Incrementables", &o.liquidacion.renglones[1]),
                importe("Valor en aduana", aduana),
            ]],
        ),
    ];

    // Lo que falta, con los nombres de la pantalla: es lo que la persona puede completar.
    let mut pendientes: Vec<String> = Vec::new();
    for (grupo, campos) in GRUPOS {
        for c in campos {
            let texto = escrito(c.clave);
            if let Some(error) = error(c.tipo, texto) {
                pendientes.push(format!("{grupo}: {}. {error}", c.etiqueta));
            } else if texto.is_empty() && c.obligatorio {
                pendientes.push(format!("{grupo}: {}.", c.etiqueta));
            }
        }
    }
    let mut falta = |si: bool, texto: String| {
        if si {
            pendientes.push(texto);
        }
    };
    falta(dolar.is_none() && e.moneda != "USD", "Fechas y pago: tipo de cambio del dólar.".into());
    falta(otra_unidad && (escrito("umc").is_empty() || cifra("umc_cantidad").is_none()), "Mercancía en la factura: unidad y cantidad van juntas.".into());
    falta(c.fraccion.is_empty() || c.nico.is_empty(), "Cálculo: fracción y NICO.".into());
    falta(o.catalogo.clave_pais(&c.pais).is_none(), "Cálculo: país de origen, elegido de la lista.".into());
    falta(c.incoterm.is_empty(), "Cálculo: Incoterm.".into());
    falta(umt.is_none(), "Cálculo: la unidad de la tarifa no tiene clave en el Apéndice 7.".into());
    for (r, nombre) in o.liquidacion.renglones.iter().zip(CONCEPTOS) {
        falta(r.estado == Estado::Falta, format!("Cálculo: {nombre}."));
        falta(r.capturado && causa(r), format!("Partida: tasa y tipo de tasa de {nombre}. Escribiste el importe, y la app no los conoce."));
    }

    revisar.push("Supone una importación definitiva: clave A1 y régimen IMD. Con otra clave cambian los campos y las contribuciones.".into());
    revisar.push("Tiene una sola partida. Si la factura trae más mercancías, cada una necesita la suya.".into());
    for r in o.catalogo.regulaciones(&c.fraccion, &c.nico) {
        revisar.push(format!("{}. {}", r.titulo, r.detalle));
    }
    revisar.push("Permisos y NOM: la app solo tiene los de la Secretaría de Economía, al 24/11/2026. Consulta los de Salud, SADER, SEMARNAT, SEDENA y demás dependencias.".into());
    revisar.push("La app no llena los identificadores del Apéndice 8, a nivel pedimento ni partida.".into());
    revisar.push("Los importes llevan centavos y el total va en pesos. Confirma el redondeo de cada contribución.".into());
    revisar.push("PRV y CNT: $696 sin fuente citada. El Apéndice 12 pide PRV e IVA/PRV por separado.".into());
    revisar.push("Decrementables y embalajes: la app no los pide. Si los hay, cambian el valor en aduana.".into());
    match trato {
        Some(t) => revisar.push(format!(
            "Con el {}, declara el identificador del tratado en la partida y conserva la certificación de origen válida y vigente. Sin ella no procede la preferencia.",
            t.tratado
        )),
        None if !igi.capturado => revisar.push("El IGI usa la tasa general. Si la mercancía es originaria de un país con tratado, elige el trato preferencial.".into()),
        None => {}
    }
    if e.suma[..2].contains(&false) && !e.incoterm.is_empty() {
        revisar.push(format!("Con {} el precio incluye gastos. El Anexo 22 pide el precio pagado sin fletes ni seguros cuando la factura los separa.", e.incoterm));
    }
    if escrito("proveedor_id").is_empty() {
        revisar.push("Si el proveedor no tiene identificación fiscal, dilo en Observaciones, con la declaración del importador.".into());
    }
    if causa(ieps) && e.bien.is_some() && abreviatura_ieps.is_none() {
        revisar.push("Elige la abreviatura del IEPS en el Apéndice 12: el bien admite más de una.".into());
    }
    if !o.liquidacion.total.nota.is_empty() {
        revisar.push(format!("La liquidación no está completa. {}.", o.liquidacion.total.nota.trim_end_matches('.')));
    }
    for campo in campos().filter(|c| !legible(escrito(c.clave))) {
        revisar.push(format!("{}: el PDF muestra \"?\" en las letras que no puede escribir. El CSV las conserva.", campo.etiqueta));
    }
    Pedimento { bloques, valor, pendientes, revisar }
}

/// Documentos del art. 36-A, fracción I, y del 59, fracción III. Ley Aduanera, última reforma DOF 23/10/2026.
const DOCUMENTOS: [&str; 9] = [
    "CFDI o documento equivalente, con su acuse de valor. Art. 36-A, fr. I, inciso a, y art. 59-A.",
    "Conocimiento de embarque, lista de empaque, guía u otro documento de transporte. Art. 36-A, fr. I, inciso b.",
    "Cumplimiento de regulaciones y restricciones no arancelarias. Art. 36-A, fr. I, inciso c.",
    "Origen y procedencia, para preferencias arancelarias y cuotas compensatorias. Art. 36-A, fr. I, inciso d.",
    "Garantía en cuenta aduanera, si el valor declarado es menor que el precio estimado. Art. 36-A, fr. I, inciso e.",
    "Dictamen de peso, volumen u otras características, si el SAT lo pide para la mercancía. Art. 36-A, fr. I, inciso f.",
    "Números de serie, parte, marca y modelo, si existen. Art. 36-A, fr. I.",
    "Manifestación de valor, bajo protesta de decir verdad. Art. 59, fr. III.",
    "Encargo conferido al agente aduanal o a la agencia aduanal. Art. 59, fr. III.",
];

fn pintar(pdf: &mut Pdf, bloques: &[Bloque]) {
    for b in bloques {
        pdf.banda(b.titulo);
        for fila in &b.filas {
            let valores: Vec<String> = fila.iter().map(Dato::impreso).collect();
            let celdas: Vec<Celda> = fila
                .iter()
                .zip(&valores)
                .map(|(d, valor)| Celda {
                    peso: d.peso,
                    titulo: d.campo,
                    valor,
                    tinta: match d.situacion {
                        Situacion::Falta | Situacion::Revisar => Tinta::Aviso,
                        Situacion::Agente | Situacion::Vacio => Tinta::Tenue,
                        Situacion::Listo => Tinta::Negra,
                    },
                })
                .collect();
            pdf.fila(&celdas);
        }
    }
}

impl Pedimento {
    fn pdf_pedimento(&self) -> Vec<u8> {
        let mut p = Pdf::nuevo("Pedimento de importación. Borrador", "ANEXO DEL PEDIMENTO. BORRADOR SIN VALIDEZ");
        p.parrafo(AVISO, Tinta::Aviso);
        pintar(&mut p, &self.bloques);
        p.parrafo("FIN DE PEDIMENTO. NUM. TOTAL DE PARTIDAS: 1. CLAVE PREVALIDADOR: la pone el agente aduanal.", Tinta::Negra);
        p.parrafo(FUENTES, Tinta::Tenue);
        p.terminar(AVISO)
    }

    fn pdf_valor(&self) -> Vec<u8> {
        let mut p = Pdf::nuevo("Valor en aduana", "VALOR EN ADUANA. BORRADOR SIN VALIDEZ");
        p.parrafo(
            "Reúne los datos para preparar la manifestación de valor (Ley Aduanera, art. 59, fracción III). No es la manifestación: el importador la presenta ante la autoridad, bajo protesta de decir verdad.",
            Tinta::Negra,
        );
        pintar(&mut p, &self.valor);
        p.terminar(AVISO)
    }

    fn pdf_revision(&self) -> Vec<u8> {
        let mut p = Pdf::nuevo("Revisión del pedimento", "REVISIÓN DEL PEDIMENTO. BORRADOR SIN VALIDEZ");
        p.parrafo(AVISO, Tinta::Aviso);
        p.subtitulo(&format!("Datos que faltan o debes corregir ({})", self.pendientes.len()));
        if self.pendientes.is_empty() {
            p.parrafo("No falta ningún campo de los que pide la app.", Tinta::Negra);
        }
        self.pendientes.iter().for_each(|t| p.casilla(t));
        p.subtitulo("Puntos que debes comprobar");
        self.revisar.iter().for_each(|t| p.casilla(t));
        p.subtitulo("Documentos e información que acompañan al pedimento");
        DOCUMENTOS.iter().for_each(|t| p.casilla(t));
        p.parrafo("Ley Aduanera, última reforma DOF 23/10/2026. Confirma con tu agente aduanal cuáles aplican.", Tinta::Tenue);
        p.terminar(AVISO)
    }

    fn csv(&self) -> String {
        let mut s = String::from("\u{feff}Bloque,Campo,Valor,Situación\r\n");
        for b in &self.bloques {
            for d in b.filas.iter().flatten() {
                let situacion = match d.situacion {
                    Situacion::Listo => "Con dato",
                    Situacion::Falta => "Falta",
                    Situacion::Revisar => "Revisar",
                    Situacion::Agente => "Lo pone el agente o la aduana",
                    Situacion::Vacio => "Sin dato, opcional",
                };
                s += &[b.titulo, d.campo, &d.valor, situacion].map(celda).join(",");
                s += "\r\n";
            }
        }
        s + &["Aviso", "", AVISO, ""].map(celda).join(",") + "\r\n"
    }

    /// Escribe los cuatro archivos en una carpeta nueva y devuelve su ruta.
    pub fn guardar(&self, dentro: &Path, nombre: &str) -> Result<PathBuf, String> {
        let carpeta = crear_carpeta(dentro, &format!("Pedimento {nombre}"))?;
        escribir(&carpeta, "1 Pedimento borrador", "pdf", self.pdf_pedimento())?;
        escribir(&carpeta, "2 Valor en aduana", "pdf", self.pdf_valor())?;
        escribir(&carpeta, "3 Revisión y documentos", "pdf", self.pdf_revision())?;
        escribir(&carpeta, "4 Datos del pedimento", "csv", self.csv())?;
        Ok(carpeta)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn rfc_y_curp() {
        for bueno in ["eje010203ab1", "AAAA010203AB1", "Ñ&A991231ZZ9"] {
            assert_eq!(error(Tipo::Rfc, bueno), None, "{bueno}");
        }
        for malo in ["ABC", "EJE011303AB1", "EJE 010203 AB1", "EJE-010203-AB", "ññññññññññññ", "EJE0102€3AB1"] {
            assert!(error(Tipo::Rfc, malo).is_some(), "{malo}");
        }
        assert_eq!(error(Tipo::Curp, "AAAA010203HDFBBB01"), None);
        assert!(error(Tipo::Curp, "AAAA010203QDFBBB01").is_some());
    }

    /// Las claves se guardan en el archivo: repetir una mezclaría dos datos.
    #[test]
    fn claves_unicas_y_listas_con_opciones() {
        let c = Catalogo::cargar();
        let mut claves: Vec<_> = campos().map(|c| c.clave).collect();
        let n = claves.len();
        claves.sort_unstable();
        claves.dedup();
        assert_eq!(claves.len(), n);
        for campo in campos() {
            if let Tipo::De(lista) = campo.tipo {
                assert!(!opciones(&c.anexo22, lista).is_empty(), "{}", campo.clave);
            }
        }
        // Solo quedan sin clave las que no son una unidad.
        let sin: std::collections::BTreeSet<_> =
            c.registros.iter().map(|r| r.fila.unidad.as_str()).filter(|u| clave_unidad(u).is_none()).collect();
        assert!(sin.iter().all(|u| ["", "Prohibida"].contains(u)), "{sin:?}");
    }
}
