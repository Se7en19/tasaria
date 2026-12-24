//! La operación que se está capturando: lectura del formulario, cálculo, guardar y abrir.
use crate::almacen::{Captura, Operacion};
use crate::app::{Accion, App, total_entre};
use crate::calculo::{Entrada, Estado, Gasto, anio, liquidar, miles, numero, pesos};
use crate::factura;
use crate::pedimento::{self, Tipo};
use crate::unidades;
use crate::{CampoPedimento, Fila, FilaRegla, GrupoPedimento, Linea, Op, Ventana, exportar};
use rust_decimal::Decimal;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

const SIMULANDO: &str = "Guarda la simulación o sal de ella antes de exportar.";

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

fn indice(lista: ModelRc<SharedString>, codigo: &str) -> i32 {
    lista.iter().position(|x| x == codigo).unwrap_or(0) as i32
}

/// Los importes en cero siguen valiendo cuando cambia la base ("no aplica", "exenta").
fn es_cero(texto: &str) -> bool {
    matches!(numero(texto), Ok(Some(n)) if n.is_zero())
}

fn capturas(op: &Op) -> [SharedString; 4] {
    [op.get_captura_igi(), op.get_captura_cuota(), op.get_captura_ieps(), op.get_captura_dta()]
}

fn poner_capturas(op: &Op, [igi, cuota, ieps, dta]: [SharedString; 4]) {
    op.set_captura_igi(igi);
    op.set_captura_cuota(cuota);
    op.set_captura_ieps(ieps);
    op.set_captura_dta(dta);
}

/// Lo que depende de la mercancía elegida.
fn limpiar_mercancia(op: &Op) {
    poner_capturas(op, Default::default());
    op.set_bien(0);
    op.set_cantidad_ieps(SharedString::new());
    op.set_cantidad_tarifa(SharedString::new());
}

impl App {
    fn leer_entrada(&self, v: &Ventana) -> Entrada {
        let op = v.global::<Op>();
        let sel = self.seleccion.borrow();

        let (cantidad, error) = leer(op.get_cantidad(), true);
        op.set_error_cantidad(error);
        let (precio, error) = leer(op.get_precio(), true);
        op.set_error_precio(error);
        let moneda = opcion(op.get_monedas(), op.get_moneda());
        let (tipo_cambio, error) = leer(op.get_tipo_cambio(), true);
        op.set_error_tipo_cambio(error);
        let (anio, error) = match anio(&op.get_fecha()) {
            Ok(a) => (a, SharedString::new()),
            Err(e) => (None, e.into()),
        };
        op.set_error_fecha(error);

        let incoterm = opcion(op.get_incoterms(), op.get_incoterm());
        let suma = self
            .catalogo
            .incoterms
            .iter()
            .find(|(c, _)| *c == incoterm)
            .map_or([true; 3], |(_, s)| *s);

        let gasto = |importe, indice, tc| {
            let (importe, error) = leer(importe, false);
            let (tipo_cambio, error_tc) = leer(tc, true);
            let moneda = opcion(op.get_monedas(), indice);
            (Gasto { importe, moneda, tipo_cambio }, error, error_tc)
        };
        let (flete, e, et) = gasto(op.get_flete(), op.get_moneda_flete(), op.get_tc_flete());
        op.set_error_flete(e);
        op.set_error_tc_flete(et);
        let (seguro, e, et) = gasto(op.get_seguro(), op.get_moneda_seguro(), op.get_tc_seguro());
        op.set_error_seguro(e);
        op.set_error_tc_seguro(et);
        let (otros, e, et) = gasto(op.get_otros(), op.get_moneda_otros(), op.get_tc_otros());
        op.set_error_otros(e);
        op.set_error_tc_otros(et);

        let nota = |i: usize| -> SharedString {
            if incoterm.is_empty() || suma[i] {
                SharedString::new()
            } else {
                format!("No se suma: con {incoterm} ya va en el precio.").into()
            }
        };
        op.set_nota_flete(nota(0));
        op.set_nota_seguro(nota(1));
        op.set_nota_otros(nota(2));

        let bien = usize::try_from(op.get_bien() - 1).ok().and_then(|i| self.catalogo.bienes.get(i)).cloned();
        let (cantidad_ieps, error) = leer(op.get_cantidad_ieps(), true);
        op.set_error_cantidad_ieps(error);
        op.set_unidad_ieps(bien.as_ref().map(|b| b.unidad.as_str()).unwrap_or_default().into());

        let capturas = capturas(&op).map(|t| leer(t, false));
        op.set_errores_captura(ModelRc::new(VecModel::from(
            capturas.iter().map(|c| c.1.clone()).collect::<Vec<_>>(),
        )));

        let tratado = self.tratado(&op, sel.pais.as_deref());
        Entrada {
            mercancia: sel.fraccion.map(|i| self.catalogo.mercancia(i, sel.pais.as_deref(), &tratado, anio)),
            hay_pais: sel.pais.is_some(),
            anio,
            unidad: match cantidad {
                Some(n) if n == Decimal::ONE => unidades::singular(&self.unidad(&op)).into(),
                _ => unidades::plural(&self.unidad(&op)).into(),
            },
            cantidad,
            precio,
            moneda,
            tipo_cambio,
            incoterm,
            suma,
            gastos: [flete, seguro, otros],
            bien,
            cantidad_ieps,
            capturas: capturas.map(|c| c.0),
        }
    }

