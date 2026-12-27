//! Borrador del pedimento de importación definitiva, con los campos del Anexo 22 de las RGCE 2026.
//!
//! Lo que la app no sabe se marca "Falta". Lo que solo pone el agente aduanal o la aduana, también se dice.
//! Un solo armado (`Pedimento`) alimenta los cinco archivos: así no pueden contradecirse.
use crate::almacen::Captura;
use crate::calculo::{ANIO_DTA, DTA_MINIMO, Entrada, Estado, Liquidacion, Renglon, Trato, anio, miles, numero};
use crate::catalogo::{Anexo22, Catalogo};
use crate::exportar::{CONCEPTOS, celda, crear_carpeta, escribir};
use crate::m3::{self, M3};
use crate::unidades;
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
    Pago,
    Guia,
    Figura,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tipo {
    Texto,
    Numero,
    Fecha,
    Rfc,
    Curp,
    /// Exactamente tantos dígitos.
    Cifras(usize),
    De(Lista),
}

pub struct Campo {
    pub clave: &'static str,
    pub etiqueta: &'static str,
    pub tipo: Tipo,
    pub obligatorio: bool,
    /// Ocupa más ancho: nombres, domicilios, descripciones.
    pub largo: bool,
    pub ayuda: &'static str,
}

const fn campo(clave: &'static str, etiqueta: &'static str, tipo: Tipo) -> Campo {
    Campo { clave, etiqueta, tipo, obligatorio: true, largo: false, ayuda: "" }
}
const fn largo(clave: &'static str, etiqueta: &'static str) -> Campo {
    Campo { clave, etiqueta, tipo: Tipo::Texto, obligatorio: true, largo: true, ayuda: "" }
}
const fn opcional(c: Campo) -> Campo {
    Campo { obligatorio: false, ..c }
}

/// Explicación breve de qué va en el campo. Se abre con la «i» o con F1.
const fn con(ayuda: &'static str, c: Campo) -> Campo {
    Campo { ayuda, ..c }
}

