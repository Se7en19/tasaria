//! Une la interfaz con los datos: navegación, avisos, diálogo y listas del tablero.
use crate::almacen::{Almacen, Captura, Operacion};
use crate::calculo::{Liquidacion, pesos};
use crate::catalogo::{Catalogo, Cuota, TipoCuota, normaliza};
use crate::{Aviso, Barra, Cuenta, Fila, FilaCuota, FilaDato, FilaIncoterm, FilaOp, Nav, Op, Tablero, Tema, Ventana, exportar};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    path::PathBuf,
    rc::Rc,
};

#[derive(Default)]
pub struct Seleccion {
    pub fraccion: Option<usize>,
    /// Filas visibles en el buscador de la operación.
    pub halladas: Vec<usize>,
    pub paises: Vec<String>,
    /// Último país válido, para saber cuándo cambió.
    pub pais: Option<String>,
    /// Último valor en aduana, para descartar importes capturados sobre otro valor.
    pub aduana: Option<Decimal>,
}

/// Lo que espera la respuesta del diálogo.
#[derive(Clone, Copy)]
pub enum Accion {
    Nueva,
    Abrir(i32),
    Duplicar(i32),
    Borrar(i32),
    BorrarCuenta,
    Salir,
}

pub struct App {
    pub catalogo: Catalogo,
    pub almacen: RefCell<Almacen>,
    /// Dónde se guardan los archivos exportados.
    pub carpeta: PathBuf,
    pub seleccion: RefCell<Seleccion>,
    pub filas: Rc<VecModel<Fila>>,
    pub liquidacion: RefCell<Option<Liquidacion>>,
    /// La captura como se abrió o se guardó por última vez.
    pub base: RefCell<Captura>,
    pub editando: Cell<Option<i32>>,
    /// Lo escrito en la pantalla del pedimento, por clave de campo.
    pub pedimento: RefCell<BTreeMap<String, String>>,
    pendiente: Cell<Option<Accion>>,
    tarifa: Rc<VecModel<Fila>>,
    cuotas: Vec<Cuota>,
}

fn modelo<T: Clone + 'static>(filas: impl IntoIterator<Item = T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(filas.into_iter().collect::<Vec<_>>()))
}

/// Suma sin pánico: un archivo alterado con cifras enormes no debe impedir que la app abra.
fn sumar(n: impl Iterator<Item = Decimal>) -> Decimal {
    n.fold(Decimal::ZERO, |a, b| a.saturating_add(b))
}

/// Barras proporcionales a la mayor.
fn barras(datos: Vec<(String, Decimal, String)>) -> ModelRc<Barra> {
    let mayor = datos.iter().map(|d| d.1).max().unwrap_or_default();
    modelo(datos.into_iter().map(|(nombre, n, valor)| Barra {
        nombre: nombre.into(),
        valor: valor.into(),
        proporcion: n.checked_div(mayor).and_then(|p| p.to_f32()).unwrap_or(0.0),
    }))
}

/// dd/mm/aaaa como número que se puede ordenar. Lo ilegible va al final.
fn orden_fecha(texto: &str) -> u32 {
    let mut partes = texto.trim().split('/').map(|p| p.parse::<u32>().unwrap_or(0));
    let (d, m, a) = (partes.next().unwrap_or(0), partes.next().unwrap_or(0), partes.next().unwrap_or(0));
    a * 10_000 + m * 100 + d
}

impl App {
    pub fn avisar(&self, v: &Ventana, texto: &str, error: bool) {
        let a = v.global::<Aviso>();
        a.set_es_error(error);
        a.set_texto(texto.into());
    }

    pub fn avisar_exportado(&self, v: &Ventana, r: Result<PathBuf, String>) {
        match r {
            Ok(ruta) => self.avisar(v, &format!("Guardado en {}", ruta.display()), false),
            Err(e) => self.avisar(v, &e, true),
        }
    }

    pub fn preguntar(&self, v: &Ventana, titulo: &str, pregunta: &str, boton: &str, accion: Accion) {
        self.pendiente.set(Some(accion));
        let a = v.global::<Aviso>();
        a.set_titulo(titulo.into());
        a.set_pregunta(pregunta.into());
        a.set_accion(boton.into());
        a.set_marcado(0);
        a.set_abierto(true);
        v.invoke_enfocar();
    }

