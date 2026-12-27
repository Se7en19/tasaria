//! Une la interfaz con los datos: navegación, avisos, diálogo y listas del tablero.
use crate::almacen::{Almacen, Captura, Datos, Estado, Falla, Iniciales, Operacion};
use crate::calculo::{Liquidacion, con_miles, pesos};
use crate::diferencias::{self, Cambio, diferencia, importe};
use crate::factura::{self, Factura};
use crate::catalogo::{Catalogo, Cuota, TipoCuota, normaliza};
use crate::version;
use crate::{
    Aviso, Barra, Fila, FilaAduana, FilaComparada, FilaCuota, FilaDato, FilaIncoterm, FilaOp, LineaDif, Nav, Op, Partida, Seguro, Tablero, Tema, Tour, ValorComparado,
    Ventana, exportar, pedimento, seguridad::modo,
};
use rust_decimal::{Decimal, prelude::ToPrimitive};
use slint::{CloseRequestResponse, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    path::{Path, PathBuf},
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

/// Los datos del pedimento que casi nunca cambian entre operaciones.
const IMPORTADOR: [&str; 15] = [
    "importador", "rfc", "curp", "calle", "num_exterior", "num_interior", "codigo_postal", "municipio", "entidad",
    "aduana_entrada", "aduana_despacho", "patente", "agente_curp", "agente_rfc", "agente_figura",
];

fn campos_importador() -> impl Iterator<Item = &'static pedimento::Campo> {
    IMPORTADOR.iter().filter_map(|clave| pedimento::campos().find(|c| c.clave == *clave))
}

/// Lo que espera la respuesta del diálogo.
#[derive(Clone, Copy)]
pub enum Accion {
    Nueva,
    Abrir(i32),
    Duplicar(i32),
    Borrar(i32),
    /// Poner en la operación una línea de la factura leída.
    Partida(usize),
    /// Cambiar la fracción de la operación en pantalla.
    Fraccion(usize),
    /// Empezar otra operación con esta fracción.
    NuevaCon(usize),
    BorrarTodo,
    Restaurar,
    Empezar,
    Salir,
}

/// La operación fijada como base mientras se prueban cambios.
pub struct Simulacion {
    pub foto: Operacion,
    /// Lo que se estaba editando, para volver a ello al salir.
    pub editando: Option<i32>,
    pub base: Captura,
}

pub struct App {
    pub catalogo: Catalogo,
    pub almacen: RefCell<Almacen>,
    /// Dónde se guardan los archivos exportados si no se eligió otra carpeta.
    descargas: PathBuf,
    pub seleccion: RefCell<Seleccion>,
    pub filas: Rc<VecModel<Fila>>,
    pub liquidacion: RefCell<Option<Liquidacion>>,
    /// La captura como se abrió o se guardó por última vez.
    pub base: RefCell<Captura>,
    pub editando: Cell<Option<i32>>,
    /// El siguiente cambio guardado deja la versión anterior en la bitácora.
    pub conservar: Cell<bool>,
    /// Lo que había por guardar la vez anterior: se guarda cuando deja de cambiar.
    pub vista: RefCell<Option<Captura>>,
    /// Lo último que se guardó fuera de la app: el botón "Abrir" del aviso.
    guardado: RefCell<Option<PathBuf>>,
    /// La consulta de versiones al abrir se hace una vez.
    consultado: Cell<bool>,
    /// Lo escrito en la pantalla del pedimento, por clave de campo.
    pub pedimento: RefCell<BTreeMap<String, String>>,
    pendiente: Cell<Option<Accion>>,
    /// El respaldo leído, mientras se confirma.
    respaldo: RefCell<Option<Datos>>,
    /// El respaldo de otro equipo, mientras se escribe su código.
    pub respaldo_cerrado: RefCell<Option<PathBuf>>,
    /// El código en pantalla, hasta que se confirma.
    pub codigo: RefCell<zeroize::Zeroizing<String>>,
    /// La ventana para guardar el PDF del código está abierta.
    pub guardando: Cell<bool>,
    pub simulacion: RefCell<Option<Simulacion>>,
    /// La factura leída, mientras se elige una línea.
    pub factura: RefCell<Factura>,
    /// Las diferencias en pantalla, y la operación cuya bitácora se ve.
    diferencias: RefCell<Vec<Cambio>>,
    bitacora: Cell<i32>,
    /// Operaciones por comparar, en el orden en que se marcaron.
    marcadas: RefCell<Vec<i32>>,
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

/// Segundos desde 1970 a fecha y hora de este equipo.
fn fecha_hora(segundos: u64) -> String {
    let utc = i64::try_from(segundos).ok().and_then(|s| chrono::DateTime::from_timestamp(s, 0));
    utc.map_or_else(String::new, |d| d.with_timezone(&chrono::Local).format("%d/%m/%Y %H:%M").to_string())
}

/// 1 si sube, -1 si baja: para el color. Lee "+$1", "−$1", "Sube $1" y "Baja $1".
fn signo(texto: &str) -> i32 {
    match texto.chars().next() {
        Some('+' | 'S') if !texto.starts_with("Se ") => 1,
        Some('−' | 'B') => -1,
        _ => 0,
    }
}

/// Qué pasó con el total, en una frase.
pub fn total_entre(antes: &Operacion, despues: &Operacion) -> String {
    let texto = |o: &Operacion| Some(importe(o, o.total)).filter(|t| !t.is_empty()).unwrap_or("sin total".into());
    let (a, d) = (texto(antes), texto(despues));
    if a == d {
        return format!("El total no cambia: {a}");
    }
    let dif = diferencia(antes.total, despues.total);
    match (dif.strip_prefix('+'), dif.strip_prefix('−')) {
        (Some(x), _) => format!("El total sube {x}: de {a} a {d}"),
        (_, Some(x)) => format!("El total baja {x}: de {a} a {d}"),
        _ => format!("Total antes: {a}. Total ahora: {d}"),
    }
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
        a.set_con_ruta(false);
        a.set_texto(texto.into());
    }

    /// Un aviso de algo recién guardado, con el botón para abrir donde quedó.
    pub fn avisar_guardado(&self, v: &Ventana, texto: &str, ruta: PathBuf) {
        self.avisar(v, texto, false);
        v.global::<Aviso>().set_con_ruta(true);
        *self.guardado.borrow_mut() = Some(ruta);
    }

