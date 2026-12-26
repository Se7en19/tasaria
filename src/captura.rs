//! Capturas de la app sin abrir ventana: TASARIA_CAPTURA=carpeta cargo test --release captura
//!
//! Los datos son de ejemplo y viven en una carpeta temporal.
use crate::almacen::pruebas::{Carpeta, abrir};
use crate::pruebas::{captura_regresion, escribe};
use crate::{Aviso, Catalogo, Nav, Op, Seguro, Tablero, Tema, Ventana, app};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, Rgb8Pixel};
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
        app::conectar(&v, Catalogo::cargar(), abrir(datos.0.join("operaciones.json")), datos.0.clone());
        v.global::<crate::Tour>().invoke_salir(false);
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
            op.set_incoterm(op.get_incoterms().iter().position(|i| i == incoterm).unwrap_or(0) as i32);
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
        for (fraccion, nico) in [("7304.19.01", "01"), ("7204.21.01", "00"), ("8471.30.01", "01")] {
            t.invoke_marcar(fraccion.into(), nico.into());
        }
        op.invoke_nueva();
        self.v.global::<Aviso>().invoke_confirmar();
        assert_eq!(t.get_todas(), "5");
    }
}

/// Rectificación, bitácora, simulación y factura, sobre operaciones de ejemplo que luego se borran.
fn cambios(e: &mut Estudio, carpeta: &str, sufijo: &str) {
    e.v.global::<Op>().invoke_nueva();
    captura_regresion(&e.v, || ());
    e.v.global::<Op>().set_nombre("Tubería, original".into());
    e.v.global::<Op>().invoke_guardar();
    let id = e.v.global::<Tablero>().get_recientes().row_data(0).unwrap().id;
    e.v.global::<Op>().set_cantidad("900".into());
    e.v.global::<Op>().set_precio("29.00".into());
    e.v.global::<Op>().invoke_calcular();
    e.v.global::<Op>().invoke_guardar();
    e.guarda(carpeta, &format!("con-bitacora-{sufijo}"));
    e.v.global::<Op>().invoke_ver_cambios();
    e.guarda(carpeta, &format!("bitacora-{sufijo}"));
    e.v.global::<Tablero>().set_ver_dif(false);
    e.v.global::<Op>().invoke_simular();
    e.v.global::<Op>().set_cantidad("1500".into());
    e.v.global::<Op>().invoke_calcular();
    e.guarda(carpeta, &format!("simulacion-{sufijo}"));
    e.v.global::<Op>().invoke_salir_simulacion();
    e.v.global::<Op>().set_partidas(slint::ModelRc::new(slint::VecModel::from(vec![
        crate::Partida { descripcion: "Tubo de acero sin costura".into(), detalle: "1,000 KGM × 28.5 USD".into() },
        crate::Partida { descripcion: "Brida de acero para tubo".into(), detalle: "200 H87 × 4.75 USD".into() },
        crate::Partida { descripcion: "Codo de acero, 90 grados".into(), detalle: "150 H87 × 3.2 USD".into() },
        crate::Partida { descripcion: "Válvula de bola".into(), detalle: "40 H87 × 18.75 USD".into() },
        crate::Partida { descripcion: "Servicio de empaque".into(), detalle: "5 E48 × 10 USD".into() },
    ])));
    e.v.global::<Op>().set_aviso_factura("Datos de la factura: revisa cada uno. La unidad «E48» no se reconoce: elígela.".into());
    e.v.global::<Op>().set_ver_partidas(true);
    e.guarda(carpeta, &format!("partidas-{sufijo}"));
    e.v.global::<Op>().set_ver_partidas(false);
    e.guarda(carpeta, &format!("factura-{sufijo}"));
    // Una copia corregida contra la original.
    e.v.global::<Tablero>().invoke_duplicar(id);
    e.v.global::<Op>().set_nombre("Tubería, corregida".into());
    e.v.global::<Op>().set_cantidad("1100".into());
    e.v.global::<Op>().set_precio("28.00".into());
    e.v.global::<Op>().invoke_calcular();
    e.v.global::<Op>().invoke_guardar();
    let copia = e.v.global::<Tablero>().get_operaciones().iter().map(|o| o.id).max().unwrap();
    assert_ne!(copia, id);
    for x in [id, copia] {
        e.v.global::<Tablero>().invoke_marcar_comparar(x);
    }
    e.v.global::<Nav>().invoke_ir(1);
    e.v.global::<Tablero>().invoke_comparar();
    assert!(e.v.global::<Tablero>().get_ver_dif());
    e.guarda(carpeta, &format!("rectificacion-{sufijo}"));
    e.v.global::<Tablero>().set_ver_dif(false);
    for x in [id, copia] {
        e.v.global::<Tablero>().invoke_borrar(x);
        e.v.global::<Aviso>().invoke_confirmar();
    }
    e.v.global::<Op>().invoke_nueva();
}

