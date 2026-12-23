//! Catálogos incluidos en el programa y búsqueda de fracciones.
use crate::Fila;
use crate::calculo::{Bien, CuotaPais, Igi, Mercancia};
use rust_decimal::Decimal;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fraccion {
    fraccion: String,
    nico: String,
    descripcion: String,
    unidad: String,
    igi_general: f64,
    igi_especial: Option<String>,
    prohibida_importacion: bool,
}

/// Textos de la ley que dan sentido a "Los demás". Los genera `herramientas/extraer_descripciones.py`.
#[derive(Deserialize)]
struct Descripciones {
    partidas: HashMap<String, String>,
    fracciones: HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CuotaJson {
    aplica: bool,
    desc: String,
    por_pais: HashMap<String, PaisJson>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PaisJson {
    tipo: String,
    tasa: f64,
    especial_texto: String,
    nota: String,
    #[serde(default)]
    fuente: String,
}

#[derive(Deserialize)]
struct Listado {
    fracciones: HashSet<String>,
}

#[derive(Deserialize)]
struct Ieps {
    bienes: Vec<Bien>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Incoterm {
    fletes_inc: bool,
    seguros_inc: bool,
    otros_inc: bool,
    desc: String,
}

#[derive(Deserialize)]
struct Pais {
    name: String,
    /// Clave SAAI M3 del Apéndice 4.
    saai: String,
}

/// Claves del Anexo 22 de las RGCE: clave y descripción.
#[derive(Deserialize)]
pub struct Anexo22 {
    pub aduanas: Vec<(String, String)>,
    /// El Anexo 22 las publica con la sección en blanco.
    pub aduanas_sin_clave: Vec<String>,
    pub transportes: Vec<(String, String)>,
    pub paises: Vec<(String, String)>,
    pub unidades: Vec<(String, String)>,
    pub valoracion: Vec<(String, String)>,
    pub pagos: Vec<(String, String)>,
    pub destinos: Vec<(String, String)>,
}

pub struct Registro {
    pub fila: Fila,
    /// Palabras de la descripción, sin acentos, cada una precedida por un espacio.
    propio: String,
    /// Lo mismo, más las palabras de la partida y de los niveles superiores.
    texto: String,
    /// Fracción y NICO sin puntos.
    clave: String,
    pub igi: Igi,
}

/// Una fila de la consulta de cuotas compensatorias.
pub struct Cuota {
    pub fraccion: String,
    pub pais: String,
    pub cuota: String,
    /// Porcentaje, especial o sin detalle.
    pub tipo: TipoCuota,
    pub aplica: bool,
    pub nota: String,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TipoCuota {
    Porcentaje,
    Especial,
    /// Está en el listado de la SE, pero la app no tiene la cuota.
    SinDetalle,
}

pub struct Catalogo {
    pub registros: Vec<Registro>,
    pub paises: Vec<String>,
    /// Código y qué gastos se suman: flete, seguro, otros.
    pub incoterms: Vec<(String, [bool; 3])>,
    pub incoterms_detalle: Vec<String>,
    pub anexo22: Anexo22,
    /// Nombre del país en la app y su clave SAAI M3.
    saai: HashMap<String, String>,
    pub tratados: usize,
    cuotas: HashMap<String, CuotaJson>,
    listado: HashSet<String>,
    pub bienes: Vec<Bien>,
}

fn leer<T: DeserializeOwned>(nombre: &str, texto: &str) -> T {
    serde_json::from_str(texto).unwrap_or_else(|e| panic!("datos/{nombre} no es válido: {e}"))
}

fn decimal(f: f64) -> Decimal {
    f.to_string().parse().expect("tasa fuera de rango")
}

pub fn normaliza(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect()
}

fn palabras_de(s: &str) -> String {
    normaliza(s)
        .split_whitespace()
        .flat_map(|p| [" ", p])
        .collect()
}

/// Niveles superiores, del más cercano a la partida, sin repetir la descripción.
fn contexto(descripcion: &str, niveles: &[&str]) -> String {
    let mut vistos = vec![palabras_de(descripcion)];
    let mut partes = Vec::new();
    for nivel in niveles.iter().rev() {
        let palabras = palabras_de(nivel);
        if !vistos.contains(&palabras) {
            vistos.push(palabras);
            partes.push(nivel.trim_end_matches(['.', ':']));
        }
    }
    partes.join(" / ")
}

/// Un IGI que no es un porcentaje simple nunca se muestra como "0 %".
fn igi_de(f: &Fraccion) -> Igi {
    match &f.igi_especial {
        _ if f.prohibida_importacion => Igi::Prohibida,
        Some(e) if e == "Prohibida" => Igi::Prohibida,
        Some(e) => Igi::Especial(e.clone()),
        None => Igi::Tasa(decimal(f.igi_general)),
    }
}

// ponytail: los catálogos van dentro del binario; cambiar cuando se decida cómo se actualizan.
impl Catalogo {
    pub fn cargar() -> Self {
        let fracciones: Vec<Fraccion> = leer("ligie.json", include_str!("../datos/ligie.json"));
        let ley: Descripciones =
            leer("descripciones.json", include_str!("../datos/descripciones.json"));
        let registros = fracciones
            .into_iter()
            .map(|f| {
                let partida = format!("{}.{}", &f.fraccion[..2], &f.fraccion[2..4]);
                let niveles: Vec<&str> = std::iter::once(&ley.partidas[&partida])
                    .chain(&ley.fracciones[&f.fraccion])
                    .map(String::as_str)
                    .collect();
                let propio = palabras_de(&f.descripcion);
                let igi = igi_de(&f);
                let texto_igi = match &igi {
                    Igi::Tasa(t) => format!("{t} %"),
                    Igi::Especial(_) => "Especial".into(),
                    Igi::Prohibida => "Prohibida".into(),
                };
                Registro {
                    texto: niveles
                        .iter()
                        .fold(propio.clone(), |t, n| t + &palabras_de(n)),
                    propio,
                    clave: format!("{}{}", f.fraccion.replace('.', ""), f.nico),
                    fila: Fila {
                        igi: texto_igi.into(),
                        contexto: contexto(&f.descripcion, &niveles).into(),
                        fraccion: f.fraccion.into(),
                        nico: f.nico.into(),
                        descripcion: f.descripcion.replace('\n', " ").into(),
                        unidad: f.unidad.into(),
                        favorita: false,
                    },
                    igi,
                }
            })
            .collect();

        let paises: Vec<Pais> = leer("paises.json", include_str!("../datos/paises.json"));
        let saai = paises.iter().map(|p| (p.name.clone(), p.saai.clone())).collect();
        let mut paises: Vec<String> = paises.into_iter().map(|p| p.name).collect();
        paises.sort_by_key(|p| normaliza(p));

        let incoterms: Map<String, Value> =
            leer("incoterms.json", include_str!("../datos/incoterms.json"));
        let (incoterms, incoterms_detalle) = incoterms
            .into_iter()
            .map(|(codigo, v)| {
                let i: Incoterm = serde_json::from_value(v).expect("datos/incoterms.json no es válido");
                ((codigo, [i.fletes_inc, i.seguros_inc, i.otros_inc]), i.desc)
            })
            .unzip();
        let tratados: Map<String, Value> =
            leer("tratados.json", include_str!("../datos/tratados.json"));

        let listado: Listado =
            leer("cuotas-listado.json", include_str!("../datos/cuotas-listado.json"));

        Catalogo {
            registros,
            paises,
            incoterms,
            incoterms_detalle,
            anexo22: leer("anexo22.json", include_str!("../datos/anexo22.json")),
            saai,
            tratados: tratados.len(),
            cuotas: leer(
                "cuotas-compensatorias.json",
                include_str!("../datos/cuotas-compensatorias.json"),
            ),
            listado: listado.fracciones,
            bienes: leer::<Ieps>("ieps.json", include_str!("../datos/ieps.json")).bienes,
        }
    }

    /// Clave SAAI M3 de un país del catálogo.
    pub fn clave_pais(&self, nombre: &str) -> Option<&str> {
        self.saai.get(nombre).map(String::as_str)
    }

    /// Lo que el cálculo necesita saber de una fracción y un país de origen.
    pub fn mercancia(&self, i: usize, pais: Option<&str>) -> Mercancia {
        let r = &self.registros[i];
        let clave = r.fila.fraccion.as_str();
        let cuota = self.cuotas.get(clave);
        Mercancia {
            igi: r.igi.clone(),
            // Los dos listados difieren: basta con figurar en uno para pedir revisión.
            con_cuota: cuota.is_some() || self.listado.contains(clave),
            cuota: cuota.zip(pais).and_then(|(c, pais)| {
                let p = c.por_pais.get(pais)?;
                Some(CuotaPais {
                    aplica: c.aplica,
                    tasa: (p.tipo == "porcentaje").then(|| decimal(p.tasa)),
                    texto: match (c.aplica, p.tipo.as_str()) {
                        (false, _) => c.desc.clone(),
                        (true, "porcentaje") => p.nota.clone(),
                        _ => p.especial_texto.clone(),
                    },
                })
            }),
        }
    }

    /// Posición de una fracción guardada por su clave.
    pub fn posicion(&self, fraccion: &str, nico: &str) -> Option<usize> {
        self.registros
            .iter()
            .position(|r| r.fila.fraccion == fraccion && r.fila.nico == nico)
    }

    /// Fracciones con cuota en la app, en el listado de la SE, y las que solo están en uno.
    pub fn conteo_cuotas(&self) -> [usize; 4] {
        let solo_listado = self.listado.iter().filter(|f| !self.cuotas.contains_key(*f)).count();
        let solo_app = self.cuotas.keys().filter(|f| !self.listado.contains(*f)).count();
        [self.cuotas.len(), self.listado.len(), solo_listado, solo_app]
    }

    /// Resumen de la cuota de una fracción, para el detalle de la tarifa.
    pub fn resumen_cuota(&self, fraccion: &str) -> String {
        match self.cuotas.get(fraccion) {
            Some(c) if !c.aplica => c.desc.clone(),
            Some(c) => {
                let mut paises: Vec<&str> = c.por_pais.keys().map(String::as_str).collect();
                paises.sort_by_key(|p| normaliza(p));
                format!("Con cuota para: {}.", paises.join(", "))
            }
            None if self.listado.contains(fraccion) => {
                "Figura en el listado de la SE. La app no tiene el detalle.".into()
            }
            None => "No figura en el listado del 06/01/2026.".into(),
        }
    }

    /// Todas las cuotas, por fracción y país. Incluye las que solo están en el listado.
    pub fn lista_cuotas(&self) -> Vec<Cuota> {
        let mut filas: Vec<Cuota> = self
            .cuotas
            .iter()
            .flat_map(|(fraccion, c)| {
                c.por_pais.iter().map(move |(pais, p)| {
                    let porcentaje = p.tipo == "porcentaje";
                    Cuota {
                        fraccion: fraccion.clone(),
                        pais: pais.clone(),
                        cuota: if porcentaje {
                            format!("{} %", decimal(p.tasa))
                        } else {
                            p.especial_texto.clone()
                        },
                        tipo: if porcentaje { TipoCuota::Porcentaje } else { TipoCuota::Especial },
                        aplica: c.aplica,
                        nota: [&p.nota, &p.fuente]
                            .into_iter()
                            .filter(|t| !t.is_empty())
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("\n"),
                    }
                })
            })
            .chain(self.listado.iter().filter(|f| !self.cuotas.contains_key(*f)).map(|f| Cuota {
                fraccion: f.clone(),
                pais: "Sin dato".into(),
                cuota: "Sin detalle en la app. Consulta el DOF.".into(),
                tipo: TipoCuota::SinDetalle,
                aplica: true,
                nota: "SE, listado del 06/01/2026".into(),
            }))
            .collect();
        filas.sort_by(|a, b| (&a.fraccion, normaliza(&a.pais)).cmp(&(&b.fraccion, normaliza(&b.pais))));
        filas
    }

    /// Solo cifras y puntos: busca por inicio de la clave.
    /// Texto: todas las palabras deben iniciar una palabra de la descripción o de sus niveles
    /// superiores. Primero van las que coinciden con la descripción propia.
    pub fn buscar(&self, consulta: &str) -> Vec<usize> {
        let registros = &self.registros;
        let por_clave = consulta
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ' ');
        let digitos: String = consulta.chars().filter(char::is_ascii_digit).collect();
        let palabras: Vec<String> = normaliza(consulta)
            .split_whitespace()
            .map(|p| format!(" {p}"))
            .collect();
        let mut halladas: Vec<usize> = (0..registros.len())
            .filter(|&i| {
                let r = &registros[i];
                if por_clave {
                    r.clave.starts_with(&digitos)
                } else {
                    palabras.iter().all(|p| r.texto.contains(p))
                }
            })
            .collect();
        if !por_clave {
            halladas.sort_by_key(|&i| !palabras.iter().all(|p| registros[i].propio.contains(p)));
        }
        halladas
    }

    /// Países cuyo nombre tiene palabras que empiezan como lo escrito.
    pub fn buscar_paises(&self, consulta: &str) -> Vec<String> {
        let palabras: Vec<String> = normaliza(consulta)
            .split_whitespace()
            .map(|p| format!(" {p}"))
            .collect();
        self.paises
            .iter()
            .filter(|n| {
                let n = palabras_de(n);
                palabras.iter().all(|p| n.contains(p))
            })
            .cloned()
            .collect()
    }

    /// El país cuyo nombre es exactamente lo escrito, sin contar acentos ni mayúsculas.
    pub fn pais(&self, texto: &str) -> Option<&str> {
        let t = palabras_de(texto);
        self.paises
            .iter()
            .find(|n| palabras_de(n) == t)
            .map(String::as_str)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn busca_por_clave_y_por_texto() {
        let c = Catalogo::cargar();
        let r = &c.registros;
        assert_eq!(c.buscar("").len(), r.len());
        let por_clave = c.buscar("7304.19");
        assert!(!por_clave.is_empty());
        assert!(por_clave.iter().all(|&i| r[i].fila.fraccion.starts_with("7304.19")));
        assert!(
            c.buscar("REPRODUCTÓRES pura")
                .iter()
                .any(|&i| r[i].fila.fraccion == "0101.21.01")
        );
        assert!(c.buscar("zzzz").is_empty());
        for x in r.iter().filter(|x| !matches!(x.igi, Igi::Tasa(_))) {
            assert_ne!(x.fila.igi.as_str(), "0 %", "{}", x.fila.fraccion);
        }
        // "De acero inoxidable." solo se encuentra como chatarra por su partida.
        assert!(
            c.buscar("chatarra inoxidable")
                .iter()
                .any(|&i| r[i].fila.fraccion == "7204.21.01")
        );
        let chatarra = &r[c.buscar("7204.21.01")[0]];
        assert!(chatarra.fila.contexto.starts_with("Desperdicios y desechos, de aceros aleados /"));
        // Las coincidencias en la descripción propia van primero.
        assert!(r[c.buscar("chatarra")[0]].propio.contains(" chatarra"));
    }

    #[test]
    fn paises_y_cuotas() {
        let c = Catalogo::cargar();
        assert_eq!(c.pais("japon"), Some("Japón"));
        assert_eq!(c.pais("Alemania"), Some("Alemania"));
        assert_eq!(c.pais("Chi"), None);
        assert!(c.buscar_paises("uni").iter().any(|p| p == "Estados Unidos"));
        // Todo país con cuota se puede elegir.
        for (fraccion, cuota) in &c.cuotas {
            for pais in cuota.por_pais.keys() {
                assert!(c.paises.contains(pais), "{fraccion}: falta {pais} en paises.json");
            }
        }
        let i = c.buscar("7304.19.01")[0];
        let china = c.mercancia(i, Some("China"));
        assert!(china.con_cuota);
        assert!(china.cuota.is_some_and(|q| q.tasa.is_none()));
        // En el PDF de la SE pero no en el JSON heredado: se pide revisión, nunca 0.
        let i = c.buscar("7209.26.01")[0];
        assert!(c.mercancia(i, Some("China")).con_cuota);
    }
}