    pub fn avisar_exportado(&self, v: &Ventana, r: Result<PathBuf, String>) {
        match r {
            Ok(ruta) => self.avisar_guardado(v, &format!("Guardado en {}", ruta.display()), ruta),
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
            Accion::Partida(i) => {
                // Una cantidad o un precio ya escritos no se pisan con la factura: se empieza otra.
                let c = self.captura(v);
                if !(c.cantidad.is_empty() && c.precio.is_empty()) && self.simulacion.borrow().is_none() {
                    self.nueva(v);
                }
                self.poner_partida(v, i);
            }
            Accion::Fraccion(i) => {
                self.elegir_fraccion(v, i);
                self.ir(v, 2);
            }
            Accion::NuevaCon(i) => {
                self.nueva(v);
                self.elegir_fraccion(v, i);
            }
            Accion::BorrarTodo => self.borrar_todo(v),
            Accion::Restaurar => self.restaurar(v),
            Accion::Empezar => self.empezar_de_nuevo(v),
            Accion::Salir => {
                let _ = slint::quit_event_loop();
            }
        }
    }

    pub fn ir(&self, v: &Ventana, pagina: i32) {
        let nav = v.global::<Nav>();
        nav.set_ajustes(pagina == 8);
        if pagina != 8 {
            v.global::<Tablero>().set_comparando(false);
        }
        v.global::<Tablero>().set_ver_dif(false);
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
            self.soltar(v);
        }
        self.refrescar(v);
        self.avisar(v, "Operación borrada", false);
    }

    /// La operación en pantalla ya no existe en el archivo: sigue ahí, como nueva sin guardar.
    /// No se vuelve a guardar sola mientras no se cambie.
    fn soltar(&self, v: &Ventana) {
        if self.editando.take().is_some() {
            self.sin_pendientes(v);
            v.global::<Op>().set_guardada(false);
            if let Some(s) = self.simulacion.borrow_mut().as_mut() {
                (s.editando, s.base) = (None, s.foto.captura.clone());
            }
        }
    }

    /// La carpeta elegida en Ajustes, o la de descargas.
    pub fn carpeta(&self) -> PathBuf {
        self.almacen.borrow().datos.carpeta.clone().unwrap_or_else(|| self.descargas.clone())
    }

    fn borrar_todo(&self, v: &Ventana) {
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.operaciones.clear()) {
            return self.avisar(v, &e, true);
        }
        self.soltar(v);
        self.refrescar(v);
        self.avisar(v, "Operaciones borradas", false);
    }

    fn respaldar(&self, v: &Ventana) {
        let datos = self.almacen.borrow().respaldo();
        self.avisar_exportado(v, datos.and_then(|d| exportar::escribir(&self.carpeta(), "Respaldo de Tasaria", "json", d)));
    }

    /// Lee el respaldo y pide permiso para cambiar lo guardado.
    pub fn pedir_restaurar(&self, v: &Ventana, ruta: &Path) {
        let leido = self.almacen.borrow().leer_respaldo(ruta, None);
        match leido {
            Ok(d) => self.confirmar_restaurar(v, d),
            Err(Falla::PideSecreto) => self.pedir_secreto_del_respaldo(v, ruta),
            Err(Falla::Otra(e)) => self.avisar(v, &e, true),
        }
    }

    pub fn confirmar_restaurar(&self, v: &Ventana, datos: Datos) {
        let cuantas = |n: usize| if n == 1 { "1 operación".into() } else { format!("{n} operaciones") };
        let pregunta = format!(
            "El respaldo tiene {}. Reemplaza lo guardado: {}, tus favoritas, los valores iniciales y el importador. Antes se copia lo actual en la carpeta de datos.",
            cuantas(datos.operaciones.len()),
            cuantas(self.almacen.borrow().datos.operaciones.len()),
        );
        *self.respaldo.borrow_mut() = Some(datos);
        self.preguntar(v, "¿Restaurar este respaldo?", &pregunta, "Restaurar", Accion::Restaurar);
    }

    fn restaurar(&self, v: &Ventana) {
        let Some(datos) = self.respaldo.take() else { return };
        let intacta = self.editando.get().is_none() && !self.hay_cambios(v);
        if let Err(e) = self.almacen.borrow_mut().restaurar(datos) {
            return self.avisar(v, &e, true);
        }
        self.soltar(v);
        if intacta {
            self.empezar(v);
        }
        self.mostrar_ajustes(v);
        self.refrescar(v);
        self.avisar(v, "Respaldo restaurado", false);
    }

    /// Cambia un ajuste. Una operación nueva sin tocar toma los valores nuevos.
    fn ajustar(&self, v: &Ventana, cambio: impl FnOnce(&mut Datos)) {
        let intacta = self.editando.get().is_none() && !self.hay_cambios(v);
        if let Err(e) = self.almacen.borrow_mut().cambiar(cambio) {
            return self.avisar(v, &e, true);
        }
        if intacta {
            self.empezar(v);
        }
    }

    /// Pone en pantalla los ajustes guardados.
    fn mostrar_ajustes(&self, v: &Ventana) {
        let t = v.global::<Tablero>();
        let op = v.global::<Op>();
        let almacen = self.almacen.borrow();
        let Iniciales { moneda, incoterm, pais, pagina } = &almacen.datos.iniciales;
        let lugar = |m: ModelRc<SharedString>, x: &str| m.iter().position(|y| y == x).unwrap_or(0) as i32;
        t.set_moneda_inicial(lugar(op.get_monedas(), moneda));
        t.set_incoterm_inicial(lugar(op.get_incoterms(), incoterm));
        t.set_pais_inicial(lugar(t.get_paises(), pais));
        t.set_pagina_inicial((*pagina).clamp(0, 3));
        t.set_importador(modelo(campos_importador().map(|c| {
            // En Ajustes nada es obligatorio.
            let mut campo = self.campo_pedimento(c, &almacen.datos.importador);
            campo.etiqueta = c.etiqueta.into();
            campo
        })));
        t.set_carpeta_propia(almacen.datos.carpeta.is_some());
        drop(almacen);
        t.set_carpeta_exportar(self.carpeta().display().to_string().into());
    }

    fn elegir_iniciales(&self, v: &Ventana) {
        let (t, op) = (v.global::<Tablero>(), v.global::<Op>());
        // El primer renglón de cada lista es "sin elegir".
        let texto = |m: ModelRc<SharedString>, i: i32| {
            if i > 0 { m.row_data(i as usize).unwrap_or_default().to_string() } else { String::new() }
        };
        let iniciales = Iniciales {
            moneda: texto(op.get_monedas(), t.get_moneda_inicial()),
            incoterm: texto(op.get_incoterms(), t.get_incoterm_inicial()),
            pais: texto(t.get_paises(), t.get_pais_inicial()),
            pagina: t.get_pagina_inicial(),
        };
        self.ajustar(v, |d| d.iniciales = iniciales);
    }

    // ponytail: guarda en cada tecla; si el archivo llega a pesar varios MB, guardar al salir del campo.
    fn editar_importador(&self, v: &Ventana, i: i32, texto: &str, indice: i32) {
        let Some(campo) = usize::try_from(i).ok().and_then(|i| campos_importador().nth(i)) else { return };
        let mut importador = self.almacen.borrow().datos.importador.clone();
        let campos = v.global::<Tablero>().get_importador();
        self.anotar(campo, &mut importador, (campos, i as usize), (texto, indice));
        self.ajustar(v, |d| d.importador = importador);
    }

    fn elegir_carpeta(&self, v: &Ventana, carpeta: Option<PathBuf>) {
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.carpeta = carpeta) {
            return self.avisar(v, &e, true);
        }
        self.mostrar_ajustes(v);
    }

    fn marcar_comparar(&self, v: &Ventana, id: i32) {
        let mut marcadas = self.marcadas.borrow_mut();
        if let Some(i) = marcadas.iter().position(|m| *m == id) {
            marcadas.remove(i);
        } else if marcadas.len() == 3 {
            return self.avisar(v, "Puedes comparar hasta 3 operaciones", false);
        } else {
            marcadas.push(id);
        }
        v.global::<Tablero>().set_marcadas(marcadas.len() as i32);
        drop(marcadas);
        // Fila por fila: recrear la lista perdería el desplazamiento.
        let filas = v.global::<Tablero>().get_operaciones();
        for (i, mut fila) in filas.iter().enumerate() {
            if fila.id == id {
                fila.marcada = !fila.marcada;
                filas.set_row_data(i, fila);
            }
        }
    }

    /// Las operaciones marcadas, línea por línea. La diferencia es contra la primera.
    fn comparar(&self, v: &Ventana) {
        let ops: Vec<Operacion> = self.marcadas.borrow().iter().filter_map(|id| self.operacion(*id)).collect();
        if ops.len() < 2 {
            return self.avisar(v, "Marca 2 o 3 operaciones para compararlas", false);
        }
        // Dos se ven como diferencias: la creada primero es la anterior, como un pedimento y su rectificación.
        if let [a, b] = &ops[..] {
            let (a, b) = if a.id < b.id { (a, b) } else { (b, a) };
            return self.ver_diferencias(v, "Rectificación", (a, &a.captura.nombre), (b, &b.captura.nombre));
        }
        let t = v.global::<Tablero>();
        t.set_comparadas(modelo(ops.iter().map(|o| self.fila_op(o))));
        t.set_comparacion(modelo(self.filas_comparadas(&ops)));
        t.set_comparando(true);
    }

    /// Los datos capturados y los importes de cada operación, con la diferencia contra la primera.
    fn filas_comparadas(&self, ops: &[Operacion]) -> Vec<FilaComparada> {
        let junto = |a: &str, b: &str| if a.is_empty() { String::new() } else { format!("{a} {b}").trim_end().to_string() };
        let fila_texto = |concepto: &str, dato: &dyn Fn(&Captura) -> String| FilaComparada {
            concepto: concepto.into(),
            valores: modelo(ops.iter().map(|o| ValorComparado {
                texto: Some(dato(&o.captura)).filter(|t| !t.is_empty()).unwrap_or("—".into()).into(),
                ..Default::default()
            })),
            suma: false,
        };
        let mut filas = vec![
            fila_texto("Fracción", &|c| c.fraccion.clone()),
            fila_texto("País de origen", &|c| c.pais.clone()),
            fila_texto("Fecha", &|c| c.fecha.clone()),
            fila_texto("Trato preferencial", &|c| exportar::nombre_tratado(&c.tratado).to_string()),
            fila_texto("Cantidad", &|c| junto(&con_miles(&c.cantidad), self.catalogo.unidad_de(c))),
            fila_texto("Precio unitario", &|c| junto(&con_miles(&c.precio), &c.moneda)),
            fila_texto("Tipo de cambio", &|c| junto(&c.tipo_cambio, &format!("MXN/{}", c.moneda))),
            fila_texto("Incoterm", &|c| c.incoterm.clone()),
        ];

        let importes = |dato: &dyn Fn(&Operacion) -> Option<Decimal>, concepto: &str, suma| {
            let primera = dato(&ops[0]);
            FilaComparada {
                concepto: concepto.into(),
                valores: modelo(ops.iter().enumerate().map(|(i, o)| {
                    let n = dato(o);
                    let diferencia = match (n, primera) {
                        (Some(_), Some(_)) if i > 0 => Some(diferencia(primera, n)).filter(|d| !d.is_empty()).unwrap_or("Igual".into()),
                        _ => String::new(),
                    };
                    ValorComparado {
                        // Con valor en aduana, un renglón vacío es un dato que falta.
                        texto: match n {
                            Some(n) => pesos(n).into(),
                            None if o.total.is_some() => "Falta".into(),
                            None => "—".into(),
                        },
                        signo: signo(&diferencia),
                        diferencia: diferencia.into(),
                        falta: n.is_none() && o.total.is_some(),
                    }
                })),
                suma,
            }
        };
        for (i, concepto) in exportar::CONCEPTOS.iter().enumerate() {
            filas.push(importes(&|o| o.renglones[i], concepto, i == 2));
        }
        filas.push(importes(&|o| o.total, "Total", true));
        filas
    }

    fn ver_diferencias(&self, v: &Ventana, titulo: &str, (antes, nombre_antes): (&Operacion, &str), (despues, nombre_despues): (&Operacion, &str)) {
        let t = v.global::<Tablero>();
        let filas = diferencias::comparar(&self.catalogo, antes, despues);
        t.set_dif_titulo(titulo.into());
        t.set_dif_antes(nombre_antes.into());
        t.set_dif_despues(nombre_despues.into());
        let cuantos = |calculado: bool| filas.iter().filter(|f| f.cambio && f.calculado == calculado).count();
        let uno = |n: usize, uno: &str, varios: &str| if n == 1 { format!("1 {uno}") } else { format!("{n} {varios}") };
        let (datos, importes) = (cuantos(false), cuantos(true));
        t.set_dif_resumen(
            match datos + importes {
                0 => "No hay cambios".into(),
                _ => format!("Diferencias: {} y {}", uno(datos, "dato capturado", "datos capturados"), uno(importes, "importe", "importes")),
            }
            .into(),
        );
        t.set_dif_total(total_entre(antes, despues).into());
        t.set_dif_signo(signo(&diferencia(antes.total, despues.total)));
        t.set_dif_paso(0);
        t.set_dif_pasos(0);
        *self.diferencias.borrow_mut() = filas;
        self.filtrar_diferencias(v);
        t.set_ver_dif(true);
    }

    fn filtrar_diferencias(&self, v: &Ventana) {
        let t = v.global::<Tablero>();
        let todo = t.get_dif_todo();
        let mut lineas: Vec<LineaDif> = Vec::new();
        let mut grupo = None;
        for f in self.diferencias.borrow().iter().filter(|f| todo || f.cambio) {
            let seccion = if grupo == Some(f.calculado) {
                ""
            } else if f.calculado {
                "Importes calculados"
            } else {
                "Datos capturados"
            };
            grupo = Some(f.calculado);
            lineas.push(LineaDif {
                seccion: seccion.into(),
                concepto: f.concepto.as_str().into(),
                antes: f.antes.as_str().into(),
                despues: f.despues.as_str().into(),
                nota: f.nota.as_str().into(),
                cambio: f.cambio,
                signo: signo(&f.nota),
            });
        }
        t.set_dif_lineas(modelo(lineas));
    }

    /// Abre la bitácora de una operación guardada en su último cambio.
    fn historial(&self, v: &Ventana, id: i32) {
        let Some(o) = self.operacion(id).filter(|o| !o.anteriores.is_empty()) else {
            return self.avisar(v, "Esta operación no tiene cambios guardados", false);
        };
        self.bitacora.set(id);
        self.mostrar_cambio(v, &o, o.anteriores.len());
    }

    /// El cambio número `paso`, desde 1: lo que había antes de él y lo que dejó.
    fn mostrar_cambio(&self, v: &Ventana, o: &Operacion, paso: usize) {
        let n = o.anteriores.len();
        let paso = paso.clamp(1, n);
        let (a, b) = (&o.anteriores[paso - 1], o.anteriores.get(paso).unwrap_or(o));
        let nombre = |o: &Operacion| format!("Guardada el {}", fecha_hora(o.guardada));
        self.ver_diferencias(v, "Cambios guardados", (a, &nombre(a)), (b, &nombre(b)));
        let t = v.global::<Tablero>();
        t.set_dif_resumen(format!("Cambio {paso} de {n}. {}", t.get_dif_resumen()).into());
        t.set_dif_paso(paso as i32);
        t.set_dif_pasos(n as i32);
    }

    fn mover_cambio(&self, v: &Ventana, pasos: i32) {
        let paso = v.global::<Tablero>().get_dif_paso() + pasos;
        if let Some(o) = self.operacion(self.bitacora.get()).filter(|o| !o.anteriores.is_empty()) {
            self.mostrar_cambio(v, &o, paso.max(1) as usize);
        }
    }

    /// Cuántos cambios tiene la operación en pantalla.
    pub fn mostrar_cambios(&self, v: &Ventana) {
        let n = self.editando.get().and_then(|id| self.operacion(id)).map_or(0, |o| o.anteriores.len());
        v.global::<Op>().set_cambios(n as i32);
    }

    fn simular(&self, v: &Ventana) {
        // Lo pendiente se guarda antes: durante la simulación no se guarda nada solo.
        self.autoguardar(v, false);
        if self.liquidacion.borrow().as_ref().is_none_or(|l| l.renglones[2].importe.is_none()) {
            return self.avisar(v, "Captura la cantidad, el precio y el tipo de cambio antes de simular", false);
        }
        let foto = self.foto(self.captura(v));
        let base = self.base.borrow().clone();
        v.global::<Op>().set_sim_resumen(total_entre(&foto, &foto).into());
        *self.simulacion.borrow_mut() = Some(Simulacion { foto, editando: self.editando.get(), base });
        v.global::<Op>().set_simulando(true);
    }

    fn ver_simulacion(&self, v: &Ventana) {
        let Some(base) = self.simulacion.borrow().as_ref().map(|s| s.foto.clone()) else { return };
        let ahora = self.foto(self.captura(v));
        self.ver_diferencias(v, "Simulación", (&base, "Como estaba"), (&ahora, "Con tus cambios"));
    }

    fn salir_simulacion(&self, v: &Ventana) {
        let Some(s) = self.simulacion.take() else { return };
        self.poner(v, &s.foto.captura);
        self.editando.set(s.editando);
        *self.base.borrow_mut() = s.base;
        v.global::<Op>().set_guardada(s.editando.is_some());
        self.mostrar_cambios(v);
    }

    pub fn cargar_factura(&self, v: &Ventana, ruta: &Path) {
        let factura = match factura::leer(ruta) {
            Ok(f) => f,
            Err(e) => return self.avisar(v, &e, true),
        };
        let op = v.global::<Op>();
        let o = |t: &str, si_no: &str| if t.is_empty() { si_no.to_string() } else { t.to_string() };
        op.set_partidas(modelo(factura.lineas.iter().map(|l| Partida {
            descripcion: o(&l.descripcion, "Sin descripción").into(),
            detalle: format!("{} {} × {} {}", o(&con_miles(&l.cantidad), "sin cantidad"), l.unidad, o(&con_miles(&l.precio), "sin precio"), l.moneda).into(),
        })));
        *self.factura.borrow_mut() = factura;
        op.set_ver_partidas(true);
    }

    fn usar_partida(&self, v: &Ventana, i: i32) {
        v.global::<Op>().set_ver_partidas(false);
        v.invoke_enfocar();
        let accion = Accion::Partida(i.max(0) as usize);
        if self.simulacion.borrow().is_none() {
            self.con_permiso(v, accion);
        } else {
            self.hacer(v, accion);
        }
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
        // Las comparaciones son una foto: con otras operaciones ya no valen.
        t.set_comparando(false);
        t.set_ver_dif(false);
        self.mostrar_cambios(v);
        let almacen = self.almacen.borrow();
        let ops = &almacen.datos.operaciones;

        let cuantas = |estado| ops.iter().filter(|o| o.estado() == estado).count().to_string();
        t.set_todas(ops.len().to_string().into());
        t.set_completas(cuantas(0).into());
        t.set_parciales(cuantas(1).into());
        t.set_sin_total(cuantas(2).into());
        let suma = sumar(ops.iter().filter(|o| o.estado() == 0).filter_map(|o| o.total));
        t.set_suma_completas(pesos(suma).into());
        {
            let mut marcadas = self.marcadas.borrow_mut();
            marcadas.retain(|id| ops.iter().any(|o| o.id == *id));
            t.set_marcadas(marcadas.len() as i32);
        }

        let mut recientes: Vec<&Operacion> = ops.iter().collect();
        recientes.sort_by_key(|o| std::cmp::Reverse((o.guardada, o.id)));
        t.set_recientes(modelo(recientes.iter().take(5).map(|o| self.fila_op(o))));

        // Solo operaciones con total: sin él, los renglones no están completos.
        // Un renglón sin dato en alguna es una suma parcial, nunca un cero.
        let con_total: Vec<&Operacion> = ops.iter().filter(|o| o.total.is_some()).collect();
        t.set_desglose(if con_total.is_empty() {
            modelo([])
        } else {
            barras(
                (3..9)
                    .map(|i| {
                        let con_dato: Vec<Decimal> = con_total.iter().filter_map(|o| o.renglones[i]).collect();
                        let n = sumar(con_dato.iter().copied());
                        let valor = match con_dato.len() {
                            // "$0.00 parcial" se leería como cero.
                            c if c < con_total.len() && n.is_zero() => "Falta".into(),
                            c if c < con_total.len() => format!("{} parcial", pesos(n)),
                            _ => pesos(n),
                        };
                        (exportar::CONCEPTOS[i].to_string(), n, valor)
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
            marcada: self.marcadas.borrow().contains(&o.id),
            cambios: o.anteriores.len() as i32,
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
        t.set_detalle_reglas(self.filas_reglas(&fila.fraccion, &fila.nico));
        t.set_detalle_cuota(self.catalogo.resumen_cuota(&fila.fraccion).into());
        t.set_detalle(fila);
    }

    fn usar_fraccion(&self, v: &Ventana, fraccion: &str, nico: &str) {
        let Some(i) = self.catalogo.posicion(fraccion, nico) else { return };
        let actual = self.seleccion.borrow().fraccion;
        match actual {
            None => self.hacer(v, Accion::Fraccion(i)),
            // Elegirla otra vez borraría lo capturado.
            Some(a) if a == i => self.ir(v, 2),
            // La operación se guarda sola: sin permiso, un clic cambiaría algo ya guardado.
            Some(a) => {
                let pregunta = format!(
                    "La operación abierta usa la {}. Con la {fraccion} se borran los importes y el bien de IEPS que escribiste.",
                    self.catalogo.registros[a].fila.fraccion
                );
                self.preguntar(v, "¿Cambiar la fracción?", &pregunta, "Cambiar", Accion::Fraccion(i));
            }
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
        let palabras: Vec<&str> = texto.split_whitespace().collect();
        let con_clave = a.aduanas.iter().map(|(clave, nombre)| (clave.as_str(), nombre.as_str()));
        let sin_clave = a.aduanas_sin_clave.iter().map(|nombre| ("", nombre.as_str()));
        let t = v.global::<Tablero>();
        t.set_sel_aduana(0);
        t.set_aduanas(modelo(
            con_clave
                .chain(sin_clave)
                .filter(|(clave, nombre)| {
                    let todo = normaliza(&format!("{clave} {nombre}"));
                    palabras.iter().all(|p| todo.contains(p))
                })
                .map(|(clave, nombre)| {
                    // El Anexo 22 escribe "nombre, municipio, estado", y a veces menos.
                    let (resto, estado) = nombre.rsplit_once(", ").unwrap_or((nombre, ""));
                    let (nombre, municipio) = resto.rsplit_once(", ").unwrap_or((resto, ""));
                    FilaAduana { clave: clave.into(), nombre: nombre.into(), municipio: municipio.into(), estado: estado.into() }
                }),
        ));
    }

    /// Pone el Incoterm en la operación en curso.
    fn usar_incoterm(&self, v: &Ventana, i: i32) {
        // En la lista del cálculo, el primer renglón es "Elegir".
        v.global::<Op>().set_incoterm(i + 1);
        self.calcular(v);
        self.ir(v, 2);
    }

    /// Pone la aduana en el pedimento de la operación en curso y lo muestra.
    fn usar_aduana(&self, v: &Ventana, clave: &str, campo: &str) {
        if clave.is_empty() {
            return;
        }
        self.pedimento.borrow_mut().insert(campo.into(), clave.into());
        self.mostrar_pedimento(v);
        self.ir(v, 2);
        v.global::<Op>().set_ver_pedimento(true);
        let cual = if campo == "aduana_entrada" { "entrada" } else { "despacho" };
        self.avisar(v, &format!("Aduana de {cual}: {clave}"), false);
    }

    fn exportar_csv(&self, v: &Ventana) {
        let texto = {
            let almacen = self.almacen.borrow();
            if almacen.datos.operaciones.is_empty() {
                return self.avisar(v, "Aún no hay operaciones que exportar", false);
            }
            exportar::csv(&almacen.datos.operaciones, |o| self.catalogo.unidad_de(&o.captura))
        };
        self.avisar_exportado(v, exportar::escribir(&self.carpeta(), "Operaciones de Tasaria", "csv", &texto));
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

    fn elegir_paleta(&self, v: &Ventana, paleta: i32) {
        v.global::<Tema>().set_paleta(paleta);
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.paleta = paleta) {
            self.avisar(v, &e, true);
        }
    }

    fn elegir_letra(&self, v: &Ventana, letra: i32) {
        v.global::<Tema>().set_talla(letra);
        if let Err(e) = self.almacen.borrow_mut().cambiar(|d| d.letra = letra) {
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
        v.global::<Op>().set_unidades(modelo(
            std::iter::once("Unidad").chain(c.anexo22.unidades.iter().map(|(_, n)| n.as_str())).map(SharedString::from),
        ));
        t.set_paises(modelo(
            std::iter::once("Ninguno").chain(c.paises.iter().map(String::as_str)).map(SharedString::from),
        ));
        t.set_incoterms(modelo(c.incoterms.iter().zip(&c.incoterms_detalle).map(
            |((codigo, [flete, seguro, otros]), detalle)| FilaIncoterm {
                codigo: codigo.as_str().into(),
                nombre: detalle.split_once(": ").map_or("", |(n, _)| n).into(),
                flete: *flete,
                seguro: *seguro,
                otros: *otros,
                detalle: detalle.split_once(": ").map_or(detalle.as_str(), |(_, d)| d).into(),
            },
        )));
        let [con_cuota, listado, solo_listado, solo_app] = c.conteo_cuotas();
        let [tasas, reguladas] = c.conteo_reglas();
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
            fila("Tasas de T-MEC, TLCUEM y TIPAT", "22/06/2026", tasas, "Fuente oficial", false),
            fila("Permisos y NOM de Economía", "24/11/2026", reguladas, "Solo una dependencia", true),
            fila("Incoterms", "Sin fecha", c.incoterms.len(), "Sin validar", true),
            fila("Países", "Sin fecha", c.paises.len(), "Sin validar", true),
            fila("Aduanas y secciones", "23/11/2026", c.anexo22.aduanas.len() + c.anexo22.aduanas_sin_clave.len(), "Fuente oficial", false),
        ]));
        t.set_pendientes(modelo(
            [
                "Permisos y NOM: solo los de la Secretaría de Economía. Faltan Salud, SADER, SEMARNAT, SEDENA y otras.".to_string(),
                "DTA: falta la cuota mínima de 2027.".into(),
                format!("Cuotas: {solo_listado} fracciones del listado de la SE no tienen detalle en la app."),
                "Tratados: solo T-MEC, TLCUEM y TIPAT. Los demás se capturan.".into(),
                format!("Cuotas: {solo_app} fracciones de la app no figuran en el listado de la SE."),
                "IVA, PRV y CNT: falta que un agente aduanal los valide.".into(),
            ]
            .map(SharedString::from),
        ));
        t.set_version(env!("CARGO_PKG_VERSION").into());
        t.set_ruta_datos(self.almacen.borrow().ruta().display().to_string().into());
        self.buscar_cuotas(v);
        self.buscar_aduanas(v, "");
    }
}

/// Registra una respuesta de la ventana. No la mantiene viva: si ya se cerró, no hace nada.
macro_rules! al {
    ($de:ident, $registrar:ident, |$app:ident, $v:ident $(, $arg:ident)*| $cuerpo:expr) => {{
        let ($app, debil) = ($app.clone(), $v.as_weak());
        $v.global::<$de>().$registrar(move |$($arg),*| {
            if let Some($v) = debil.upgrade() {
                $cuerpo
            }
        });
    }};
}

/// La pantalla del cálculo, el pedimento, la factura y la simulación.
fn conectar_operacion(v: &Ventana, app: &Rc<App>) {
    al!(Nav, on_ir, |app, v, pagina| app.ir(&v, pagina));
    al!(Op, on_buscar, |app, v, consulta| app.buscar(&v, &consulta));
    al!(Op, on_usar, |app, v, fila| app.usar(&v, fila));
    al!(Op, on_buscar_pais, |app, v, texto| app.buscar_pais(&v, &texto));
    al!(Op, on_usar_pais, |app, v, fila| app.usar_pais(&v, fila));
    al!(Op, on_dejar_pais, |app, v| app.dejar_pais(&v));
    al!(Op, on_calcular, |app, v| app.calcular(&v));
    al!(Op, on_nueva, |app, v| app.con_permiso(&v, Accion::Nueva));
    al!(Op, on_guardar, |app, v| app.guardar(&v));
    al!(Op, on_autoguardar, |app, v| app.autoguardar(&v, true));
    al!(Op, on_exportar, |app, v| app.exportar_liquidacion(&v));
    al!(Op, on_exportar_pedimento, |app, v| app.exportar_pedimento(&v));
    al!(Op, on_editar_pedimento, |app, v, grupo, i, texto, indice| app.editar_pedimento(&v, (grupo, i), &texto, indice));
    al!(Op, on_ver_cambios, |app, v| {
        if let Some(id) = app.editando.get() {
            app.historial(&v, id)
        }
    });
    al!(Op, on_simular, |app, v| app.simular(&v));
    al!(Op, on_ver_simulacion, |app, v| app.ver_simulacion(&v));
    al!(Op, on_salir_simulacion, |app, v| app.salir_simulacion(&v));
    al!(Op, on_usar_partida, |app, v, i| app.usar_partida(&v, i));
    al!(Op, on_leer_factura, |app, v| {
        let (app, debil) = (app.clone(), v.as_weak());
        let _ = slint::spawn_local(async move {
            let dialogo = rfd::AsyncFileDialog::new()
                .set_title("Leer una factura")
                .add_filter("Factura: CFDI, Excel o CSV", &["xml", "xlsx", "csv"]);
            if let (Some(archivo), Some(v)) = (dialogo.pick_file().await, debil.upgrade()) {
                app.cargar_factura(&v, archivo.path());
            }
        });
    });
    al!(Op, on_marcar_favorita, |app, v| {
        let fila = app.seleccion.borrow().fraccion.map(|i| app.catalogo.registros[i].fila.clone()).unwrap_or_default();
        app.marcar(&v, &fila.fraccion, &fila.nico)
    });
}

/// Las operaciones guardadas: filtrar, abrir, borrar, comparar y bitácora.
fn conectar_operaciones(v: &Ventana, app: &Rc<App>) {
    al!(Tablero, on_historial, |app, v, id| app.historial(&v, id));
    al!(Tablero, on_dif_mover, |app, v, pasos| app.mover_cambio(&v, pasos));
    al!(Tablero, on_dif_filtrar, |app, v| app.filtrar_diferencias(&v));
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
    al!(Tablero, on_marcar_comparar, |app, v, id| app.marcar_comparar(&v, id));
    al!(Tablero, on_comparar, |app, v| app.comparar(&v));
}

/// Tarifa, favoritas, cuotas, aduanas e Incoterms.
fn conectar_consultas(v: &Ventana, app: &Rc<App>) {
    al!(Tablero, on_buscar_tarifa, |app, v, texto| app.buscar_tarifa(&v, &texto));
    al!(Tablero, on_ver_fraccion, |app, v, i| app.ver_fraccion(&v, i));
    al!(Tablero, on_usar_fraccion, |app, v, f, n| app.usar_fraccion(&v, &f, &n));
    al!(Tablero, on_nueva_con, |app, v, f, n| {
        if let Some(i) = app.catalogo.posicion(&f, &n) {
            app.con_permiso(&v, Accion::NuevaCon(i));
        }
    });
    al!(Tablero, on_marcar, |app, v, f, n| app.marcar(&v, &f, &n));
    al!(Tablero, on_buscar_cuotas, |app, v| app.buscar_cuotas(&v));
    al!(Tablero, on_buscar_aduanas, |app, v, texto| app.buscar_aduanas(&v, &texto));
    al!(Tablero, on_usar_incoterm, |app, v, i| app.usar_incoterm(&v, i));
    al!(Tablero, on_usar_aduana, |app, v, clave, entrada| {
        app.usar_aduana(&v, &clave, if entrada { "aduana_entrada" } else { "aduana_despacho" })
    });
}

/// Ajustes: apariencia, valores iniciales, importador y aviso de versiones.
fn conectar_ajustes(v: &Ventana, app: &Rc<App>) {
    al!(Tablero, on_elegir_tema, |app, v, modo| app.elegir_tema(&v, modo));
    al!(Tablero, on_elegir_quieto, |app, v, quieto| app.elegir_quieto(&v, quieto));
    al!(Tablero, on_elegir_paleta, |app, v, i| app.elegir_paleta(&v, i));
    al!(Tablero, on_elegir_letra, |app, v, i| app.elegir_letra(&v, i));
    al!(Tablero, on_elegir_iniciales, |app, v| app.elegir_iniciales(&v));
    al!(Tablero, on_editar_importador, |app, v, i, texto, indice| app.editar_importador(&v, i, &texto, indice));
    // Sin `al!`: no usa la app.
    let debil = v.as_weak();
    v.global::<Tablero>().on_buscar_version(move || {
        if let Some(v) = debil.upgrade() {
            buscar_version(&v);
        }
    });
    al!(Tablero, on_elegir_avisar_versiones, |app, v, activo| {
        let r = app.almacen.borrow_mut().cambiar(|d| d.avisar_versiones = activo);
        let t = v.global::<Tablero>();
        if let Err(e) = r {
            t.set_avisar_versiones(!activo);
            return app.avisar(&v, &e, true);
        }
        if activo {
            buscar_version(&v);
        } else {
            t.set_version_nueva(Default::default());
            t.set_consulta_version(Default::default());
        }
    });
}

/// Respaldo, carpetas y borrado de las operaciones.
fn conectar_archivos(v: &Ventana, app: &Rc<App>) {
    al!(Tablero, on_respaldar, |app, v| app.respaldar(&v));
    al!(Tablero, on_restaurar, |app, v| {
        let (app, debil) = (app.clone(), v.as_weak());
        let _ = slint::spawn_local(async move {
            let dialogo = rfd::AsyncFileDialog::new().set_title("Restaurar un respaldo").add_filter("Respaldo de Tasaria", &["json"]);
            if let (Some(archivo), Some(v)) = (dialogo.pick_file().await, debil.upgrade()) {
                app.pedir_restaurar(&v, archivo.path());
            }
        });
    });
    al!(Tablero, on_elegir_carpeta, |app, v| {
        let (app, debil) = (app.clone(), v.as_weak());
        let _ = slint::spawn_local(async move {
            let dialogo = rfd::AsyncFileDialog::new().set_title("Carpeta para los archivos exportados").set_directory(app.carpeta());
            if let (Some(carpeta), Some(v)) = (dialogo.pick_folder().await, debil.upgrade()) {
                app.elegir_carpeta(&v, Some(carpeta.path().to_path_buf()));
            }
        });
    });
    al!(Tablero, on_usar_descargas, |app, v| app.elegir_carpeta(&v, None));
    al!(Tablero, on_abrir_datos, |app, v| {
        let ruta = app.almacen.borrow().ruta().parent().map(Path::to_path_buf).unwrap_or_default();
        if let Err(e) = abrir_carpeta(&ruta) {
            app.avisar(&v, &format!("No se pudo abrir la carpeta: {e}"), true);
        }
    });
    al!(Tablero, on_borrar_todo, |app, v| {
        let n = app.almacen.borrow().datos.operaciones.len();
        if n == 0 {
            return app.avisar(&v, "No hay operaciones que borrar", false);
        }
        let titulo = if n == 1 { "¿Borrar tu operación?".into() } else { format!("¿Borrar tus {n} operaciones?") };
        let texto = "No se puede deshacer. Los respaldos y los archivos exportados no se borran.";
        app.preguntar(&v, &titulo, texto, "Borrar todo", Accion::BorrarTodo);
    });
}

/// Código de recuperación y contraseña.
fn conectar_seguridad(v: &Ventana, app: &Rc<App>) {
    al!(Seguro, on_aceptar, |app, v| app.aceptar_seguridad(&v));
    al!(Seguro, on_cancelar, |app, v| app.cancelar_seguridad(&v));
    al!(Seguro, on_guardar_hoja, |app, v| {
        let (app, debil) = (app.clone(), v.as_weak());
        let _ = slint::spawn_local(async move {
            if app.guardando.replace(true) {
                return;
            }
            let dialogo = rfd::AsyncFileDialog::new()
                .set_title("Guardar el código de recuperación")
                .set_directory(app.carpeta())
                .set_file_name("Código de recuperación de Tasaria.pdf")
                .add_filter("PDF", &["pdf"]);
            let elegido = dialogo.save_file().await;
            app.guardando.set(false);
            if let (Some(archivo), Some(v)) = (elegido, debil.upgrade()) {
                v.global::<Seguro>().set_error("".into());
                app.guardar_hoja(&v, archivo.path());
            }
        });
    });
    al!(Seguro, on_empezar, |app, v| app.pedir_empezar(&v));
    al!(Seguro, on_copiado, |app, v| app.avisar(&v, "Código copiado. Pégalo en un lugar seguro.", false));
    al!(Seguro, on_codigo_nuevo, |app, v| app.pedir_seguridad(&v, modo::CODIGO));
    al!(Seguro, on_cambiar_contrasena, |app, v| app.pedir_seguridad(&v, modo::CONTRASENA));
    al!(Seguro, on_quitar_contrasena, |app, v| app.pedir_seguridad(&v, modo::QUITAR));
}

/// El aviso, el diálogo y el tour.
fn conectar_avisos(v: &Ventana, app: &Rc<App>) {
    al!(Aviso, on_abrir, |app, v| {
        let Some(ruta) = app.guardado.borrow().clone() else { return };
        // De un archivo se abre su carpeta, no el archivo.
        let carpeta = if ruta.is_dir() { ruta.as_path() } else { ruta.parent().unwrap_or(&ruta) };
        if let Err(e) = abrir_carpeta(carpeta) {
            app.avisar(&v, &format!("No se pudo abrir la carpeta: {e}"), true);
        }
    });
    al!(Tour, on_cerrado, |app, v, omitido| {
        let r = app.almacen.borrow_mut().cambiar(|d| d.tour_visto = true);
        match r {
            Err(e) => app.avisar(&v, &e, true),
            Ok(()) if omitido => app.avisar(&v, "Para ver el tour, ve a Ajustes → Tour.", false),
            Ok(()) => {}
        }
    });
    al!(Aviso, on_cancelar, |app, v| {
        app.pendiente.set(None);
        app.respaldo.take();
        v.global::<Aviso>().set_abierto(false);
    });
    al!(Aviso, on_confirmar, |app, v| {
        v.global::<Aviso>().set_abierto(false);
        if let Some(accion) = app.pendiente.take() {
            app.hacer(&v, accion);
        }
    });
}

pub fn conectar(v: &Ventana, catalogo: Catalogo, (almacen, error): (Almacen, Option<String>), carpeta: PathBuf) -> Rc<App> {
    let app = Rc::new(App {
        cuotas: catalogo.lista_cuotas(),
        catalogo,
        almacen: RefCell::new(almacen),
        descargas: carpeta,
        seleccion: RefCell::default(),
        filas: Rc::default(),
        liquidacion: RefCell::default(),
        base: RefCell::default(),
        editando: Cell::new(None),
        conservar: Cell::default(),
        vista: RefCell::default(),
        guardado: RefCell::default(),
        consultado: Cell::default(),
        pedimento: RefCell::default(),
        pendiente: Cell::new(None),
        respaldo: RefCell::default(),
        respaldo_cerrado: RefCell::default(),
        codigo: RefCell::default(),
        guardando: Cell::default(),
        simulacion: RefCell::default(),
        factura: RefCell::default(),
        diferencias: RefCell::default(),
        bitacora: Cell::default(),
        marcadas: RefCell::default(),
        tarifa: Rc::default(),
    });
    let (op, t) = (v.global::<Op>(), v.global::<Tablero>());
    op.set_filas(app.filas.clone().into());
    t.set_tarifa(app.tarifa.clone().into());

    conectar_operacion(v, &app);
    conectar_operaciones(v, &app);
    conectar_consultas(v, &app);
    conectar_ajustes(v, &app);
    conectar_archivos(v, &app);
    conectar_seguridad(v, &app);
    conectar_avisos(v, &app);

    let (cierre, debil) = (app.clone(), v.as_weak());
    v.window().on_close_requested(move || {
        let Some(v) = debil.upgrade() else { return CloseRequestResponse::HideWindow };
        cierre.autoguardar(&v, false);
        // Solo queda algo si es una simulación o si no se pudo guardar.
        if cierre.hay_cambios(&v) {
            cierre.preguntar(&v, "Hay cambios sin guardar", "Si sales, se pierde lo que escribiste en esta operación.", "Salir sin guardar", Accion::Salir);
            CloseRequestResponse::KeepWindowShown
        } else {
            CloseRequestResponse::HideWindow
        }
    });

    app.poner_catalogos(v);
    app.cargar(v);
    app.mostrar_seguridad(v, error);
    app
}

impl App {
    /// Pone en pantalla lo guardado: al iniciar, y otra vez cuando se abre con el código.
    pub fn cargar(&self, v: &Ventana) {
        let (app, t) = (self, v.global::<Tablero>());
        let (tema, quieto, paleta, letra, pagina) = {
            let d = &app.almacen.borrow().datos;
            (d.tema, d.quieto, d.paleta, d.letra, d.iniciales.pagina.clamp(0, 3))
        };
        t.set_tema(tema);
        t.set_quieto(quieto);
        v.global::<Tema>().set_quieto(quieto);
        v.global::<Tema>().set_paleta(paleta.clamp(0, 4));
        v.global::<Tema>().set_talla(letra.clamp(0, 2));
        if tema != 0 {
            v.global::<Tema>().invoke_elegir(tema);
        }
        app.mostrar_ajustes(v);
        app.empezar(v);
        app.refrescar(v);
        if pagina != 0 {
            app.ir(v, pagina);
        }
        // El tour sale solo una vez, cuando los datos ya están abiertos.
        let (abierto, visto) = {
            let almacen = app.almacen.borrow();
            (almacen.estado() == Estado::Abierto, almacen.datos.tour_visto)
        };
        let avisar = app.almacen.borrow().datos.avisar_versiones;
        t.set_avisar_versiones(avisar);
        if abierto && avisar && !app.consultado.replace(true) {
            buscar_version(v);
        }
        v.global::<Tour>().set_paso(-1);
        if abierto && !visto {
            v.global::<Tour>().invoke_empezar();
        }
    }
}

const BUSCANDO: &str = "Buscando…";

/// Pregunta por la última versión sin detener la ventana.
fn buscar_version(v: &Ventana) {
    // Una consulta a la vez, aunque se pulse el botón muchas veces.
    if v.global::<Tablero>().get_consulta_version() == BUSCANDO {
        return;
    }
    v.global::<Tablero>().set_consulta_version(BUSCANDO.into());
    let ventana = v.as_weak();
    std::thread::spawn(move || {
        // Un fallo dentro de la librería cuenta como "no se pudo consultar".
        let publicada = std::panic::catch_unwind(version::ultima).unwrap_or_default();
        // Si la app ya se cerró, no hay a quién avisar.
        let _ = ventana.upgrade_in_event_loop(move |v| {
            // Si la persona apagó el aviso mientras tanto, la respuesta se descarta.
            if v.global::<Tablero>().get_consulta_version() == BUSCANDO {
                mostrar_version(&v, publicada.as_deref());
            }
        });
    });
}

pub fn mostrar_version(v: &Ventana, publicada: Option<&str>) {
    let t = v.global::<Tablero>();
    let nueva = publicada.and_then(|p| version::posterior(p, env!("CARGO_PKG_VERSION")));
    t.set_consulta_version(match (publicada, &nueva) {
        (None, _) => "No se pudo consultar. Revisa tu conexión.".into(),
        (_, Some(n)) => format!("Hay una versión nueva: {n}.").into(),
        _ => "Tienes la última versión.".into(),
    });
    t.set_version_nueva(nueva.unwrap_or_default().into());
}

/// Abre una carpeta en el administrador de archivos del sistema.
fn abrir_carpeta(ruta: &Path) -> std::io::Result<()> {
    let programa = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    std::fs::create_dir_all(ruta)?;
    std::process::Command::new(programa).arg(ruta).spawn().map(|_| ())
}
