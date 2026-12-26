//! Prepara en tiempo de compilación lo que la app lee al abrirse: la tarifa con sus textos ya
//! normalizados (`datos/ligie.json` y `datos/descripciones.json`) y los conteos de tasas y permisos.
use rust_decimal::Decimal;
use serde::Deserialize;
use std::{collections::HashMap, fmt::Write, path::PathBuf};

#[path = "src/catalogo_datos.rs"]
mod datos;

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

fn leer<T: serde::de::DeserializeOwned>(nombre: &str) -> T {
    let texto = std::fs::read_to_string(format!("datos/{nombre}"))
        .unwrap_or_else(|e| panic!("no se pudo leer datos/{nombre}: {e}"));
    serde_json::from_str(&texto).unwrap_or_else(|e| panic!("datos/{nombre} no es válido: {e}"))
}

/// Niveles superiores, del más cercano a la partida, sin repetir la descripción.
fn contexto(descripcion: &str, niveles: &[&str]) -> String {
    let mut vistos = vec![datos::palabras_de(descripcion)];
    let mut partes = Vec::new();
    for nivel in niveles.iter().rev() {
        let palabras = datos::palabras_de(nivel);
        if !vistos.contains(&palabras) {
            vistos.push(palabras);
            partes.push(nivel.trim_end_matches(['.', ':']));
        }
    }
    partes.join(" / ")
}

/// Todos los textos de la tarifa en un bloque. Cada valor es un tramo de él: así el programa no
/// guarda un puntero por texto, y no hace falta reubicarlos al abrirse.
#[derive(Default)]
struct Bloque(String);

impl Bloque {
    fn tramo(&mut self, texto: &str) -> String {
        let inicio = self.0.len();
        self.0.push_str(texto);
        format!("Tramo({inicio}, {})", self.0.len())
    }
}

/// Un registro de la tarifa, con lo que se calcula a partir de sus textos.
fn registros(salida: &mut String) {
    let fracciones: Vec<Fraccion> = leer("ligie.json");
    let ley: Descripciones = leer("descripciones.json");
    let mut orden: Vec<(String, String, usize)> = Vec::with_capacity(fracciones.len());
    // Muchas fracciones comparten contexto: cada texto se guarda una vez.
    let mut contextos: Vec<String> = Vec::new();
    let mut indice_contexto: HashMap<String, usize> = HashMap::new();
    let mut bloque = Bloque::default();
    let mut cuerpo = String::new();
    for (i, f) in fracciones.iter().enumerate() {
        let partida = format!("{}.{}", &f.fraccion[..2], &f.fraccion[2..4]);
        let partida = ley.partidas.get(&partida).unwrap_or_else(|| panic!("falta la partida {partida} en descripciones.json"));
        let niveles_fraccion = ley.fracciones.get(&f.fraccion).unwrap_or_else(|| panic!("falta la fracción {} en descripciones.json", f.fraccion));
        let niveles: Vec<&str> = std::iter::once(partida).chain(niveles_fraccion).map(String::as_str).collect();
        let propio = datos::palabras_de(&f.descripcion);
        let texto = niveles.iter().fold(propio.clone(), |t, n| t + &datos::palabras_de(n));
        let clave = format!("{}{}", f.fraccion.replace('.', ""), f.nico);
        let tasa: Decimal = f.igi_general.to_string().parse().expect("tasa fuera de rango");
        let c = contexto(&f.descripcion, &niveles);
        let id_contexto = *indice_contexto.entry(c.clone()).or_insert_with(|| {
            contextos.push(bloque.tramo(&c));
            contextos.len() - 1
        });
        let especial = match &f.igi_especial {
            Some(e) => format!("Some({})", bloque.tramo(e)),
            None => "None".into(),
        };
        writeln!(
            cuerpo,
            "    Estatico {{ fraccion: {}, nico: {}, descripcion: {}, unidad: {}, igi_mantisa: {:?}, igi_escala: {:?}, igi_texto: {}, igi_especial: {especial}, prohibida: {:?}, contexto: {id_contexto}, propio: {}, texto: {}, clave: {} }},",
            bloque.tramo(&f.fraccion),
            bloque.tramo(&f.nico),
            bloque.tramo(&f.descripcion.replace('\n', " ")),
            bloque.tramo(&f.unidad),
            tasa.mantissa(),
            tasa.scale(),
            bloque.tramo(&format!("{tasa} %")),
            f.prohibida_importacion,
            bloque.tramo(&propio),
            bloque.tramo(&texto),
            bloque.tramo(&clave),
        )
        .unwrap();
        orden.push((f.fraccion.clone(), f.nico.clone(), i));
    }
    salida.push_str("static REGISTROS: &[Estatico] = &[\n");
    salida.push_str(&cuerpo);
    salida.push_str("];\n");
    salida.push_str("static CONTEXTOS: &[Tramo] = &[\n");
    for c in &contextos {
        writeln!(salida, "    {c},").unwrap();
    }
    salida.push_str("];\n");
    // Índice por fracción y NICO: la primera posición de cada clave, en orden.
    orden.sort();
    salida.push_str("static POR_CLAVE: &[u32] = &[");
    for (_, _, i) in &orden {
        write!(salida, "{i},").unwrap();
    }
    salida.push_str("];\n");
    salida.push_str(&format!("static TEXTOS: &str = {:?};\n", bloque.0));
}

/// Cuántas tasas preferenciales y cuántas fracciones con permiso o NOM hay.
fn conteos(salida: &mut String) {
    let prefs: datos::Preferencias = leer("preferencias.json");
    let regs: datos::Regulaciones = leer("regulaciones.json");
    let tasas: usize = prefs.acuerdos.iter().map(|a| a.fracciones.len()).sum();
    writeln!(salida, "static CONTEO_REGLAS: [usize; 2] = [{tasas}, {}];", regs.fracciones.len()).unwrap();
}

fn main() {
    // "fluent" sigue el tema del sistema y permite forzar claro u oscuro.
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("ui/app.slint no compila");

    // Icono y datos del .exe.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=recursos/tasaria.ico");
        winresource::WindowsResource::new()
            .set_icon("recursos/tasaria.ico")
            .set("ProductName", "Tasaria")
            .set("FileDescription", "Tasaria")
            .compile()
            .expect("no se pudo incluir el icono");
    }

    let mut salida = String::from("// Generado por build.rs. No se edita.\n");
    registros(&mut salida);
    conteos(&mut salida);
    let destino = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("registros.rs");
    std::fs::write(destino, salida).expect("no se pudo escribir registros.rs");
    for archivo in ["ligie.json", "descripciones.json", "preferencias.json", "regulaciones.json"] {
        println!("cargo:rerun-if-changed=datos/{archivo}");
    }
    println!("cargo:rerun-if-changed=src/catalogo_datos.rs");
    println!("cargo:rerun-if-changed=build.rs");
}