    pub fn hacer(&self, v: &Ventana, accion: Accion) {
        match accion {
            Accion::Nueva => self.nueva(v),
            Accion::Abrir(id) => self.abrir(v, id, false),
            Accion::Duplicar(id) => self.abrir(v, id, true),
            Accion::Borrar(id) => self.borrar(v, id),
            Accion::BorrarCuenta => v.global::<Cuenta>().invoke_borrar(),
            Accion::Salir => {
                let _ = slint::quit_event_loop();
            }
        }
    }

    pub fn ir(&self, v: &Ventana, pagina: i32) {
        let nav = v.global::<Nav>();
        nav.set_ajustes(pagina == 8);
        let op = v.global::<Op>();
        op.set_abierto_fraccion(false);
        op.set_abierto_pais(false);
        // Primero el foco general; la página puede pedirlo para su buscador.
        v.invoke_enfocar();
        if pagina == 3 && self.tarifa.row_count() == 0 {
            self.buscar_tarifa(v, &v.global::<Tablero>().get_consulta_tarifa());
        }
        if pagina == 8 {
            nav.set_seccion(0);
        } else {
            nav.set_pagina(pagina);
        }
    }

    pub fn operacion(&self, id: i32) -> Option<Operacion> {
        self.almacen.borrow().datos.operaciones.iter().find(|o| o.id == id).cloned()
    }

    fn borrar(&self, v: &Ventana, id: i32) {
        let r = self.almacen.borrow_mut().cambiar(|d| d.operaciones.retain(|o| o.id != id));
        if let Err(e) = r {
            return self.avisar(v, &e, true);
        }
        if self.editando.get() == Some(id) {
            // Lo que está en pantalla sigue ahí, como operación nueva sin guardar.
            self.editando.set(None);
            *self.base.borrow_mut() = Captura::default();
            v.global::<Op>().set_guardada(false);
        }
        self.refrescar(v);
        self.avisar(v, "Operación borrada", false);
    }

    pub fn es_favorita(&self, fraccion: &str, nico: &str) -> bool {
        self.almacen.borrow().datos.favoritas.iter().any(|(f, n)| f == fraccion && n == nico)
    }

    fn marcar(&self, v: &Ventana, fraccion: &str, nico: &str) {
        if fraccion.is_empty() {
            return self.avisar(v, "Elige una fracción para agregarla a favoritas", false);
        }
        let clave = (fraccion.to_string(), nico.to_string());
        let r = self.almacen.borrow_mut().cambiar(|d| {
            let antes = d.favoritas.len();
            d.favoritas.retain(|f| *f != clave);
            if d.favoritas.len() == antes {
                d.favoritas.push(clave);
            }
        });
        if let Err(e) = r {
            return self.avisar(v, &e, true);
        }
        let marcada = self.es_favorita(fraccion, nico);
        let t = v.global::<Tablero>();
        let mut detalle = t.get_detalle();
        if detalle.fraccion == fraccion && detalle.nico == nico {
            detalle.favorita = marcada;
            t.set_detalle(detalle);
        }
        let elegida = self.seleccion.borrow().fraccion.map(|i| self.catalogo.registros[i].fila.clone());
        if elegida.is_some_and(|f| f.fraccion == fraccion && f.nico == nico) {
            v.global::<Op>().set_favorita(marcada);
        }
        self.refrescar(v);
    }

