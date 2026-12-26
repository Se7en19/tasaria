//! Cuánto tarda cada parte y una huella de sus resultados, para comparar antes y después de un cambio:
//! cargo test --release medidas -- --ignored --nocapture --test-threads=1
//!
//! Los datos son inventados y viven en una carpeta temporal.
use crate::almacen::{Captura, Operacion, pruebas::{Carpeta, abrir}};
use crate::{Catalogo, Nav, Op, Tablero, Ventana, app};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Rgb8Pixel};
use std::{fmt::Write, hint::black_box, rc::Rc, time::{Duration, Instant}};

struct Pantalla(Rc<MinimalSoftwareWindow>, Instant);
impl Platform for Pantalla {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.1.elapsed()
    }
}

/// La mediana de varias veces, en milisegundos.
fn mide<R>(nombre: &str, veces: usize, mut f: impl FnMut() -> R) {
    let mut t: Vec<Duration> = (0..veces)
        .map(|_| {
            let i = Instant::now();
            black_box(f());
            i.elapsed()
        })
        .collect();
    t.sort();
    println!("{nombre:<46} {:>10.3} ms", t[veces / 2].as_secs_f64() * 1000.0);
}

fn operaciones(c: &Catalogo, n: usize, versiones: usize) -> Vec<Operacion> {
    (0..n)
        .map(|i| {
            let fila = &c.registros[i * 7919 % c.registros.len()].fila;
            let una = |v: usize| Operacion {
                id: i as i32 + 1,
                guardada: 1_760_000_000 + (i * 60 + v) as u64,
                captura: Captura {
                    nombre: format!("Embarque inventado {i}"),
                    fraccion: fila.fraccion.to_string(),
                    nico: fila.nico.to_string(),
                    pais: c.paises[i % c.paises.len()].clone(),
                    fecha: "15/12/2026".into(),
                    cantidad: (100 + i + v).to_string(),
                    precio: "28.50".into(),
                    moneda: "USD".into(),
                    tipo_cambio: "17.2450".into(),
                    incoterm: "FOB".into(),
                    pedimento: crate::pedimento::campos().map(|c| (c.clave.to_string(), "Dato inventado".to_string())).collect(),
                    ..Default::default()
                },
                renglones: std::array::from_fn(|r| Some((r * 1000 + i).into())),
                total: Some((i * 1000).into()),
                completa: i % 2 == 0,
                falta: String::new(),
                anteriores: Vec::new(),
            };
            Operacion { anteriores: (0..versiones).map(una).collect(), ..una(versiones) }
        })
        .collect()
}

#[test]
#[ignore]
fn medidas() {
    let ventana = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Pantalla(ventana.clone(), Instant::now()))).unwrap();
    mide("arranque: catálogo", 9, Catalogo::cargar);
    let c = Catalogo::cargar();
    for q in ["", "7", "7304.19", "t", "tubo", "tubos de acero sin costura"] {
        mide(&format!("buscar «{q}»"), 21, || c.buscar(q));
    }
    mide("lista de cuotas", 21, || c.lista_cuotas());

    for (n, versiones) in [(10, 2), (300, 3), (3000, 5)] {
        println!("--- {n} operaciones, {versiones} versiones anteriores");
        let datos = Carpeta::nueva("medidas");
        let ruta = datos.0.join("operaciones.json");
        let mut a = abrir(ruta.clone()).0;
        a.cambiar(|d| {
            d.operaciones = operaciones(&c, n, versiones);
            d.tour_visto = true;
        })
        .unwrap();
        println!("{:<46} {:>10} KB", "archivo", std::fs::metadata(&ruta).unwrap().len() / 1024);
        let veces = if n > 1000 { 5 } else { 15 };
        mide("abrir el archivo", veces, || abrir(ruta.clone()));
        mide("guardar el archivo", veces, || a.cambiar(|_| ()).unwrap());
        let i = Instant::now();
        let v = Ventana::new().unwrap();
        println!("{:<46} {:>10.3} ms", "crear la ventana", i.elapsed().as_secs_f64() * 1000.0);
        let i = Instant::now();
        let app = app::conectar(&v, Catalogo::cargar(), abrir(ruta), datos.0.clone());
        println!("{:<46} {:>10.3} ms", "conectar, con catálogo y archivo", i.elapsed().as_secs_f64() * 1000.0);
        v.show().unwrap();
        ventana.set_size(slint::PhysicalSize::new(1280, 800));
        let mut pixeles = vec![Rgb8Pixel::default(); 1280 * 800];
        let mut cuadro = || {
            slint::platform::update_timers_and_animations();
            ventana.request_redraw();
            ventana.draw_if_needed(|r| {
                r.render(&mut pixeles, 1280);
            });
        };
        mide("primer cuadro", 1, &mut cuadro);
        let (op, t, nav) = (v.global::<Op>(), v.global::<Tablero>(), v.global::<Nav>());
        for (pagina, nombre) in ["Inicio", "Operaciones", "Cálculo", "Tarifa", "Cuotas", "Referencias", "Favoritas", "Datos"].iter().enumerate() {
            mide(&format!("pantalla {nombre}: abrir y pintar"), 5, || {
                nav.invoke_ir(if pagina == 0 { 1 } else { 0 });
                nav.invoke_ir(pagina as i32);
                cuadro();
            });
            mide(&format!("pantalla {nombre}: repintar"), 5, &mut cuadro);
        }
        mide("refrescar", veces, || app.refrescar(&v));
        mide("filtrar operaciones", veces, || {
            t.set_filtro_texto("embarque 2".into());
            t.invoke_filtrar();
        });
        t.set_filtro_texto("".into());
        mide("tarifa: escribir «t»", 15, || t.invoke_buscar_tarifa("t".into()));
        mide("tarifa: borrar el texto", 15, || t.invoke_buscar_tarifa("".into()));
        mide("abrir una operación", veces, || app.abrir(&v, 5, false));
        mide("operación: calcular", 21, || op.invoke_calcular());
        mide("operación: revisar si hay algo por guardar", 21, || op.invoke_autoguardar());
        mide("operación: buscar «7304»", 15, || op.invoke_buscar("7304".into()));
        app.abrir(&v, 5, false);
        let mut k = 0;
        mide("operación: guardar un cambio", veces, || {
            k += 1;
            op.set_cantidad(k.to_string().into());
            op.invoke_calcular();
            op.invoke_autoguardar();
            op.invoke_autoguardar();
        });
        assert!(!op.get_fallo_guardar() && op.get_guardada());
        mide("Ajustes: una tecla en el importador", veces, || t.invoke_editar_importador(0, "Dato".into(), 0));
        mide("pedimento: exportar", 5, || op.invoke_exportar_pedimento());
        mide("operaciones: exportar CSV", 5, || t.invoke_exportar_csv());
    }
}