    /// Clave de la unidad de la factura, como está en la lista. Vacía si no hay ninguna.
    fn unidad(&self, op: &Op) -> String {
        let i = usize::try_from(op.get_unidad_factura() - 1).ok();
        i.and_then(|i| self.catalogo.anexo22.unidades.get(i)).map(|(clave, _)| clave.clone()).unwrap_or_default()
    }

    fn poner_unidad(&self, op: &Op, clave: &str) {
        let lugar = self.catalogo.anexo22.unidades.iter().position(|(c, _)| c == clave);
        op.set_unidad_factura(lugar.map_or(0, |i| i as i32 + 1));
    }

    /// Los textos que nombran la unidad, y la cantidad de la tarifa cuando la factura usa otra unidad.
    fn mostrar_unidad(&self, op: &Op, cantidad: Option<Decimal>) {
        let unidad = self.unidad(op);
        op.set_etiqueta_precio(match unidades::singular(&unidad) {
            "" => "Precio unitario".into(),
            u => format!("Precio por {u}").into(),
        });
        let tarifa = unidades::clave(&op.get_unidad()).filter(|t| !unidad.is_empty() && *t != unidad);
        // Con cualquier cantidad se sabe si la equivalencia existe.
        let exacta = tarifa.and_then(|t| unidades::convertir(cantidad.unwrap_or(Decimal::ONE), &unidad, t));
        op.set_unidad_tarifa(tarifa.filter(|_| exacta.is_none()).map(unidades::plural).unwrap_or_default().into());
        op.set_nota_cantidad(match (tarifa, exacta, cantidad) {
            (Some(t), Some(n), Some(_)) => format!("{} {} para la tarifa.", miles(n, n.scale()), unidades::plural(t)).into(),
            _ => SharedString::new(),
        });
        let (_, error) = leer(op.get_cantidad_tarifa(), true);
        op.set_error_cantidad_tarifa(error);
    }

    /// Clave del acuerdo elegido. Vacía con la tasa general.
    fn tratado(&self, op: &Op, pais: Option<&str>) -> String {
        let tratados = pais.map(|p| self.catalogo.tratados(p)).unwrap_or_default();
        let i = usize::try_from(op.get_tratado() - 1).ok();
        i.and_then(|i| tratados.get(i)).map(|(id, _)| id.to_string()).unwrap_or_default()
    }

    /// Pone en la lista los acuerdos que cubren al país y elige uno por su clave.
    fn poner_tratados(&self, op: &Op, clave: &str) {
        let sel = self.seleccion.borrow();
        let tratados = sel.pais.as_deref().map(|p| self.catalogo.tratados(p)).unwrap_or_default();
        let nombres = tratados.iter().map(|(_, n)| SharedString::from(*n));
        // Sin acuerdos la lista queda vacía y el renglón no pregunta.
        let nombres: Vec<_> =
            if tratados.is_empty() { Vec::new() } else { std::iter::once("Tasa general".into()).chain(nombres).collect() };
        op.set_tratados(ModelRc::new(VecModel::from(nombres)));
        op.set_tratado(tratados.iter().position(|(id, _)| *id == clave).map_or(0, |i| i as i32 + 1));
    }

