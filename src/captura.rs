//! Capturas de la app sin abrir ventana: TASARIA_CAPTURA=carpeta cargo test --release captura
//!
//! Los datos son de ejemplo y viven en una carpeta temporal.
use crate::almacen::{Almacen, pruebas::Carpeta};
use crate::pruebas::{captura_regresion, escribe};
use crate::{Aviso, Catalogo, Nav, Op, Tablero, Ventana, app};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Rgb8Pixel};
use std::{cell::Cell, io::Write, rc::Rc, time::Duration};

/// Plataforma con reloj propio: cada cuadro dura lo mismo, sin importar cuánto tarde en dibujarse.
struct Memoria(Rc<MinimalSoftwareWindow>, Rc<Cell<Duration>>);
impl Platform for Memoria {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
    fn duration_since_start(&self) -> Duration {
        self.1.get()
    }
}

pub struct Estudio {
    ventana: Rc<MinimalSoftwareWindow>,
    reloj: Rc<Cell<Duration>>,
    pub v: Ventana,
    tamano: (u32, u32),
    pixeles: Vec<Rgb8Pixel>,
    _datos: Carpeta,
}

impl Estudio {
    pub fn nuevo(ancho: u32, alto: u32, escala: f32) -> Self {
        let ventana = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        let reloj = Rc::new(Cell::new(Duration::ZERO));
        slint::platform::set_platform(Box::new(Memoria(ventana.clone(), reloj.clone()))).unwrap();
        let datos = Carpeta::nueva("captura");
        let v = Ventana::new().unwrap();
        app::conectar(&v, Catalogo::cargar(), Almacen::abrir(datos.0.join("operaciones.json")), datos.0.clone());
        let t = v.global::<Tablero>();
        t.set_ruta_datos("~/.local/share/tasaria/operaciones.json".into());
        t.set_carpeta_exportar("~/Descargas".into());
        v.show().unwrap();
        ventana.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: escala });
        let mut e = Estudio { ventana, reloj, v, tamano: (0, 0), pixeles: Vec::new(), _datos: datos };
        e.medir(ancho, alto);
        e
    }

    /// Tamaño en píxeles reales.
    pub fn medir(&mut self, ancho: u32, alto: u32) {
        self.tamano = (ancho, alto);
        self.pixeles = vec![Rgb8Pixel::default(); (ancho * alto) as usize];
        self.ventana.set_size(slint::PhysicalSize::new(ancho, alto));
        self.esperar(3);
    }

    /// Avanza un cuadro de 1/30 s y lo dibuja.
    pub fn cuadro(&mut self) -> Vec<u8> {
        self.reloj.set(self.reloj.get() + Duration::from_micros(33_333));
        slint::platform::update_timers_and_animations();
        self.ventana.request_redraw();
        let ancho = self.tamano.0 as usize;
        self.ventana.draw_if_needed(|r| {
            r.render(&mut self.pixeles, ancho);
        });
        self.pixeles.iter().flat_map(|p| [p.r, p.g, p.b]).collect()
    }

    pub fn esperar(&mut self, cuadros: usize) {
        for _ in 0..cuadros {
            self.cuadro();
        }
    }

    fn guarda(&mut self, carpeta: &str, nombre: &str) {
        self.v.global::<Aviso>().set_texto("".into());
        self.esperar(15);
        let (ancho, alto) = self.tamano;
        let mut f = std::fs::File::create(format!("{carpeta}/{nombre}.ppm")).unwrap();
        writeln!(f, "P6 {ancho} {alto} 255").unwrap();
        f.write_all(&self.cuadro()).unwrap();
    }

    /// Operaciones de ejemplo: importes redondos y fracciones reales de la tarifa.
    pub fn ejemplos(&self) {
        let (op, t) = (self.v.global::<Op>(), self.v.global::<Tablero>());
        let filas = [
            ("Tubería sin costura", "7304.19.01", "China", "15/12/2026", "1000", "28.50", "FOB", ["1500", "220", "80"], ["", "", "", ""]),
            ("Chatarra de acero inoxidable", "7204.21.01", "Estados Unidos", "16/12/2026", "24000", "1.10", "CIF", ["", "", ""], ["", "0", "0", ""]),
            ("Lote de prueba", "7304.19.01", "Japón", "", "", "", "", ["", "", ""], ["", "", "", ""]),
            ("Chatarra, segundo embarque", "7204.21.01", "Canadá", "18/12/2026", "18000", "1.05", "CIF", ["", "", ""], ["", "0", "0", ""]),
            ("Tubería, reposición", "7304.19.01", "Japón", "21/12/2026", "400", "31.20", "CIF", ["", "", ""], ["", "0", "0", ""]),
        ];
        for (nombre, fraccion, pais, fecha, cantidad, precio, incoterm, gastos, importes) in filas {
            op.invoke_nueva();
            op.invoke_buscar(fraccion.into());
            op.invoke_usar(0);
            op.set_nombre(nombre.into());
            op.set_pais(pais.into());
            op.invoke_buscar_pais(pais.into());
            op.invoke_usar_pais(0);
            op.set_fecha(fecha.into());
            op.set_cantidad(cantidad.into());
            op.set_precio(precio.into());
            op.set_moneda(if precio.is_empty() { 0 } else { 1 });
            op.set_tipo_cambio(if precio.is_empty() { "" } else { "17.2450" }.into());
            op.set_incoterm(slint::Model::iter(&op.get_incoterms()).position(|i| i == incoterm).unwrap_or(0) as i32);
            let [flete, seguro, otros] = gastos;
            op.set_flete(flete.into());
            op.set_seguro(seguro.into());
            op.set_otros(otros.into());
            if !flete.is_empty() {
                op.set_moneda_flete(1);
                op.set_moneda_seguro(1);
                op.set_moneda_otros(1);
            }
            let [_, cuota, ieps, _] = importes;
            op.set_captura_cuota(cuota.into());
            op.set_captura_ieps(ieps.into());
            op.invoke_calcular();
            op.invoke_guardar();
        }
        for fraccion in ["7304.19.01", "7204.21.01", "8471.30.01"] {
            op.invoke_buscar(fraccion.into());
            op.invoke_usar(0);
            op.invoke_marcar_favorita();
        }
        op.invoke_nueva();
        self.v.global::<Aviso>().invoke_confirmar();
        assert_eq!(t.get_todas(), "5");
    }
}

