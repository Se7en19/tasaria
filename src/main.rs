//! Tasaria, fase 1: pantalla de operación.
mod calculo;
mod catalogo;

use calculo::{Entrada, Estado, Gasto, anio, liquidar, numero, pesos};
use catalogo::Catalogo;
use rust_decimal::Decimal;
use slint::{Model, ModelRc, SharedString, VecModel};
use std::{cell::RefCell, rc::Rc};

slint::include_modules!();

#[derive(Default)]
struct Seleccion {
    fraccion: Option<usize>,
    /// Filas visibles en el buscador.
    halladas: Vec<usize>,
    paises: Vec<String>,
    /// Último país válido, para saber cuándo cambió.
    pais: Option<String>,
    /// Último valor en aduana, para descartar importes capturados sobre otro valor.
    aduana: Option<Decimal>,
}

struct App {
    catalogo: Catalogo,
    seleccion: RefCell<Seleccion>,
    filas: Rc<VecModel<Fila>>,
}

/// Lee un número del formulario. `positivo` rechaza el cero.
fn leer(texto: SharedString, positivo: bool) -> (Option<Decimal>, SharedString) {
    match numero(&texto) {
        Ok(Some(n)) if positivo && n.is_zero() => (None, "Debe ser mayor que cero.".into()),
        Ok(n) => (n, SharedString::new()),
        Err(e) => (None, e.into()),
    }
}

fn opcion(lista: ModelRc<SharedString>, indice: i32) -> String {
    // El índice 0 es "Elegir" o "Moneda".
    usize::try_from(indice)
        .ok()
        .filter(|&i| i > 0)
        .and_then(|i| lista.row_data(i))
        .map(Into::into)
        .unwrap_or_default()
}

/// Los importes en cero siguen valiendo cuando cambia la base ("no aplica", "exenta").
fn es_cero(texto: &str) -> bool {
    matches!(numero(texto), Ok(Some(n)) if n.is_zero())
}

impl App {
    fn leer_entrada(&self, v: &Ventana) -> Entrada {
        let sel = self.seleccion.borrow();

        let (cantidad, error) = leer(v.get_cantidad(), true);
        v.set_error_cantidad(error);
        let (precio, error) = leer(v.get_precio(), true);
        v.set_error_precio(error);
        let moneda = opcion(v.get_monedas(), v.get_moneda());
        let (tipo_cambio, error) = leer(v.get_tipo_cambio(), true);
        v.set_error_tipo_cambio(error);
        let anio = match anio(&v.get_fecha()) {
            Ok(a) => {
                v.set_error_fecha(SharedString::new());
                a
            }
            Err(e) => {
                v.set_error_fecha(e.into());
                None
            }
        };

        let incoterm = opcion(v.get_incoterms(), v.get_incoterm());
        let suma = self
            .catalogo
            .incoterms
            .iter()
            .find(|(c, _)| *c == incoterm)
            .map_or([true; 3], |(_, s)| *s);

        let gasto = |importe, indice, tc| {
            let (importe, error) = leer(importe, false);
            let (tipo_cambio, error_tc) = leer(tc, true);
            let gasto = Gasto {
                importe,
                moneda: opcion(v.get_monedas_gasto(), indice),
                tipo_cambio,
            };
            (gasto, error, error_tc)
        };
        let (flete, e, et) = gasto(v.get_flete(), v.get_moneda_flete(), v.get_tc_flete());
        v.set_error_flete(e);
        v.set_error_tc_flete(et);
        let (seguro, e, et) = gasto(v.get_seguro(), v.get_moneda_seguro(), v.get_tc_seguro());
        v.set_error_seguro(e);
        v.set_error_tc_seguro(et);
        let (otros, e, et) = gasto(v.get_otros(), v.get_moneda_otros(), v.get_tc_otros());
        v.set_error_otros(e);
        v.set_error_tc_otros(et);

        let nota = |i: usize| -> SharedString {
            if incoterm.is_empty() || suma[i] {
                SharedString::new()
            } else {
                format!("No se suma: con {incoterm} ya va en el precio.").into()
            }
        };
        v.set_nota_flete(nota(0));
        v.set_nota_seguro(nota(1));
        v.set_nota_otros(nota(2));

        let capturas = [
            leer(v.get_captura_igi(), false),
            leer(v.get_captura_cuota(), false),
            leer(v.get_captura_ieps(), false),
            leer(v.get_captura_dta(), false),
        ];
        v.set_errores_captura(ModelRc::new(VecModel::from(
            capturas.iter().map(|c| c.1.clone()).collect::<Vec<_>>(),
        )));

        Entrada {
            mercancia: sel
                .fraccion
                .map(|i| self.catalogo.mercancia(i, sel.pais.as_deref())),
            hay_pais: sel.pais.is_some(),
            anio,
            cantidad,
            precio,
            moneda,
            tipo_cambio,
            incoterm,
            suma,
            gastos: [flete, seguro, otros],
            capturas: capturas.map(|c| c.0),
        }
    }

