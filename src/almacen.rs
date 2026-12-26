//! Las operaciones de la persona, en un archivo de su equipo.
//!
//! Cada cambio lee el archivo, lo modifica y lo reemplaza completo. Así dos ventanas no se pisan
//! y un archivo que no se puede leer nunca se sobrescribe. Siempre se escribe cifrado.
use crate::boveda::{Cabecera, FORMATO, Llave, Llavero, Sobre, llave_nueva};
use crate::calculo::numero;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    rc::Rc,
};

const VERSION: u32 = 1;

/// Lo que la persona escribió, tal cual.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Captura {
    pub nombre: String,
    pub fraccion: String,
    pub nico: String,
    pub pais: String,
    pub fecha: String,
    pub cantidad: String,
    /// Unidad de la factura: clave del Apéndice 7. Vacía: la de la tarifa.
    pub unidad: String,
    /// La cantidad en la unidad de la tarifa, si la factura usa otra que la app no sabe convertir.
    pub cantidad_tarifa: String,
    pub precio: String,
    pub moneda: String,
    pub tipo_cambio: String,
    pub incoterm: String,
    /// Flete, seguro y otros: importe, moneda y tipo de cambio.
    pub gastos: [[String; 3]; 3],
    /// Importes escritos a mano: IGI, cuota, IEPS, DTA.
    pub importes: [String; 4],
    /// Bien que causa IEPS: su clave en `datos/ieps.json` y la cantidad para la cuota.
    pub ieps: [String; 2],
    /// Acuerdo con trato preferencial: su clave en `datos/preferencias.json`. Vacía: tasa general.
    pub tratado: String,
    /// Datos que solo pide el pedimento: clave del campo y lo escrito o elegido. Sin vacíos.
    pub pedimento: BTreeMap<String, String>,
}

impl Captura {
    /// Hasta la 1.2.0 la unidad de la factura se pedía en el pedimento, y la cantidad iba en la de la tarifa.
    fn al_dia(&mut self) {
        domicilio_al_dia(&mut self.pedimento);
        let (unidad, cantidad) = (self.pedimento.remove("umc"), self.pedimento.remove("umc_cantidad"));
        let leer = |t: &str| numero(t).ok().flatten().filter(|n| !n.is_zero());
        if let (Some(unidad), Some(texto)) = (unidad, cantidad)
            && self.unidad.is_empty()
            && let (Some(tarifa), Some(factura)) = (leer(&self.cantidad), leer(&texto))
        {
            // El valor total no cambia: el precio pasa a ser por unidad de la factura.
            if let Some(precio) = leer(&self.precio) {
                let Some(nuevo) = tarifa.checked_mul(precio).and_then(|v| v.checked_div(factura)) else { return };
                self.precio = nuevo.round_dp(10).normalize().to_string();
            }
            self.cantidad_tarifa = std::mem::replace(&mut self.cantidad, texto);
            self.unidad = unidad;
        }
    }
}

/// Hasta la 1.2.0 el domicilio iba en un solo campo. Queda en la calle, a la vista, para repartirlo.
fn domicilio_al_dia(escritos: &mut BTreeMap<String, String>) {
    if let Some(d) = escritos.remove("domicilio") {
        escritos.entry("calle".into()).or_insert(d);
    }
}

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Operacion {
    pub id: i32,
    /// Segundos desde 1970.
    pub guardada: u64,
    pub captura: Captura,
    /// Los nueve renglones al guardar. `None` es "sin dato", no cero.
    pub renglones: [Option<rust_decimal::Decimal>; 9],
    pub total: Option<rust_decimal::Decimal>,
    pub completa: bool,
    pub falta: String,
    /// La bitácora: las versiones que esta reemplazó, de la más antigua a la más reciente, sin las suyas.
    // ponytail: crece con cada cambio guardado; recortar si el archivo llega a pesar varios MB.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub anteriores: Vec<Operacion>,
}

impl Operacion {
    /// 0 completa, 1 parcial, 2 sin total.
    pub fn estado(&self) -> i32 {
        match (self.completa, self.total) {
            (true, Some(_)) => 0,
            (_, Some(_)) => 1,
            _ => 2,
        }
    }
}

/// Con qué empieza una operación nueva, y la app.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Iniciales {
    pub moneda: String,
    pub incoterm: String,
    pub pais: String,
    /// Página con la que abre la app, como en `Nav.pagina`.
    pub pagina: i32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Datos {
    version: u32,
    pub operaciones: Vec<Operacion>,
    /// Fracción y NICO.
    pub favoritas: Vec<(String, String)>,
    /// 0 sistema, 1 claro, 2 oscuro.
    pub tema: i32,
    pub quieto: bool,
    /// Tema de color, como en `Tema.nombres`.
    pub paleta: i32,
    /// Tamaño del texto: 0 normal, 1 grande, 2 muy grande.
    pub letra: i32,
    pub iniciales: Iniciales,
    /// Ya se vio o se omitió el tour.
    pub tour_visto: bool,
    /// Al abrir, preguntar a GitHub si hay una versión nueva. Apagado hasta que la persona lo encienda.
    pub avisar_versiones: bool,
    /// Datos del importador para el pedimento, por clave de campo.
    pub importador: BTreeMap<String, String>,
    /// Dónde se guarda lo que se exporta. `None`: la carpeta de descargas.
    pub carpeta: Option<PathBuf>,
}

impl Datos {
    /// Pasa a los campos de hoy lo que guardó una versión anterior.
    fn al_dia(mut self) -> Self {
        self.operaciones.iter_mut().for_each(|o| o.captura.al_dia());
        domicilio_al_dia(&mut self.importador);
        self
    }
}

