//! Archivos que la persona se lleva: operaciones en CSV y la liquidación en HTML para imprimir.
use crate::almacen::{Operacion, crear_privado};
use crate::calculo::{Estado, Liquidacion, pesos};
use std::{
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

pub const CONCEPTOS: [&str; 9] = [
    "Valor comercial",
    "Incrementables",
    "Valor en aduana",
    "IGI",
    "Cuota compensatoria",
    "IEPS",
    "DTA",
    "IVA",
    "PRV y CNT",
];

const AVISO: &str = "Herramienta de apoyo. No sustituye al agente aduanal ni a la autoridad. Verifica cada dato antes de declarar.";

/// Una celda. Lo que parece fórmula se marca como texto para que Excel no lo ejecute.
pub fn celda(texto: &str) -> String {
    let riesgo = texto.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let texto = if riesgo { format!("'{texto}") } else { texto.to_string() };
    if texto.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", texto.replace('"', "\"\""))
    } else {
        texto
    }
}

pub fn csv(operaciones: &[Operacion], unidad: impl Fn(&Operacion) -> &'static str) -> String {
    // Con la marca BOM, Excel respeta los acentos.
    let mut s = String::from("\u{feff}");
    let titulos = [
        "Nombre", "Fracción", "NICO", "País de origen", "Fecha", "Cantidad", "Precio unitario",
        "Moneda", "Tipo de cambio", "Incoterm",
    ];
    let fila = |campos: Vec<String>| campos.join(",") + "\r\n";
    s += &fila(
        titulos.iter().chain(&CONCEPTOS).chain(&["Total", "Estado", "Falta", "Trato preferencial", "Unidad", "Moneda de los importes"]).map(|t| celda(t)).collect(),
    );
    for o in operaciones {
        let c = &o.captura;
        let mut campos: Vec<String> = [
            &c.nombre, &c.fraccion, &c.nico, &c.pais, &c.fecha, &c.cantidad, &c.precio, &c.moneda,
            &c.tipo_cambio, &c.incoterm,
        ]
        .into_iter()
        .map(|t| celda(t))
        .collect();
        // Un importe sin dato queda vacío; nunca 0.
        campos.extend(o.renglones.iter().chain([&o.total]).map(|n| n.map_or(String::new(), |n| n.round_dp(2).to_string())));
        campos.push(["Completa", "Parcial", "Sin total"][o.estado() as usize].into());
        campos.push(celda(&o.falta));
        campos.push(celda(nombre_tratado(&c.tratado)));
        campos.push(celda(unidad(o)));
        campos.push("MXN".into());
        s += &fila(campos);
    }
    s
}

/// El nombre del acuerdo guardado por su clave.
pub fn nombre_tratado(clave: &str) -> &str {
    match clave {
        "tmec" => "T-MEC",
        "ue" => "TLCUEM",
        "tipat" => "TIPAT",
        otra => otra,
    }
}