    fn calcular(&self, v: &Ventana) {
        let mut entrada = self.leer_entrada(v);
        let mut l = liquidar(&entrada);

        let aduana = l.renglones[2].importe;
        let anterior = std::mem::replace(&mut self.seleccion.borrow_mut().aduana, aduana);
        if anterior.is_some() && anterior != aduana {
            // Un importe escrito para otro valor en aduana ya no sirve.
            for (i, texto) in [
                v.get_captura_igi(),
                v.get_captura_cuota(),
                v.get_captura_ieps(),
                v.get_captura_dta(),
            ]
            .iter()
            .enumerate()
            {
                if !es_cero(texto) {
                    entrada.capturas[i] = None;
                    match i {
                        0 => v.set_captura_igi(SharedString::new()),
                        1 => v.set_captura_cuota(SharedString::new()),
                        2 => v.set_captura_ieps(SharedString::new()),
                        _ => v.set_captura_dta(SharedString::new()),
                    }
                }
            }
            l = liquidar(&entrada);
        }

        let lineas: Vec<Linea> = l
            .renglones
            .iter()
            .map(|r| Linea {
                importe: match (r.estado, r.importe) {
                    (Estado::Falta, _) => "Falta".into(),
                    (_, Some(n)) => pesos(n).into(),
                    _ => "—".into(),
                },
                falta: r.estado == Estado::Falta,
                parcial: r.estado == Estado::Parcial,
                detalle: r.detalle.as_str().into(),
                capturado: r.capturado,
            })
            .collect();
        // Se actualiza fila por fila: recrear el modelo quitaría el foco del campo de captura.
        let modelo = v.get_lineas();
        if modelo.row_count() == lineas.len() {
            for (i, linea) in lineas.into_iter().enumerate() {
                modelo.set_row_data(i, linea);
            }
        } else {
            v.set_lineas(ModelRc::new(VecModel::from(lineas)));
        }

        v.set_total_titulo(l.total.titulo.into());
        v.set_total_importe(l.total.importe.map_or("—".into(), |n| pesos(n).into()));
        v.set_total_nota(l.total.nota.into());
    }

    fn borrar_capturas(v: &Ventana) {
        v.set_captura_igi(SharedString::new());
        v.set_captura_cuota(SharedString::new());
        v.set_captura_ieps(SharedString::new());
        v.set_captura_dta(SharedString::new());
    }

    fn mostrar_fraccion(&self, v: &Ventana, i: Option<usize>) {
        let fila = i.map(|i| &self.catalogo.registros[i].fila);
        v.set_sel_clave(fila.map_or_else(SharedString::new, |f| {
            format!("{} NICO {}", f.fraccion, f.nico).into()
        }));
        v.set_sel_descripcion(fila.map_or_else(SharedString::new, |f| f.descripcion.clone()));
        v.set_sel_contexto(fila.map_or_else(SharedString::new, |f| f.contexto.clone()));
        v.set_unidad(fila.map_or_else(SharedString::new, |f| f.unidad.clone()));
    }

    fn buscar(&self, v: &Ventana, consulta: &str) {
        let halladas = self.catalogo.buscar(consulta);
        self.filas.set_vec(
            halladas
                .iter()
                .map(|&i| self.catalogo.registros[i].fila.clone())
                .collect::<Vec<_>>(),
        );
        // Lo escrito ya no corresponde a la fracción elegida.
        let habia = {
            let mut sel = self.seleccion.borrow_mut();
            sel.halladas = halladas;
            sel.fraccion.take().is_some()
        };
        v.set_sel(0);
        v.set_abierto_fraccion(!consulta.is_empty());
        if habia {
            Self::borrar_capturas(v);
            self.mostrar_fraccion(v, None);
            self.calcular(v);
        }
    }

    fn usar(&self, v: &Ventana, fila: i32) {
        let elegida = usize::try_from(fila)
            .ok()
            .and_then(|f| self.seleccion.borrow().halladas.get(f).copied());
        let Some(i) = elegida else { return };
        self.seleccion.borrow_mut().fraccion = Some(i);
        v.set_consulta(self.catalogo.registros[i].fila.fraccion.clone());
        v.set_abierto_fraccion(false);
        Self::borrar_capturas(v);
        self.mostrar_fraccion(v, Some(i));
        self.calcular(v);
    }

    /// Fija el país según el texto del campo y recalcula si cambió.
    fn fijar_pais(&self, v: &Ventana) {
        let pais = self.catalogo.pais(&v.get_pais()).map(String::from);
        let cambio = {
            let mut sel = self.seleccion.borrow_mut();
            let cambio = sel.pais != pais;
            sel.pais = pais;
            cambio
        };
        if cambio {
            v.set_captura_cuota(SharedString::new());
            self.calcular(v);
        }
    }