#[test]
fn captura() {
    let Ok(carpeta) = std::env::var("TASARIA_CAPTURA") else {
        return;
    };
    // TASARIA_ESCALA=2 para pantallas de alta densidad.
    let escala: f32 = std::env::var("TASARIA_ESCALA").ok().and_then(|e| e.parse().ok()).unwrap_or(1.0);
    let real = |n: u32| (n as f32 * escala) as u32;
    let mut e = Estudio::nuevo(real(1280), real(800), escala);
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
                // El foco en la fracción sube el formulario al inicio.
                op.set_turno(op.get_turno() + 1);
                e.cuadro();
                e.v.global::<Op>().set_activo(3);
            } else {
                e.v.global::<Nav>().invoke_ir(i as i32);
            }
            if i == 3 {
                e.v.global::<Tablero>().set_consulta_tarifa("".into());
                escribe(&e.v, "tubos acero");
            }
            e.guarda(&carpeta, &format!("{pagina}-{sufijo}"));
        }
        // IEPS con tasa y cuota.
        let op = e.v.global::<Op>();
        op.set_captura_cuota("0".into());
        op.set_bien(6);
        op.set_cantidad_ieps("20000".into());
        op.invoke_calcular();
        op.set_activo(6);
        e.v.global::<Nav>().invoke_ir(2);
        e.guarda(&carpeta, &format!("ieps-{sufijo}"));
        // Trato preferencial en el renglón del IGI.
        trato(&e, "Canadá", 1);
        e.guarda(&carpeta, &format!("trato-{sufijo}"));
        trato(&e, "China", 0);
        let op = e.v.global::<Op>();
        op.set_ver_pedimento(true);
        op.invoke_editar_pedimento(0, 1, "ABC".into(), 0);
        e.guarda(&carpeta, &format!("pedimento-{sufijo}"));
        // Lo capturado se guardó solo: se borra, para que las listas lleven solo los ejemplos.
        e.v.global::<Op>().invoke_nueva();
        let t = e.v.global::<Tablero>();
        t.invoke_borrar(t.get_recientes().row_data(0).unwrap().id);
        e.guarda(&carpeta, &format!("dialogo-{sufijo}"));
        e.v.global::<Aviso>().invoke_confirmar();
        let t = e.v.global::<Tablero>();
        assert_eq!(t.get_todas(), "5");
        let ids: Vec<i32> = t.get_operaciones().iter().map(|o| o.id).collect();
        for i in [4, 2, 0] {
            t.invoke_marcar_comparar(ids[i]);
        }
        e.v.global::<Nav>().invoke_ir(1);
        e.guarda(&carpeta, &format!("marcadas-{sufijo}"));
        e.v.global::<Tablero>().invoke_comparar();
        e.guarda(&carpeta, &format!("comparar-{sufijo}"));
        for i in [4, 2, 0] {
            e.v.global::<Tablero>().invoke_marcar_comparar(ids[i]);
        }
        e.v.global::<Nav>().invoke_ir(8);
        for (i, seccion) in SECCIONES.iter().enumerate() {
            e.v.global::<Nav>().set_seccion(i as i32);
            e.guarda(&carpeta, &format!("ajustes-{seccion}-{sufijo}"));
        }
        e.v.global::<Nav>().set_ajustes(false);
        for (nombre, modo) in [("crear", 1), ("abrir", 2), ("codigo", 5), ("contrasena", 6)] {
            seguridad(&e, modo);
            e.guarda(&carpeta, &format!("seguridad-{nombre}-{sufijo}"));
        }
        seguridad(&e, 0);
        // Los otros temas de color, en la pantalla con más elementos.
        e.v.global::<Nav>().invoke_ir(1);
        for color in 1..5 {
            e.v.global::<Tema>().set_paleta(color);
            e.guarda(&carpeta, &format!("color{color}-{sufijo}"));
        }
        e.v.global::<Tema>().set_paleta(0);
        cambios(&mut e, &carpeta, sufijo);
    }
    for (ancho, alto, sufijo) in [(1280, 800, "oscuro"), (900, 600, "angosta")] {
        e.medir(real(ancho), real(alto));
        e.v.global::<Nav>().invoke_ir(5);
        e.v.global::<Tablero>().set_referencia(1);
        e.guarda(&carpeta, &format!("aduanas-{sufijo}"));
        e.v.global::<Tablero>().set_referencia(0);
    }
    // La ayuda de un campo, abierta con un clic en su "i".
    e.medir(real(1280), real(800));
    e.v.global::<Nav>().invoke_ir(2);
    e.esperar(15);
    let (position, button) = (slint::LogicalPosition::new(264.0, 179.0), slint::platform::PointerEventButton::Left);
    e.v.window().dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
    e.esperar(6);
    e.v.window().dispatch_event(slint::platform::WindowEvent::PointerPressed { position, button });
    e.esperar(6);
    e.v.window().dispatch_event(slint::platform::WindowEvent::PointerReleased { position, button });
    e.guarda(&carpeta, "ayuda");
    let escape = slint::platform::Key::Escape.into();
    e.v.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: escape });
    e.medir(real(900), real(600));
    for (i, pagina) in paginas.iter().enumerate() {
        e.v.global::<Nav>().invoke_ir(i as i32);
        e.guarda(&carpeta, &format!("{pagina}-angosta"));
    }
    let op = e.v.global::<Op>();
    e.v.global::<Nav>().invoke_ir(2);
    op.set_ver_pedimento(true);
    e.guarda(&carpeta, "pedimento-angosta");
    e.v.global::<Op>().set_ver_pedimento(false);
    // El texto más grande, en la ventana mínima y en la normal.
    e.v.global::<Tema>().set_talla(2);
    e.medir(real(1125), real(600));
    cambios(&mut e, &carpeta, "mayor-angosta");
    for (ancho, alto, sufijo) in [(1125, 600, "mayor-angosta"), (1280, 800, "mayor")] {
        e.medir(real(ancho), real(alto));
        for (i, pagina) in paginas.iter().enumerate() {
            e.v.global::<Nav>().invoke_ir(i as i32);
            e.guarda(&carpeta, &format!("{pagina}-{sufijo}"));
        }
        for (i, seccion) in SECCIONES.iter().enumerate() {
            e.v.global::<Nav>().set_seccion(i as i32);
            e.guarda(&carpeta, &format!("ajustes-{seccion}-{sufijo}"));
        }
        e.v.global::<Nav>().set_ajustes(false);
        // El caso más alto: primera vez en un equipo sin llavero.
        seguridad(&e, 1);
        e.v.global::<Seguro>().set_sin_llavero(true);
        e.guarda(&carpeta, &format!("seguridad-crear-{sufijo}"));
        seguridad(&e, 0);
    }
}