#[test]
fn captura() {
    let Ok(carpeta) = std::env::var("TASARIA_CAPTURA") else {
        return;
    };
    let mut e = Estudio::nuevo(1280, 800, 1.0);
    e.v.global::<Nav>().invoke_ir(0);
    e.guarda(&carpeta, "inicio-vacio");
    e.ejemplos();
    let paginas = ["inicio", "operaciones", "calculo", "tarifa", "cuotas", "referencias", "favoritas", "datos", "ajustes"];
    for (tema, sufijo) in [(1, "claro"), (2, "oscuro")] {
        e.v.global::<Tablero>().invoke_elegir_tema(tema);
        for (i, pagina) in paginas.iter().enumerate() {
            if i == 2 {
                let op = e.v.global::<Op>();
                op.invoke_nueva();
                captura_regresion(&e.v, || ());
                op.set_activo(3);
            } else {
                e.v.global::<Nav>().invoke_ir(i as i32);
            }
            if i == 3 {
                e.v.global::<Tablero>().set_consulta_tarifa("".into());
                escribe(&e.v, "tubos acero");
            }
            e.guarda(&carpeta, &format!("{pagina}-{sufijo}"));
        }
        // Lo capturado no se guarda: se limpia para la siguiente vuelta.
        e.v.global::<Op>().invoke_nueva();
        e.guarda(&carpeta, &format!("dialogo-{sufijo}"));
        e.v.global::<Aviso>().invoke_confirmar();
    }
    e.medir(900, 600);
    for (i, pagina) in paginas.iter().enumerate() {
        e.v.global::<Nav>().invoke_ir(i as i32);
        e.guarda(&carpeta, &format!("{pagina}-angosta"));
    }
}