fn html(texto: &str) -> String {
    texto
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// La liquidación con la cuenta y la fuente de cada renglón.
pub fn liquidacion(datos: &[(&str, String)], l: &Liquidacion) -> String {
    let datos: String = datos
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(k, v)| format!("<dt>{}</dt><dd>{}</dd>\n", html(k), html(v)))
        .collect();
    let filas: String = l
        .renglones
        .iter()
        .zip(CONCEPTOS)
        .enumerate()
        .map(|(i, (r, concepto))| {
            let importe = match (r.estado, r.importe) {
                (Estado::Falta, _) => "Falta".into(),
                (Estado::Parcial, Some(n)) => format!("{} (parcial)", pesos(n)),
                (_, Some(n)) => pesos(n),
                _ => "—".into(),
            };
            format!(
                "<tr><td>{}</td><td>{concepto}<small>{}</small></td><td>{importe}</td></tr>\n",
                i + 1,
                html(&r.detalle)
            )
        })
        .collect();
    let total = l.total.importe.map_or("—".into(), |n| format!("{} MXN", pesos(n)));
    format!(
        r#"<!doctype html>
<html lang="es-MX">
<meta charset="utf-8">
<title>Liquidación</title>
<style>
body {{ font: 14px/1.45 Inter, system-ui, sans-serif; color: #14161a; max-width: 720px; margin: 40px auto; padding: 0 24px; }}
h1 {{ font-size: 24px; letter-spacing: -.02em; margin: 0 0 24px; }}
dl {{ display: grid; grid-template-columns: 160px 1fr; gap: 4px 16px; }}
dt {{ color: #63676f; }} dd {{ margin: 0; }}
table {{ width: 100%; border-collapse: collapse; margin: 24px 0 0; font-variant-numeric: tabular-nums; }}
td {{ padding: 8px 4px; border-top: 1px solid #e4e4e3; vertical-align: top; }}
td:first-child {{ width: 24px; color: #63676f; }} td:last-child {{ text-align: right; white-space: nowrap; }}
small {{ display: block; color: #63676f; font-size: 12px; }}
.total {{ display: flex; justify-content: space-between; border-top: 4px solid #111728; padding: 12px 4px; font-size: 20px; font-weight: 600; }}
footer {{ color: #63676f; font-size: 12px; margin-top: 32px; }}
</style>
<h1>Liquidación</h1>
<p>Importes en pesos mexicanos (MXN).</p>
<dl>
{datos}</dl>
<table>
{filas}</table>
<div class="total"><span>{}</span><span>{total}</span></div>
<p>{}</p>
<footer>Tarifa con corte 14/10/2026. Cuotas compensatorias del 06/01/2026.<br>{AVISO}<br>Hecho con Tasaria.</footer>
</html>
"#,
        l.total.titulo,
        html(&l.total.nota),
    )
}

/// Prueba "nombre", "nombre (2)"… hasta que uno esté libre. Lo escrito nunca sale de la carpeta.
fn sin_pisar<T>(
    carpeta: &Path,
    nombre: &str,
    extension: &str,
    crear: impl Fn(&Path) -> std::io::Result<T>,
) -> Result<(PathBuf, T), String> {
    let limpio: String = nombre
        .chars()
        .map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '-' })
        .take(80)
        .collect();
    let limpio = match limpio.trim_matches([' ', '.']) {
        "" => "Tasaria",
        t => t,
    };
    for i in 1..1000 {
        let sufijo = if i == 1 { String::new() } else { format!(" ({i})") };
        let ruta = carpeta.join(format!("{limpio}{sufijo}{extension}"));
        match crear(&ruta) {
            Ok(t) => return Ok((ruta, t)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("No se pudo exportar: {e}")),
        }
    }
    Err("No se pudo exportar: hay demasiados archivos con ese nombre.".into())
}

/// Guarda sin pisar nada: si el nombre existe, agrega un número.
pub fn escribir(carpeta: &Path, nombre: &str, extension: &str, datos: impl AsRef<[u8]>) -> Result<PathBuf, String> {
    let (ruta, mut f) = sin_pisar(carpeta, nombre, &format!(".{extension}"), |r| crear_privado(r, false))?;
    f.write_all(datos.as_ref()).map_err(|e| format!("No se pudo exportar: {e}"))?;
    Ok(ruta)
}

/// Crea una carpeta nueva que solo su dueño puede abrir.
pub fn crear_carpeta(dentro: &Path, nombre: &str) -> Result<PathBuf, String> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut c = std::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut c, 0o700);
    sin_pisar(dentro, nombre, "", |r| c.create(r)).map(|(ruta, ())| ruta)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::almacen::pruebas::Carpeta;
    use crate::calculo::{Entrada, liquidar};

    #[test]
    fn el_csv_no_lleva_formulas_ni_ceros_inventados() {
        let mut o = Operacion::default();
        o.captura.nombre = "=HYPERLINK(\"x\"),1".into();
        o.falta = "Falta: IEPS, DTA".into();
        let s = csv(&[o], |_| "kilos");
        let fila = s.lines().nth(1).unwrap();
        assert!(fila.starts_with("\"'=HYPERLINK(\"\"x\"\"),1\","), "{fila}");
        assert!(fila.ends_with(",,,,,,,,,,,Sin total,\"Falta: IEPS, DTA\",,kilos,MXN"), "{fila}");
    }

    #[test]
    fn la_liquidacion_escapa_lo_que_se_escribio() {
        let l = liquidar(&Entrada::default());
        let s = liquidacion(&[("Referencia", "<script>alert(1)</script>".into())], &l);
        assert!(!s.contains("<script>") && s.contains("&lt;script&gt;"));
        assert!(s.contains("Sin total"));
    }

    #[test]
    fn exportar_no_pisa_ni_sale_de_la_carpeta() {
        let c = Carpeta::nueva("exportar");
        let a = escribir(&c.0, "../../etc/x", "csv", "1").unwrap();
        let b = escribir(&c.0, "../../etc/x", "csv", "2").unwrap();
        assert_ne!(a, b);
        assert!(a.parent() == Some(&c.0) && b.parent() == Some(&c.0));
        assert_eq!(std::fs::read_to_string(a).unwrap(), "1");
        let a = crear_carpeta(&c.0, "../y").unwrap();
        let b = crear_carpeta(&c.0, "../y").unwrap();
        assert!(a != b && a.parent() == Some(&c.0) && b.parent() == Some(&c.0));
    }
}