    pub fn calcular(&self, v: &Ventana) {
        let op = v.global::<Op>();
        let mut entrada = self.leer_entrada(v);
        self.mostrar_unidad(&op, entrada.cantidad);
        let mut l = liquidar(&entrada);

        let aduana = l.renglones[2].importe;
        let anterior = std::mem::replace(&mut self.seleccion.borrow_mut().aduana, aduana);
        if anterior.is_some() && anterior != aduana {
            // Un importe escrito para otro valor en aduana ya no sirve.
            let textos = capturas(&op).map(|t| if es_cero(&t) { t } else { SharedString::new() });
            for (captura, texto) in entrada.capturas.iter_mut().zip(&textos) {
                if texto.is_empty() {
                    *captura = None;
                }
            }
            poner_capturas(&op, textos);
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
        let modelo = op.get_lineas();
        if modelo.row_count() == lineas.len() {
            for (i, linea) in lineas.into_iter().enumerate() {
                modelo.set_row_data(i, linea);
            }
        } else {
            op.set_lineas(ModelRc::new(VecModel::from(lineas)));
        }

        op.set_total_titulo(l.total.titulo.into());
        op.set_total_importe(l.total.importe.map_or("—".into(), |n| pesos(n).into()));
        op.set_total_nota(l.total.nota.as_str().into());
        *self.liquidacion.borrow_mut() = Some(l);
        if let Some(s) = &*self.simulacion.borrow() {
            op.set_sim_resumen(total_entre(&s.foto, &self.foto(Captura::default())).into());
        }
    }

    fn mostrar_fraccion(&self, v: &Ventana, i: Option<usize>) {
        let op = v.global::<Op>();
        let fila = i.map(|i| self.catalogo.registros[i].fila.clone()).unwrap_or_default();
        op.set_sel_clave(if fila.fraccion.is_empty() {
            SharedString::new()
        } else {
            format!("{} NICO {}", fila.fraccion, fila.nico).into()
        });
        op.set_favorita(self.es_favorita(&fila.fraccion, &fila.nico));
        op.set_regulaciones(self.filas_reglas(&fila.fraccion, &fila.nico));
        op.set_sel_descripcion(fila.descripcion);
        op.set_sel_contexto(fila.contexto);
        // La unidad de la tarifa es la de inicio; la que eligió la persona se respeta.
        let anterior = unidades::clave(&op.get_unidad()).unwrap_or_default();
        if self.unidad(&op) == anterior {
            self.poner_unidad(&op, unidades::clave(&fila.unidad).unwrap_or_default());
        }
        op.set_unidad(fila.unidad);
    }

    pub fn filas_reglas(&self, fraccion: &str, nico: &str) -> ModelRc<FilaRegla> {
        let filas = self.catalogo.regulaciones(fraccion, nico).into_iter();
        let filas = filas.map(|r| FilaRegla { titulo: r.titulo.into(), detalle: r.detalle.into() });
        ModelRc::new(VecModel::from(filas.collect::<Vec<_>>()))
    }

    pub fn buscar(&self, v: &Ventana, consulta: &str) {
        let op = v.global::<Op>();
        let halladas = self.catalogo.buscar(consulta);
        self.filas.set_vec(
            halladas.iter().map(|&i| self.catalogo.registros[i].fila.clone()).collect::<Vec<Fila>>(),
        );
        // Lo escrito ya no corresponde a la fracción elegida.
        let habia = {
            let mut sel = self.seleccion.borrow_mut();
            sel.halladas = halladas;
            sel.fraccion.take().is_some()
        };
        op.set_sel(0);
        op.set_abierto_fraccion(!consulta.is_empty());
        if habia {
            limpiar_mercancia(&op);
            self.mostrar_fraccion(v, None);
            self.calcular(v);
        }
    }

    pub fn usar(&self, v: &Ventana, fila: i32) {
        let elegida = usize::try_from(fila)
            .ok()
            .and_then(|f| self.seleccion.borrow().halladas.get(f).copied());
        if let Some(i) = elegida {
            self.elegir_fraccion(v, i);
        }
    }

    pub fn elegir_fraccion(&self, v: &Ventana, i: usize) {
        let op = v.global::<Op>();
        self.seleccion.borrow_mut().fraccion = Some(i);
        op.set_consulta(self.catalogo.registros[i].fila.fraccion.clone());
        op.set_abierto_fraccion(false);
        limpiar_mercancia(&op);
        self.mostrar_fraccion(v, Some(i));
        self.calcular(v);
    }

    /// Fija el país según el texto del campo y recalcula si cambió.
    fn fijar_pais(&self, v: &Ventana) {
        let op = v.global::<Op>();
        let pais = self.catalogo.pais(&op.get_pais()).map(String::from);
        let cambio = {
            let mut sel = self.seleccion.borrow_mut();
            let cambio = sel.pais != pais;
            sel.pais = pais;
            cambio
        };
        if cambio {
            // El trato, el IGI, la cuota y el DTA dependen del origen.
            self.poner_tratados(&op, "");
            op.set_captura_igi(SharedString::new());
            op.set_captura_cuota(SharedString::new());
            op.set_captura_dta(SharedString::new());
            self.calcular(v);
        }
    }

    pub fn buscar_pais(&self, v: &Ventana, texto: &str) {
        let op = v.global::<Op>();
        let paises = self.catalogo.buscar_paises(texto);
        op.set_paises(ModelRc::new(VecModel::from(
            paises.iter().map(SharedString::from).collect::<Vec<_>>(),
        )));
        self.seleccion.borrow_mut().paises = paises;
        op.set_sel_pais(0);
        op.set_abierto_pais(!texto.is_empty());
        op.set_error_pais(SharedString::new());
        self.fijar_pais(v);
    }

    pub fn usar_pais(&self, v: &Ventana, fila: i32) {
        let op = v.global::<Op>();
        let nombre = usize::try_from(fila)
            .ok()
            .and_then(|f| self.seleccion.borrow().paises.get(f).cloned());
        let Some(nombre) = nombre else { return };
        op.set_pais(nombre.into());
        op.set_abierto_pais(false);
        op.set_error_pais(SharedString::new());
        self.fijar_pais(v);
    }

    /// Al salir del campo: si lo escrito solo puede ser un país, se completa.
    pub fn dejar_pais(&self, v: &Ventana) {
        let op = v.global::<Op>();
        let texto = op.get_pais();
        if texto.is_empty() {
            op.set_error_pais(SharedString::new());
        } else if let Some(nombre) = self.catalogo.pais(&texto) {
            op.set_pais(nombre.into());
        } else {
            match &self.catalogo.buscar_paises(&texto)[..] {
                [unico] => op.set_pais(unico.into()),
                _ => op.set_error_pais("Elige un país de la lista.".into()),
            }
        }
        self.fijar_pais(v);
    }

    /// Llena la operación con una línea de la factura. Lo que el archivo no dice se avisa.
    pub fn poner_partida(&self, v: &Ventana, i: usize) {
        let op = v.global::<Op>();
        let factura = self.factura.borrow();
        let Some(l) = factura.lineas.get(i) else { return };
        let mut avisos: Vec<String> = Vec::new();
        op.set_cantidad(l.cantidad.as_str().into());
        op.set_precio(l.precio.as_str().into());
        op.set_cantidad_tarifa(SharedString::new());
        if l.cantidad.is_empty() || l.precio.is_empty() {
            avisos.push("Falta la cantidad o el precio.".into());
        }
        match factura::unidad(&l.unidad) {
            Some(clave) => self.poner_unidad(&op, clave),
            None if l.unidad.is_empty() => avisos.push("El archivo no dice la unidad.".into()),
            None => {
                op.set_unidad_factura(0);
                avisos.push(format!("La unidad «{}» no se reconoce: elígela.", l.unidad));
            }
        }
        if l.moneda.is_empty() {
            avisos.push("El archivo no dice la moneda: revisa la elegida.".into());
        } else {
            let moneda = indice(op.get_monedas(), &l.moneda);
            if moneda != op.get_moneda() {
                op.set_tipo_cambio(SharedString::new());
                op.set_moneda(moneda);
            }
            if moneda == 0 {
                avisos.push(format!("La moneda «{}» no está en la lista.", l.moneda));
            }
        }
        let incoterm = indice(op.get_incoterms(), &factura.incoterm);
        if incoterm > 0 {
            op.set_incoterm(incoterm);
        }
        if l.descuento {
            avisos.push("La línea trae un descuento que no se restó del precio.".into());
        }
        if factura.dudosas > 0 {
            avisos.push(format!("Filas del archivo sin leer completas: {}.", factura.dudosas));
        }
        for (clave, valor) in [("descripcion", &l.descripcion), ("factura", &factura.numero), ("factura_fecha", &factura.fecha)] {
            let mut escritos = self.pedimento.borrow_mut();
            if valor.is_empty() {
                escritos.remove(clave);
            } else {
                escritos.insert(clave.into(), valor.clone());
            }
        }
        if op.get_nombre().is_empty() {
            let nombre = format!("{} {}", factura.numero, l.descripcion);
            op.set_nombre(nombre.trim().chars().take(40).collect::<String>().into());
        }
        op.set_aviso_factura(format!("Datos de la factura: revisa cada uno. {}", avisos.join(" ")).trim().into());
        drop(factura);
        self.mostrar_pedimento(v);
        self.calcular(v);
        self.ir(v, 2);
    }

    /// Lo que hay escrito en el formulario.
    pub fn captura(&self, v: &Ventana) -> Captura {
        let op = v.global::<Op>();
        let fila = self.seleccion.borrow().fraccion.map(|i| &self.catalogo.registros[i].fila);
        let gasto = |importe: SharedString, moneda, tc: SharedString| {
            [importe.into(), opcion(op.get_monedas(), moneda), tc.into()]
        };
        Captura {
            nombre: op.get_nombre().into(),
            fraccion: fila.map(|f| f.fraccion.to_string()).unwrap_or_default(),
            nico: fila.map(|f| f.nico.to_string()).unwrap_or_default(),
            // Con el nombre del catálogo: "china" y "China" son el mismo país en los filtros.
            pais: self.catalogo.pais(&op.get_pais()).map_or_else(|| op.get_pais().into(), String::from),
            fecha: op.get_fecha().into(),
            cantidad: op.get_cantidad().into(),
            // Si es la de la tarifa, no hace falta anotarla.
            unidad: Some(self.unidad(&op)).filter(|u| unidades::clave(&op.get_unidad()) != Some(u)).unwrap_or_default(),
            cantidad_tarifa: if op.get_unidad_tarifa().is_empty() { String::new() } else { op.get_cantidad_tarifa().into() },
            precio: op.get_precio().into(),
            moneda: opcion(op.get_monedas(), op.get_moneda()),
            tipo_cambio: op.get_tipo_cambio().into(),
            incoterm: opcion(op.get_incoterms(), op.get_incoterm()),
            gastos: [
                gasto(op.get_flete(), op.get_moneda_flete(), op.get_tc_flete()),
                gasto(op.get_seguro(), op.get_moneda_seguro(), op.get_tc_seguro()),
                gasto(op.get_otros(), op.get_moneda_otros(), op.get_tc_otros()),
            ],
            importes: capturas(&op).map(Into::into),
            ieps: [
                usize::try_from(op.get_bien() - 1)
                    .ok()
                    .and_then(|i| self.catalogo.bienes.get(i))
                    .map(|b| b.clave.clone())
                    .unwrap_or_default(),
                op.get_cantidad_ieps().into(),
            ],
            tratado: self.tratado(&op, self.seleccion.borrow().pais.as_deref()),
            pedimento: self.pedimento.borrow().clone(),
        }
    }

    pub fn campo_pedimento(&self, c: &pedimento::Campo, escritos: &BTreeMap<String, String>) -> CampoPedimento {
        let valor = escritos.get(c.clave).map(String::as_str).unwrap_or_default();
        let (mut opciones, mut indice) = (Vec::new(), 0);
        if let Tipo::De(lista) = c.tipo {
            let todas = pedimento::opciones(&self.catalogo.anexo22, lista);
            indice = todas.iter().position(|(clave, _)| clave == valor).map_or(0, |i| i as i32 + 1);
            opciones.push("Elegir".into());
            opciones.extend(todas.iter().map(|(clave, nombre)| SharedString::from(format!("{clave}  {nombre}"))));
        }
        CampoPedimento {
            etiqueta: if c.obligatorio { c.etiqueta.into() } else { format!("{} (opcional)", c.etiqueta).into() },
            valor: valor.into(),
            marcador: if c.tipo == Tipo::Fecha { "dd/mm/aaaa".into() } else { SharedString::new() },
            numerico: matches!(c.tipo, Tipo::Numero | Tipo::Cifras(_)),
            largo: c.largo,
            error: pedimento::error(c.tipo, valor).unwrap_or_default().into(),
            opciones: ModelRc::new(VecModel::from(opciones)),
            indice,
            ayuda: c.ayuda.into(),
        }
    }

    /// Anota lo escrito o elegido en un campo y lo refleja en su lista de pantalla.
    pub fn anotar(
        &self,
        campo: &pedimento::Campo,
        escritos: &mut BTreeMap<String, String>,
        (campos, i): (ModelRc<CampoPedimento>, usize),
        (texto, indice): (&str, i32),
    ) {
        let valor = match campo.tipo {
            Tipo::De(lista) => usize::try_from(indice - 1)
                .ok()
                .and_then(|n| pedimento::opciones(&self.catalogo.anexo22, lista).into_iter().nth(n))
                .map(|(clave, _)| clave)
                .unwrap_or_default(),
            _ => texto.to_string(),
        };
        if let Some(mut fila) = campos.row_data(i) {
            fila.error = pedimento::error(campo.tipo, &valor).unwrap_or_default().into();
            fila.valor = texto.into();
            fila.indice = indice;
            campos.set_row_data(i, fila);
        }
        if valor.is_empty() {
            escritos.remove(campo.clave);
        } else {
            escritos.insert(campo.clave.into(), valor);
        }
    }

    /// Llena la pantalla del pedimento con lo que hay en `self.pedimento`.
    pub fn mostrar_pedimento(&self, v: &Ventana) {
        let escritos = self.pedimento.borrow();
        let grupos = pedimento::GRUPOS.iter().map(|(titulo, campos)| {
            let campos: Vec<CampoPedimento> = campos.iter().map(|c| self.campo_pedimento(c, &escritos)).collect();
            GrupoPedimento { titulo: (*titulo).into(), campos: ModelRc::new(VecModel::from(campos)) }
        });
        v.global::<Op>().set_pedimento(ModelRc::new(VecModel::from(grupos.collect::<Vec<_>>())));
    }

    /// `indice` cuenta desde 1 en las listas; en los campos de texto no se usa.
    pub fn editar_pedimento(&self, v: &Ventana, (grupo, i): (i32, i32), texto: &str, indice: i32) {
        let (grupo, i) = (grupo as usize, i as usize);
        let Some(campo) = pedimento::GRUPOS.get(grupo).and_then(|(_, c)| c.get(i)) else { return };
        if let Some(g) = v.global::<Op>().get_pedimento().row_data(grupo) {
            self.anotar(campo, &mut self.pedimento.borrow_mut(), (g.campos, i), (texto, indice));
        }
    }

    /// Guarda los cinco archivos del pedimento en una carpeta nueva.
    pub fn exportar_pedimento(&self, v: &Ventana) {
        if self.simulacion.borrow().is_some() {
            return self.avisar(v, SIMULANDO, true);
        }
        let captura = self.captura(v);
        let r = {
            let l = self.liquidacion.borrow();
            let Some(liquidacion) = l.as_ref().filter(|l| l.renglones[2].importe.is_some() && !captura.fraccion.is_empty()) else {
                return self.avisar(v, "Captura la fracción, la cantidad, el precio y el tipo de cambio en el cálculo", true);
            };
            let pedimento = pedimento::armar(&pedimento::Origen {
                captura: &captura,
                entrada: &self.leer_entrada(v),
                liquidacion,
                catalogo: &self.catalogo,
                unidad: &v.global::<Op>().get_unidad(),
            });
            let nombre = if captura.nombre.trim().is_empty() { &captura.fraccion } else { &captura.nombre };
            pedimento.guardar(&self.carpeta(), nombre).map(|ruta| (ruta, pedimento.pendientes.len()))
        };
        match r {
            Ok((ruta, n)) => {
                let faltan = match n {
                    0 => "Revisa cada dato antes de usarlos.".into(),
                    1 => "Falta 1 dato: está en el archivo 3.".into(),
                    n => format!("Faltan {n} datos: están en el archivo 3."),
                };
                self.avisar_guardado(v, &format!("5 archivos en {}. {faltan}", ruta.display()), ruta);
            }
            Err(e) => self.avisar(v, &e, true),
        }
    }

    /// Pone una captura en el formulario y calcula. `false` si la fracción ya no está en la tarifa.
    pub fn poner(&self, v: &Ventana, c: &Captura) -> bool {
        let op = v.global::<Op>();
        self.simulacion.take();
        op.set_simulando(false);
        op.set_fallo_guardar(false);
        op.set_aviso_factura(SharedString::new());
        let fraccion = self.catalogo.posicion(&c.fraccion, &c.nico);
        op.set_nombre(c.nombre.as_str().into());
        op.set_consulta(c.fraccion.as_str().into());
        op.set_pais(c.pais.as_str().into());
        op.set_fecha(c.fecha.as_str().into());
        op.set_cantidad(c.cantidad.as_str().into());
        op.set_precio(c.precio.as_str().into());
        op.set_moneda(indice(op.get_monedas(), &c.moneda));
        op.set_tipo_cambio(c.tipo_cambio.as_str().into());
        op.set_incoterm(indice(op.get_incoterms(), &c.incoterm));
        let [flete, seguro, otros] = &c.gastos;
        op.set_flete(flete[0].as_str().into());
        op.set_moneda_flete(indice(op.get_monedas(), &flete[1]));
        op.set_tc_flete(flete[2].as_str().into());
        op.set_seguro(seguro[0].as_str().into());
        op.set_moneda_seguro(indice(op.get_monedas(), &seguro[1]));
        op.set_tc_seguro(seguro[2].as_str().into());
        op.set_otros(otros[0].as_str().into());
        op.set_moneda_otros(indice(op.get_monedas(), &otros[1]));
        op.set_tc_otros(otros[2].as_str().into());
        poner_capturas(&op, c.importes.each_ref().map(|t| t.as_str().into()));
        op.set_bien(self.catalogo.bienes.iter().position(|b| b.clave == c.ieps[0]).map_or(0, |i| i as i32 + 1));
        op.set_cantidad_ieps(c.ieps[1].as_str().into());
        *self.pedimento.borrow_mut() = c.pedimento.clone();
        self.mostrar_pedimento(v);
        op.set_ver_pedimento(false);
        op.set_abierto_fraccion(false);
        op.set_abierto_pais(false);
        op.set_error_pais(SharedString::new());
        op.set_activo(0);
        {
            let mut sel = self.seleccion.borrow_mut();
            sel.fraccion = fraccion;
            sel.pais = self.catalogo.pais(&c.pais).map(String::from);
            // Sin valor anterior, los importes capturados se conservan.
            sel.aduana = None;
        }
        self.poner_tratados(&op, &c.tratado);
        // Sin unidad anotada, la de la tarifa.
        op.set_unidad(SharedString::new());
        op.set_unidad_factura(0);
        self.mostrar_fraccion(v, fraccion);
        if !c.unidad.is_empty() {
            self.poner_unidad(&op, &c.unidad);
        }
        op.set_cantidad_tarifa(c.cantidad_tarifa.as_str().into());
        self.calcular(v);
        c.fraccion.is_empty() || fraccion.is_some()
    }

    pub fn hay_cambios(&self, v: &Ventana) -> bool {
        self.captura(v) != *self.base.borrow()
    }

    /// Una captura vacía, con los valores iniciales y el importador de Ajustes.
    fn inicial(&self) -> Captura {
        let almacen = self.almacen.borrow();
        let (i, importador) = (&almacen.datos.iniciales, &almacen.datos.importador);
        Captura {
            moneda: i.moneda.clone(),
            incoterm: i.incoterm.clone(),
            pais: i.pais.clone(),
            pedimento: importador.clone(),
            ..Default::default()
        }
    }

    /// Lo que hay en pantalla pasa a ser la referencia: no queda nada por guardar.
    pub fn sin_pendientes(&self, v: &Ventana) {
        *self.base.borrow_mut() = self.captura(v);
        v.global::<Op>().set_guardando(false);
    }

    /// Deja el formulario como una operación nueva, sin cambiar de página.
    pub fn empezar(&self, v: &Ventana) {
        let c = self.inicial();
        self.poner(v, &c);
        self.sin_pendientes(v);
        self.editando.set(None);
        self.mostrar_cambios(v);
    }

    pub fn nueva(&self, v: &Ventana) {
        self.empezar(v);
        let op = v.global::<Op>();
        op.set_guardada(false);
        self.ir(v, 2);
        op.set_turno(op.get_turno() + 1);
    }

    pub fn abrir(&self, v: &Ventana, id: i32, copia: bool) {
        let Some(guardada) = self.operacion(id) else { return };
        let mut c = guardada.captura.clone();
        if copia {
            c.nombre += " (copia)";
        }
        let esta = self.poner(v, &c);
        self.sin_pendientes(v);
        // La copia todavía no está guardada: cuenta como cambio.
        if copia {
            *self.base.borrow_mut() = Captura::default();
        }
        // El primer cambio deja en la bitácora la operación como se abrió.
        self.conservar.set(true);
        self.editando.set((!copia).then_some(id));
        v.global::<Op>().set_guardada(!copia);
        self.mostrar_cambios(v);
        self.ir(v, 2);
        let total = self.liquidacion.borrow().as_ref().and_then(|l| l.total.importe);
        if !esta {
            self.avisar(v, &format!("La fracción {} no está en esta tarifa. Elige otra.", c.fraccion), true);
        } else if total != guardada.total {
            self.avisar(v, "El total cambió desde que guardaste esta operación. Revísalo.", true);
        }
    }

    /// La captura con lo que hay calculado en pantalla, como se guarda.
    pub fn foto(&self, captura: Captura) -> Operacion {
        let (renglones, total, completa, falta) = match &*self.liquidacion.borrow() {
            Some(l) => (
                l.renglones.each_ref().map(|r| r.importe),
                l.total.importe,
                l.total.titulo == "Total",
                l.total.nota.clone(),
            ),
            None => Default::default(),
        };
        let guardada = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        Operacion { id: 0, guardada, captura, renglones, total, completa, falta, anteriores: Vec::new() }
    }

    /// Ctrl+S: guarda y marca una versión para la bitácora.
    pub fn guardar(&self, v: &Ventana) {
        self.escribir(v, self.captura(v), false);
    }

    /// Guarda lo escrito sin que se pida. Con `esperar`, solo cuando no cambió desde la vez anterior.
    /// Una simulación nunca se guarda sola.
    pub fn autoguardar(&self, v: &Ventana, esperar: bool) {
        if self.simulacion.borrow().is_some() {
            return;
        }
        let captura = self.captura(v);
        let pendiente = captura != *self.base.borrow() && !self.vacia(&captura);
        v.global::<Op>().set_guardando(pendiente);
        if !pendiente {
            v.global::<Op>().set_fallo_guardar(false);
            return;
        }
        if esperar {
            if self.vista.borrow().as_ref() != Some(&captura) {
                *self.vista.borrow_mut() = Some(captura);
                // Con algo nuevo escrito, se vuelve a intentar.
                v.global::<Op>().set_fallo_guardar(false);
                return;
            }
            // Lo que no se pudo guardar no se reintenta cada segundo.
            if v.global::<Op>().get_fallo_guardar() {
                return;
            }
        }
        self.escribir(v, captura, true);
    }

    /// Una operación nueva sin nada escrito.
    fn vacia(&self, captura: &Captura) -> bool {
        self.editando.get().is_none() && (*captura == Captura::default() || *captura == self.inicial())
    }

    // ponytail: escribe en el hilo de la interfaz; si el archivo llega a pesar varios MB, pasarlo a otro.
    fn escribir(&self, v: &Ventana, captura: Captura, sola: bool) {
        let op = v.global::<Op>();
        if self.vacia(&captura) {
            return self.avisar(v, "No hay nada que guardar", false);
        }
        let mut guardada = captura.clone();
        if guardada.nombre.trim().is_empty() {
            guardada.nombre = match (guardada.fraccion.as_str(), guardada.pais.as_str()) {
                ("", _) => "Sin nombre".into(),
                (f, "") => f.into(),
                (f, p) => format!("{f}, {p}"),
            };
        }
        // Lo simulado se guarda aparte: la operación de la que partió no cambia.
        let mut editando = self.editando.get();
        if let Some(s) = &*self.simulacion.borrow() {
            editando = None;
            if guardada.nombre == s.base.nombre || guardada.nombre == s.foto.captura.nombre {
                guardada.nombre += " (simulación)";
            }
        }
        let nueva = self.foto(guardada.clone());
        let r = self.almacen.borrow_mut().guardar(nueva, editando, self.conservar.get());
        match r {
            Ok(id) => {
                self.editando.set(Some(id));
                // Al guardarse sola, los pasos intermedios no llenan la bitácora.
                self.conservar.set(!sola);
                self.simulacion.take();
                op.set_simulando(false);
                op.set_guardada(true);
                op.set_guardando(false);
                op.set_fallo_guardar(false);
                if sola {
                    // El campo no se toca: la persona puede estar escribiendo en él.
                    *self.base.borrow_mut() = captura;
                    self.refrescar(v);
                } else {
                    op.set_nombre(guardada.nombre.as_str().into());
                    *self.base.borrow_mut() = guardada;
                    self.refrescar(v);
                    self.avisar(v, "Operación guardada", false);
                }
            }
            Err(e) => {
                op.set_guardando(false);
                op.set_fallo_guardar(true);
                self.avisar(v, &e, true);
            }
        }
    }

    /// Guarda la liquidación como página para imprimir.
    pub fn exportar_liquidacion(&self, v: &Ventana) {
        if self.simulacion.borrow().is_some() {
            return self.avisar(v, SIMULANDO, true);
        }
        let c = self.captura(v);
        let r = {
            let l = self.liquidacion.borrow();
            let Some(l) = l.as_ref().filter(|l| l.renglones[2].importe.is_some()) else {
                return self.avisar(v, "Captura la cantidad, el precio y el tipo de cambio para exportar", true);
            };
            let op = v.global::<Op>();
            let junto = |a: &str, b: &str| if a.is_empty() { String::new() } else { format!("{a} {b}") };
            let con_miles = |t: &str| match numero(t) {
                Ok(Some(n)) => miles(n, n.scale()),
                _ => t.to_string(),
            };
            let datos = [
                ("Referencia", c.nombre.clone()),
                ("Fracción", if c.fraccion.is_empty() { String::new() } else { format!("{} NICO {}", c.fraccion, c.nico) }),
                ("Descripción", op.get_sel_descripcion().into()),
                ("País de origen", c.pais.clone()),
                ("Trato preferencial", exportar::nombre_tratado(&c.tratado).into()),
                ("Fecha", c.fecha.clone()),
                ("Cantidad", junto(&con_miles(&c.cantidad), unidades::plural(&self.unidad(&op)))),
                ("Precio unitario", junto(&con_miles(&c.precio), &c.moneda)),
                ("Tipo de cambio", junto(&c.tipo_cambio, &format!("MXN/{}", c.moneda))),
                ("Incoterm", c.incoterm.clone()),
            ];
            let nombre = if c.nombre.is_empty() { &c.fraccion } else { &c.nombre };
            exportar::escribir(&self.carpeta(), &format!("Liquidación {nombre}"), "html", exportar::liquidacion(&datos, l))
        };
        self.avisar_exportado(v, r);
    }

    /// Ejecuta la acción, o pide permiso si se perdería lo escrito.
    pub fn con_permiso(&self, v: &Ventana, accion: Accion) {
        self.autoguardar(v, false);
        if self.hay_cambios(v) {
            self.preguntar(v, "Hay cambios sin guardar", "Si continúas, se pierde lo que escribiste en esta operación.", "Descartar", accion);
        } else {
            self.hacer(v, accion);
        }
    }
}