    /// Cifras y listas que dependen de lo guardado.
    pub fn refrescar(&self, v: &Ventana) {
        let t = v.global::<Tablero>();
        let almacen = self.almacen.borrow();
        let ops = &almacen.datos.operaciones;

        let cuantas = |estado| ops.iter().filter(|o| o.estado() == estado).count().to_string();
        t.set_todas(ops.len().to_string().into());
        t.set_completas(cuantas(0).into());
        t.set_parciales(cuantas(1).into());
        t.set_sin_total(cuantas(2).into());
        let suma = sumar(ops.iter().filter(|o| o.estado() == 0).filter_map(|o| o.total));
        t.set_suma_completas(pesos(suma).into());

        let mut recientes: Vec<&Operacion> = ops.iter().collect();
        recientes.sort_by_key(|o| std::cmp::Reverse((o.guardada, o.id)));
        t.set_recientes(modelo(recientes.iter().take(5).map(|o| self.fila_op(o))));

        // Solo operaciones con total: sin él, los renglones no están completos.
        let con_total: Vec<&Operacion> = ops.iter().filter(|o| o.total.is_some()).collect();
        t.set_desglose(if con_total.is_empty() {
            modelo([])
        } else {
            barras(
                (3..9)
                    .map(|i| {
                        let n = sumar(con_total.iter().filter_map(|o| o.renglones[i]));
                        (exportar::CONCEPTOS[i].to_string(), n, pesos(n))
                    })
                    .collect(),
            )
        });

        let mut origenes: BTreeMap<&str, u32> = BTreeMap::new();
        for o in ops.iter().filter(|o| !o.captura.pais.is_empty()) {
            *origenes.entry(&o.captura.pais).or_default() += 1;
        }
        let paises: Vec<SharedString> =
            std::iter::once("Todos los países").chain(origenes.keys().copied()).map(Into::into).collect();
        if t.get_paises_filtro().iter().ne(paises.iter().cloned()) {
            t.set_filtro_pais(0);
            t.set_paises_filtro(modelo(paises));
        }
        let mut origenes: Vec<_> = origenes.into_iter().collect();
        origenes.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        origenes.truncate(4);
        t.set_origenes(barras(
            origenes.into_iter().map(|(p, n)| (p.to_string(), n.into(), n.to_string())).collect(),
        ));

        t.set_favoritas(modelo(almacen.datos.favoritas.iter().filter_map(|(f, n)| {
            let mut fila = self.catalogo.registros[self.catalogo.posicion(f, n)?].fila.clone();
            fila.favorita = true;
            Some(fila)
        })));
        drop(almacen);
        self.filtrar(v);
    }

    fn fila_op(&self, o: &Operacion) -> FilaOp {
        let c = &o.captura;
        let descripcion = self
            .catalogo
            .posicion(&c.fraccion, &c.nico)
            .map(|i| self.catalogo.registros[i].fila.descripcion.to_string())
            .unwrap_or_default();
        let detalle = if c.fraccion.is_empty() { "Sin fracción".into() } else { format!("{}  {descripcion}", c.fraccion) };
        let dato = |t: &str| if t.is_empty() { "—".into() } else { t.into() };
        FilaOp {
            id: o.id,
            nombre: c.nombre.as_str().into(),
            detalle: detalle.into(),
            origen: dato(&c.pais),
            fecha: dato(&c.fecha),
            aduana: o.renglones[2].map_or("—".into(), |n| pesos(n).into()),
            total: o.total.map_or("—".into(), |n| pesos(n).into()),
            estado: o.estado(),
        }
    }

    fn filtrar(&self, v: &Ventana) {
        let t = v.global::<Tablero>();
        let almacen = self.almacen.borrow();
        let texto = normaliza(&t.get_filtro_texto());
        let palabras: Vec<&str> = texto.split_whitespace().collect();
        let estado = t.get_filtro_estado() - 1;
        let pais = t.get_paises_filtro().row_data(t.get_filtro_pais().max(0) as usize).filter(|_| t.get_filtro_pais() > 0);
        let mut filas: Vec<(&Operacion, FilaOp)> = almacen
            .datos
            .operaciones
            .iter()
            .filter(|o| estado < 0 || o.estado() == estado)
            .filter(|o| pais.as_ref().is_none_or(|p| *p == o.captura.pais))
            .map(|o| (o, self.fila_op(o)))
            .filter(|(o, f)| {
                let todo = normaliza(&format!("{} {} {}", f.nombre, f.detalle, o.captura.pais));
                palabras.iter().all(|p| todo.contains(p))
            })
            .collect();
        match t.get_orden() {
            1 => filas.sort_by_key(|(o, _)| std::cmp::Reverse((orden_fecha(&o.captura.fecha), o.guardada))),
            2 => filas.sort_by_key(|(o, _)| std::cmp::Reverse(o.total)),
            _ => filas.sort_by_key(|(o, _)| std::cmp::Reverse((o.guardada, o.id))),
        }
        t.set_operaciones(modelo(filas.into_iter().map(|(_, f)| f)));
    }

    fn buscar_tarifa(&self, v: &Ventana, consulta: &str) {
        self.tarifa.set_vec(
            self.catalogo.buscar(consulta).into_iter().map(|i| self.catalogo.registros[i].fila.clone()).collect::<Vec<_>>(),
        );
        self.ver_fraccion(v, 0);
    }