/// Lo que pide la pantalla, en orden. Las claves se guardan en el archivo de operaciones: no las cambies.
pub const GRUPOS: [(&str, &[Campo]); 5] = [
    (
        "Importador y proveedor",
        &[
            con("Quien importa, escrito igual que en su constancia de situación fiscal.", largo("importador", "Importador: nombre o razón social")),
            campo("rfc", "RFC del importador", Tipo::Rfc),
            opcional(con("Solo si el importador es una persona física.", campo("curp", "CURP del importador", Tipo::Curp))),
            con("Domicilio fiscal del importador, como aparece en el RFC.", largo("calle", "Calle del importador")),
            con("Si no tiene número, escribe S/N.", campo("num_exterior", "Número exterior", Tipo::Texto)),
            opcional(campo("num_interior", "Número interior", Tipo::Texto)),
            campo("codigo_postal", "Código postal", Tipo::Cifras(5)),
            campo("municipio", "Municipio o ciudad", Tipo::Texto),
            opcional(campo("entidad", "Estado", Tipo::Texto)),
            con("Quien te vende la mercancía en el extranjero, como aparece en la factura.", largo("proveedor", "Proveedor: nombre o razón social")),
            con("El número con el que el proveedor paga impuestos en su país. Por ejemplo, el EIN o el VAT.", campo("proveedor_id", "Identificación fiscal del proveedor", Tipo::Texto)),
            largo("proveedor_domicilio", "Domicilio del proveedor"),
            campo("factura", "Número de factura", Tipo::Texto),
            campo("factura_fecha", "Fecha de la factura", Tipo::Fecha),
            con("El número que devuelve la Ventanilla Digital al transmitir los datos de la factura. También se le llama COVE.", campo("acuse", "Acuse de valor", Tipo::Texto)),
            con("Hay vinculación si comprador y vendedor están relacionados: socios, familiares o empresas del mismo grupo.", campo("vinculacion", "Vinculación con el proveedor", Tipo::De(Lista::Vinculacion))),
            con("El país de quien te vende. Puede ser distinto del país de origen de la mercancía.", campo("pais_vendedor", "País vendedor", Tipo::De(Lista::Pais))),
        ],
    ),
    (
        "Mercancía en la factura",
        &[
            con("Qué es la mercancía, con el detalle que permite clasificarla: material, uso y características.", largo("descripcion", "Descripción comercial")),
            con("Cómo se determinó el valor. Lo más común es el valor de transacción: lo que pagaste por la mercancía.", campo("valoracion", "Método de valoración", Tipo::De(Lista::Valoracion))),
            opcional(campo("marca", "Marca", Tipo::Texto)),
            opcional(campo("modelo", "Modelo", Tipo::Texto)),
            opcional(campo("codigo", "Código de producto", Tipo::Texto)),
            opcional(con("Los permisos, avisos o normas que cumple la mercancía. La lista que ves en Cálculo solo cubre a la Secretaría de Economía.", largo("permisos", "Permisos y NOM: clave y número"))),
        ],
    ),
    (
        "Transporte y despacho",
        &[
            con("La aduana por la que la mercancía entra a México.", campo("aduana_entrada", "Aduana de entrada", Tipo::De(Lista::Aduana))),
            con("La aduana donde se presenta el pedimento. Suele ser la misma de entrada.", campo("aduana_despacho", "Aduana de despacho", Tipo::De(Lista::Aduana))),
            con("La zona del país donde se queda la mercancía.", campo("destino", "Destino de la mercancía", Tipo::De(Lista::Destino))),
            con("En qué llega la mercancía a México.", campo("transporte_entrada", "Transporte de entrada al país", Tipo::De(Lista::Transporte))),
            con("En qué llega la mercancía a la aduana de despacho.", campo("transporte_arribo", "Transporte de arribo a la aduana", Tipo::De(Lista::Transporte))),
            con("En qué sale la mercancía de la aduana de despacho.", campo("transporte_salida", "Transporte de salida de la aduana", Tipo::De(Lista::Transporte))),
            opcional(con("Por carretera, las placas. Por tren, el furgón. Por mar, el nombre de la embarcación.", campo("transporte_id", "Placas, furgón o embarcación", Tipo::Texto))),
            opcional(con("El país del vehículo o la bandera del barco.", campo("transporte_pais", "País del transporte", Tipo::De(Lista::Pais)))),
            opcional(largo("transportista", "Transportista: nombre o razón social")),
            opcional(campo("transportista_rfc", "RFC del transportista", Tipo::Rfc)),
            con("El número del documento de transporte: guía aérea, conocimiento de embarque o carta de porte.", campo("guia", "Guía o conocimiento de embarque", Tipo::Texto)),
            con("Master es la guía de la línea que transporta. House es la que emite el agente de carga.", campo("guia_tipo", "Tipo de guía", Tipo::De(Lista::Guia))),
            opcional(con("El número y la clave de tipo del Apéndice 10, por ejemplo: MSCU1234567 1. Separa varios con comas.", campo("contenedor", "Contenedores: número y tipo", Tipo::Texto))),
            con("Lo que dicen los bultos por fuera y cuántos son. Por ejemplo: S/M, S/N, 40 cajas.", largo("bultos", "Marcas, números y total de bultos")),
            con("El peso de la mercancía con su empaque, siempre en kilogramos.", campo("peso", "Peso bruto en kilogramos", Tipo::Numero)),
        ],
    ),
    (
        "Fechas y pago",
        &[
            con("El día en que la mercancía entró a México.", campo("fecha_entrada", "Fecha de entrada", Tipo::Fecha)),
            campo("fecha_pago", "Fecha de pago", Tipo::Fecha),
            opcional(con("Cuántos pesos vale un dólar. El pedimento lo pide aunque la factura esté en otra moneda.", campo("tc_dolar", "Tipo de cambio del dólar, si la factura usa otra moneda", Tipo::Numero))),
            con("El valor total que cubre el seguro, no lo que pagaste por él. La prima va en Cálculo, en Seguro.", campo("seguro_valor", "Valor asegurado en pesos (MXN)", Tipo::Numero)),
            con("Cómo se pagan las contribuciones. Lo más común es la clave 0, efectivo.", campo("pago", "Forma de pago", Tipo::De(Lista::Pago))),
            opcional(largo("observaciones", "Observaciones")),
        ],
    ),
    (
        "Agente aduanal, para el archivo M3",
        &[
            opcional(con("Los 4 dígitos de la patente o autorización de quien firma. Si tiene menos, agrega ceros al principio.", campo("patente", "Patente o autorización", Tipo::Cifras(4)))),
            opcional(con("Los 7 dígitos que asigna el agente. El primero es el último dígito del año.", campo("num_pedimento", "Número de pedimento", Tipo::Cifras(7)))),
            opcional(campo("agente_curp", "CURP del agente o representante", Tipo::Curp)),
            opcional(con("El RFC del agente o de la sociedad que te factura el servicio.", campo("agente_rfc", "RFC de quien factura el despacho", Tipo::Rfc))),
            opcional(campo("agente_figura", "Quién firma", Tipo::De(Lista::Figura))),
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
        Lista::Pago => a.pagos.clone(),
        // Anexo 22, partidas, campo 4.
        Lista::Vinculacion => fijas(&[
            ("0", "No existe vinculación"),
            ("1", "Sí existe y no afecta el valor en aduana"),
            ("2", "Sí existe y afecta el valor en aduana"),
        ]),
        Lista::Guia => fijas(&[("M", "Master"), ("H", "House")]),
        // Lineamientos M3, registro 800, campo 3.
        Lista::Figura => fijas(&[
            ("1", "Agente aduanal"),
            ("2", "Apoderado aduanal o representante legal acreditado"),
            ("3", "Mandatario de agente aduanal"),
        ]),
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
        Tipo::Cifras(n) if texto.len() != n || !texto.bytes().all(|b| b.is_ascii_digit()) => Some(match n {
            4 => "Son 4 dígitos.",
            5 => "Son 5 dígitos.",
            _ => "Son 7 dígitos.",
        }),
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
    pub m3: M3,
}

pub struct Origen<'a> {
    pub captura: &'a Captura,
    pub entrada: &'a Entrada,
    pub liquidacion: &'a Liquidacion,
    pub catalogo: &'a Catalogo,
    /// Unidad de la tarifa, como la escribe la LIGIE.
    pub unidad: &'a str,
}

/// La cantidad en la unidad de la tarifa: la misma, convertida, o la que escribió la persona.
pub fn cantidad_tarifa(c: &Captura, factura: Option<Decimal>, ligie: &str) -> Option<Decimal> {
    let tarifa = unidades::clave(ligie)?;
    let unidad = if c.unidad.is_empty() { tarifa } else { &c.unidad };
    factura.and_then(|n| unidades::convertir(n, unidad, tarifa)).or_else(|| {
        numero(&c.cantidad_tarifa).ok().flatten().filter(|n| !n.is_zero() && unidad != tarifa)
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

/// Un cero conocido no se declara; un dato que falta sí se muestra.
fn causa(r: &Renglon) -> bool {
    !(r.estado == Estado::Completo && r.importe.is_some_and(|n| n.is_zero()))
}

fn cantidad(n: Decimal) -> String {
    miles(n, n.scale())
}

fn bloque(titulo: &'static str, filas: Vec<Vec<Dato>>) -> Bloque {
    Bloque { titulo, filas }
}

impl<'a> Origen<'a> {
    /// Lo escrito en la pantalla.
    fn escrito(&self, clave: &str) -> &'a str {
        self.captura.pedimento.get(clave).map(|t| t.trim()).unwrap_or_default()
    }

    /// Lo escrito en la pantalla, con su validación.
    fn ficha(&self, clave: &str, nombre: &'static str) -> Dato {
        let campo = campos().find(|c| c.clave == clave).expect("la clave está en GRUPOS");
        let texto = self.escrito(clave);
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
    }

    /// Lo que llena el agente, si la persona no lo escribió.
    fn de_agente(&self, clave: &str, campo: &'static str) -> Dato {
        if self.escrito(clave).is_empty() { agente(campo) } else { self.ficha(clave, campo) }
    }

    /// El Anexo 22 lo imprime en una línea; el M3 lo pide por partes.
    fn domicilio(&self, nombre: &'static str) -> Dato {
        let partes = ["calle", "num_exterior", "num_interior", "codigo_postal", "municipio", "entidad"].map(|k| self.ficha(k, nombre));
        let de = |s| partes.iter().any(|d| d.situacion == s);
        let texto = partes.iter().map(|d| d.valor.as_str()).filter(|v| !v.is_empty()).collect::<Vec<_>>().join(", ");
        match texto.is_empty() {
            true => dato(nombre, Situacion::Falta, ""),
            _ if de(Situacion::Falta) || de(Situacion::Revisar) => dato(nombre, Situacion::Revisar, texto),
            _ => listo(nombre, texto),
        }
    }

    fn vinculacion(&self, campo: &'static str) -> Dato {
        match self.escrito("vinculacion") {
            "" => dato(campo, Situacion::Falta, ""),
            "0" => listo(campo, "NO"),
            _ => listo(campo, "SI"),
        }
    }

    fn incoterm(&self, campo: &'static str) -> Dato {
        let c = self.captura;
        si_hay(campo, (!c.incoterm.is_empty()).then(|| c.incoterm.clone()))
    }

    /// Un gasto que ya va en el precio no se declara aparte.
    fn gasto(&self, i: usize, campo: &'static str) -> Dato {
        let e = self.entrada;
        if e.incoterm.is_empty() {
            return dato(campo, Situacion::Falta, "");
        }
        match e.gastos[i].en_pesos(e) {
            _ if !e.suma[i] => listo(campo, "0.00"),
            Some(n) => listo(campo, miles(n, 2)),
            None if i == 2 && e.gastos[i].importe.is_none() => dato(campo, Situacion::Vacio, ""),
            None => dato(campo, Situacion::Falta, ""),
        }
    }

    /// Pesos por dólar: el de la factura si es en dólares, o el que pide el pedimento.
    fn dolar(&self) -> Option<Decimal> {
        let e = self.entrada;
        if e.moneda == "USD" { e.tipo_cambio } else { numero(self.escrito("tc_dolar")).ok().flatten().filter(|n| !n.is_zero()) }
    }

    fn en_dolares(&self) -> Dato {
        let aduana = &self.liquidacion.renglones[2];
        match (self.dolar().and_then(|tc| aduana.importe?.checked_div(tc)), aduana.estado) {
            (Some(n), Estado::Completo) => listo("VALOR DOLARES", miles(n, 2)),
            (Some(n), _) => dato("VALOR DOLARES", Situacion::Revisar, miles(n, 2)),
            _ => dato("VALOR DOLARES", Situacion::Falta, ""),
        }
    }

    fn trato(&self) -> Option<&'a Trato> {
        self.entrada.mercancia.as_ref().and_then(|m| m.trato.as_ref())
    }

    fn abreviatura_ieps(&self) -> Option<&'static str> {
        self.entrada.bien.as_ref().and_then(|b| clave_ieps(&b.clave))
    }

    /// Clave de la unidad de la factura.
    fn umc(&self) -> Option<&'a str> {
        let c = self.captura;
        if c.unidad.is_empty() { unidades::clave(self.unidad) } else { Some(c.unidad.as_str()) }
    }

    /// La tasa del DTA depende de cuál de las reglas ganó: tipo y tasa.
    fn tasa_dta(&self) -> [Dato; 2] {
        let (e, dta, trato) = (self.entrada, &self.liquidacion.renglones[6], self.trato());
        let par = |tipo: &str, tasa: String| [listo("CVE. T. TASA", tipo), listo("TASA", tasa)];
        let sin = |s| [dato("CVE. T. TASA", s, ""), dato("TASA", s, "")];
        match dta.importe {
            Some(_) if !dta.capturado && trato.is_some_and(|t| t.sin_dta) => sin(Situacion::Vacio),
            Some(n) if !dta.capturado && trato.is_some() => par("4", miles(n, 2)),
            Some(_) if dta.capturado => sin(Situacion::Falta),
            Some(n) if e.anio == Some(ANIO_DTA) && n == Decimal::from(DTA_MINIMO) => par("3", miles(n, 2)),
            Some(_) => par("7", "8".into()),
            None => sin(Situacion::Falta),
        }
    }

    fn total(&self, campo: &'static str, aplica: Option<bool>) -> Dato {
        let t = &self.liquidacion.total;
        match (t.importe, aplica) {
            (Some(_), Some(false)) => listo(campo, "0.00"),
            (Some(n), Some(true)) if t.titulo == "Total" => listo(campo, miles(n, 2)),
            (Some(n), Some(true)) => dato(campo, Situacion::Revisar, miles(n, 2)),
            _ => dato(campo, Situacion::Falta, ""),
        }
    }

    fn cuadro_liquidacion(&self) -> Vec<Vec<Dato>> {
        let [_, _, _, igi, cuota, ieps, dta, iva, prv] = &self.liquidacion.renglones;
        let mut cuadro = Vec::new();
        if causa(dta) {
            cuadro.push(("DTA", dta));
        }
        if causa(cuota) {
            cuadro.push(("C.C.", cuota));
        }
        cuadro.push(("IVA", iva));
        if causa(ieps) {
            cuadro.push((self.abreviatura_ieps().unwrap_or("IEPS"), ieps));
        }
        cuadro.push(("IGI/IGE", igi));
        cuadro.push(("PRV y CNT", prv));
        let mut filas: Vec<Vec<Dato>> = cuadro
            .iter()
            .map(|(concepto, r)| vec![listo("CONCEPTO", *concepto), self.ficha("pago", "F.P."), importe("IMPORTE", r).peso(2.0)])
            .collect();
        let efectivo = match self.escrito("pago") {
            "" => None,
            p => Some(p == "0"),
        };
        filas.push(vec![
            self.total("EFECTIVO", efectivo),
            self.total("OTROS", efectivo.map(|e| !e)),
            self.total("TOTAL", Some(true)),
        ]);
        filas
    }

    /// Una fila de la partida: la contribución con su tasa y su importe.
    fn contribucion(&self, concepto: &'static str, r: &Renglon, tasa: Option<(String, &str)>) -> Vec<Dato> {
        let (tasa, tipo) = match tasa.filter(|_| !r.capturado) {
            Some((t, k)) => (listo("TASA", t), listo("T.T.", k)),
            None => (dato("TASA", Situacion::Falta, ""), dato("T.T.", Situacion::Falta, "")),
        };
        vec![listo("CON.", concepto), tasa, tipo, self.ficha("pago", "F.P."), importe("IMPORTE", r).peso(2.0)]
    }

    fn partida(&self) -> Vec<Vec<Dato>> {
        let (c, e) = (self.captura, self.entrada);
        let [comercial, _, aduana, igi, cuota, ieps, _, iva, _] = &self.liquidacion.renglones;
        let umt = unidades::clave(self.unidad);
        let umt_cantidad = cantidad_tarifa(c, e.cantidad, self.unidad);
        let unitario = comercial.importe.zip(e.cantidad).and_then(|(v, n)| v.checked_div(n)).map(|n| {
            let n = n.round_dp_with_strategy(5, RoundingStrategy::MidpointAwayFromZero).normalize();
            miles(n, n.scale().max(2))
        });
        let pais_vendedor = self.escrito("pais_vendedor");
        let mut partida = vec![
            vec![
                listo("SEC.", "1").peso(0.6),
                si_hay("FRACCION", (!c.fraccion.is_empty()).then(|| c.fraccion.replace('.', ""))).peso(1.3),
                si_hay("SUBD. / NÚM. IDENTIFICACIÓN COMERCIAL", (!c.nico.is_empty()).then(|| c.nico.clone())).peso(1.7),
                self.ficha("vinculacion", "VINC."),
                self.ficha("valoracion", "MET. VAL."),
                si_hay("P. V/C", (!pais_vendedor.is_empty()).then(|| pais_vendedor.into())),
                si_hay("P. O/D", self.catalogo.clave_pais(&c.pais).map(String::from)),
            ],
            vec![
                si_hay("UMC", self.umc().map(String::from)),
                si_hay("CANTIDAD UMC", e.cantidad.map(cantidad)).peso(2.0),
                si_hay("UMT", umt.map(String::from)),
                si_hay("CANTIDAD UMT", umt_cantidad.map(cantidad)).peso(2.0),
            ],
            vec![self.ficha("descripcion", "DESCRIPCION")],
            vec![
                importe("VAL. ADU/USD", aduana),
                importe("IMP. PRECIO PAG.", comercial),
                si_hay("PRECIO UNIT.", unitario),
                dato("VAL. AGREG.", Situacion::Vacio, ""),
            ],
            vec![self.ficha("marca", "MARCA"), self.ficha("modelo", "MODELO"), self.ficha("codigo", "CÓDIGO PRODUCTO")],
        ];
        let mercancia = self.entrada.mercancia.as_ref();
        let tasa_igi = mercancia.and_then(|m| m.tasa_igi()).map(|t| (t.to_string(), "1"));
        let tasa_cuota = mercancia.and_then(|m| m.cuota.as_ref()?.tasa).map(|t| (t.to_string(), "1"));
        partida.push(self.contribucion("IGI/IGE", igi, tasa_igi));
        if causa(cuota) {
            partida.push(self.contribucion("C.C.", cuota, tasa_cuota));
        }
        if causa(ieps) {
            partida.push(self.contribucion(self.abreviatura_ieps().unwrap_or("IEPS"), ieps, None));
        }
        partida.push(self.contribucion("IVA", iva, Some(("16".into(), "1"))));
        partida
    }

    fn bloque_pedimento(&self) -> Bloque {
        let [comercial, _, aduana, ..] = &self.liquidacion.renglones;
        bloque(
            "PEDIMENTO",
            vec![
                vec![
                    self.de_agente("num_pedimento", "NUM. PEDIMENTO").peso(2.0),
                    listo("T. OPER", "IMP"),
                    listo("CVE. PEDIMENTO", "A1"),
                    listo("REGIMEN", "IMD"),
                    agente("CERTIFICACIONES").peso(1.6),
                ],
                vec![
                    self.ficha("destino", "DESTINO"),
                    si_hay("TIPO CAMBIO", self.dolar().map(|n| miles(n, n.scale().max(4)))),
                    self.ficha("peso", "PESO BRUTO"),
                    self.ficha("aduana_entrada", "ADUANA E/S"),
                ],
                vec![
                    self.ficha("transporte_entrada", "MEDIO DE TRANSPORTE ENTRADA/SALIDA"),
                    self.ficha("transporte_arribo", "MEDIO DE TRANSPORTE ARRIBO"),
                    self.ficha("transporte_salida", "MEDIO DE TRANSPORTE SALIDA"),
                ],
                vec![self.en_dolares(), importe("VALOR ADUANA", aduana), importe("PRECIO PAGADO/VALOR COMERCIAL", comercial)],
            ],
        )
    }

    fn bloque_importador(&self) -> Bloque {
        bloque(
            "DATOS DEL IMPORTADOR/EXPORTADOR",
            vec![
                vec![self.ficha("rfc", "CLAVE EN EL RFC"), self.ficha("curp", "CURP")],
                vec![self.ficha("importador", "NOMBRE, DENOMINACION O RAZON SOCIAL")],
                vec![self.domicilio("DOMICILIO")],
                vec![
                    self.ficha("seguro_valor", "VAL. SEGUROS"),
                    self.gasto(1, "SEGUROS"),
                    self.gasto(0, "FLETES"),
                    dato("EMBALAJES", Situacion::Vacio, ""),
                    self.gasto(2, "OTROS INCREMENTABLES"),
                ],
            ],
        )
    }

    /// Decrementables, fechas y lo que se liquida.
    fn bloques_liquidacion(&self) -> [Bloque; 4] {
        let [dta_tipo, dta_tasa] = self.tasa_dta();
        [
            bloque(
                "VALOR DECREMENTABLES",
                vec![
                    ["TRANSPORTE", "SEGURO", "CARGA", "DESCARGA", "OTROS"].map(|n| dato(n, Situacion::Vacio, "")).to_vec(),
                    vec![
                        agente("CODIGO DE ACEPTACION"),
                        agente("CODIGO DE BARRAS"),
                        self.ficha("aduana_despacho", "CLAVE DE LA SECCION ADUANERA DE DESPACHO"),
                    ],
                    vec![self.ficha("bultos", "MARCAS, NÚMEROS Y TOTAL DE BULTOS")],
                ],
            ),
            bloque("FECHAS", vec![vec![self.ficha("fecha_entrada", "ENTRADA"), self.ficha("fecha_pago", "PAGO")]]),
            bloque("TASAS A NIVEL PEDIMENTO", vec![vec![listo("CONTRIB.", "DTA"), dta_tipo, dta_tasa]]),
            bloque("CUADRO DE LIQUIDACION", self.cuadro_liquidacion()),
        ]
    }

    /// Proveedor, transporte, guías y observaciones.
    fn bloques_proveedor_transporte(&self) -> [Bloque; 4] {
        [
            bloque(
                "DATOS DEL PROVEEDOR O COMPRADOR",
                vec![
                    vec![self.ficha("proveedor_id", "ID. FISCAL"), self.ficha("proveedor", "NOMBRE, DENOMINACION O RAZON SOCIAL").peso(2.0)],
                    vec![
                        self.ficha("factura", "NUM. CFDI O DOCUMENTO EQUIVALENTE"),
                        self.ficha("acuse", "NÚMERO DE ACUSE DE VALOR"),
                        self.vinculacion("VINCULACIÓN"),
                        self.incoterm("INCOTERM"),
                    ],
                ],
            ),
            bloque(
                "DATOS DEL TRANSPORTE Y TRANSPORTISTA",
                vec![
                    vec![self.ficha("transporte_id", "IDENTIFICACION").peso(3.0), self.ficha("transporte_pais", "PAÍS")],
                    vec![self.ficha("transportista", "TRANSPORTISTA").peso(3.0), self.ficha("transportista_rfc", "RFC")],
                ],
            ),
            bloque(
                "GUIAS, MANIFIESTOS O CONOCIMIENTOS DE EMBARQUE",
                vec![vec![
                    self.ficha("guia", "NÚMERO (GUIA/ORDEN EMBARQUE)").peso(3.0),
                    self.ficha("guia_tipo", "ID"),
                    self.ficha("contenedor", "CONTENEDORES: NÚMERO/TIPO").peso(3.0),
                ]],
            ),
            bloque("OBSERVACIONES", vec![vec![self.ficha("observaciones", "OBSERVACIONES")]]),
        ]
    }

    /// Los bloques del formato M1.1, en su orden.
    fn bloques(&self) -> Vec<Bloque> {
        let mut bloques = vec![self.bloque_pedimento(), self.bloque_importador()];
        bloques.extend(self.bloques_liquidacion());
        bloques.extend(self.bloques_proveedor_transporte());
        bloques.push(bloque("PARTIDAS", self.partida()));
        bloques.push(bloque(
            "REGULACIONES, RESTRICCIONES NO ARANCELARIAS Y NOM",
            vec![vec![self.ficha("permisos", "CLAVE Y NUM. PERMISO O NOM")]],
        ));
        bloques.push(bloque(
            "AGENTE ADUANAL, AGENCIA ADUANAL, APODERADO ADUANAL O DE ALMACÉN",
            vec![
                vec![agente("NOMBRE O RAZ. SOC."), self.de_agente("patente", "PATENTE O AUTORIZACIÓN")],
                vec![agente("NÚMERO DE SERIE DEL CERTIFICADO"), agente("E.FIRMA")],
            ],
        ));
        bloques
    }

    fn bloque_factura(&self) -> Bloque {
        let e = self.entrada;
        let factura = e.cantidad.zip(e.precio).and_then(|(n, p)| n.checked_mul(p)).filter(|_| !e.moneda.is_empty());
        bloque(
            "FACTURA",
            vec![
                vec![self.ficha("factura", "Número"), self.ficha("factura_fecha", "Fecha"), self.ficha("acuse", "Acuse de valor"), self.incoterm("Incoterm")],
                vec![self.ficha("descripcion", "Descripción comercial")],
                vec![
                    si_hay("Cantidad", e.cantidad.map(|n| format!("{} {}", cantidad(n), self.umc().map_or("", unidades::plural)))),
                    si_hay("Precio unitario", e.precio.map(|n| format!("{} {}", miles(n, n.scale().max(2)), e.moneda))),
                    si_hay("Valor en su moneda", factura.map(|n| format!("{} {}", miles(n, 2), e.moneda))),
                    si_hay("Tipo de cambio", if e.moneda == "MXN" { Some("1".into()) } else { e.tipo_cambio.map(|n| n.to_string()) }),
                ],
            ],
        )
    }

    /// Los datos con los que se determina el valor en aduana.
    fn valor(&self) -> Vec<Bloque> {
        let [comercial, incrementables, aduana, ..] = &self.liquidacion.renglones;
        // Apoyo para la manifestación de valor: cada gasto con su cuenta.
        let gasto = |(i, nombre): (usize, &str)| {
            let g = &self.entrada.gastos[i];
            vec![
                listo("Concepto", nombre),
                match g.importe {
                    Some(n) => listo("Importe y moneda", format!("{} {}", miles(n, 2), g.moneda)),
                    None => dato("Importe y moneda", Situacion::Vacio, ""),
                },
                self.gasto(i, "Se suma, en pesos"),
            ]
        };
        let gastos = ["Flete", "Seguro", "Otros gastos"].into_iter().enumerate().map(gasto).collect();
        vec![
            bloque(
                "IMPORTADOR",
                vec![
                    vec![self.ficha("importador", "Nombre o razón social").peso(2.0), self.ficha("rfc", "RFC")],
                    vec![self.domicilio("Domicilio fiscal")],
                ],
            ),
            bloque(
                "PROVEEDOR",
                vec![
                    vec![self.ficha("proveedor", "Nombre o razón social").peso(2.0), self.ficha("proveedor_id", "Identificación fiscal")],
                    vec![self.ficha("proveedor_domicilio", "Domicilio")],
                    vec![self.vinculacion("Existe vinculación"), self.ficha("valoracion", "Método de valoración (Apéndice 11)")],
                ],
            ),
            self.bloque_factura(),
            bloque("INCREMENTABLES", gastos),
            bloque(
                "VALOR EN ADUANA, EN PESOS",
                vec![vec![
                    importe("Precio pagado", comercial),
                    importe("Incrementables", incrementables),
                    importe("Valor en aduana", aduana),
                ]],
            ),
        ]
    }

    /// Lo que falta, con los nombres de la pantalla: es lo que la persona puede completar.
    fn pendientes(&self) -> Vec<String> {
        let (c, e) = (self.captura, self.entrada);
        let mut pendientes: Vec<String> = Vec::new();
        for (grupo, campos) in GRUPOS {
            for c in campos {
                let texto = self.escrito(c.clave);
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
        let umt = unidades::clave(self.unidad);
        falta(self.dolar().is_none() && e.moneda != "USD", "Fechas y pago: tipo de cambio del dólar.".into());
        falta(umt.is_some() && cantidad_tarifa(c, e.cantidad, self.unidad).is_none(), "Cálculo: cantidad en la unidad de la tarifa.".into());
        falta(c.fraccion.is_empty() || c.nico.is_empty(), "Cálculo: fracción y NICO.".into());
        falta(self.catalogo.clave_pais(&c.pais).is_none(), "Cálculo: país de origen, elegido de la lista.".into());
        falta(c.incoterm.is_empty(), "Cálculo: Incoterm.".into());
        falta(umt.is_none(), "Cálculo: la unidad de la tarifa no tiene clave en el Apéndice 7.".into());
        for (r, nombre) in self.liquidacion.renglones.iter().zip(CONCEPTOS) {
            falta(r.estado == Estado::Falta, format!("Cálculo: {nombre}."));
            falta(r.capturado && causa(r), format!("Partida: tasa y tipo de tasa de {nombre}. Escribiste el importe, y la app no los conoce."));
        }
        pendientes
    }

    /// Lo que hay que comprobar aunque no falte ningún dato.
    fn revisar(&self) -> Vec<String> {
        let mut revisar: Vec<String> = Vec::new();
        revisar.push("Supone una importación definitiva: clave A1 y régimen IMD. Con otra clave cambian los campos y las contribuciones.".into());
        revisar.push("Tiene una sola partida. Si la factura trae más mercancías, cada una necesita la suya.".into());
        for r in self.catalogo.regulaciones(&self.captura.fraccion, &self.captura.nico) {
            revisar.push(format!("{}. {}", r.titulo, r.detalle));
        }
        revisar.push("Permisos y NOM: la app solo tiene los de la Secretaría de Economía, al 24/11/2026. Consulta los de Salud, SADER, SEMARNAT, SEDENA y demás dependencias.".into());
        revisar.push("La app no llena los identificadores del Apéndice 8, a nivel pedimento ni partida.".into());
        revisar.push("Los importes llevan centavos y el total va en pesos. Confirma el redondeo de cada contribución.".into());
        revisar.push("PRV y CNT: $696 sin fuente citada. El Apéndice 12 pide PRV e IVA/PRV por separado.".into());
        revisar.push("Decrementables y embalajes: la app no los pide. Si los hay, cambian el valor en aduana.".into());
        let e = self.entrada;
        let [_, _, _, igi, _, ieps, ..] = &self.liquidacion.renglones;
        match self.trato() {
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
        if self.escrito("proveedor_id").is_empty() {
            revisar.push("Si el proveedor no tiene identificación fiscal, dilo en Observaciones, con la declaración del importador.".into());
        }
        if causa(ieps) && e.bien.is_some() && self.abreviatura_ieps().is_none() {
            revisar.push("Elige la abreviatura del IEPS en el Apéndice 12: el bien admite más de una.".into());
        }
        let total = &self.liquidacion.total;
        if !total.nota.is_empty() {
            revisar.push(format!("La liquidación no está completa. {}.", total.nota.trim_end_matches('.')));
        }
        for campo in campos().filter(|c| !legible(self.escrito(c.clave))) {
            revisar.push(format!("{}: el PDF muestra \"?\" en las letras que no puede escribir. El CSV las conserva.", campo.etiqueta));
        }
        revisar
    }
}

pub fn armar(o: &Origen) -> Pedimento {
    let bloques = o.bloques();
    let m3 = m3::armar(&bloques, &o.captura.pedimento);
    Pedimento { bloques, valor: o.valor(), pendientes: o.pendientes(), revisar: o.revisar(), m3 }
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
        p.subtitulo(&format!("Qué le falta al archivo M3 ({})", self.m3.pendientes.len()));
        p.parrafo(m3::FUENTE, Tinta::Tenue);
        self.m3.pendientes.iter().for_each(|t| p.casilla(t));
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

    /// Escribe los cinco archivos en una carpeta nueva y devuelve su ruta.
    pub fn guardar(&self, dentro: &Path, nombre: &str) -> Result<PathBuf, String> {
        let carpeta = crear_carpeta(dentro, &format!("Pedimento {nombre}"))?;
        escribir(&carpeta, "1 Pedimento borrador", "pdf", self.pdf_pedimento())?;
        escribir(&carpeta, "2 Valor en aduana", "pdf", self.pdf_valor())?;
        escribir(&carpeta, "3 Revisión y documentos", "pdf", self.pdf_revision())?;
        escribir(&carpeta, "4 Datos del pedimento", "csv", self.csv())?;
        escribir(&carpeta, "5 Borrador M3", "txt", &self.m3.datos)?;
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
    }
}