impl Default for Datos {
    fn default() -> Self {
        Datos {
            version: VERSION,
            operaciones: Vec::new(),
            favoritas: Vec::new(),
            tema: 0,
            quieto: false,
            paleta: 0,
            letra: 0,
            iniciales: Iniciales::default(),
            tour_visto: false,
            avisar_versiones: false,
            importador: BTreeMap::new(),
            carpeta: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Estado {
    Abierto,
    /// No hay archivo, o es de la 1.0.0 y está sin cifrar. Falta crear el código.
    PorCrear,
    /// Está cifrado y falta el código o la contraseña.
    Cerrado,
    /// No se puede leer. No se toca.
    Ilegible,
}

pub struct Almacen {
    ruta: PathBuf,
    pub datos: Datos,
    llavero: Rc<dyn Llavero>,
    llave: Option<(Llave, Cabecera)>,
    estado: Estado,
    /// Lo último que esta ventana leyó o escribió. Si el archivo sigue igual, `datos` ya es lo que hay en disco.
    visto: Option<Vec<u8>>,
}

/// Por qué no se leyó un respaldo.
#[derive(Debug)]
pub enum Falla {
    PideSecreto,
    Otra(String),
}

enum Archivo {
    Claro(Datos),
    Cifrado(Box<Sobre>),
}

/// Cualquier otro JSON se rechaza: con `serde(default)` parecería un archivo vacío.
fn interpretar(bytes: &[u8], cual: &str) -> Result<Archivo, String> {
    let danado = || format!("{cual} está dañado o no es de Tasaria. No se modificó nada.");
    let forma: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| danado())?;
    match forma["version"].as_u64() {
        Some(1) if forma["operaciones"].is_array() => {
            serde_json::from_value(forma).map(|d: Datos| Archivo::Claro(d.al_dia())).map_err(|_| danado())
        }
        Some(v) if v == u64::from(FORMATO) => {
            serde_json::from_value(forma).map(Archivo::Cifrado).map_err(|_| danado())
        }
        Some(v) if v > u64::from(FORMATO) => {
            Err(format!("{cual} es de una versión más nueva de Tasaria. No se modificó nada."))
        }
        _ => Err(danado()),
    }
}

/// `None` si el archivo no existe.
fn leer_bytes(ruta: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(ruta) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("No se pudo leer el archivo de operaciones: {e}")),
    }
}

/// `None` si el archivo no existe.
fn leer(ruta: &Path) -> Result<Option<Archivo>, String> {
    leer_bytes(ruta)?.map(|b| interpretar(&b, "El archivo de operaciones")).transpose()
}

fn descifrar(sobre: &Sobre, llave: &Llave) -> Option<Datos> {
    serde_json::from_slice(&sobre.abrir(llave)?).ok().map(Datos::al_dia)
}

/// Abre un archivo nuevo que solo su dueño puede leer.
pub fn crear_privado(ruta: &Path, reemplazar: bool) -> std::io::Result<fs::File> {
    let mut o = fs::OpenOptions::new();
    o.write(true);
    if reemplazar {
        o.create(true).truncate(true);
    } else {
        o.create_new(true);
    }
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    o.open(ruta)
}

fn cifrar(datos: &Datos, llave: &Llave, cabecera: &Cabecera) -> Result<Vec<u8>, String> {
    let claro = zeroize::Zeroizing::new(serde_json::to_vec(datos).map_err(|e| e.to_string())?);
    serde_json::to_vec_pretty(&Sobre::nuevo(cabecera, llave, &claro)?).map_err(|e| e.to_string())
}

/// Reemplaza el archivo solo después de comprobar que lo escrito se puede abrir.
fn escribir(ruta: &Path, datos: &Datos, llave: &Llave, cabecera: &Cabecera) -> Result<Vec<u8>, String> {
    let bytes = cifrar(datos, llave, cabecera)?;
    let guardar = || -> std::io::Result<()> {
        let carpeta = ruta.parent().expect("la ruta tiene carpeta");
        if !carpeta.exists() {
            let mut c = fs::DirBuilder::new();
            c.recursive(true);
            #[cfg(unix)]
            std::os::unix::fs::DirBuilderExt::mode(&mut c, 0o700);
            c.create(carpeta)?;
        }
        let temporal = ruta.with_extension("tmp");
        let mut f = crear_privado(&temporal, true)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
        drop(f);
        // Lo releído del disco debe ser lo cifrado, abrirse con la llave y leerse como datos.
        let releido = fs::read(&temporal)?;
        let sobre: Sobre = serde_json::from_slice(&releido)?;
        if releido != bytes || descifrar(&sobre, llave).is_none() {
            return Err(std::io::Error::other("lo escrito no se pudo comprobar"));
        }
        fs::rename(&temporal, ruta)
    };
    guardar().map_err(|e| format!("No se pudo guardar: {e}"))?;
    Ok(bytes)
}

const CERRADO: &str = "Tus datos están cerrados. Vuelve a abrir Tasaria.";
const SECRETO: &str = "Ese código o contraseña no es correcto.";
pub const SIN_LLAVERO: &str = "Este equipo no tiene un llavero disponible. Crea una contraseña.";