    fn buscar_pais(&self, v: &Ventana, texto: &str) {
        let paises = self.catalogo.buscar_paises(texto);
        v.set_paises(ModelRc::new(VecModel::from(
            paises.iter().map(SharedString::from).collect::<Vec<_>>(),
        )));
        self.seleccion.borrow_mut().paises = paises;
        v.set_sel_pais(0);
        v.set_abierto_pais(!texto.is_empty());
        v.set_error_pais(SharedString::new());
        self.fijar_pais(v);
    }

    fn usar_pais(&self, v: &Ventana, fila: i32) {
        let nombre = usize::try_from(fila)
            .ok()
            .and_then(|f| self.seleccion.borrow().paises.get(f).cloned());
        let Some(nombre) = nombre else { return };
        v.set_pais(nombre.into());
        v.set_abierto_pais(false);
        v.set_error_pais(SharedString::new());
        self.fijar_pais(v);
    }

    /// Al salir del campo: si lo escrito solo puede ser un país, se completa.
    fn dejar_pais(&self, v: &Ventana) {
        let texto = v.get_pais();
        if texto.is_empty() {
            v.set_error_pais(SharedString::new());
        } else if self.catalogo.pais(&texto).is_none() {
            let paises = self.catalogo.buscar_paises(&texto);
            match &paises[..] {
                [unico] => v.set_pais(unico.into()),
                _ => v.set_error_pais("Elige un país de la lista.".into()),
            }
        }
        self.fijar_pais(v);
    }
}

fn conectar(v: &Ventana, catalogo: Catalogo) {
    let filas = Rc::new(VecModel::<Fila>::default());
    v.set_filas(ModelRc::from(filas.clone()));
    v.set_incoterms(ModelRc::new(VecModel::from(
        std::iter::once("Elegir")
            .chain(catalogo.incoterms.iter().map(|(c, _)| c.as_str()))
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )));
    let app = Rc::new(App {
        catalogo,
        seleccion: RefCell::default(),
        filas,
    });

    macro_rules! al {
        ($registrar:ident, |$app:ident, $v:ident $(, $arg:ident)*| $cuerpo:expr) => {{
            let ($app, debil) = (app.clone(), v.as_weak());
            v.$registrar(move |$($arg),*| {
                if let Some($v) = debil.upgrade() {
                    $cuerpo
                }
            });
        }};
    }
    al!(on_buscar, |app, v, consulta| app.buscar(&v, &consulta));
    al!(on_usar, |app, v, fila| app.usar(&v, fila));
    al!(on_buscar_pais, |app, v, texto| app.buscar_pais(&v, &texto));
    al!(on_usar_pais, |app, v, fila| app.usar_pais(&v, fila));
    al!(on_dejar_pais, |app, v| app.dejar_pais(&v));
    al!(on_calcular, |app, v| app.calcular(&v));

    app.calcular(v);
}