    fn ver_fraccion(&self, v: &Ventana, i: i32) {
        let t = v.global::<Tablero>();
        t.set_sel_tarifa(i);
        let mut fila = self.tarifa.row_data(i.max(0) as usize).unwrap_or_default();
        fila.favorita = self.es_favorita(&fila.fraccion, &fila.nico);
        t.set_detalle_cuota(self.catalogo.resumen_cuota(&fila.fraccion).into());
        t.set_detalle(fila);
    }

    fn usar_fraccion(&self, v: &Ventana, fraccion: &str, nico: &str) {
        if let Some(i) = self.catalogo.posicion(fraccion, nico) {
            self.elegir_fraccion(v, i);
            self.ir(v, 2);
        }
    }

    fn buscar_cuotas(&self, v: &Ventana) {
        let t = v.global::<Tablero>();
        let consulta = t.get_consulta_cuotas();
        let texto = normaliza(&consulta);
        let palabras: Vec<&str> = texto.split_whitespace().collect();
        let por_clave = consulta.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ' ');
        let tipo = match t.get_filtro_cuotas() {
            1 => Some(TipoCuota::Porcentaje),
            2 => Some(TipoCuota::Especial),
            3 => Some(TipoCuota::SinDetalle),
            _ => None,
        };
        t.set_sel_cuota(0);
        t.set_cuotas(modelo(
            self.cuotas
                .iter()
                .filter(|c| tipo.is_none_or(|t| t == c.tipo))
                .filter(|c| {
                    if por_clave {
                        c.fraccion.starts_with(consulta.trim())
                    } else {
                        let todo = normaliza(&format!("{} {} {} {}", c.fraccion, c.pais, c.cuota, c.nota));
                        palabras.iter().all(|p| todo.contains(p))
                    }
                })
                .map(|c| FilaCuota {
                    fraccion: c.fraccion.as_str().into(),
                    pais: c.pais.as_str().into(),
                    cuota: c.cuota.as_str().into(),
                    situacion: match (c.tipo, c.aplica) {
                        (TipoCuota::SinDetalle, _) => "Sin detalle",
                        (_, true) => "Se aplica",
                        _ => "No se aplica",
                    }
                    .into(),
                    nota: c.nota.as_str().into(),
                }),
        ));
    }

    fn buscar_aduanas(&self, v: &Ventana, texto: &str) {
        let texto = normaliza(texto);
        let a = &self.catalogo.anexo22;
        let con_clave = a.aduanas.iter().map(|(clave, nombre)| format!("{clave}  {nombre}"));
        let sin_clave = a.aduanas_sin_clave.iter().map(|nombre| format!("Sin clave  {nombre}"));
        v.global::<Tablero>().set_aduanas(modelo(
            con_clave.chain(sin_clave).filter(|a| normaliza(a).contains(texto.trim())).map(SharedString::from),
        ));
    }

    fn exportar_csv(&self, v: &Ventana) {
        let texto = {
            let almacen = self.almacen.borrow();
            if almacen.datos.operaciones.is_empty() {
                return self.avisar(v, "Aún no hay operaciones que exportar", false);
            }
            exportar::csv(&almacen.datos.operaciones)
        };
        self.avisar_exportado(v, exportar::escribir(&self.carpeta, "Operaciones de Tasaria", "csv", &texto));
    }

    fn elegir_tema(&self, v: &Ventana, modo: i32) {
        v.global::<Tablero>().set_tema(modo);
        v.global::<Tema>().invoke_elegir(modo);
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.tema = modo) {
            self.avisar(v, &e, true);
        }
    }

    fn elegir_quieto(&self, v: &Ventana, quieto: bool) {
        v.global::<Tema>().set_quieto(quieto);
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.quieto = quieto) {
            self.avisar(v, &e, true);
        }
    }

    /// Listas que no cambian mientras la app está abierta.
    fn poner_catalogos(&self, v: &Ventana) {
        let c = &self.catalogo;
        let t = v.global::<Tablero>();
        v.global::<Op>().set_incoterms(modelo(
            std::iter::once("Elegir").chain(c.incoterms.iter().map(|(c, _)| c.as_str())).map(SharedString::from),
        ));
        v.global::<Op>().set_bienes(modelo(
            std::iter::once("Elegir").chain(c.bienes.iter().map(|b| b.nombre.as_str())).map(SharedString::from),
        ));
        t.set_incoterms(modelo(c.incoterms.iter().zip(&c.incoterms_detalle).map(
            |((codigo, [flete, seguro, otros]), detalle)| FilaIncoterm {
                codigo: codigo.as_str().into(),
                flete: *flete,
                seguro: *seguro,
                otros: *otros,
                detalle: detalle.as_str().into(),
            },
        )));
        let [con_cuota, listado, solo_listado, solo_app] = c.conteo_cuotas();
        let fila = |nombre: &str, corte: &str, registros: usize, estado: &str, revisar| FilaDato {
            nombre: nombre.into(),
            corte: corte.into(),
            registros: crate::calculo::miles(registros.into(), 0).into(),
            estado: estado.into(),
            revisar,
        };
        t.set_catalogos(modelo([
            fila("Tarifa LIGIE con NICO", "14/10/2026", c.registros.len(), "Fuente oficial", false),
            fila("Listado de cuotas compensatorias", "06/01/2026", listado, "Fuente oficial", false),
            fila("Detalle de cuotas compensatorias", "06/01/2026", con_cuota, "Incompleto", true),
            fila("Tasas y cuotas de IEPS", "22/12/2026", c.bienes.len(), "Fuente oficial", false),
            fila("Tratados", "Sin fecha", c.tratados, "Sin tasas preferenciales", true),
            fila("Incoterms", "Sin fecha", c.incoterms.len(), "Sin validar", true),
            fila("Países", "Sin fecha", c.paises.len(), "Sin validar", true),
            fila("Aduanas y secciones", "23/11/2026", c.anexo22.aduanas.len() + c.anexo22.aduanas_sin_clave.len(), "Fuente oficial", false),
        ]));
        t.set_pendientes(modelo(
            [
                "DTA: falta la cuota mínima de 2027.".to_string(),
                format!("Cuotas: {solo_listado} fracciones del listado de la SE no tienen detalle en la app."),
                "Tratados: la app no aplica tasas preferenciales.".into(),
                format!("Cuotas: {solo_app} fracciones de la app no figuran en el listado de la SE."),
                "IVA, PRV y CNT: falta que un agente aduanal los valide.".into(),
            ]
            .map(SharedString::from),
        ));
        t.set_version(env!("CARGO_PKG_VERSION").into());
        t.set_carpeta_exportar(self.carpeta.display().to_string().into());
        t.set_ruta_datos(self.almacen.borrow().ruta().display().to_string().into());
        self.buscar_cuotas(v);
        self.buscar_aduanas(v, "");
    }
}