impl Almacen {
    /// Si el archivo no se puede leer, devuelve el motivo.
    pub fn abrir(ruta: PathBuf, llavero: Rc<dyn Llavero>) -> (Self, Option<String>) {
        let mut a = Almacen { ruta, datos: Datos::default(), llavero, llave: None, estado: Estado::PorCrear, visto: None };
        match leer(&a.ruta) {
            Ok(None) => {}
            Ok(Some(Archivo::Claro(d))) => a.datos = d,
            Ok(Some(Archivo::Cifrado(s))) => {
                a.estado = Estado::Cerrado;
                // Con contraseña, la llave no debe salir del llavero aunque siga ahí.
                if !s.cabecera.tiene_contrasena()
                    && let Some(llave) = a.llavero.leer(&s.cabecera.id)
                    && let Some(datos) = descifrar(&s, &llave)
                {
                    a.entrar(datos, llave, s.cabecera, None);
                }
            }
            Err(e) => {
                a.estado = Estado::Ilegible;
                return (a, Some(e));
            }
        }
        (a, None)
    }

    fn entrar(&mut self, datos: Datos, llave: Llave, cabecera: Cabecera, visto: Option<Vec<u8>>) {
        self.datos = datos;
        self.llave = Some((llave, cabecera));
        self.visto = visto;
        self.estado = Estado::Abierto;
    }

    pub fn ruta(&self) -> &Path {
        &self.ruta
    }

    pub fn estado(&self) -> Estado {
        self.estado
    }

    pub fn hay_llavero(&self) -> bool {
        self.llavero.disponible()
    }

    pub fn tiene_contrasena(&self) -> bool {
        self.llave.as_ref().is_some_and(|(_, c)| c.tiene_contrasena())
    }

    /// Lo que hay en disco, con la cabecera de disco: otra ventana pudo cambiar la contraseña.
    /// Si el archivo es igual a lo último que esta ventana leyó o escribió, no hay que descifrarlo.
    fn actual(&self) -> Result<(Datos, Llave, Cabecera), String> {
        let (llave, cabecera) = self.llave.as_ref().ok_or(CERRADO)?;
        let bytes = leer_bytes(&self.ruta)?;
        if let (Some(b), Some(visto)) = (&bytes, &self.visto)
            && b == visto
        {
            return Ok((self.datos.clone().al_dia(), llave.clone(), cabecera.clone()));
        }
        match bytes.map(|b| interpretar(&b, "El archivo de operaciones")).transpose()? {
            // Se borró con la app abierta: lo que está en memoria es lo único que queda.
            None => Ok((self.datos.clone().al_dia(), llave.clone(), cabecera.clone())),
            Some(Archivo::Cifrado(s)) => match descifrar(&s, llave) {
                Some(d) => Ok((d, llave.clone(), s.cabecera)),
                None => Err("El archivo cambió fuera de esta ventana. Cierra y vuelve a abrir Tasaria.".into()),
            },
            Some(Archivo::Claro(_)) => Err("El archivo fue reemplazado por uno sin cifrar. Vuelve a abrir Tasaria.".into()),
        }
    }

    /// Crea la llave y cifra lo que haya. Hasta que termina, el archivo anterior no cambia.
    pub fn crear(&mut self, codigo: &str, contrasena: Option<&str>) -> Result<(), String> {
        let datos = match leer(&self.ruta)? {
            None => Datos::default(),
            Some(Archivo::Claro(d)) => d,
            Some(Archivo::Cifrado(_)) => return Err("Otra ventana ya cifró tus datos. Vuelve a abrir Tasaria.".into()),
        };
        self.poner_llave(datos, codigo, contrasena)?;
        self.cifrar_copias();
        Ok(())
    }

    /// Las copias que la 1.0.0 hacía antes de restaurar también se cifran. Si una no se puede, se queda igual.
    fn cifrar_copias(&self) {
        let (Some((llave, cabecera)), Some(carpeta)) = (&self.llave, self.ruta.parent()) else { return };
        for f in fs::read_dir(carpeta).into_iter().flatten().flatten() {
            let nombre = f.file_name();
            let nombre = nombre.to_string_lossy();
            if nombre.starts_with("Antes de restaurar")
                && nombre.ends_with(".json")
                && let Ok(Some(Archivo::Claro(d))) = leer(&f.path())
            {
                let _ = escribir(&f.path(), &d, llave, cabecera);
            }
        }
    }

    fn poner_llave(&mut self, datos: Datos, codigo: &str, contrasena: Option<&str>) -> Result<(), String> {
        let llave = llave_nueva()?;
        let cabecera = Cabecera::nueva(&llave, codigo, contrasena)?;
        if contrasena.is_none() && !self.llavero.guardar(&cabecera.id, &llave) {
            return Err(SIN_LLAVERO.into());
        }
        let bytes = escribir(&self.ruta, &datos, &llave, &cabecera).inspect_err(|_| {
            self.llavero.borrar(&cabecera.id);
        })?;
        self.entrar(datos, llave, cabecera, Some(bytes));
        Ok(())
    }

    /// Abre con el código o la contraseña. Falso si el llavero no pudo recordar la llave.
    pub fn desbloquear(&mut self, secreto: &str) -> Result<bool, String> {
        let Some(Archivo::Cifrado(s)) = leer(&self.ruta)? else { return Err(CERRADO.into()) };
        let llave = s.cabecera.abrir(secreto).ok_or(SECRETO)?;
        let datos = descifrar(&s, &llave).ok_or("El código es correcto, pero el archivo está dañado. No se modificó.")?;
        let recordada = s.cabecera.tiene_contrasena() || self.llavero.guardar(&s.cabecera.id, &llave);
        self.entrar(datos, llave, s.cabecera, None);
        Ok(recordada)
    }

    /// Cambia el código y la llave: el código anterior ya no abre lo que se guarde desde ahora.
    pub fn cambiar_codigo(&mut self, codigo: &str, contrasena: &str) -> Result<(), String> {
        let (datos, _, cabecera) = self.actual()?;
        let contrasena = if cabecera.tiene_contrasena() {
            cabecera.abrir_contrasena(contrasena).ok_or("La contraseña no es correcta.")?;
            Some(contrasena)
        } else {
            None
        };
        self.poner_llave(datos, codigo, contrasena)?;
        self.llavero.borrar(&cabecera.id);
        Ok(())
    }

