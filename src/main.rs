//! Tasaria: contribuciones de comercio exterior en México, en tu equipo.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod almacen;
mod app;
mod boveda;
mod calculo;
#[cfg(test)]
mod captura;
mod catalogo;
mod diferencias;
mod exportar;
mod factura;
mod m3;
#[cfg(test)]
mod medidas;
mod operacion;
mod pdf;
mod pedimento;
mod seguridad;
mod unidades;
mod version;

use almacen::Almacen;
use catalogo::Catalogo;
use std::{path::PathBuf, rc::Rc};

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
    let almacen = Almacen::abrir(datos.join("operaciones.json"), Rc::new(boveda::Sistema));
    app::conectar(&ventana, Catalogo::cargar(), almacen, dirs::download_dir().unwrap_or(casa));
    ventana.run()
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use almacen::pruebas::{Carpeta, Memoria, abrir};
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

    /// Las filas de las diferencias de un concepto: antes, después y qué pasó.
    fn lineas(v: &Ventana, concepto: &str) -> Vec<(String, String, String)> {
        let lineas = v.global::<Tablero>().get_dif_lineas();
        lineas.iter().filter(|l| l.concepto == concepto).map(|l| (l.antes.into(), l.despues.into(), l.nota.into())).collect()
    }

    fn fila(antes: &str, despues: &str, nota: &str) -> Vec<(String, String, String)> {
        vec![(antes.into(), despues.into(), nota.into())]
    }

    fn linea(v: &Ventana, i: usize) -> String {
        v.global::<Op>().get_lineas().row_data(i).unwrap().importe.into()
    }

    fn ventana(c: &Carpeta) -> Ventana {
        let v = Ventana::new().unwrap();
        app::conectar(&v, Catalogo::cargar(), abrir(c.0.join("datos.json")), c.0.clone());
        v.show().unwrap();
        // El tour tiene su propia prueba.
        v.global::<Tour>().invoke_salir(false);
        v
    }

    /// Captura el caso de regresión de CLAUDE.md sin tocar el ratón.
    pub fn captura_regresion(v: &Ventana, mut tras_cada_campo: impl FnMut()) {
        escribe(v, "7304.19.01");
        tras_cada_campo();
        pulsa(v, Key::Return);
        for (campo, flechas) in [
            ("chin\n", 0), ("23/12/2026", 0), ("1000", 0), ("", 0), ("28.50", 0), ("", 1), ("17.2450", 0), ("", 4),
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

        // Con cambios, "Nueva" no pregunta: primero se guardan.
        op.set_cantidad("3000".into());
        op.invoke_calcular();
        control(&v, 'n');
        let aviso = v.global::<Aviso>();
        assert!(!aviso.get_abierto());
        assert_eq!((op.get_cantidad(), op.get_guardada()), ("".into(), false));
        t.invoke_abrir(fila.id);
        assert_eq!(op.get_cantidad(), "3000");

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
        assert!(aviso.get_con_ruta(), "lo exportado se puede abrir");
        t.invoke_exportar_csv();
        let archivos: Vec<String> =
            std::fs::read_dir(&c.0).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        assert!(archivos.iter().any(|a| a.ends_with(".html")) && archivos.iter().any(|a| a.ends_with(".csv")), "{archivos:?}");
        control(&v, 's');
        assert!(!aviso.get_con_ruta(), "otro aviso no hereda el botón");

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

    /// La cantidad y el precio van en la unidad de la factura. La app solo convierte lo exacto.
    #[test]
    fn unidad_de_la_factura() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("unidad");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        control(&v, 'n');
        let unidad = |op: &Op| op.get_unidades().row_data(op.get_unidad_factura() as usize).unwrap().to_string();
        let elegir = |op: &Op, nombre: &str| {
            op.set_unidad_factura(op.get_unidades().iter().position(|u| u == nombre).unwrap() as i32);
            op.invoke_calcular();
        };
        // Los puros van por pieza; el chocolate y los cigarrillos, por kilo.
        for (fraccion, espera) in [("2402.10.01", "Pieza"), ("1806.31.01", "Kilo"), ("2402.20.01", "Kilo")] {
            op.invoke_buscar(fraccion.into());
            op.invoke_usar(0);
            assert_eq!(unidad(&op), espera, "{fraccion}");
        }
        assert_eq!(op.get_etiqueta_precio(), "Precio por kilo");
        op.set_cantidad("5000".into());
        op.set_precio("0.10".into());
        op.set_moneda(1);
        op.set_tipo_cambio("20".into());
        elegir(&op, "Gramo");
        assert_eq!((op.get_nota_cantidad(), op.get_unidad_tarifa()), ("5 kilos para la tarifa.".into(), "".into()));
        elegir(&op, "Pieza");
        assert_eq!((op.get_nota_cantidad(), op.get_unidad_tarifa()), ("".into(), "kilos".into()));
        assert_eq!((op.get_etiqueta_precio(), linea(&v, 0)), ("Precio por pieza".into(), "$10,000.00".into()));
        assert_eq!(op.get_lineas().row_data(0).unwrap().detalle, "5,000 piezas × 0.10 USD × 20 MXN/USD");

        // Sin la cantidad en kilos se dice que falta; con ella, cada una va con su unidad.
        let csv = |n: &str| std::fs::read_to_string(c.0.join(n).join("4 Datos del pedimento.csv")).unwrap();
        op.set_nombre("sin".into());
        op.invoke_exportar_pedimento();
        assert!(csv("Pedimento sin").contains("CANTIDAD UMT,,Falta"));
        op.set_cantidad_tarifa("4.5".into());
        op.invoke_calcular();
        op.set_nombre("con".into());
        op.invoke_exportar_pedimento();
        let texto = csv("Pedimento con");
        for esperado in ["UMC,6,", "CANTIDAD UMC,\"5,000\",", "UMT,1,", "CANTIDAD UMT,4.5,", "PRECIO UNIT.,2.00,"] {
            assert!(texto.contains(&format!("PARTIDAS,{esperado}")), "falta {esperado}\n{texto}");
        }
        op.invoke_guardar();
        let id = t.get_operaciones().row_data(0).unwrap().id;
        let v = ventana(&c);
        let op = v.global::<Op>();
        v.global::<Tablero>().invoke_abrir(id);
        assert_eq!((unidad(&op), op.get_cantidad_tarifa(), linea(&v, 0)), ("Pieza".into(), "4.5".into(), "$10,000.00".into()));
        // Abrir no cuenta como cambio.
        control(&v, 'n');
        assert!(!v.global::<Aviso>().get_abierto());
        assert_eq!(unidad(&op), "Unidad");
    }

    /// Desde el catálogo, el Incoterm y la aduana llegan a la operación en curso.
    #[test]
    fn referencias_se_usan() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("referencias");
        let v = ventana(&c);
        let (op, t, nav) = (v.global::<Op>(), v.global::<Tablero>(), v.global::<Nav>());
        nav.invoke_ir(5);
        let cif = t.get_incoterms().iter().position(|i| i.codigo == "CIF").unwrap() as i32;
        assert_eq!(t.get_incoterms().row_data(cif as usize).unwrap().nombre, "Costo, Seguro y Flete");
        t.invoke_usar_incoterm(cif);
        assert_eq!((nav.get_pagina(), op.get_incoterms().row_data(op.get_incoterm() as usize).unwrap()), (2, "CIF".into()));
        t.invoke_buscar_aduanas("chihuahua juarez".into());
        let a = t.get_aduanas().iter().find(|a| a.clave == "070").unwrap();
        assert_eq!((a.nombre, a.municipio, a.estado), ("Ciudad Juárez".into(), "Juárez".into(), "Chihuahua".into()));
        t.invoke_usar_aduana("070".into(), true);
        assert!(op.get_ver_pedimento());
        let campos: Vec<_> = op.get_pedimento().iter().flat_map(|g| g.campos.iter().collect::<Vec<_>>()).collect();
        let de = |nombre: &str| campos.iter().find(|c| c.etiqueta == nombre).unwrap().indice;
        assert!(de("Aduana de entrada") > 0 && de("Aduana de despacho") == 0);
    }

    /// Todos los campos del pedimento con datos de ejemplo. Las listas toman su primera opción.
    pub fn llena_pedimento(op: &Op) {
        for (g, (_, campos)) in pedimento::GRUPOS.iter().enumerate() {
            for (i, c) in campos.iter().enumerate() {
                let texto = match (c.clave, c.tipo) {
                    ("contenedor", _) => "MSCU1234567 1",
                    ("num_pedimento", _) => "6000123",
                    (_, pedimento::Tipo::Cifras(n)) => &"01234"[..n],
                    (_, pedimento::Tipo::Rfc) => "eje010203ab1",
                    (_, pedimento::Tipo::Curp) => "AAAA010203HDFBBB01",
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

    /// Se captura con teclado, se guarda, vuelve al abrir y genera sus cinco archivos sin inventar datos.
    #[test]
    fn pedimento_en_cinco_archivos() {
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

        // Con datos a medias, el M3 deja vacío lo que falta y nunca pone un importe parcial.
        let m3 = String::from_utf8(leer("5 Borrador M3.txt")).unwrap();
        assert!(m3.starts_with("500|1||||\n") && m3.contains("\n551||73041901|1|01||"), "{m3}");
        assert!(!m3.contains("113533") && !m3.contains("113534"), "el IVA es parcial\n{m3}");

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

        // El M3 completo: cada registro con los campos del manual y los importes del caso de regresión.
        let m3 = String::from_utf8(std::fs::read(c.0.join("Pedimento ..-Tubería (2)/5 Borrador M3.txt")).unwrap()).unwrap();
        let registros: Vec<Vec<&str>> = m3.lines().map(|l| l.split('|').collect()).collect();
        for r in &registros {
            let campos = match r[0] {
                "500" => 6, "501" => 35, "502" => 9, "503" | "504" | "506" | "511" => 4, "505" => 17,
                "509" | "510" | "800" | "801" => 5, "551" => 26, "556" | "557" => 7,
                otro => panic!("registro {otro}"),
            };
            assert_eq!(r.len(), campos, "{r:?}");
        }
        let claves: Vec<&str> = registros.iter().map(|r| r[0]).collect();
        assert_eq!(
            claves,
            ["500", "501", "502", "503", "504", "505", "506", "506", "509", "510", "511", "551", "556", "556", "557", "557", "800", "801"]
        );
        for esperado in [
            "500|1|0123|6000123|010|\n",
            "|17.24500|25868|3794||1380||12500.000|",
            "506|6000123|1|21122026\n",
            "509|6000123|1|8.0000000000|7\n510|6000123|1|0|4180\n",
            "|491.48250|522524|491483|28500.00|1000.000|1|1000.00000|1||0|1||",
            "556|6000123|73041901|1|6|35.0000000000|1\n",
            "557|6000123|73041901|1|6|0|182883\n",
            "557|6000123|73041901|1|3|0|113534\n",
            "800|6000123|1||\n801||1|17|\n",
        ] {
            assert!(m3.contains(esperado), "falta {esperado}\n{m3}");
        }
        op.invoke_guardar();
        let id = v.global::<Tablero>().get_operaciones().row_data(0).unwrap().id;
        let v = ventana(&c);
        v.global::<Tablero>().invoke_abrir(id);
        let grupo = v.global::<Op>().get_pedimento().row_data(0).unwrap().campos;
        assert_eq!(grupo.row_data(1).unwrap().valor, "eje010203ab1");
        assert_eq!(grupo.iter().find(|c| c.etiqueta.starts_with("Vinculación")).unwrap().indice, 1);

        // Una operación nueva no hereda los datos de la abierta.
        control(&v, 'n');
        let op = v.global::<Op>();
        assert_eq!(op.get_pedimento().row_data(0).unwrap().campos.row_data(1).unwrap().valor, "");
    }

    /// Un dato mal escrito se dice en su campo, y con el pedimento a la vista el cálculo no recibe teclas.
    #[test]
    fn pedimento_vacio_con_teclado() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("pedimento-teclado");
        let v = ventana(&c);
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

    /// El trato cambia IGI y DTA, se guarda, vuelve al abrir y se quita al cambiar de país.
    #[test]
    fn trato_preferencial() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("trato");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        control(&v, 'n');
        captura_regresion(&v, || ());
        assert_eq!(op.get_tratados().row_count(), 0, "China no tiene acuerdo");
        let pais = |op: &Op, nombre: &str| {
            op.set_pais(nombre.into());
            op.invoke_buscar_pais(nombre.into());
            op.invoke_usar_pais(0);
        };
        pais(&op, "Canadá");
        assert_eq!(op.get_tratados().iter().collect::<Vec<_>>(), ["Tasa general", "T-MEC", "TIPAT"]);
        // Nunca se aplica solo.
        assert_eq!((op.get_tratado(), linea(&v, 3)), (0, "$182,883.23".into()));
        op.set_tratado(1);
        op.invoke_calcular();
        assert_eq!((linea(&v, 3), linea(&v, 6)), ("$0.00".into(), "$0.00".into()));
        op.invoke_guardar();
        op.set_ver_pedimento(true);
        op.invoke_exportar_pedimento();
        let carpeta = std::fs::read_dir(&c.0).unwrap().map(|f| f.unwrap().path()).find(|p| p.is_dir()).unwrap();
        let csv = std::fs::read_to_string(carpeta.join("4 Datos del pedimento.csv")).unwrap();
        assert!(!csv.contains("CUADRO DE LIQUIDACION,DTA"), "exento: no se declara\n{csv}");
        let id = t.get_operaciones().row_data(0).unwrap().id;

        let v = ventana(&c);
        let op = v.global::<Op>();
        v.global::<Tablero>().invoke_abrir(id);
        assert_eq!((op.get_tratado(), linea(&v, 3)), (1, "$0.00".into()));
        op.set_tratado(2);
        op.invoke_calcular();
        assert_eq!(linea(&v, 6), "$462.00");
        pais(&op, "China");
        assert_eq!((op.get_tratado(), op.get_tratados().row_count(), linea(&v, 3)), (0, 0, "$182,883.23".into()));
    }

    /// Los valores iniciales llenan cada operación nueva, y dejarla así no cuenta como cambio.
    #[test]
    fn valores_iniciales_e_importador() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("iniciales");
        let v = ventana(&c);
        let t = v.global::<Tablero>();
        t.set_moneda_inicial(1);
        t.set_pais_inicial(t.get_paises().iter().position(|p| p == "Japón").unwrap() as i32);
        t.set_pagina_inicial(2);
        t.invoke_elegir_iniciales();
        t.invoke_editar_importador(1, "EJE010203AB1".into(), 0);
        t.invoke_editar_importador(9, "".into(), 1);
        t.invoke_elegir_letra(1);
        t.invoke_elegir_paleta(3);

        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        assert_eq!((v.global::<Nav>().get_pagina(), t.get_pagina_inicial(), t.get_moneda_inicial()), (2, 2, 1));
        assert_eq!((v.global::<Tema>().get_talla(), v.global::<Tema>().get_paleta()), (1, 3));
        assert_eq!((op.get_moneda(), op.get_pais()), (1, "Japón".into()));
        assert_eq!(op.get_tratados().row_count(), 2);
        let datos: Vec<String> =
            op.get_pedimento().iter().flat_map(|g| g.campos.iter().map(|c| c.valor.to_string()).collect::<Vec<_>>()).collect();
        assert!(datos.contains(&"EJE010203AB1".to_string()));
        control(&v, 'n');
        assert!(!v.global::<Aviso>().get_abierto());
        op.set_cantidad("5".into());
        control(&v, 'n');
        assert!(!v.global::<Aviso>().get_abierto(), "lo escrito se guarda, no se pregunta");
        assert_eq!((t.get_todas(), op.get_cantidad()), ("1".into(), "".into()));
    }

    /// Respaldar, borrar todo desde Ajustes con el teclado, restaurar y comparar.
    #[test]
    fn archivos_y_comparacion() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("archivos");
        let v = Ventana::new().unwrap();
        let app = app::conectar(&v, Catalogo::cargar(), abrir(c.0.join("datos.json")), c.0.clone());
        v.show().unwrap();
        v.global::<Tour>().invoke_salir(false);
        let (op, t, aviso) = (v.global::<Op>(), v.global::<Tablero>(), v.global::<Aviso>());
        control(&v, 'n');
        captura_regresion(&v, || ());
        op.invoke_guardar();
        let id = t.get_operaciones().row_data(0).unwrap().id;
        // Cuota e IEPS faltan: el desglose no los suma como cero.
        let valores: Vec<_> = t.get_desglose().iter().map(|b| b.valor).collect();
        assert!(valores.contains(&"Falta".into()) && !valores.contains(&"$0.00".into()), "{valores:?}");
        t.invoke_comparar();
        assert!(!t.get_comparando(), "una sola no se compara");

        t.invoke_duplicar(id);
        op.set_cantidad("2000".into());
        op.invoke_calcular();
        op.set_captura_cuota("10".into());
        op.invoke_calcular();
        op.invoke_guardar();
        let copia = t.get_operaciones().iter().find(|o| o.id != id).unwrap().id;
        t.invoke_marcar_comparar(id);
        t.invoke_marcar_comparar(copia);
        v.global::<Nav>().invoke_ir(1);
        t.invoke_comparar();
        assert!(t.get_ver_dif() && !t.get_comparando(), "dos se ven como diferencias");
        // La marcada primero no importa: la anterior es la que se creó primero.
        assert_eq!(lineas(&v, "Cantidad"), fila("1,000 kilos", "2,000 kilos", "Sube 1,000 kilos"));
        assert_eq!(lineas(&v, "Cuota compensatoria"), fila("Falta", "$10.00", "Se agregó"));
        assert!(lineas(&v, "PRV y CNT").is_empty(), "lo que no cambió no se ve");
        assert!(lineas(&v, "Total")[0].2.starts_with("Sube $"));
        assert!(t.get_dif_total().starts_with("El total sube $"), "{}", t.get_dif_total());
        assert_eq!(t.get_dif_signo(), 1);
        assert!(t.get_dif_total().contains("de $301,293.00 a $"), "{}", t.get_dif_total());
        let secciones: Vec<String> = t.get_dif_lineas().iter().filter(|l| !l.seccion.is_empty()).map(|l| l.seccion.into()).collect();
        assert_eq!(secciones, ["Datos capturados", "Importes calculados"]);
        t.set_dif_todo(true);
        t.invoke_dif_filtrar();
        assert_eq!(lineas(&v, "PRV y CNT"), fila("$696.00", "$696.00", "Igual"));
        pulsa(&v, Key::Escape);
        assert!(!t.get_ver_dif());

        // Con tres, la tabla por columnas.
        t.invoke_duplicar(id);
        op.invoke_guardar();
        let tercera = t.get_operaciones().iter().map(|o| o.id).max().unwrap();
        t.invoke_marcar_comparar(tercera);
        v.global::<Nav>().invoke_ir(1);
        t.invoke_comparar();
        assert!(t.get_comparando() && !t.get_ver_dif());
        let total = t.get_comparacion().iter().find(|f| f.concepto == "Total").unwrap();
        assert!(total.valores.iter().any(|v| v.diferencia.starts_with('+')));
        pulsa(&v, Key::Escape);
        assert!(!t.get_comparando());
        t.invoke_borrar(tercera);
        aviso.invoke_confirmar();
        // La borrada seguía en pantalla: abrir otra no la vuelve a guardar.
        t.invoke_abrir(copia);
        assert_eq!(t.get_todas(), "2");

        t.invoke_respaldar();
        assert!(!aviso.get_es_error(), "{}", aviso.get_texto());
        let respaldo = c.0.join("Respaldo de Tasaria.json");
        // El diálogo se abre sobre Ajustes: cancelar no borra ni cierra la ventana.
        v.global::<Nav>().invoke_ir(8);
        t.invoke_borrar_todo();
        assert!(aviso.get_abierto());
        pulsa(&v, Key::Escape);
        assert!(!aviso.get_abierto() && v.global::<Nav>().get_ajustes());
        assert_eq!(t.get_todas(), "2");
        t.invoke_borrar_todo();
        pulsa(&v, Key::Tab);
        pulsa(&v, Key::Return);
        assert_eq!((t.get_todas(), t.get_marcadas(), op.get_guardada()), ("0".into(), 0, false));
        assert_eq!(op.get_cantidad(), "2000", "lo que está en pantalla no se pierde");
        assert!(v.global::<Nav>().get_ajustes());
        pulsa(&v, Key::Escape);
        assert!(!v.global::<Nav>().get_ajustes(), "el teclado vuelve a Ajustes al cerrar el diálogo");

        // Un archivo ajeno se rechaza; cancelar no cambia nada; confirmar trae todo de vuelta.
        std::fs::write(c.0.join("otro.json"), "{}").unwrap();
        app.pedir_restaurar(&v, &c.0.join("otro.json"));
        assert!(aviso.get_es_error() && !aviso.get_abierto());
        app.pedir_restaurar(&v, &respaldo);
        aviso.invoke_cancelar();
        assert_eq!(t.get_todas(), "0");
        app.pedir_restaurar(&v, &respaldo);
        aviso.invoke_confirmar();
        assert_eq!(t.get_todas(), "2");
        assert!(c.0.join("Antes de restaurar.json").exists());
    }

    #[test]
    fn bitacora_y_simulacion() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("bitacora-ui");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        control(&v, 'n');
        captura_regresion(&v, || ());
        control(&v, 's');
        assert_eq!(op.get_cambios(), 0);
        let cambiar = |cantidad: &str| {
            op.set_cantidad(cantidad.into());
            op.invoke_calcular();
        };

        // Guardar otra cosa deja la versión anterior en la bitácora.
        cambiar("900");
        control(&v, 's');
        cambiar("800");
        control(&v, 's');
        assert_eq!((op.get_cambios(), t.get_operaciones().row_count()), (2, 1));
        op.invoke_ver_cambios();
        assert!(t.get_ver_dif());
        assert_eq!((t.get_dif_paso(), t.get_dif_pasos()), (2, 2));
        assert_eq!(lineas(&v, "Cantidad"), fila("900 kilos", "800 kilos", "Baja 100 kilos"));
        pulsa(&v, Key::LeftArrow);
        assert_eq!((t.get_dif_paso(), lineas(&v, "Cantidad")[0].0.as_str()), (1, "1,000 kilos"));
        pulsa(&v, Key::LeftArrow);
        assert_eq!(t.get_dif_paso(), 1);
        pulsa(&v, Key::Escape);
        assert!(!t.get_ver_dif());

        // Simular no toca lo guardado, ni deja exportar.
        let total = op.get_total_importe();
        op.invoke_simular();
        cambiar("2000");
        assert!(op.get_simulando() && op.get_sim_resumen().starts_with("El total sube"), "{}", op.get_sim_resumen());
        op.invoke_exportar();
        assert!(v.global::<Aviso>().get_es_error());
        op.invoke_ver_simulacion();
        assert_eq!(lineas(&v, "Cantidad")[0].1, "2,000 kilos");
        assert_eq!(t.get_dif_pasos(), 0);
        pulsa(&v, Key::Escape);
        op.invoke_salir_simulacion();
        assert_eq!((op.get_cantidad(), op.get_total_importe(), op.get_guardada()), ("800".into(), total.clone(), true));
        assert!(!op.get_simulando() && !v.global::<Aviso>().get_abierto());
        control(&v, 'n');
        assert!(!v.global::<Aviso>().get_abierto(), "salir deja la operación sin cambios");
        t.invoke_abrir(1);

        // Guardar durante la simulación crea otra; la base sigue igual.
        op.invoke_simular();
        cambiar("2000");
        control(&v, 's');
        assert_eq!((t.get_operaciones().row_count(), op.get_simulando()), (2, false));
        assert!(op.get_nombre().ends_with(" (simulación)"));
        let original = t.get_operaciones().iter().find(|o| o.id == 1).unwrap();
        assert_eq!((original.total, original.cambios), (total, 2));
        // Abrir otra operación termina la simulación.
        op.invoke_simular();
        t.invoke_abrir(1);
        assert!(!op.get_simulando());
    }

    #[test]
    fn se_guarda_sola() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("autoguardado");
        let v = ventana(&c);
        let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
        // Lo que tarda en guardarse: una vuelta para verlo y otra sin cambios.
        let esperar = || (0..2).for_each(|_| i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(700)));
        let cambiar = |cantidad: &str| {
            op.set_cantidad(cantidad.into());
            op.invoke_calcular();
        };

        // Sin escribir nada, no se crea ninguna operación.
        control(&v, 'n');
        esperar();
        assert_eq!((t.get_todas(), op.get_guardada()), ("0".into(), false));

        // El nombre vacío no se llena mientras se escribe.
        captura_regresion(&v, || ());
        esperar();
        assert_eq!((t.get_todas(), op.get_guardada(), op.get_nombre()), ("1".into(), true, "".into()));
        assert_eq!(t.get_operaciones().row_data(0).unwrap().nombre, "7304.19.01, China");
        op.set_nombre("Tubería de marzo".into());
        cambiar("900");
        esperar();
        assert_eq!((t.get_todas(), op.get_cambios()), ("1".into(), 0), "crearla no deja versiones");
        assert_eq!(t.get_operaciones().row_data(0).unwrap().nombre, "Tubería de marzo");

        // Al abrirla, los cambios de esa sesión dejan una sola versión; Ctrl+S marca otra.
        control(&v, 'n');
        t.invoke_abrir(1);
        esperar();
        assert_eq!(op.get_cambios(), 0, "abrir no cuenta como cambio");
        cambiar("800");
        esperar();
        cambiar("700");
        esperar();
        assert_eq!(op.get_cambios(), 1);
        control(&v, 's');
        cambiar("600");
        esperar();
        assert_eq!(op.get_cambios(), 2);

        // Borrada, no revive sola; la simulación tampoco se guarda sola.
        op.invoke_simular();
        cambiar("5000");
        esperar();
        assert_eq!((t.get_todas(), op.get_cambios()), ("1".into(), 2));
        op.invoke_salir_simulacion();
        t.invoke_borrar(1);
        v.global::<Aviso>().invoke_confirmar();
        esperar();
        assert_eq!((t.get_todas(), op.get_cantidad()), ("0".into(), "600".into()));

        // Si no se puede escribir, se dice, y se vuelve a intentar con lo siguiente que se escriba.
        #[cfg(unix)]
        {
            use std::{fs, os::unix::fs::PermissionsExt};
            let permiso = |m| fs::set_permissions(&c.0, fs::Permissions::from_mode(m)).unwrap();
            permiso(0o500);
            cambiar("10");
            esperar();
            assert!(op.get_fallo_guardar() && v.global::<Aviso>().get_es_error());
            assert_eq!(t.get_todas(), "0");
            permiso(0o700);
            cambiar("11");
            esperar();
            assert_eq!((op.get_fallo_guardar(), t.get_todas()), (false, "1".into()));
        }
    }

    #[test]
    fn tour_una_vez_y_desde_ajustes() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("tour");
        let abre = || {
            let v = Ventana::new().unwrap();
            app::conectar(&v, Catalogo::cargar(), abrir(c.0.join("datos.json")), c.0.clone());
            v.show().unwrap();
            v
        };
        let v = abre();
        let (tour, nav) = (v.global::<Tour>(), v.global::<Nav>());
        assert_eq!(tour.get_paso(), 0, "la primera vez sale solo");
        // Las teclas son del tour: no crea operaciones ni cambia de página.
        control(&v, '3');
        assert_eq!(nav.get_pagina(), 0);
        pulsa(&v, Key::Return);
        pulsa(&v, Key::RightArrow);
        assert_eq!((tour.get_paso(), nav.get_pagina()), (2, 2));
        pulsa(&v, Key::LeftArrow);
        assert_eq!((tour.get_paso(), nav.get_pagina()), (1, 0));
        pulsa(&v, Key::Escape);
        assert_eq!(tour.get_paso(), -1);
        assert!(v.global::<Aviso>().get_texto().contains("Ajustes → Tour"));

        // Otra sesión: ya no sale. Desde Ajustes se repite y regresa a donde estaba.
        let v = abre();
        let (tour, nav, t) = (v.global::<Tour>(), v.global::<Nav>(), v.global::<Tablero>());
        assert_eq!(tour.get_paso(), -1);
        nav.invoke_ir(1);
        nav.invoke_ir(8);
        tour.invoke_empezar();
        assert!(!nav.get_ajustes());
        (0..8).for_each(|_| pulsa(&v, Key::Return));
        assert_eq!((tour.get_paso(), nav.get_pagina(), t.get_todas()), (-1, 1, "0".into()));
    }

    #[test]
    fn aviso_de_versiones() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("versiones");
        let v = ventana(&c);
        let t = v.global::<Tablero>();
        assert!(!t.get_avisar_versiones(), "apagado hasta que la persona lo encienda");
        app::mostrar_version(&v, Some("v999.0.0"));
        assert_eq!(t.get_version_nueva(), "999.0.0");
        app::mostrar_version(&v, Some(concat!("v", env!("CARGO_PKG_VERSION"))));
        assert_eq!((t.get_version_nueva(), t.get_consulta_version()), ("".into(), "Tienes la última versión.".into()));
        app::mostrar_version(&v, None);
        assert!(t.get_consulta_version().starts_with("No se pudo consultar"));

        // La elección se guarda; al apagarla se quita el aviso.
        t.invoke_elegir_avisar_versiones(true);
        let v = ventana(&c);
        let t = v.global::<Tablero>();
        assert!(t.get_avisar_versiones());
        app::mostrar_version(&v, Some("v999.0.0"));
        t.invoke_elegir_avisar_versiones(false);
        assert_eq!(t.get_version_nueva(), "");
        assert!(!ventana(&c).global::<Tablero>().get_avisar_versiones());
    }

    #[test]
    fn factura_llena_la_operacion() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("factura-ui");
        let v = Ventana::new().unwrap();
        let app = app::conectar(&v, Catalogo::cargar(), abrir(c.0.join("datos.json")), c.0.clone());
        v.show().unwrap();
        v.global::<Tour>().invoke_salir(false);
        let (op, t, aviso) = (v.global::<Op>(), v.global::<Tablero>(), v.global::<Aviso>());
        let ruta = c.0.join("factura.xml");
        std::fs::write(&ruta, factura::pruebas::CFDI).unwrap();

        control(&v, 'n');
        app.cargar_factura(&v, &ruta);
        assert!(op.get_ver_partidas());
        assert_eq!(op.get_partidas().row_count(), 2);
        // Con teclado, como lo haría la persona.
        pulsa(&v, Key::Return);
        assert!(!op.get_ver_partidas());
        assert_eq!((op.get_cantidad(), op.get_precio(), op.get_moneda()), ("1000".into(), "28.5".into(), 1));
        assert_eq!(op.get_incoterms().row_data(op.get_incoterm() as usize).unwrap(), "FOB");
        assert_eq!((op.get_consulta(), op.get_pais()), ("".into(), "".into()), "no se adivinan");
        assert!(op.get_aviso_factura().starts_with("Datos de la factura"));
        control(&v, 's');
        assert_eq!(t.get_todas(), "1");

        // La otra línea no pisa la guardada. La unidad desconocida y el descuento se avisan.
        app.cargar_factura(&v, &ruta);
        op.invoke_usar_partida(1);
        assert_eq!((op.get_cantidad(), op.get_unidad_factura(), op.get_guardada()), ("5".into(), 0, false));
        let avisos = op.get_aviso_factura();
        assert!(avisos.contains("«E48»") && avisos.contains("descuento"), "{avisos}");
        control(&v, 's');
        assert_eq!(t.get_todas(), "2");
        assert!(op.get_aviso_factura().contains("Datos"));

        app.cargar_factura(&v, &c.0.join("no-existe.xml"));
        assert!(aviso.get_es_error() && !op.get_ver_partidas());
    }

    #[test]
    fn cifras_enormes_no_impiden_abrir() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("enormes");
        let (mut a, _) = abrir(c.0.join("datos.json"));
        for _ in 0..2 {
            let mut o = almacen::Operacion { total: Some(rust_decimal::Decimal::MAX), completa: true, ..Default::default() };
            o.renglones = [Some(rust_decimal::Decimal::MAX); 9];
            a.guardar(o, None, true).unwrap();
        }
        assert_eq!(ventana(&c).global::<Tablero>().get_completas(), "2");
    }

    /// En las listas que llevan a otra pantalla basta un clic, y un botón de solo icono dice su nombre.
    #[test]
    fn un_clic_abre_y_el_icono_dice_su_nombre() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("clic");
        let v = ventana(&c);
        v.window().set_size(slint::LogicalSize::new(1280.0, 800.0));
        let (op, nav, pista) = (v.global::<Op>(), v.global::<Nav>(), v.global::<Pista>());
        control(&v, 'n');
        captura_regresion(&v, || ());
        control(&v, 's');
        control(&v, 'n');
        nav.invoke_ir(1);
        let button = slint::platform::PointerEventButton::Left;
        let en = |x: f32, y: f32| slint::LogicalPosition::new(x, y);
        // Duplicar, en la primera fila.
        v.window().dispatch_event(WindowEvent::PointerMoved { position: en(1189.0, 239.0) });
        assert_eq!(pista.get_texto(), "Duplicar 7304.19.01, China");
        v.window().dispatch_event(WindowEvent::PointerMoved { position: en(500.0, 239.0) });
        assert_eq!(pista.get_texto(), "");
        v.window().dispatch_event(WindowEvent::PointerPressed { position: en(500.0, 239.0), button });
        v.window().dispatch_event(WindowEvent::PointerReleased { position: en(500.0, 239.0), button });
        assert_eq!((nav.get_pagina(), op.get_cantidad(), op.get_guardada()), (2, "1000".into(), true));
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

        // Con una fracción ya puesta, otra no la reemplaza sin permiso; la misma no borra lo capturado.
        let aviso = v.global::<Aviso>();
        op.set_captura_ieps("3".into());
        t.invoke_usar_fraccion("7204.21.01".into(), "00".into());
        assert_eq!((aviso.get_abierto(), op.get_captura_ieps()), (false, "3".into()));
        t.invoke_usar_fraccion("8471.30.01".into(), "01".into());
        assert!(aviso.get_abierto() && op.get_sel_clave().starts_with("7204.21.01"));
        aviso.invoke_cancelar();
        assert_eq!(op.get_captura_ieps(), "3");
        t.invoke_usar_fraccion("8471.30.01".into(), "01".into());
        aviso.invoke_confirmar();
        assert!(op.get_sel_clave().starts_with("8471.30.01") && op.get_captura_ieps().is_empty());
        // Desde Inicio empieza otra operación: la abierta se guarda como estaba.
        op.invoke_guardar();
        let id = t.get_operaciones().row_data(0).unwrap().id;
        t.invoke_nueva_con("7204.21.01".into(), "00".into());
        assert!(!aviso.get_abierto() && !op.get_guardada() && op.get_sel_clave().starts_with("7204.21.01"));
        t.invoke_abrir(id);
        assert!(op.get_sel_clave().starts_with("8471.30.01"));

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

    #[test]
    fn el_codigo_se_confirma_solo_con_teclado() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("teclado");
        let v = Ventana::new().unwrap();
        let almacen = Almacen::abrir(c.0.join("datos.json"), Memoria::nueva(true));
        let _app = app::conectar(&v, Catalogo::cargar(), almacen, c.0.clone());
        v.show().unwrap();
        let s = v.global::<Seguro>();
        let codigo = s.get_codigo().to_string();
        let fin = &codigo[codigo.len() - 4..];
        // El primer Tab no salta al botón principal.
        pulsa(&v, Key::Tab);
        pulsa(&v, " ");
        assert!(s.get_error().is_empty(), "el primer Tab cayó en Continuar");
        // Con Tab se llega al campo; lo demás se escribe y se confirma con Intro.
        for _ in 0..8 {
            escribe(&v, &fin[..1]);
            if s.get_fin() != "" {
                break;
            }
            pulsa(&v, Key::Tab);
        }
        escribe(&v, &fin[1..]);
        pulsa(&v, Key::Return);
        assert_eq!(s.get_modo(), 0);
    }

    #[test]
    fn crea_el_codigo_y_abre_en_otro_equipo() {
        i_slint_backend_testing::init_no_event_loop();
        let c = Carpeta::nueva("seguridad");
        let ruta = c.0.join("datos.json");
        let iniciar = |hay| {
            let v = Ventana::new().unwrap();
            let app = app::conectar(&v, Catalogo::cargar(), Almacen::abrir(ruta.clone(), Memoria::nueva(hay)), c.0.clone());
            (v, app)
        };
        let (v, app) = iniciar(true);
        let s = v.global::<Seguro>();
        assert_eq!(s.get_modo(), 1);
        let codigo = s.get_codigo().to_string();
        // Guarda donde la persona elige; sin extensión, agrega .pdf y no pisa uno que ya exista.
        let hoja = c.0.join("mi código.pdf");
        app.guardar_hoja(&v, &c.0.join("mi código"));
        let contenido = std::fs::read(&hoja).unwrap();
        assert!(contenido.starts_with(b"%PDF"));
        std::fs::write(&hoja, "otro").unwrap();
        app.guardar_hoja(&v, &c.0.join("mi código"));
        assert_eq!(std::fs::read(&hoja).unwrap(), b"otro");
        app.guardar_hoja(&v, &hoja);
        assert_eq!(std::fs::read(&hoja).unwrap(), contenido);
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&hoja).unwrap().permissions()) & 0o777, 0o600);
        // Con la ventana de guardar abierta no avanza: el PDF saldría sin el código.
        app.guardando.set(true);
        s.set_fin(codigo[codigo.len() - 4..].into());
        s.invoke_aceptar();
        assert!(s.get_modo() == 1 && !s.get_error().is_empty() && !ruta.exists());
        app.guardando.set(false);
        // No se puede saltar, ni continuar sin copiar el código.
        s.invoke_cancelar();
        s.set_fin("????".into());
        s.invoke_aceptar();
        assert!(s.get_modo() == 1 && !s.get_error().is_empty() && !ruta.exists());
        s.set_fin(codigo[codigo.len() - 4..].to_lowercase().into());
        s.invoke_aceptar();
        assert_eq!((s.get_modo(), s.get_codigo().as_str()), (0, ""));
        v.global::<Tablero>().invoke_elegir_tema(2);

        // En un equipo sin llavero abre con el código, y avisa que no puede recordarlo.
        let (v, _app) = iniciar(false);
        let s = v.global::<Seguro>();
        assert_eq!((s.get_modo(), v.global::<Tablero>().get_tema()), (2, 0));
        s.set_secreto("no es".into());
        s.invoke_aceptar();
        assert!(s.get_modo() == 2 && !s.get_error().is_empty());
        s.set_secreto(codigo.as_str().into());
        s.invoke_aceptar();
        assert_eq!((s.get_modo(), v.global::<Tablero>().get_tema()), (0, 2));

        // Contraseña desde Ajustes: después abre con ella.
        s.invoke_cambiar_contrasena();
        s.set_nueva("una frase larga".into());
        s.set_repetida("otra frase".into());
        s.invoke_aceptar();
        assert_eq!(s.get_modo(), 6);
        s.set_repetida("una frase larga".into());
        s.invoke_aceptar();
        assert!(s.get_modo() == 0 && s.get_hay_contrasena() && s.get_nueva().is_empty());
        let (v, _app) = iniciar(true);
        let s = v.global::<Seguro>();
        s.set_secreto("una frase larga".into());
        s.invoke_aceptar();
        assert_eq!(s.get_modo(), 0);
    }
}
