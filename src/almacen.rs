//! Las operaciones de la persona, en un archivo de su equipo.
//!
//! Cada cambio lee el archivo, lo modifica y lo reemplaza completo. Así dos ventanas no se pisan
//! y un archivo que no se puede leer nunca se sobrescribe.
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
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
    /// Datos del importador para el pedimento, por clave de campo.
    pub importador: BTreeMap<String, String>,
    /// Dónde se guarda lo que se exporta. `None`: la carpeta de descargas.
    pub carpeta: Option<PathBuf>,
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
            importador: BTreeMap::new(),
            carpeta: None,
        }
    }
}

pub struct Almacen {
    ruta: PathBuf,
    pub datos: Datos,
}

/// Lee un respaldo. Cualquier otro JSON se rechaza: restaurarlo borraría todo.
pub fn leer_respaldo(ruta: &Path) -> Result<Datos, String> {
    let texto = fs::read_to_string(ruta).map_err(|e| format!("No se pudo leer el respaldo: {e}"))?;
    let forma: serde_json::Value = serde_json::from_str(&texto).unwrap_or_default();
    if !forma["version"].is_u64() || !forma["operaciones"].is_array() {
        return Err("Ese archivo no es un respaldo de Tasaria.".into());
    }
    if forma["version"].as_u64() > Some(VERSION.into()) {
        return Err("El respaldo es de una versión más nueva de Tasaria.".into());
    }
    serde_json::from_value(forma).map_err(|_| "El respaldo está dañado.".into())
}

fn leer(ruta: &Path) -> Result<Datos, String> {
    let texto = match fs::read_to_string(ruta) {
        Ok(t) => t,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Datos::default()),
        Err(e) => return Err(format!("No se pudo leer el archivo de operaciones: {e}")),
    };
    let datos: Datos = serde_json::from_str(&texto)
        .map_err(|_| "El archivo de operaciones está dañado. No se modificó.".to_string())?;
    if datos.version > VERSION {
        return Err("El archivo de operaciones es de una versión más nueva. No se modificó.".into());
    }
    Ok(datos)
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

fn escribir(ruta: &Path, datos: &Datos) -> std::io::Result<()> {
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
    f.write_all(&serde_json::to_vec_pretty(datos)?)?;
    f.sync_all()?;
    fs::rename(&temporal, ruta)
}

impl Almacen {
    /// Si el archivo no se puede leer, devuelve el motivo y la app sigue sin operaciones.
    pub fn abrir(ruta: PathBuf) -> (Self, Option<String>) {
        let (datos, error) = match leer(&ruta) {
            Ok(d) => (d, None),
            Err(e) => (Datos::default(), Some(e)),
        };
        (Almacen { ruta, datos }, error)
    }

    pub fn ruta(&self) -> &Path {
        &self.ruta
    }

    /// Aplica un cambio sobre lo que hay en disco y lo guarda. Si falla, nada cambia.
    pub fn cambiar<R>(&mut self, cambio: impl FnOnce(&mut Datos) -> R) -> Result<R, String> {
        let mut datos = leer(&self.ruta)?;
        let r = cambio(&mut datos);
        datos.version = VERSION;
        escribir(&self.ruta, &datos).map_err(|e| format!("No se pudo guardar: {e}"))?;
        self.datos = datos;
        Ok(r)
    }

    /// Lo guardado, listo para escribirse en un respaldo.
    pub fn respaldo(&self) -> Result<Vec<u8>, String> {
        let datos = Datos { version: VERSION, ..leer(&self.ruta)? };
        serde_json::to_vec_pretty(&datos).map_err(|e| format!("No se pudo respaldar: {e}"))
    }