fn seguridad(e: &Estudio, modo: i32) {
    let s = e.v.global::<Seguro>();
    s.set_codigo("ABCDE-FGHJK-MNPQR-STVWX-YZ0123".into());
    s.set_sin_llavero(false);
    s.set_modo(modo);
}

fn trato(e: &Estudio, pais: &str, tratado: i32) {
    let op = e.v.global::<Op>();
    op.set_pais(pais.into());
    op.invoke_buscar_pais(pais.into());
    op.invoke_usar_pais(0);
    op.set_tratado(tratado);
    op.invoke_calcular();
    op.set_activo(4);
}

const SECCIONES: [&str; 6] = ["apariencia", "iniciales", "importador", "archivos", "seguridad", "acerca"];

/// Graba un recorrido: TASARIA_VIDEO=archivo.mp4 cargo test --release video (necesita ffmpeg)
/// Con TASARIA_TEMA=claro lo graba en el tema claro.
#[test]
fn video() {
    use crate::pruebas::{abajo, pulsa};
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    use std::process::{Child, Command, Stdio};

    // El dibujante coloca cada letra en píxeles enteros: se graba al triple y se reduce en videos_sitio.sh.
    const ESCALA: f32 = 3.0;
    let Ok(salida) = std::env::var("TASARIA_VIDEO") else {
        return;
    };

    struct Camara {
        e: Estudio,
        ffmpeg: Child,
        puntero: (f32, f32),
        visible: bool,
        cuadros: usize,
    }
    impl Camara {
        /// Dice en qué segundo empieza cada parte, para los recortes de herramientas/videos_sitio.sh.
        fn marca(&self, parte: &str) {
            println!("{parte}: {:.2}", self.cuadros as f32 / 30.0);
        }
        /// Graba `n` cuadros a 30 por segundo.
        fn graba(&mut self, n: usize) {
            self.cuadros += n;
            for _ in 0..n {
                let mut cuadro = self.e.cuadro();
                if self.visible {
                    flecha(&mut cuadro, self.e.tamano, self.puntero, ESCALA);
                }
                self.ffmpeg.stdin.as_mut().unwrap().write_all(&cuadro).unwrap();
            }
        }
        fn evento(&self, e: WindowEvent) {
            self.e.v.window().dispatch_event(e);
        }
        fn mover(&mut self, x: f32, y: f32) {
            self.visible = true;
            let (x0, y0) = self.puntero;
            let pasos = 12 + (((x - x0).hypot(y - y0)) / 60.0) as usize;
            for i in 1..=pasos {
                let t = i as f32 / pasos as f32;
                let s = t * t * (3.0 - 2.0 * t);
                self.puntero = (x0 + (x - x0) * s, y0 + (y - y0) * s);
                let position = slint::LogicalPosition::new(self.puntero.0, self.puntero.1);
                self.evento(WindowEvent::PointerMoved { position });
                self.graba(1);
            }
        }
        fn clic(&mut self, x: f32, y: f32) {
            self.mover(x, y);
            self.graba(5);
            let position = slint::LogicalPosition::new(x, y);
            let button = PointerEventButton::Left;
            self.evento(WindowEvent::PointerPressed { position, button });
            self.graba(3);
            self.evento(WindowEvent::PointerReleased { position, button });
            self.graba(6);
        }
        fn teclea(&mut self, texto: &str) {
            self.visible = false;
            for c in texto.chars() {
                pulsa(&self.e.v, c);
                self.graba(2);
            }
            self.graba(5);
        }
    }

    let mut e = Estudio::nuevo(3840, 2400, ESCALA);
    let claro = std::env::var("TASARIA_TEMA").is_ok_and(|t| t == "claro");
    e.v.global::<Tablero>().invoke_elegir_tema(if claro { 1 } else { 2 });
    e.ejemplos();
    e.v.global::<Nav>().invoke_ir(0);
    e.v.global::<Aviso>().set_texto("".into());
    e.esperar(30);
    let ffmpeg = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", "3840x2400", "-r", "30", "-i", "-"])
        // Intermedio casi sin pérdida y con todo el color.
        .args(["-c:v", "libx264", "-preset", "veryfast", "-crf", "12", "-pix_fmt", "yuv444p"])
        .arg(&salida)
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut c = Camara { e, ffmpeg, puntero: (760.0, 430.0), visible: true, cuadros: 0 };

    // Inicio, y una operación nueva.
    c.graba(45);
    c.clic(1177.0, 84.0);
    c.graba(12);
    c.teclea("7304.19");
    c.graba(25);
    pulsa(&c.e.v, Key::Return);
    c.graba(25);
    for (campo, flechas) in [
        ("china", 0), ("23/12/2026", 0), ("1000", 0), ("", 0), ("28.50", 0), ("", 1), ("17.2450", 0), ("", 4),
        ("1500", 0), ("", 1), ("220", 0), ("", 1), ("80", 0), ("", 1),
    ] {
        pulsa(&c.e.v, Key::Tab);
        c.graba(4);
        c.teclea(campo);
        abajo(&c.e.v, flechas);
        c.graba(6);
    }
    c.graba(20);
    // La cuenta de cada renglón.
    c.clic(1198.0, 159.0);
    c.graba(75);
    c.clic(1190.0, 159.0);
    // El nombre; la operación se guarda sola.
    c.clic(450.0, 78.0);
    c.teclea("Tubería, diciembre");
    c.mover(1000.0, 590.0);
    c.graba(50);
    // Operaciones y filtro.
    c.clic(30.0, 139.0);
    c.graba(40);
    c.clic(645.0, 142.0);
    c.graba(35);
    c.clic(541.0, 142.0);
    c.graba(20);
    // Consulta de la tarifa y regreso al inicio, donde empieza el video.
    c.clic(120.0, 243.0);
    c.graba(12);
    c.teclea("café tostado");
    c.graba(45);
    c.clic(100.0, 103.0);
    c.graba(75);
    // Video de la sección de privacidad: Ajustes, Archivos y Abrir carpeta.
    // Se muestra solo el nombre del archivo: la ruta queda en la documentación.
    c.e.v.global::<Tablero>().set_ruta_datos("operaciones.json".into());
    c.graba(20);
    c.clic(70.0, 771.0);
    c.graba(30);
    c.clic(310.0, 330.0);
    c.graba(30);
    c.mover(940.0, 269.0);
    c.graba(12);
    // Se pulsa sin soltar dentro: soltar abriría la carpeta de verdad.
    let position = slint::LogicalPosition::new(940.0, 269.0);
    c.evento(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    c.graba(6);
    c.evento(WindowEvent::PointerExited);
    c.evento(WindowEvent::PointerMoved { position });
    c.graba(60);
    c.evento(WindowEvent::PointerReleased { position: slint::LogicalPosition::new(0.0, 0.0), button: PointerEventButton::Left });

    // Datos faltantes: la operación guardada pasa de «Total parcial» a «Total».
    c.e.v.global::<Nav>().set_ajustes(false);
    c.e.v.global::<Nav>().invoke_ir(2);
    c.e.v.global::<Op>().set_activo(-1);
    c.puntero = (700.0, 520.0);
    c.e.esperar(20);
    c.marca("faltante");
    c.graba(45);
    c.clic(1000.0, 352.0);
    c.graba(30);
    c.clic(1065.0, 478.0);
    c.teclea("27056.03");
    c.graba(20);
    c.clic(1000.0, 544.0);
    c.graba(25);
    for _ in 0..2 {
        pulsa(&c.e.v, Key::Tab);
        c.graba(4);
    }
    c.teclea("0");
    c.graba(20);
    c.mover(1000.0, 703.0);
    c.graba(70);
    assert_eq!(c.e.v.global::<Op>().get_total_titulo(), "Total", "el dato faltante no se completó");
    c.marca("fin de faltante");

    // Pedimento: captura con datos inventados, archivos y aviso.
    c.e.v.global::<Op>().set_activo(-1);
    c.puntero = (700.0, 300.0);
    c.e.esperar(20);
    c.marca("pedimento");
    c.graba(30);
    c.clic(1196.0, 85.0);
    c.graba(20);
    c.clic(311.0, 209.0);
    c.visible = false;
    for (i, campo) in [
        "Importadora Ejemplo, S.A. de C.V.", "XAXX010101000", "", "Calle Ejemplo", "1", "", "01000", "Ciudad de México", "",
        "Example Steel Co., Ltd.", "EJEMPLO-001", "Example Road 1, Tianjin", "F-001", "20/12/2026", "EJEMPLO-001",
    ].iter().enumerate() {
        if i > 0 {
            pulsa(&c.e.v, Key::Tab);
            c.graba(3);
        }
        for letra in campo.chars() {
            pulsa(&c.e.v, letra);
            c.graba(1);
        }
    }
    // Lo demás se llena fuera de cámara.
    let op = c.e.v.global::<Op>();
    // Por clave, para que agregar un campo no recorra los demás. En las listas, el primer renglón es "Elegir".
    for (clave, texto, elegido) in [
        ("vinculacion", "", "0"), ("pais_vendedor", "", "CHN"), ("descripcion", "Tubos de acero sin costura", ""), ("valoracion", "", ""),
        ("aduana_entrada", "", ""), ("aduana_despacho", "", ""), ("destino", "", ""), ("transporte_entrada", "", ""),
        ("transporte_arribo", "", ""), ("transporte_salida", "", ""), ("guia", "EJEMPLO-001", ""), ("guia_tipo", "", ""),
        ("bultos", "Sin marcas, 10 bultos", ""), ("peso", "1050", ""), ("fecha_entrada", "22/12/2026", ""),
        ("fecha_pago", "23/12/2026", ""), ("seguro_valor", "500000", ""), ("pago", "", ""),
    ] {
        let lugar = crate::pedimento::GRUPOS.iter().enumerate().find_map(|(g, (_, campos))| Some((g, campos.iter().position(|c| c.clave == clave)?)));
        let (g, i) = lugar.unwrap();
        let opciones = op.get_pedimento().row_data(g).unwrap().campos.row_data(i).unwrap().opciones;
        let indice = if elegido.is_empty() { 1 } else { opciones.iter().position(|o| o.starts_with(elegido)).unwrap() };
        op.invoke_editar_pedimento(g as i32, i as i32, texto.into(), if opciones.row_count() > 0 { indice as i32 } else { 0 });
    }
    c.graba(1);
    c.mover(500.0, 520.0);
    for _ in 0..75 {
        let position = slint::LogicalPosition::new(500.0, 520.0);
        c.evento(WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y: -28.0 });
        c.graba(1);
    }
    c.graba(25);
    c.marca("generar");
    c.clic(200.0, 700.0);
    // La carpeta temporal se muestra como la de descargas.
    let texto = c.e.v.global::<Aviso>().get_texto().to_string();
    let ruta = std::path::PathBuf::from(texto.strip_prefix("5 archivos en ").unwrap().split(". Falta").next().unwrap());
    std::fs::copy(ruta.join("1 Pedimento borrador.pdf"), format!("{salida}.pdf")).unwrap();
    c.e.v.global::<Aviso>().set_texto(texto.replace(ruta.parent().unwrap().to_str().unwrap(), "~/Descargas").into());
    c.graba(90);
    c.marca("fin");

    drop(c.ffmpeg.stdin.take());
    assert!(c.ffmpeg.wait().unwrap().success());
}