pub fn conectar(v: &Ventana, catalogo: Catalogo, (almacen, error): (Almacen, Option<String>), carpeta: PathBuf) {
    let app = Rc::new(App {
        cuotas: catalogo.lista_cuotas(),
        catalogo,
        almacen: RefCell::new(almacen),
        carpeta,
        seleccion: RefCell::default(),
        filas: Rc::default(),
        liquidacion: RefCell::default(),
        base: RefCell::default(),
        editando: Cell::new(None),
        pedimento: RefCell::default(),
        pendiente: Cell::new(None),
        tarifa: Rc::default(),
    });
    let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
    op.set_filas(app.filas.clone().into());
    t.set_tarifa(app.tarifa.clone().into());

    macro_rules! al {
        ($de:ident, $registrar:ident, |$app:ident, $v:ident $(, $arg:ident)*| $cuerpo:expr) => {{
            let ($app, debil) = (app.clone(), v.as_weak());
            v.global::<$de>().$registrar(move |$($arg),*| {
                if let Some($v) = debil.upgrade() {
                    $cuerpo
                }
            });
        }};
    }
    al!(Nav, on_ir, |app, v, pagina| app.ir(&v, pagina));

    al!(Op, on_buscar, |app, v, consulta| app.buscar(&v, &consulta));
    al!(Op, on_usar, |app, v, fila| app.usar(&v, fila));
    al!(Op, on_buscar_pais, |app, v, texto| app.buscar_pais(&v, &texto));
    al!(Op, on_usar_pais, |app, v, fila| app.usar_pais(&v, fila));
    al!(Op, on_dejar_pais, |app, v| app.dejar_pais(&v));
    al!(Op, on_calcular, |app, v| app.calcular(&v));
    al!(Op, on_nueva, |app, v| app.con_permiso(&v, Accion::Nueva));
    al!(Op, on_guardar, |app, v| app.guardar(&v));
    al!(Op, on_exportar, |app, v| app.exportar_liquidacion(&v));
    al!(Op, on_exportar_pedimento, |app, v| app.exportar_pedimento(&v));
    al!(Op, on_editar_pedimento, |app, v, grupo, i, texto, indice| app.editar_pedimento(&v, (grupo, i), &texto, indice));
    al!(Op, on_marcar_favorita, |app, v| {
        let fila = app.seleccion.borrow().fraccion.map(|i| app.catalogo.registros[i].fila.clone()).unwrap_or_default();
        app.marcar(&v, &fila.fraccion, &fila.nico)
    });

    al!(Tablero, on_filtrar, |app, v| app.filtrar(&v));
    al!(Tablero, on_abrir, |app, v, id| {
        // La que ya está en pantalla solo se muestra.
        if app.editando.get() == Some(id) { app.ir(&v, 2) } else { app.con_permiso(&v, Accion::Abrir(id)) }
    });
    al!(Tablero, on_duplicar, |app, v, id| app.con_permiso(&v, Accion::Duplicar(id)));
    al!(Tablero, on_borrar, |app, v, id| {
        if let Some(o) = app.operacion(id) {
            let titulo = format!("¿Borrar «{}»?", o.captura.nombre);
            app.preguntar(&v, &titulo, "No se puede deshacer.", "Borrar", Accion::Borrar(id));
        }
    });
    al!(Tablero, on_exportar_csv, |app, v| app.exportar_csv(&v));
    al!(Tablero, on_buscar_tarifa, |app, v, texto| app.buscar_tarifa(&v, &texto));
    al!(Tablero, on_ver_fraccion, |app, v, i| app.ver_fraccion(&v, i));
    al!(Tablero, on_usar_fraccion, |app, v, f, n| app.usar_fraccion(&v, &f, &n));
    al!(Tablero, on_marcar, |app, v, f, n| app.marcar(&v, &f, &n));
    al!(Tablero, on_buscar_cuotas, |app, v| app.buscar_cuotas(&v));
    al!(Tablero, on_buscar_aduanas, |app, v, texto| app.buscar_aduanas(&v, &texto));
    al!(Tablero, on_elegir_tema, |app, v, modo| app.elegir_tema(&v, modo));
    al!(Tablero, on_elegir_quieto, |app, v, quieto| app.elegir_quieto(&v, quieto));

    al!(Cuenta, on_cerrar, |app, v| {
        v.global::<Cuenta>().set_abierta(false);
        v.invoke_enfocar();
        if !app.almacen.borrow().datos.bienvenida
            && let Err(e) = app.almacen.borrow_mut().cambiar(|d| d.bienvenida = true)
        {
            app.avisar(&v, &e, true);
        }
    });
    al!(Cuenta, on_pedir_borrar, |app, v| {
        let texto = "Se borran tu nombre, tu correo y tus sesiones. Las operaciones de este equipo se conservan.";
        app.preguntar(&v, "¿Borrar tu cuenta?", texto, "Enviar correo de confirmación", Accion::BorrarCuenta);
    });

    al!(Aviso, on_cancelar, |app, v| {
        app.pendiente.set(None);
        v.global::<Aviso>().set_abierto(false);
    });
    al!(Aviso, on_confirmar, |app, v| {
        v.global::<Aviso>().set_abierto(false);
        if let Some(accion) = app.pendiente.take() {
            app.hacer(&v, accion);
        }
    });

    let (cierre, debil) = (app.clone(), v.as_weak());
    v.window().on_close_requested(move || match debil.upgrade() {
        Some(v) if cierre.hay_cambios(&v) => {
            cierre.preguntar(&v, "Hay cambios sin guardar", "Si sales, se pierde lo que escribiste en esta operación.", "Salir sin guardar", Accion::Salir);
            CloseRequestResponse::KeepWindowShown
        }
        _ => CloseRequestResponse::HideWindow,
    });

    app.poner_catalogos(v);
    let (tema, quieto) = {
        let a = app.almacen.borrow();
        (a.datos.tema, a.datos.quieto)
    };
    t.set_tema(tema);
    t.set_quieto(quieto);
    v.global::<Tema>().set_quieto(quieto);
    if tema != 0 {
        v.global::<Tema>().invoke_elegir(tema);
    }
    app.mostrar_pedimento(v);
    app.calcular(v);
    app.refrescar(v);
    if let Some(e) = error {
        app.avisar(v, &e, true);
    }
}