/// Todo lo que la app saca de los catálogos, en texto. Si un cambio es solo de velocidad, no cambia.
#[test]
#[ignore]
fn medidas_huella() {
    let c = Catalogo::cargar();
    let mut s = String::new();
    for r in &c.registros {
        let f = &r.fila;
        writeln!(s, "{}|{}|{}|{}|{}|{}|{}|{:?}", f.fraccion, f.nico, f.descripcion, f.contexto, f.unidad, f.igi, f.favorita, r.igi).unwrap();
    }
    for q in ["", " ", ".", "7", "73", "7304.19", "7304 19 01", "t", "de", "tubo", "TUBOS de acero", "REPRODUCTÓRES pura", "chatarra inoxidable", "ñ", "ü", "zzzz", "100%", "a b", "los demás", "7304 tubo", "%", "e", "acero de"] {
        writeln!(s, "{q}: {:?}", c.buscar(q)).unwrap();
        writeln!(s, "{q}: {:?} {:?}", c.buscar_paises(q), c.pais(q)).unwrap();
    }
    writeln!(s, "{:?} {:?} {:?}", c.paises, c.incoterms, c.incoterms_detalle).unwrap();
    writeln!(s, "{:?} {:?}", c.conteo_reglas(), c.conteo_cuotas()).unwrap();
    for q in c.lista_cuotas() {
        writeln!(s, "{}|{}|{}|{:?}|{}|{}", q.fraccion, q.pais, q.cuota, q.tipo, q.aplica, q.nota).unwrap();
    }
    for p in &c.paises {
        writeln!(s, "{p} {:?} {:?} {:?}", c.clave_pais(p), c.tratados(p), c.pais(p)).unwrap();
    }
    for (i, r) in c.registros.iter().enumerate() {
        let (f, n) = (&r.fila.fraccion, &r.fila.nico);
        writeln!(s, "{:?} {}", c.posicion(f, n), c.resumen_cuota(f)).unwrap();
        for g in c.regulaciones(f, n) {
            writeln!(s, "{}|{}", g.titulo, g.detalle).unwrap();
        }
        for (pais, id) in [("China", ""), ("Canadá", "tmec"), ("Alemania", "ue"), ("Japón", "tipat"), ("India", "")] {
            for anio in [None, Some(2025), Some(2026), Some(2027)] {
                writeln!(s, "{:?}", c.mercancia(i, Some(pais), id, anio)).unwrap();
            }
        }
    }
    let x = &c.anexo22;
    writeln!(s, "{:?}{:?}{:?}{:?}{:?}{:?}{:?}{:?}", x.aduanas, x.aduanas_sin_clave, x.transportes, x.paises, x.unidades, x.valoracion, x.pagos, x.destinos).unwrap();
    for b in &c.bienes {
        // Las cuotas por año no tienen orden fijo.
        let mut texto: Vec<char> = format!("{b:?}").chars().collect();
        texto.sort();
        writeln!(s, "{}", texto.into_iter().collect::<String>()).unwrap();
    }
    if let Some(ruta) = std::env::var_os("TASARIA_HUELLA") {
        std::fs::write(ruta, &s).unwrap();
    }
    println!("{} bytes", s.len());
}
