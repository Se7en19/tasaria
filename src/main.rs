//! Tasaria: contribuciones de comercio exterior en México, en tu equipo.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod almacen;
mod app;
mod calculo;
#[cfg(test)]
mod captura;
mod catalogo;
mod cuenta;
mod exportar;
mod operacion;
mod pdf;
mod pedimento;

use almacen::Almacen;
use catalogo::Catalogo;
use std::path::PathBuf;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let casa = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    // TASARIA_DATOS cambia la carpeta de datos: sirve para probar sin tocar las operaciones reales.
    let datos = std::env::var_os("TASARIA_DATOS").map_or_else(
        || dirs::data_dir().unwrap_or_else(|| casa.clone()).join("tasaria"),
        PathBuf::from,
    );
    let ventana = Ventana::new()?;
    // Une la ventana con el icono de tasaria.desktop. Falla si aún no hay plataforma: va después de crearla.
    slint::set_xdg_app_id("tasaria")?;
    let almacen = Almacen::abrir(datos.join("operaciones.json"));
    // Con el archivo dañado no se sabe si ya la vio: no estorba.
    let bienvenida = almacen.1.is_none() && !almacen.0.datos.bienvenida;
    app::conectar(&ventana, Catalogo::cargar(), almacen, dirs::download_dir().unwrap_or(casa));
    let servidor = cuenta::Servidor::incluido();
    ventana.global::<Cuenta>().set_sitio(servidor.sitio.as_str().into());
    if servidor.disponible() {
        cuenta::conectar(&ventana, servidor, bienvenida);
    }
    ventana.run()
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use almacen::pruebas::Carpeta;
    use slint::platform::{Key, WindowEvent};
    use slint::{Model, SharedString};

    pub fn pulsa(v: &Ventana, texto: impl Into<SharedString>) {
        let text = texto.into();
        v.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        v.window().dispatch_event(WindowEvent::KeyReleased { text });
    }

    pub fn escribe(v: &Ventana, texto: &str) {
        for c in texto.chars() {
            pulsa(v, c);
        }
    }

    pub fn abajo(v: &Ventana, veces: usize) {
        for _ in 0..veces {
            pulsa(v, Key::DownArrow);
        }
    }

    pub fn control(v: &Ventana, tecla: char) {
        v.window().dispatch_event(WindowEvent::KeyPressed { text: Key::Control.into() });
        pulsa(v, tecla);
        v.window().dispatch_event(WindowEvent::KeyReleased { text: Key::Control.into() });
    }

    fn linea(v: &Ventana, i: usize) -> String {
        v.global::<Op>().get_lineas().row_data(i).unwrap().importe.into()
    }

    fn ventana(c: &Carpeta) -> Ventana {
        let v = Ventana::new().unwrap();
        app::conectar(&v, Catalogo::cargar(), Almacen::abrir(c.0.join("datos.json")), c.0.clone());
        v.show().unwrap();
        v
    }

    /// Captura el caso de regresión de CLAUDE.md sin tocar el ratón.
    pub fn captura_regresion(v: &Ventana, mut tras_cada_campo: impl FnMut()) {
        escribe(v, "7304.19.01");
        tras_cada_campo();
        pulsa(v, Key::Return);
        for (campo, flechas) in [
            ("chin\n", 0), ("23/12/2026", 0), ("1000", 0), ("28.50", 0), ("", 1), ("17.2450", 0), ("", 4),
            ("1500", 0), ("", 1), ("220", 0), ("", 1), ("80", 0), ("", 1),
        ] {
            pulsa(v, Key::Tab);
            escribe(v, campo);
            abajo(v, flechas);
            tras_cada_campo();
        }
    }

    /// Una operación completa: capturar, guardar, cerrar, abrir, duplicar, exportar y borrar.
    #[test]
    fn recorrido_con_teclado() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("recorrido");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        assert_eq!(v.global::<Nav>().get_pagina(), 0);
        control(&v, 'n');
        assert_eq!(v.global::<Nav>().get_pagina(), 2);
        assert_eq!(op.get_total_nota(), "Faltan la mercancía y el valor");

        captura_regresion(&v, || ());
        assert_eq!(op.get_pais(), "China");
        assert_eq!(linea(&v, 2), "$522,523.50");
        assert_eq!(linea(&v, 3), "$182,883.23");
        assert_eq!(linea(&v, 4), "Falta");
        assert_eq!(linea(&v, 7), "$113,533.88");
        assert_eq!((op.get_total_titulo(), op.get_total_importe()), ("Total parcial".into(), "$301,293.00".into()));

        // Cero en cuota e IEPS completa el total; un importe para otro valor en aduana se descarta.
        op.set_captura_cuota("0".into());
        op.set_captura_ieps("0".into());
        op.set_captura_igi("5".into());
        op.invoke_calcular();
        assert_eq!((op.get_total_titulo(), linea(&v, 3)), ("Total".into(), "$5.00".into()));
        op.set_cantidad("2000".into());
        op.invoke_calcular();
        assert_eq!((op.get_captura_igi(), op.get_captura_ieps()), ("".into(), "0".into()));
        op.set_cantidad("1000".into());
        op.set_captura_igi("9".into());
        op.invoke_calcular();
        op.set_captura_igi("7".into());
        op.invoke_calcular();
        control(&v, 's');
        assert_eq!((t.get_todas(), t.get_completas()), ("1".into(), "1".into()));
        assert_eq!(op.get_nombre(), "7304.19.01, China");
        let total = op.get_total_importe();

        // Otra sesión: lo guardado vuelve igual, con sus importes capturados.
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        let fila = t.get_operaciones().row_data(0).unwrap();
        assert_eq!((fila.total, fila.estado), (total.clone(), 0));
        t.invoke_abrir(fila.id);
        assert_eq!((op.get_total_importe(), op.get_captura_igi()), (total, "7".into()));
        assert!(!v.global::<Aviso>().get_es_error(), "{}", v.global::<Aviso>().get_texto());

        // Con cambios, "Nueva" pregunta. Cancelar conserva lo escrito.
        op.set_cantidad("3000".into());
        control(&v, 'n');
        let aviso = v.global::<Aviso>();
        assert!(aviso.get_abierto());
        pulsa(&v, Key::Return);
        assert!(!aviso.get_abierto());
        assert_eq!(op.get_cantidad(), "3000");
        control(&v, 'n');
        pulsa(&v, Key::Tab);
        pulsa(&v, Key::Return);
        assert_eq!((op.get_cantidad(), op.get_guardada()), ("".into(), false));

        t.invoke_duplicar(fila.id);
        assert_eq!(op.get_nombre(), "7304.19.01, China (copia)");
        op.invoke_guardar();
        assert_eq!(t.get_todas(), "2");

        // Filtros
        t.set_filtro_texto("COPIA china".into());
        t.invoke_filtrar();
        assert_eq!(t.get_operaciones().row_count(), 1);
        t.set_filtro_estado(2);
        t.invoke_filtrar();
        assert_eq!(t.get_operaciones().row_count(), 0);

        op.invoke_exportar();
        t.invoke_exportar_csv();
        let archivos: Vec<String> =
            std::fs::read_dir(&c.0).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        assert!(archivos.iter().any(|a| a.ends_with(".html")) && archivos.iter().any(|a| a.ends_with(".csv")), "{archivos:?}");

        // El país se guarda con el nombre del catálogo, sin importar cómo se escriba.
        op.invoke_nueva();
        if aviso.get_abierto() {
            aviso.invoke_confirmar();
        }
        op.set_pais("japon".into());
        op.invoke_buscar_pais("japon".into());
        op.invoke_guardar();
        assert_eq!(t.get_recientes().row_data(0).unwrap().origen, "Japón");
        assert_eq!(t.get_paises_filtro().row_count(), 3);
        t.invoke_borrar(t.get_recientes().row_data(0).unwrap().id);
        aviso.invoke_confirmar();
        assert_eq!(t.get_todas(), "2");

        t.invoke_borrar(fila.id);
        aviso.invoke_confirmar();
        assert_eq!(t.get_todas(), "1");
    }

    /// El bien gravado se guarda, vuelve al abrir y se quita al cambiar de fracción.
    #[test]
    fn ieps_se_elige_y_se_guarda() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("ieps");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        control(&v, 'n');
        captura_regresion(&v, || ());
        let cigarros = op.get_bienes().iter().position(|b| b == "Cigarros").unwrap() as i32;
        op.set_captura_cuota("0".into());
        op.set_bien(cigarros);
        op.invoke_calcular();
        assert_eq!((linea(&v, 5), op.get_unidad_ieps()), ("Falta".into(), "cigarros".into()));
        op.set_cantidad_ieps("1000".into());
        op.invoke_calcular();
        // 200 % × 709,586.725 + 1,000 × 0.8516
        assert_eq!((linea(&v, 5), op.get_total_titulo()), ("$1,420,025.05".into(), "Total".into()));
        op.invoke_guardar();
        let id = t.get_operaciones().row_data(0).unwrap().id;

        let v = ventana(&c);
        let op = v.global::<Op>();
        v.global::<Tablero>().invoke_abrir(id);
        assert_eq!((op.get_bien(), linea(&v, 5)), (cigarros, "$1,420,025.05".into()));
        op.invoke_buscar("7204.21.01".into());
        op.invoke_usar(0);
        assert_eq!((op.get_bien(), op.get_cantidad_ieps(), linea(&v, 5)), (0, "".into(), "Falta".into()));
    }

    /// Todos los campos del pedimento con datos de ejemplo. Las listas toman su primera opción.
    pub fn llena_pedimento(op: &Op) {
        for (g, (_, campos)) in pedimento::GRUPOS.iter().enumerate() {
            for (i, c) in campos.iter().enumerate() {
                let texto = match (c.clave, c.tipo) {
                    ("umc_cantidad", _) => "1000",
                    ("rfc", _) => "eje010203ab1",
                    ("curp", _) => "AAAA010203HDFBBB01",
                    (_, pedimento::Tipo::Fecha) => "21/12/2026",
                    (_, pedimento::Tipo::Numero) => "12,500",
                    _ => "Dato de ejemplo",
                };
                op.invoke_editar_pedimento(g as i32, i as i32, texto.into(), 1);
            }
        }
    }

    /// Ajustes se abre sobre la página y se cierra con Esc o con un clic afuera, no con uno adentro.
    #[test]
    fn ajustes_en_ventana() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("ajustes");
        let v = ventana(&c);
        v.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
        let nav = v.global::<Nav>();
        let clic = |x: f32, y: f32| {
            let position = slint::LogicalPosition::new(x, y);
            let button = slint::platform::PointerEventButton::Left;
            v.window().dispatch_event(WindowEvent::PointerPressed { position, button });
            v.window().dispatch_event(WindowEvent::PointerReleased { position, button });
        };
        nav.invoke_ir(1);
        nav.invoke_ir(8);
        assert!(nav.get_ajustes() && nav.get_pagina() == 1);
        clic(640.0, 600.0);
        clic(640.0, 166.0);
        assert!(nav.get_ajustes());
        clic(1200.0, 700.0);
        assert!(!nav.get_ajustes() && nav.get_pagina() == 1);
        // Tab da vueltas dentro de la ventana: Enter nunca cambia la página de atrás.
        nav.invoke_ir(8);
        for _ in 0..12 {
            pulsa(&v, Key::Tab);
        }
        assert!(nav.get_ajustes());
        pulsa(&v, Key::Escape);
        assert!(!nav.get_ajustes() && nav.get_pagina() == 1);
    }

    /// Se captura con teclado, se guarda, vuelve al abrir y genera sus cuatro archivos sin inventar datos.
    #[test]
    fn pedimento_en_cuatro_archivos() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("pedimento");
        let v = ventana(&c);
        let op = v.global::<Op>();
        control(&v, 'n');
        op.invoke_exportar_pedimento();
        assert!(v.global::<Aviso>().get_es_error());
        captura_regresion(&v, || ());
        op.set_nombre("../Tubería".into());

        // Lo escrito con teclado llega al campo y conserva el foco.
        op.set_ver_pedimento(true);
        let importador = || op.get_pedimento().row_data(0).unwrap().campos.row_data(0).unwrap().valor;
        for _ in 0..40 {
            pulsa(&v, Key::Tab);
            escribe(&v, "A");
            if importador() == "A" {
                break;
            }
        }
        escribe(&v, "cero");
        assert_eq!(importador(), "Acero");
        // El nombre va antes, en la cabecera: también recibió una letra.
        op.set_nombre("../Tubería".into());

        op.invoke_exportar_pedimento();
        let carpeta = c.0.join("Pedimento ..-Tubería");
        let leer = |n: &str| std::fs::read(carpeta.join(n)).unwrap_or_else(|e| panic!("{n}: {e}"));
        let csv = String::from_utf8(leer("4 Datos del pedimento.csv")).unwrap();
        for esperado in [
            "PEDIMENTO,VALOR ADUANA,\"522,523.50\",Con dato",
            "PEDIMENTO,VALOR DOLARES,\"30,300.00\",Con dato",
            "PEDIMENTO,NUM. PEDIMENTO,,Lo pone el agente o la aduana",
            "PEDIMENTO,PESO BRUTO,,Falta",
            "DATOS DEL IMPORTADOR/EXPORTADOR,FLETES,\"25,867.50\",Con dato",
            "PARTIDAS,FRACCION,73041901,Con dato",
            "PARTIDAS,P. O/D,CHN,Con dato",
            "PARTIDAS,PRECIO UNIT.,491.4825,Con dato",
            "PARTIDAS,IMPORTE,,Falta",
            "CUADRO DE LIQUIDACION,TOTAL,\"301,293.00\",Revisar",
        ] {
            assert!(csv.contains(esperado), "falta {esperado}\n{csv}");
        }
        for n in ["1 Pedimento borrador.pdf", "2 Valor en aduana.pdf", "3 Revisión y documentos.pdf"] {
            let pdf = String::from_utf8(leer(n)).unwrap();
            assert!(pdf.starts_with("%PDF-1.4") && pdf.contains("BORRADOR SIN VALIDEZ"), "{n}");
            assert!(pdf.contains("Tasaria no se hace responsable"), "{n}");
        }

        // Completo: sin pendientes, y vuelve igual al abrirlo.
        llena_pedimento(&op);
        op.set_captura_cuota("0".into());
        op.set_captura_ieps("0".into());
        op.invoke_calcular();
        op.invoke_exportar_pedimento();
        let aviso = v.global::<Aviso>().get_texto();
        assert!(aviso.contains("(2)") && aviso.ends_with("Revisa cada dato antes de usarlos."), "{aviso}");
        let csv = std::fs::read_to_string(c.0.join("Pedimento ..-Tubería (2)/4 Datos del pedimento.csv")).unwrap();
        assert!(!csv.contains(",Falta\r") && !csv.contains(",Revisar\r"), "{csv}");
        assert!(csv.contains("CLAVE EN EL RFC,EJE010203AB1,Con dato"));
        op.invoke_guardar();
        let id = v.global::<Tablero>().get_operaciones().row_data(0).unwrap().id;
        let v = ventana(&c);
        v.global::<Tablero>().invoke_abrir(id);
        let grupo = v.global::<Op>().get_pedimento().row_data(0).unwrap().campos;
        assert_eq!(grupo.row_data(1).unwrap().valor, "eje010203ab1");
        assert_eq!(grupo.row_data(10).unwrap().indice, 1);

        // Una operación nueva empieza vacía, y un dato mal escrito se dice en su campo.
        control(&v, 'n');
        let op = v.global::<Op>();
        assert_eq!(op.get_pedimento().row_data(0).unwrap().campos.row_data(1).unwrap().valor, "");
        op.invoke_editar_pedimento(0, 1, "ABC".into(), 0);
        assert!(!op.get_pedimento().row_data(0).unwrap().campos.row_data(1).unwrap().error.is_empty());

        // Con el pedimento a la vista, el formulario del cálculo está oculto y no recibe teclas.
        op.set_ver_pedimento(true);
        for _ in 0..120 {
            pulsa(&v, Key::Tab);
            escribe(&v, "9");
        }
        assert_eq!((op.get_cantidad(), op.get_precio()), Default::default());
    }

    /// La pantalla de acceso no deja pasar el teclado a la operación, y se puede usar la app sin cuenta.
    #[test]
    fn acceso_con_teclado() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("acceso");
        let v = ventana(&c);
        let cuenta = v.global::<Cuenta>();
        cuenta.set_abierta(true);
        let envios = std::rc::Rc::new(std::cell::Cell::new(0));
        let n = envios.clone();
        cuenta.on_enviar(move || n.set(n.get() + 1));
        escribe(&v, "ana@prueba.mx");
        pulsa(&v, Key::Tab);
        escribe(&v, "una clave");
        assert_eq!((cuenta.get_correo(), cuenta.get_contrasena()), ("ana@prueba.mx".into(), "una clave".into()));
        pulsa(&v, Key::Return);
        assert_eq!(envios.get(), 1);
        control(&v, 'n');
        assert_eq!(v.global::<Nav>().get_pagina(), 0);
        // Una vuelta completa con Tab no toca lo que está debajo.
        for _ in 0..12 {
            pulsa(&v, Key::Tab);
            assert_eq!(v.global::<Nav>().get_pagina(), 0);
        }
        pulsa(&v, Key::Escape);
        assert!(!cuenta.get_abierta());
        control(&v, 'n');
        assert_eq!(v.global::<Nav>().get_pagina(), 2);
        let (a, _) = Almacen::abrir(c.0.join("datos.json"));
        assert!(a.datos.bienvenida);
    }

    #[test]
    fn cifras_enormes_no_impiden_abrir() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("enormes");
        let (mut a, _) = Almacen::abrir(c.0.join("datos.json"));
        for _ in 0..2 {
            let mut o = almacen::Operacion { total: Some(rust_decimal::Decimal::MAX), completa: true, ..Default::default() };
            o.renglones = [Some(rust_decimal::Decimal::MAX); 9];
            a.guardar(o, None).unwrap();
        }
        assert_eq!(ventana(&c).global::<Tablero>().get_completas(), "2");
    }

    #[test]
    fn favoritas_tarifa_y_cuotas() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("favoritas");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        control(&v, 'k');
        escribe(&v, "7204.21.01");
        assert_eq!(t.get_detalle().fraccion, "7204.21.01");
        t.invoke_marcar("7204.21.01".into(), "00".into());
        assert!(t.get_detalle().favorita);
        assert_eq!(t.get_favoritas().row_count(), 1);
        pulsa(&v, Key::Return);
        assert_eq!((v.global::<Nav>().get_pagina(), op.get_favorita()), (2, true));
        assert!(op.get_sel_clave().starts_with("7204.21.01"));
        op.invoke_marcar_favorita();
        assert_eq!(t.get_favoritas().row_count(), 0);

        let todas = t.get_cuotas().row_count();
        t.set_filtro_cuotas(3);
        t.invoke_buscar_cuotas();
        let sin_detalle = t.get_cuotas().row_count();
        assert!(sin_detalle > 0 && sin_detalle < todas);
        t.set_filtro_cuotas(0);
        t.set_consulta_cuotas("china".into());
        t.invoke_buscar_cuotas();
        assert!((1..todas).contains(&t.get_cuotas().row_count()));

        // Cambiar la fracción borra lo capturado y deja de calcular sobre la anterior.
        op.set_captura_ieps("3".into());
        op.invoke_buscar("acero".into());
        assert_eq!((op.get_captura_ieps(), op.get_sel_clave()), ("".into(), "".into()));
        assert_eq!(op.get_total_titulo(), "Sin total");
    }
}
