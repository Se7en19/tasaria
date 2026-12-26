//! Lo que comparten `build.rs` y la app: el texto de la tarifa y el formato de las tasas
//! preferenciales y de los permisos. `build.rs` los lee para preparar el programa, y
//! `catalogo.rs` los usa al consultar.
#![allow(dead_code)]
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

/// Minúsculas y sin acentos. Lo que no es letra ni cifra se vuelve espacio.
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

/// Palabras de `s`, sin acentos, cada una precedida por un espacio.
pub fn palabras_de(s: &str) -> String {
    normaliza(s)
        .split_whitespace()
        .flat_map(|p| [" ", p])
        .collect()
}

/// Tasas preferenciales. Las genera `herramientas/extraer_preferencias.py`.
#[derive(Deserialize)]
pub struct Preferencias {
    /// Primer año de las listas de tasas.
    pub desde: i32,
    /// Fracciones creadas después de los acuerdos.
    pub nuevas: HashSet<String>,
    pub acuerdos: Vec<Acuerdo>,
}

#[derive(Deserialize)]
pub struct Acuerdo {
    pub id: String,
    pub nombre: String,
    pub paises: Vec<String>,
    pub dta: String,
    pub fuente: String,
    /// Tasas, modalidad y condición. Lo que no aparece está exento.
    pub fracciones: HashMap<String, Vec<(Tasas, String, String)>>,
}

#[derive(Deserialize)]
#[serde(untagged)]
pub enum Tasas {
    /// Una por año; la última sigue vigente.
    Anuales(Vec<f64>),
    /// "G" es la tasa general; "?" es un arancel que no es un porcentaje.
    Otra(String),
}

/// Permisos y NOM. Los genera `herramientas/extraer_regulaciones.py`.
#[derive(Deserialize)]
pub struct Regulaciones {
    pub reglas: Vec<Regla>,
    /// Número de regla, NICO sujetos (vacío: todos) y acotación.
    pub fracciones: HashMap<String, Vec<(usize, Vec<String>, String)>>,
}

#[derive(Deserialize)]
pub struct Regla {
    pub tipo: String,
    pub titulo: String,
    pub aplica: String,
    pub donde: String,
}