/// Dibuja el puntero sobre el cuadro.
fn flecha(cuadro: &mut [u8], (ancho, alto): (u32, u32), (x, y): (f32, f32), escala: f32) {
    // Contorno de una flecha clásica, en píxeles lógicos.
    const FORMA: [(f32, f32); 7] =
        [(0.0, 0.0), (0.0, 17.0), (4.0, 13.3), (6.6, 19.2), (9.2, 18.0), (6.7, 12.3), (12.0, 12.0)];
    let dentro = |px: f32, py: f32| {
        let mut si = false;
        for i in 0..FORMA.len() {
            let ((x1, y1), (x2, y2)) = (FORMA[i], FORMA[(i + 1) % FORMA.len()]);
            if (y1 > py) != (y2 > py) && px < (x2 - x1) * (py - y1) / (y2 - y1) + x1 {
                si = !si;
            }
        }
        si
    };
    let cobertura = |px: f32, py: f32, margen: f32| {
        // Nueve muestras por píxel; con margen, basta que alguna vecina esté dentro.
        let mut n = 0;
        for i in 0..9 {
            let (dx, dy) = ((i % 3) as f32 / 3.0 / escala, (i / 3) as f32 / 3.0 / escala);
            let vecinas = [(0.0, 0.0), (margen, 0.0), (-margen, 0.0), (0.0, margen), (0.0, -margen)];
            n += vecinas.iter().any(|(mx, my)| dentro(px + dx + mx, py + dy + my)) as u32;
        }
        n as f32 / 9.0
    };
    for fila in -2..(22.0 * escala) as i32 {
        for col in -2..(15.0 * escala) as i32 {
            let (cx, cy) = ((x * escala) as i32 + col, (y * escala) as i32 + fila);
            if cx < 0 || cy < 0 || cx >= ancho as i32 || cy >= alto as i32 {
                continue;
            }
            let (px, py) = (col as f32 / escala, fila as f32 / escala);
            let (borde, relleno) = (cobertura(px, py, 1.1), cobertura(px, py, 0.0));
            let i = (cy as usize * ancho as usize + cx as usize) * 3;
            for canal in &mut cuadro[i..i + 3] {
                let con_borde = *canal as f32 * (1.0 - borde) + 255.0 * borde;
                *canal = (con_borde * (1.0 - relleno) + 20.0 * relleno) as u8;
            }
        }
    }
}