    /// Crea, cambia o quita la contraseña. Si ya hay una, `secreto` es esa o el código.
    pub fn cambiar_contrasena(&mut self, secreto: &str, nueva: Option<&str>) -> Result<(), String> {
        let (datos, llave, mut cabecera) = self.actual()?;
        if cabecera.tiene_contrasena() && cabecera.abrir(secreto).is_none() {
            return Err(SECRETO.into());
        }
        cabecera.poner_contrasena(&llave, nueva)?;
        if nueva.is_none() && !self.llavero.guardar(&cabecera.id, &llave) {
            return Err("Este equipo no tiene un llavero disponible. La contraseña sigue activa.".into());
        }
        let bytes = escribir(&self.ruta, &datos, &llave, &cabecera).inspect_err(|_| {
            // Sigue con contraseña: la llave no debe quedarse en el llavero.
            if self.tiene_contrasena() {
                self.llavero.borrar(&cabecera.id);
            }
        })?;
        let id = cabecera.id.clone();
        self.entrar(datos, llave, cabecera, Some(bytes));
        if nueva.is_some() && !self.llavero.borrar(&id) {
            return Err("La contraseña quedó activa, pero la llave sigue en el llavero del sistema. Bórrala ahí: se llama «tasaria».".into());
        }
        Ok(())
    }

    /// Aparta el archivo que no se puede abrir y empieza uno nuevo. No borra nada.
    pub fn empezar_de_nuevo(&mut self) -> Result<PathBuf, String> {
        let carpeta = self.ruta.parent().expect("la ruta tiene carpeta");
        let apartado = (1..1000)
            .map(|n| carpeta.join(format!("Operaciones sin abrir {n}.json")))
            .find(|r| !r.exists())
            .ok_or("Hay demasiados archivos apartados.")?;
        fs::rename(&self.ruta, &apartado).map_err(|e| format!("No se pudo apartar el archivo: {e}"))?;
        self.datos = Datos::default();
        self.llave = None;
        self.estado = Estado::PorCrear;
        Ok(apartado)
    }

    /// Aplica un cambio sobre lo que hay en disco y lo guarda. Si falla, nada cambia.
    pub fn cambiar<R>(&mut self, cambio: impl FnOnce(&mut Datos) -> R) -> Result<R, String> {
        let (mut datos, llave, cabecera) = self.actual()?;
        let r = cambio(&mut datos);
        let bytes = escribir(&self.ruta, &datos, &llave, &cabecera)?;
        self.entrar(datos, llave, cabecera, Some(bytes));
        Ok(r)
    }

    /// Lo guardado, cifrado, listo para escribirse en un respaldo.
    pub fn respaldo(&self) -> Result<Vec<u8>, String> {
        let (datos, llave, cabecera) = self.actual()?;
        cifrar(&datos, &llave, &cabecera)
    }

    /// Lee un respaldo. Los de la 1.0.0 no van cifrados; los de otro equipo piden su código o contraseña.
    pub fn leer_respaldo(&self, ruta: &Path, secreto: Option<&str>) -> Result<Datos, Falla> {
        let bytes = fs::read(ruta).map_err(|e| Falla::Otra(format!("No se pudo leer el respaldo: {e}")))?;
        let s = match interpretar(&bytes, "El respaldo").map_err(Falla::Otra)? {
            Archivo::Claro(d) => return Ok(d),
            Archivo::Cifrado(s) => s,
        };
        if let Some(d) = self.llave.as_ref().and_then(|(llave, _)| descifrar(&s, llave)) {
            return Ok(d);
        }
        let llave = s.cabecera.abrir(secreto.ok_or(Falla::PideSecreto)?).ok_or(Falla::Otra(SECRETO.into()))?;
        descifrar(&s, &llave).ok_or(Falla::Otra("El respaldo está dañado.".into()))
    }

    /// Cambia lo guardado por un respaldo. Antes copia el archivo actual, cifrado como está.
    /// La apariencia y la carpeta son de este equipo: se conservan.
    pub fn restaurar(&mut self, respaldo: Datos) -> Result<(), String> {
        let (a, llave, cabecera) = self.actual()?;
        let carpeta = self.ruta.parent().expect("la ruta tiene carpeta");
        crate::exportar::escribir(carpeta, "Antes de restaurar", "json", cifrar(&a, &llave, &cabecera)?)?;
        let datos = Datos {
            version: VERSION,
            tema: a.tema,
            quieto: a.quieto,
            paleta: a.paleta,
            letra: a.letra,
            tour_visto: a.tour_visto,
            // Un respaldo de otro equipo no enciende la conexión.
            avisar_versiones: a.avisar_versiones,
            carpeta: a.carpeta,
            ..respaldo
        };
        let bytes = escribir(&self.ruta, &datos, &llave, &cabecera)?;
        self.entrar(datos, llave, cabecera, Some(bytes));
        Ok(())
    }