fn main() -> Result<(), slint::PlatformError> {
    let ventana = Ventana::new()?;
    conectar(&ventana, Catalogo::cargar());
    ventana.run()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use slint::platform::{Key, WindowEvent};

    fn pulsa(v: &Ventana, texto: impl Into<SharedString>) {
        let texto = texto.into();
        v.window()
            .dispatch_event(WindowEvent::KeyPressed { text: texto.clone() });
        v.window()
            .dispatch_event(WindowEvent::KeyReleased { text: texto });
    }

    fn escribe(v: &Ventana, texto: &str) {
        for c in texto.chars() {
            pulsa(v, c);
        }
    }

    fn abajo(v: &Ventana, veces: usize) {
        for _ in 0..veces {
            pulsa(v, Key::DownArrow);
        }
    }

    fn linea(v: &Ventana, i: usize) -> String {
        v.get_lineas().row_data(i).unwrap().importe.into()
    }

    /// El caso de regresión completo, sin tocar el ratón.
    #[test]
    fn se_captura_una_operacion_con_teclado() {
        i_slint_backend_testing::init_no_event_loop();
        let v = Ventana::new().unwrap();
        conectar(&v, Catalogo::cargar());
        v.show().unwrap();
        assert_eq!(v.get_total_nota(), "Faltan la mercancía y el valor");

        escribe(&v, "7304.19.01");
        assert!(v.get_abierto_fraccion());
        pulsa(&v, Key::Return);
        assert!(!v.get_abierto_fraccion());
        assert!(v.get_sel_clave().starts_with("7304.19.01"), "{}", v.get_sel_clave());

        pulsa(&v, Key::Tab);
        escribe(&v, "chin");
        pulsa(&v, Key::Return);
        assert_eq!(v.get_pais(), "China");
        pulsa(&v, Key::Tab);
        escribe(&v, "23/12/2026");
        pulsa(&v, Key::Tab);
        escribe(&v, "1000");
        pulsa(&v, Key::Tab);
        escribe(&v, "28.50");
        pulsa(&v, Key::Tab);
        abajo(&v, 1); // USD
        assert_eq!(v.get_moneda(), 1, "la lista de moneda no responde al teclado");
        pulsa(&v, Key::Tab);
        escribe(&v, "17.2450");
        pulsa(&v, Key::Tab);
        abajo(&v, 4); // FOB
        for importe in ["1500", "220", "80"] {
            pulsa(&v, Key::Tab);
            escribe(&v, importe);
            pulsa(&v, Key::Tab);
            abajo(&v, 1); // USD
        }

        assert_eq!(linea(&v, 2), "$522,523.50");
        assert_eq!(linea(&v, 3), "$182,883.23");
        assert_eq!(linea(&v, 4), "Falta");
        assert_eq!(linea(&v, 7), "$113,534.04");
        assert_eq!(v.get_total_titulo(), "Total parcial");
        assert_eq!(v.get_total_importe(), "$301,294.00");

        // Cero en cuota e IEPS completa el total.
        v.set_captura_cuota("0".into());
        v.set_captura_ieps("0".into());
        v.invoke_calcular();
        assert_eq!(v.get_total_titulo(), "Total");

        // Un importe escrito para otro valor en aduana se descarta; los ceros no.
        v.set_captura_igi("5".into());
        v.invoke_calcular();
        assert_eq!(linea(&v, 3), "$5.00");
        v.set_cantidad("2000".into());
        v.invoke_calcular();
        assert_eq!(v.get_captura_igi(), "");
        assert_eq!(v.get_captura_ieps(), "0");

        // Cambiar la fracción borra lo capturado y deja de calcular sobre la anterior.
        v.invoke_buscar("acero".into());
        assert_eq!(v.get_captura_ieps(), "");
        assert_eq!(v.get_sel_clave(), "");
        assert_eq!(v.get_total_titulo(), "Sin total");
    }

    /// Guarda capturas de la pantalla: TASARIA_CAPTURA=carpeta cargo test captura
    #[test]
    fn captura() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        use slint::platform::{Platform, WindowAdapter};
        use std::io::Write;

        let Ok(carpeta) = std::env::var("TASARIA_CAPTURA") else {
            return;
        };
        struct Memoria(Rc<MinimalSoftwareWindow>);
        impl Platform for Memoria {
            fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let ventana = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(Memoria(ventana.clone()))).unwrap();
        let v = Ventana::new().unwrap();
        conectar(&v, Catalogo::cargar());
        v.show().unwrap();

        let guarda = |nombre: &str, ancho: u32, alto: u32| {
            ventana.set_size(slint::PhysicalSize::new(ancho, alto));
            let mut pixeles = vec![slint::Rgb8Pixel::default(); (ancho * alto) as usize];
            // Dos pasadas: las posiciones de las listas flotantes dependen de la primera.
            for _ in 0..2 {
                slint::platform::update_timers_and_animations();
                ventana.request_redraw();
                ventana.draw_if_needed(|r| {
                    r.render(&mut pixeles, ancho as usize);
                });
            }
            let mut f = std::fs::File::create(format!("{carpeta}/{nombre}.ppm")).unwrap();
            writeln!(f, "P6 {ancho} {alto} 255").unwrap();
            for p in &pixeles {
                f.write_all(&[p.r, p.g, p.b]).unwrap();
            }
        };

        guarda("vacia", 1280, 800);

        escribe(&v, "chatarra");
        guarda("buscador", 1280, 800);
        pulsa(&v, Key::Escape);

        v.invoke_buscar("7304.19.01".into());
        v.invoke_usar(0);
        v.set_pais("China".into());
        v.invoke_buscar_pais("China".into());
        v.set_abierto_pais(false);
        v.set_fecha("23/12/2026".into());
        v.set_cantidad("1000".into());
        v.set_precio("28.50".into());
        v.set_moneda(1);
        v.set_tipo_cambio("17.2450".into());
        v.set_incoterm(4);
        v.set_flete("1500".into());
        v.set_moneda_flete(1);
        v.set_seguro("220".into());
        v.set_moneda_seguro(1);
        v.set_otros("80".into());
        v.set_moneda_otros(1);
        v.set_activo(5);
        v.invoke_calcular();
        guarda("llena", 1280, 800);
        guarda("angosta", 941, 1030);

        // Con Tab, el formulario baja solo hasta el campo enfocado.
        guarda("tab", 1280, 800);
        for _ in 0..11 {
            pulsa(&v, slint::platform::Key::Tab);
            guarda("tab", 1280, 800);
        }
    }
}