    /// Cambia lo guardado por un respaldo. Antes copia el archivo actual, aunque esté dañado.
    /// La apariencia y la carpeta son de este equipo: se conservan.
    pub fn restaurar(&mut self, respaldo: Datos) -> Result<(), String> {
        match fs::read(&self.ruta) {
            Ok(actual) => {
                let carpeta = self.ruta.parent().expect("la ruta tiene carpeta");
                crate::exportar::escribir(carpeta, "Antes de restaurar", "json", actual)?;
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(e) => return Err(format!("No se pudo copiar lo actual: {e}")),
        }
        let a = &self.datos;
        let datos = Datos {
            version: VERSION,
            tema: a.tema,
            quieto: a.quieto,
            paleta: a.paleta,
            letra: a.letra,
            carpeta: a.carpeta.clone(),
            ..respaldo
        };
        escribir(&self.ruta, &datos).map_err(|e| format!("No se pudo guardar: {e}"))?;
        self.datos = datos;
        Ok(())
    }

    /// Guarda una operación. Sin `id`, o si ya no existe, la agrega. Devuelve su id.
    pub fn guardar(&mut self, mut op: Operacion, id: Option<i32>) -> Result<i32, String> {
        self.cambiar(|d| {
            let lugar = id.and_then(|id| d.operaciones.iter().position(|o| o.id == id));
            op.id = match lugar {
                Some(i) => d.operaciones[i].id,
                None => d.operaciones.iter().map(|o| o.id).max().unwrap_or(0) + 1,
            };
            let id = op.id;
            match lugar {
                Some(i) => d.operaciones[i] = op,
                None => d.operaciones.push(op),
            }
            id
        })
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;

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

    #[test]
    fn guarda_edita_y_vuelve_a_leer() {
        let c = Carpeta::nueva("ida-y-vuelta");
        let ruta = c.0.join("sub/datos.json");
        let (mut a, error) = Almacen::abrir(ruta.clone());
        assert!(error.is_none());
        let mut op = Operacion { total: Some(5.into()), ..Default::default() };
        op.captura.nombre = "Uno".into();
        let id = a.guardar(op.clone(), None).unwrap();
        op.captura.nombre = "Dos".into();
        assert_eq!(a.guardar(op.clone(), Some(id)).unwrap(), id);
        assert_eq!(a.guardar(op, None).unwrap(), id + 1);

        let (b, error) = Almacen::abrir(ruta.clone());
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
    fn no_pisa_un_archivo_que_no_entiende() {
        let c = Carpeta::nueva("danado");
        let ruta = c.0.join("datos.json");
        for texto in ["{esto no es json", r#"{"version": 99}"#] {
            fs::write(&ruta, texto).unwrap();
            let (mut a, error) = Almacen::abrir(ruta.clone());
            assert!(error.is_some());
            assert!(a.guardar(Operacion::default(), None).is_err());
            assert_eq!(fs::read_to_string(&ruta).unwrap(), texto);
        }
    }

    #[test]
    fn respalda_y_restaura() {
        let c = Carpeta::nueva("respaldo");
        let (ruta, copia) = (c.0.join("datos.json"), c.0.join("copia.json"));
        let (mut a, _) = Almacen::abrir(ruta.clone());
        a.guardar(Operacion::default(), None).unwrap();
        fs::write(&copia, a.respaldo().unwrap()).unwrap();
        a.cambiar(|d| {
            d.operaciones.clear();
            d.paleta = 2;
        })
        .unwrap();
        let actual = fs::read_to_string(&ruta).unwrap();

        // Otros archivos no pasan: con `serde(default)`, "{}" parecería un respaldo vacío.
        for texto in ["{}", "[]", "no es json", r#"{"version": 1}"#, r#"{"version": 99, "operaciones": []}"#] {
            fs::write(c.0.join("otro.json"), texto).unwrap();
            assert!(leer_respaldo(&c.0.join("otro.json")).is_err(), "{texto}");
        }

        a.restaurar(leer_respaldo(&copia).unwrap()).unwrap();
        let (b, _) = Almacen::abrir(ruta.clone());
        assert_eq!((b.datos.operaciones.len(), b.datos.paleta), (1, 2));
        assert_eq!(fs::read_to_string(c.0.join("Antes de restaurar.json")).unwrap(), actual);

        // Con el archivo dañado también se puede, y lo dañado se conserva.
        fs::write(&ruta, "{dañado").unwrap();
        let (mut a, error) = Almacen::abrir(ruta);
        assert!(error.is_some());
        a.restaurar(leer_respaldo(&copia).unwrap()).unwrap();
        assert_eq!(fs::read_to_string(c.0.join("Antes de restaurar (2).json")).unwrap(), "{dañado");
    }

    #[test]
    fn dos_ventanas_no_se_pisan() {
        let c = Carpeta::nueva("dos");
        let ruta = c.0.join("datos.json");
        let (mut a, _) = Almacen::abrir(ruta.clone());
        let (mut b, _) = Almacen::abrir(ruta);
        a.guardar(Operacion::default(), None).unwrap();
        b.guardar(Operacion::default(), None).unwrap();
        assert_eq!(b.datos.operaciones.len(), 2);
    }
}