    /// Guarda una operación. Sin `id`, o si ya no existe, la agrega. Devuelve su id.
    /// `conservar` deja la versión reemplazada en la bitácora.
    pub fn guardar(&mut self, mut op: Operacion, id: Option<i32>, conservar: bool) -> Result<i32, String> {
        self.cambiar(|d| {
            let lugar = id.and_then(|id| d.operaciones.iter().position(|o| o.id == id));
            op.id = match lugar {
                Some(i) => d.operaciones[i].id,
                None => d.operaciones.iter().map(|o| o.id).max().unwrap_or(0) + 1,
            };
            let id = op.id;
            match lugar {
                Some(i) => {
                    let mut vieja = std::mem::replace(&mut d.operaciones[i], op);
                    let nueva = &mut d.operaciones[i];
                    nueva.anteriores = std::mem::take(&mut vieja.anteriores);
                    if (&vieja.captura, vieja.renglones, vieja.total) == (&nueva.captura, nueva.renglones, nueva.total) {
                        // Sin cambios: la fecha sigue siendo la del último cambio.
                        nueva.guardada = vieja.guardada;
                    } else if conservar {
                        nueva.anteriores.push(vieja);
                    }
                }
                None => d.operaciones.push(op),
            }
            id
        })
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};

    /// Carpeta temporal que se borra al terminar.
    pub struct Carpeta(pub PathBuf);
    impl Carpeta {
        pub fn nueva(nombre: &str) -> Self {
            let c = std::env::temp_dir().join(format!("tasaria-{nombre}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&c);
            fs::create_dir_all(&c).unwrap();
            Carpeta(c)
        }
    }
    impl Drop for Carpeta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Llavero en memoria. `false`: el equipo no tiene.
    pub struct Memoria(pub bool, RefCell<HashMap<String, Llave>>);
    impl Memoria {
        pub fn nueva(hay: bool) -> Rc<Self> {
            Rc::new(Memoria(hay, RefCell::default()))
        }
    }
    impl Llavero for Memoria {
        fn disponible(&self) -> bool {
            self.0
        }
        fn leer(&self, id: &str) -> Option<Llave> {
            self.1.borrow().get(id).cloned()
        }
        fn guardar(&self, id: &str, llave: &Llave) -> bool {
            self.0 && {
                self.1.borrow_mut().insert(id.into(), llave.clone());
                true
            }
        }
        fn borrar(&self, id: &str) -> bool {
            self.1.borrow_mut().remove(id);
            true
        }
    }

    pub const CODIGO: &str = "ABCDE-FGHJK-MNPQR-STVWX-YZ0123";

    /// Abre como en un equipo ya preparado. Cada prueba corre en su hilo, con su llavero.
    pub fn abrir(ruta: PathBuf) -> (Almacen, Option<String>) {
        thread_local!(static LLAVERO: Rc<Memoria> = Memoria::nueva(true));
        let (mut a, e) = Almacen::abrir(ruta, LLAVERO.with(|l| l.clone()));
        if a.estado == Estado::PorCrear {
            a.crear(CODIGO, None).unwrap();
        }
        (a, e)
    }

    #[test]
    fn guarda_edita_y_vuelve_a_leer() {
        let c = Carpeta::nueva("ida-y-vuelta");
        let ruta = c.0.join("sub/datos.json");
        let (mut a, error) = abrir(ruta.clone());
        assert!(error.is_none());
        let mut op = Operacion { total: Some(5.into()), ..Default::default() };
        op.captura.nombre = "Uno".into();
        let id = a.guardar(op.clone(), None, true).unwrap();
        op.captura.nombre = "Dos".into();
        assert_eq!(a.guardar(op.clone(), Some(id), true).unwrap(), id);
        assert_eq!(a.guardar(op, None, true).unwrap(), id + 1);

        let (b, error) = abrir(ruta.clone());
        assert!(error.is_none());
        assert_eq!(b.datos.operaciones.len(), 2);
        assert_eq!(b.datos.operaciones[0].captura.nombre, "Dos");
        assert_eq!(b.datos.operaciones[0].estado(), 1);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&ruta).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn la_bitacora_guarda_solo_los_cambios() {
        let c = Carpeta::nueva("bitacora");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = abrir(ruta.clone());
        let mut op = Operacion { guardada: 10, ..Default::default() };
        op.captura.cantidad = "1".into();
        let id = a.guardar(op.clone(), None, true).unwrap();
        op.guardada = 20;
        a.guardar(op.clone(), Some(id), true).unwrap();
        assert!(a.datos.operaciones[0].anteriores.is_empty());
        assert_eq!(a.datos.operaciones[0].guardada, 10);
        for (cantidad, cuando) in [("2", 30), ("3", 40)] {
            (op.captura.cantidad, op.guardada) = (cantidad.into(), cuando);
            a.guardar(op.clone(), Some(id), true).unwrap();
        }
        let (a, _) = abrir(ruta);
        let guardada = &a.datos.operaciones[0];
        let antes: Vec<_> = guardada.anteriores.iter().map(|o| (o.captura.cantidad.as_str(), o.guardada)).collect();
        assert_eq!((antes, guardada.captura.cantidad.as_str()), (vec![("1", 10), ("2", 30)], "3"));
        assert!(guardada.anteriores.iter().all(|o| o.anteriores.is_empty() && o.id == id));
    }

    #[test]
    fn no_pisa_un_archivo_que_no_entiende() {
        let c = Carpeta::nueva("danado");
        let ruta = c.0.join("datos.json");
        for texto in ["{esto no es json", r#"{"version": 99}"#] {
            fs::write(&ruta, texto).unwrap();
            let (mut a, error) = abrir(ruta.clone());
            assert!(error.is_some());
            assert!(a.guardar(Operacion::default(), None, true).is_err());
            assert_eq!(fs::read_to_string(&ruta).unwrap(), texto);
        }
    }

    #[test]
    fn respalda_y_restaura() {
        let c = Carpeta::nueva("respaldo");
        let (ruta, copia) = (c.0.join("datos.json"), c.0.join("copia.json"));
        let (mut a, _) = abrir(ruta.clone());
        a.guardar(Operacion::default(), None, true).unwrap();
        fs::write(&copia, a.respaldo().unwrap()).unwrap();
        a.cambiar(|d| {
            d.operaciones.clear();
            d.paleta = 2;
        })
        .unwrap();

        for texto in ["{}", "[]", "no es json", r#"{"version": 1}"#, r#"{"version": 2}"#, r#"{"version": 99, "operaciones": []}"#] {
            fs::write(c.0.join("otro.json"), texto).unwrap();
            assert!(matches!(a.leer_respaldo(&c.0.join("otro.json"), None), Err(Falla::Otra(_))), "{texto}");
        }

        let d = a.leer_respaldo(&copia, None).unwrap();
        a.restaurar(d).unwrap();
        let (b, _) = abrir(ruta);
        assert_eq!((b.datos.operaciones.len(), b.datos.paleta), (1, 2));
        let antes = a.leer_respaldo(&c.0.join("Antes de restaurar.json"), None).unwrap();
        assert_eq!((antes.operaciones.len(), antes.paleta), (0, 2));

        // En otro equipo pide el código de donde salió.
        let (mut otro, _) = Almacen::abrir(c.0.join("otro/datos.json"), Memoria::nueva(true));
        otro.crear(&crate::boveda::codigo_nuevo().unwrap(), None).unwrap();
        assert!(matches!(otro.leer_respaldo(&copia, None), Err(Falla::PideSecreto)));
        assert!(matches!(otro.leer_respaldo(&copia, Some("no es")), Err(Falla::Otra(_))));
        assert_eq!(otro.leer_respaldo(&copia, Some(CODIGO)).unwrap().operaciones.len(), 1);
    }

    /// Si alguien borra el archivo con la app abierta, el siguiente guardado lo vuelve a crear completo.
    #[test]
    fn borrar_el_archivo_no_pierde_lo_abierto() {
        let c = Carpeta::nueva("borrado");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = abrir(ruta.clone());
        a.guardar(Operacion::default(), None, true).unwrap();
        fs::remove_file(&ruta).unwrap();
        a.guardar(Operacion::default(), None, true).unwrap();
        assert_eq!(abrir(ruta).0.datos.operaciones.len(), 2);
    }

    /// Una bitácora demasiado anidada se escribiría, pero no se podría leer: no reemplaza el archivo.
    #[test]
    fn no_guarda_lo_que_no_se_podria_leer() {
        let c = Carpeta::nueva("anidado");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = abrir(ruta.clone());
        a.guardar(Operacion::default(), None, true).unwrap();
        let antes = fs::read(&ruta).unwrap();
        let mut profunda = Operacion { id: 9, ..Default::default() };
        for _ in 0..200 {
            profunda = Operacion { anteriores: vec![profunda], ..Default::default() };
        }
        assert!(a.cambiar(|d| d.operaciones.push(profunda)).is_err());
        assert_eq!(fs::read(&ruta).unwrap(), antes);
        assert_eq!(abrir(ruta).0.datos.operaciones.len(), 1);
    }

    /// Un archivo como lo escribía la 1.0.0.
    fn de_la_1_0(ruta: &Path) {
        let mut op = Operacion { id: 1, ..Default::default() };
        op.captura.nombre = "Nombre secreto".into();
        fs::write(ruta, serde_json::to_vec_pretty(&Datos { operaciones: vec![op], paleta: 3, ..Default::default() }).unwrap()).unwrap();
    }

    #[test]
    fn cifra_lo_de_la_1_0_sin_perder_nada() {
        let c = Carpeta::nueva("migra");
        let ruta = c.0.join("datos.json");
        de_la_1_0(&ruta);
        // La copia que la 1.0.0 hacía antes de restaurar.
        de_la_1_0(&c.0.join("Antes de restaurar.json"));
        let claro = fs::read(&ruta).unwrap();

        // Sin llavero ni contraseña no avanza, y el archivo queda como estaba.
        let (mut a, _) = Almacen::abrir(ruta.clone(), Memoria::nueva(false));
        assert_eq!((a.estado(), a.datos.paleta), (Estado::PorCrear, 3));
        assert!(a.guardar(Operacion::default(), None, true).is_err());
        assert!(a.crear(CODIGO, None).is_err());
        assert_eq!(fs::read(&ruta).unwrap(), claro);

        let llavero = Memoria::nueva(true);
        let (mut a, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        a.crear(CODIGO, None).unwrap();
        a.cambiar(|d| d.quieto = true).unwrap();
        fs::write(c.0.join("copia.json"), a.respaldo().unwrap()).unwrap();
        for f in fs::read_dir(&c.0).unwrap() {
            let texto = fs::read_to_string(f.unwrap().path()).unwrap();
            assert!(!texto.contains("secreto") && !texto.contains("operaciones"));
        }
        let (a, _) = Almacen::abrir(ruta.clone(), llavero);
        assert_eq!((a.estado(), a.datos.operaciones[0].captura.nombre.as_str(), a.datos.paleta), (Estado::Abierto, "Nombre secreto", 3));

        // Lo que hacía la 1.0.0 al leer: sin un número mayor que 1, lo tomaría por un archivo vacío.
        let visto: Datos = serde_json::from_slice(&fs::read(&ruta).unwrap()).unwrap();
        assert!(visto.version > 1);
    }

    #[test]
    fn sin_la_llave_pide_el_codigo_y_no_crea_otra() {
        let c = Carpeta::nueva("codigo");
        let ruta = c.0.join("datos.json");
        abrir(ruta.clone()).0.guardar(Operacion::default(), None, true).unwrap();
        let antes = fs::read(&ruta).unwrap();

        let llavero = Memoria::nueva(true);
        let (mut a, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        assert_eq!(a.estado(), Estado::Cerrado);
        assert!(a.crear(CODIGO, None).is_err() && a.guardar(Operacion::default(), None, true).is_err());
        assert!(a.desbloquear("ABCDE").is_err());
        assert_eq!(fs::read(&ruta).unwrap(), antes);
        assert!(a.desbloquear(&CODIGO.to_lowercase()).unwrap());
        assert_eq!(a.datos.operaciones.len(), 1);
        assert_eq!(Almacen::abrir(ruta.clone(), llavero.clone()).0.estado(), Estado::Abierto);

        // Con un código nuevo, el anterior deja de abrir y otra ventana abierta no escribe encima.
        let (mut vieja, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        let nuevo = crate::boveda::codigo_nuevo().unwrap();
        a.cambiar_codigo(&nuevo, "").unwrap();
        assert!(vieja.guardar(Operacion::default(), None, true).is_err());
        assert_eq!(llavero.1.borrow().len(), 1, "la llave anterior se borra");
        let (mut b, _) = Almacen::abrir(ruta, Memoria::nueva(true));
        assert!(b.desbloquear(CODIGO).is_err());
        b.desbloquear(&nuevo).unwrap();
        assert_eq!(b.datos.operaciones.len(), 1);
    }

    #[test]
    fn la_contrasena_saca_la_llave_del_llavero() {
        let c = Carpeta::nueva("contrasena");
        let ruta = c.0.join("datos.json");
        let llavero = Memoria::nueva(true);
        let (mut a, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        a.crear(CODIGO, None).unwrap();
        let (mut otra, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        assert!(a.cambiar_contrasena("", Some("corta")).is_err());
        a.cambiar_contrasena("", Some("una frase larga")).unwrap();
        assert!(llavero.1.borrow().is_empty());
        // Otra ventana que guarda no quita la contraseña.
        otra.guardar(Operacion::default(), None, true).unwrap();

        let (mut b, _) = Almacen::abrir(ruta.clone(), llavero.clone());
        assert_eq!(b.estado(), Estado::Cerrado);
        b.desbloquear("una frase larga").unwrap();
        assert!(llavero.1.borrow().is_empty(), "entrar no devuelve la llave al llavero");
        assert!(b.cambiar_codigo(CODIGO, "no es").is_err());
        b.cambiar_codigo(CODIGO, "una frase larga").unwrap();
        assert!(b.cambiar_contrasena("no es", None).is_err());
        // Si no se puede escribir, la contraseña sigue y la llave no se queda en el llavero.
        let estorbo = ruta.with_extension("tmp");
        fs::create_dir(&estorbo).unwrap();
        assert!(b.cambiar_contrasena("una frase larga", None).is_err());
        assert!(b.tiene_contrasena() && llavero.1.borrow().is_empty());
        fs::remove_dir(&estorbo).unwrap();
        // Quien olvidó la contraseña la cambia con el código.
        b.cambiar_contrasena(CODIGO, Some("otra frase larga")).unwrap();
        b.cambiar_contrasena("otra frase larga", None).unwrap();
        let (b, _) = Almacen::abrir(ruta, llavero);
        assert_eq!((b.estado(), b.datos.operaciones.len()), (Estado::Abierto, 1));
    }

    #[test]
    fn empezar_de_nuevo_aparta_sin_borrar() {
        let c = Carpeta::nueva("apartar");
        let ruta = c.0.join("datos.json");
        abrir(ruta.clone());
        let antes = fs::read(&ruta).unwrap();
        let (mut a, _) = Almacen::abrir(ruta.clone(), Memoria::nueva(true));
        let apartado = a.empezar_de_nuevo().unwrap();
        assert_eq!((a.estado(), fs::read(&apartado).unwrap()), (Estado::PorCrear, antes));
        a.crear(CODIGO, None).unwrap();
        assert_ne!(a.empezar_de_nuevo().unwrap(), apartado);
    }

    #[test]
    fn dos_ventanas_no_se_pisan() {
        let c = Carpeta::nueva("dos");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = abrir(ruta.clone());
        let (mut b, _) = abrir(ruta);
        a.guardar(Operacion::default(), None, true).unwrap();
        b.guardar(Operacion::default(), None, true).unwrap();
        assert_eq!(b.datos.operaciones.len(), 2);
    }

    /// Otra ventana cambia el archivo entre dos guardados: no se pierde nada y lo que queda en memoria es lo del disco.
    #[test]
    fn lo_de_otra_ventana_no_se_pierde() {
        let c = Carpeta::nueva("otra-ventana");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = abrir(ruta.clone());
        a.guardar(Operacion { guardada: 1, ..Default::default() }, None, true).unwrap();
        let (mut b, _) = abrir(ruta.clone());
        b.guardar(Operacion { guardada: 2, ..Default::default() }, None, true).unwrap();
        a.cambiar(|d| d.paleta = 2).unwrap();
        assert_eq!(a.datos.operaciones.len(), 2);
        let (fresca, _) = abrir(ruta.clone());
        assert_eq!(format!("{:?}", a.datos), format!("{:?}", fresca.datos));

        // Otra ventana pone contraseña: lo que guarda esta después la conserva.
        let (mut b, _) = abrir(ruta.clone());
        b.cambiar_contrasena(CODIGO, Some("una frase larga")).unwrap();
        a.cambiar(|d| d.paleta = 3).unwrap();
        assert!(a.tiene_contrasena());

        // Un archivo sin cifrar en su lugar: no se sobrescribe.
        let claro = r#"{"version": 1, "operaciones": []}"#;
        fs::write(&ruta, claro).unwrap();
        assert!(a.cambiar(|d| d.paleta = 4).is_err());
        assert_eq!(fs::read_to_string(&ruta).unwrap(), claro);
    }

    /// La unidad y el domicilio de la 1.2.0 pasan a los campos de hoy sin cambiar el valor.
    #[test]
    fn lo_guardado_por_la_1_2_0_se_pone_al_dia() {
        let viejo = r#"{"operaciones":[{"captura":{"cantidad":"100","precio":"30","pedimento":
            {"umc":"6","umc_cantidad":"400","domicilio":"Calle 1, Centro","rfc":"X"}}}],"importador":{"domicilio":"Calle 2"}}"#;
        let d = serde_json::from_str::<Datos>(viejo).unwrap().al_dia();
        let c = &d.operaciones[0].captura;
        assert_eq!((c.cantidad.as_str(), c.precio.as_str(), c.unidad.as_str(), c.cantidad_tarifa.as_str()), ("400", "7.5", "6", "100"));
        assert_eq!(c.pedimento.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(), [("calle", "Calle 1, Centro"), ("rfc", "X")]);
        assert_eq!(d.importador["calle"], "Calle 2");
        // Ya al día, no cambia otra vez.
        assert_eq!(d.clone().al_dia().operaciones, d.operaciones);
    }

    /// Un archivo que escribió la 1.5.0, con la contraseña `CODIGO`, sin cambiar una letra.
    const DE_LA_1_5: &str = r#"{
  "version": 2,
  "id": "d398c78bed5397a8c5b804b1c4b7e185",
  "codigo": {
    "sal": "947b62d469f88bf5e617cd97d515b08f",
    "llave": {
      "nonce": "2f63b7732574d5a4833df743",
      "datos": "a31d5615343e465ef9f35ed44d9fef01eb904017f33fc02873dcd9478aab8633f91f56d88e203b99e2f6338d36d6476f"
    }
  },
  "contrasena": null,
  "contenido": {
    "nonce": "508cb6e49a7dfb188d787843",
    "datos": "ff40609455eade6a4fd63f81f045c5a75dba4eee3d57892994c87857f04d4b3b171afe144aa717cd1a1a6c505087048ac69dc389bec1a0c4b08da7c0eb6be7b1cba370109fe0c61c251b6ca9ddff26c3bdc99723bfe59a72e092a1d63706fbb01bac4f065826e6b5b3dbcdcdb2b7a397b35a3eed43b6effb455069e5b15b55be9bbd4b9ea82a29c72e91cfd72f42b043ae944a242697bbf5ba3a660a806de34f2f9c03aa91624714f49be82aa5fe3f4bf789aece00282b3a5ab5dff6466be1eabba1bae675fa52adc872e65d2d5d6cd57d4090eec7d6b28b21429783e12f70f1ca8e60d2b59f3546c9124883a0289de27df3c469ea177b09e07522ca16b587f804bf4e65d7f024fdaedbfd59894d52ab5dcbdbcf1932f56cf3452aa24ee74c233a8814a89d24728eb8d30a2ba0b70ae9f126a02945cec435d56521dd0696dfedda0c55c193b23d342d63b57431c2d0dd0ad9c38710c5da1363afdd0aa5594143c9626ece67c2573be40c38edfae19bccbeac946ac325766afa46c96090bf3cbc7da7c10d7f21ba41e3bd1cd873c9393f40a223769d34ea88f9cd59386ef61e70cb42377ea44f484623eb2dac3cc614f9805c901984c4fd208e73f760a52d97386fef5a56c66847e2998dedc909603a42d44fad9b8815b2e29f4a07a9d474471f9af72f2ab51b84aad9ccee0ad251458ddcbe2f7eb1d8eb7951a4791ad718e9715f90f52de14197dc44f159b4945589ff8da8591643191ad7dc32c9fc0fb7ded28a2d9e39e69f59e16b893221000cc09a28c9513740cdc84b55c04a060af527cff96400fb11b40b112732367fd1eff0ecb071159021fea79e1580153106c0d3831c24b6798726ef40b7a90006f3e1b7a13bcdbaf7f53cab9996cd0c175d60d54cb022dc546cf8ba3361fc1d47bc2967341a54777c3583810b867f6cf7023cf68cace1299867f30f48fc284f3d"
  }
}"#;

    /// Lo que la 1.5.0 escribió se abre, y lo nuevo se escribe con el mismo formato.
    #[test]
    fn abre_lo_escrito_por_la_1_5() {
        let c = Carpeta::nueva("version-1-5");
        let ruta = c.0.join("datos.json");
        fs::write(&ruta, DE_LA_1_5).unwrap();
        let (mut a, error) = Almacen::abrir(ruta.clone(), Memoria::nueva(true));
        assert!(error.is_none() && a.estado() == Estado::Cerrado);
        a.desbloquear(CODIGO).unwrap();
        assert_eq!((a.datos.operaciones[0].captura.nombre.as_str(), a.datos.operaciones[0].total, a.datos.paleta), ("Ejemplo ñandú", Some(5.into()), 2));
        a.cambiar(|d| d.paleta = 1).unwrap();
        let escrito: serde_json::Value = serde_json::from_slice(&fs::read(&ruta).unwrap()).unwrap();
        assert_eq!((escrito["version"].as_u64(), escrito["contenido"]["nonce"].as_str().map(str::len)), (Some(2), Some(24)));
        let (mut b, _) = Almacen::abrir(ruta, Memoria::nueva(true));
        b.desbloquear(CODIGO).unwrap();
        assert_eq!((b.datos.paleta, b.datos.operaciones.len()), (1, 1));
    }
}
