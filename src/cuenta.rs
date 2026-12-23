//! Inicio de sesión opcional, contra el servidor de cuentas (Better Auth administrado por AWS Amplify).
//!
//! Solo viajan nombre, correo y contraseña. Las operaciones no pasan por aquí.
//! La sesión se guarda en el llavero del sistema, nunca en un archivo.
use crate::{Cuenta, Ventana};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slint::{ComponentHandle, Weak};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

const COOKIE: &str = "amplifygen3.session_token=";
const MINIMO: usize = 12;
const MAXIMO: usize = 128;

/// Dirección y clave publicable. No son secretas: el servidor las espera de cualquier cliente.
#[derive(Deserialize)]
pub struct Servidor {
    servidor: String,
    clave: String,
    /// El sitio: páginas legales y destino al terminar de cambiar la contraseña.
    pub sitio: String,
    /// Si se pueden crear cuentas. Debe coincidir con `disableSignUp` en amplify.jsonc.
    pub registro: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Sesion {
    cookie: String,
    nombre: String,
    correo: String,
}

#[derive(Debug, PartialEq)]
enum Falla {
    SinConexion,
    /// Código del servidor.
    Rechazo(String),
}

impl Falla {
    fn texto(&self) -> &'static str {
        match self {
            Falla::SinConexion => "No hay conexión con el servidor de cuentas. Puedes seguir sin cuenta.",
            Falla::Rechazo(c) => match c.as_str() {
                "INVALID_EMAIL_OR_PASSWORD" => "El correo o la contraseña no coinciden.",
                "EMAIL_NOT_VERIFIED" => "Falta confirmar tu correo. Abre el vínculo que te enviamos.",
                "INVALID_EMAIL" | "VALIDATION_ERROR" => "Revisa el correo: el servidor no lo acepta.",
                "PASSWORD_COMPROMISED" => "Esa contraseña apareció en una filtración. Usa otra.",
                "EMAIL_PASSWORD_SIGN_UP_DISABLED" => "El registro está cerrado por ahora. Puedes seguir sin cuenta.",
                "429" => "Demasiados intentos. Espera un minuto.",
                _ => "El servidor de cuentas no pudo responder. Inténtalo más tarde.",
            },
        }
    }
}

struct Respuesta {
    cuerpo: Value,
    cookie: Option<String>,
}

/// La cookie de sesión con su nombre y sin sus atributos.
fn galleta(encabezado: &str) -> Option<String> {
    let par = encabezado.split(';').next()?.trim();
    // Con https el servidor antepone "__Host-" y borra otras variantes, que llegan vacías.
    let (_, valor) = par.split_once(COOKIE)?;
    (!valor.is_empty()).then(|| par.to_string())
}

/// Errores de nombre, correo y contraseña, en ese orden. Vacío si están bien.
fn revisar(modo: i32, nombre: &str, correo: &str, contrasena: &str) -> [&'static str; 3] {
    let correo_bien = correo.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.'))
        && !correo.contains(char::is_whitespace);
    let largo = contrasena.chars().count();
    [
        if modo == 1 && nombre.is_empty() { "Escribe tu nombre." } else { "" },
        if correo_bien { "" } else { "Escribe un correo completo." },
        match modo {
            0 if largo == 0 => "Escribe tu contraseña.",
            1 if largo < MINIMO => "Usa 12 caracteres o más.",
            1 if largo > MAXIMO => "Usa 128 caracteres o menos.",
            _ => "",
        },
    ]
}

impl Servidor {
    pub fn incluido() -> Self {
        serde_json::from_str(include_str!("../recursos/cuenta.json")).expect("cuenta.json es válido")
    }

    /// Sin dirección, la app no ofrece cuentas.
    pub fn disponible(&self) -> bool {
        !self.servidor.is_empty()
    }

    fn pedir(&self, metodo: &str, ruta: &str, cuerpo: Option<Value>, cookie: Option<&str>) -> Result<Respuesta, Falla> {
        let agente: ureq::Agent = ureq::Agent::config_builder()
            // Solo la prueba contra un servidor local usa http.
            .https_only(!cfg!(test))
            .max_redirects(0)
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent(concat!("Tasaria/", env!("CARGO_PKG_VERSION")))
            .build()
            .into();
        let mut p = ureq::http::Request::builder()
            .method(metodo)
            .uri(format!("{}/auth/{ruta}", self.servidor))
            .header("apikey", &self.clave)
            .header("origin", &self.servidor)
            .header("x-amplifygen3-locale", "es");
        if let Some(c) = cookie {
            p = p.header("cookie", c);
        }
        let r = match cuerpo {
            Some(c) => p.header("content-type", "application/json").body(c.to_string()).map(|p| agente.run(p)),
            None => p.body(String::new()).map(|p| agente.run(p)),
        };
        let mut r = r.map_err(|_| Falla::SinConexion)?.map_err(|_| Falla::SinConexion)?;
        let estado = r.status();
        let cookie = r.headers().get_all("set-cookie").iter().filter_map(|c| c.to_str().ok()).find_map(galleta);
        let cuerpo = r.body_mut().with_config().limit(64 * 1024).read_json::<Value>().unwrap_or(Value::Null);
        if estado.as_u16() == 429 {
            return Err(Falla::Rechazo("429".into()));
        }
        if !estado.is_success() {
            return Err(Falla::Rechazo(cuerpo["code"].as_str().unwrap_or_default().into()));
        }
        Ok(Respuesta { cuerpo, cookie })
    }

    fn entrar(&self, correo: &str, contrasena: &str) -> Result<Sesion, Falla> {
        let r = self.pedir("POST", "sign-in/email", Some(json!({ "email": correo, "password": contrasena })), None)?;
        let cookie = r.cookie.ok_or(Falla::Rechazo(String::new()))?;
        Ok(sesion(&r.cuerpo["user"], cookie))
    }

    fn crear(&self, nombre: &str, correo: &str, contrasena: &str) -> Result<(), Falla> {
        let datos = json!({ "name": nombre, "email": correo, "password": contrasena });
        self.pedir("POST", "sign-up/email", Some(datos), None).map(|_| ())
    }

    fn recuperar(&self, correo: &str) -> Result<(), Falla> {
        // El formulario para la contraseña nueva es una página del servidor de cuentas.
        let pagina = ureq::http::Uri::try_from(&self.servidor).map_err(|_| Falla::SinConexion)?;
        let vuelta = format!(
            "{}auth/ui/reset-password?key={}&lang=es&redirect_uri={}",
            pagina,
            self.clave,
            self.sitio.replace(':', "%3A").replace('/', "%2F")
        );
        self.pedir("POST", "request-password-reset", Some(json!({ "email": correo, "redirectTo": vuelta })), None).map(|_| ())
    }

    /// La sesión al día, o `None` si el servidor ya la cerró.
    fn vigente(&self, s: &Sesion) -> Result<Option<Sesion>, Falla> {
        let r = self.pedir("GET", "get-session", None, Some(&s.cookie))?;
        Ok(r.cuerpo["user"].is_object().then(|| sesion(&r.cuerpo["user"], r.cookie.unwrap_or(s.cookie.clone()))))
    }

    /// Acciones de una sesión abierta: "sign-out", "revoke-other-sessions" y "delete-user".
    fn accion(&self, ruta: &str, s: &Sesion) -> Result<(), Falla> {
        self.pedir("POST", ruta, Some(json!({})), Some(&s.cookie)).map(|_| ())
    }
}

fn sesion(usuario: &Value, cookie: String) -> Sesion {
    let texto = |campo: &str| usuario[campo].as_str().unwrap_or_default().to_string();
    Sesion { cookie, nombre: texto("name"), correo: texto("email") }
}

/// El llavero: Secret Service en Linux, Administrador de credenciales en Windows.
fn llavero() -> Option<keyring::Entry> {
    keyring::Entry::new("tasaria", "sesion").ok()
}

fn guardada() -> Option<Sesion> {
    serde_json::from_str(&llavero()?.get_password().ok()?).ok()
}

/// Dice si se pudo guardar.
fn guardar(s: &Sesion) -> bool {
    let texto = serde_json::to_string(s).expect("la sesión es texto");
    llavero().is_some_and(|l| l.set_password(&texto).is_ok())
}

fn olvidar() {
    if let Some(l) = llavero() {
        let _ = l.delete_credential();
    }
}

fn mostrar(v: &Ventana, s: Option<&Sesion>) {
    let c = v.global::<Cuenta>();
    c.set_activa(s.is_some());
    c.set_de_nombre(s.map(|s| s.nombre.as_str()).unwrap_or_default().into());
    c.set_de_correo(s.map(|s| s.correo.as_str()).unwrap_or_default().into());
}

fn limpiar(c: &Cuenta) {
    c.set_error("".into());
    c.set_nota("".into());
    c.set_error_nombre("".into());
    c.set_error_correo("".into());
    c.set_error_contrasena("".into());
}

/// Hace el trabajo de red en otro hilo y entrega el resultado a la interfaz.
fn en_fondo<R: Send + 'static>(
    v: Weak<Ventana>,
    trabajo: impl FnOnce() -> R + Send + 'static,
    al_terminar: impl FnOnce(&Ventana, R) + Send + 'static,
) {
    std::thread::spawn(move || {
        let r = trabajo();
        let _ = v.upgrade_in_event_loop(move |v| al_terminar(&v, r));
    });
}

type Abierta = Arc<Mutex<Option<Sesion>>>;

fn actual(a: &Abierta) -> Option<Sesion> {
    a.lock().expect("ningún hilo falla con el candado").clone()
}

fn poner(a: &Abierta, s: Option<Sesion>) {
    *a.lock().expect("ningún hilo falla con el candado") = s;
}

/// Une la pantalla con el servidor. `bienvenida` la muestra al abrir por primera vez.
pub fn conectar(v: &Ventana, servidor: Servidor, bienvenida: bool) {
    let servidor = Arc::new(servidor);
    let abierta = Abierta::default();
    let c = v.global::<Cuenta>();
    c.set_disponible(true);
    c.set_registro(servidor.registro);
    // Sin registro, casi nadie tiene con qué entrar: no se interrumpe el arranque.
    c.set_abierta(bienvenida && servidor.registro);

    // La sesión guardada se muestra de inmediato y se confirma después. Sin conexión, sigue abierta.
    let (s, a) = (servidor.clone(), abierta.clone());
    let debil = v.as_weak();
    std::thread::spawn(move || {
        let Some(vieja) = guardada() else { return };
        poner(&a, Some(vieja.clone()));
        let inicial = vieja.clone();
        let _ = debil.upgrade_in_event_loop(move |v| {
            mostrar(&v, Some(&inicial));
            v.global::<Cuenta>().set_abierta(false);
        });
        let Ok(nueva) = s.vigente(&vieja) else { return };
        // Si mientras tanto salió o entró con otra cuenta, manda lo más reciente.
        let mut candado = a.lock().expect("ningún hilo falla con el candado");
        if candado.as_ref() != Some(&vieja) {
            return;
        }
        match &nueva {
            Some(n) if *n != vieja => _ = guardar(n),
            Some(_) => {}
            None => olvidar(),
        }
        *candado = nueva.clone();
        drop(candado);
        let _ = debil.upgrade_in_event_loop(move |v| mostrar(&v, nueva.as_ref()));
    });

    let debil = v.as_weak();
    c.on_cambiar(move |modo| {
        let Some(v) = debil.upgrade() else { return };
        let c = v.global::<Cuenta>();
        limpiar(&c);
        c.set_contrasena("".into());
        c.set_modo(modo);
    });

    let (debil, s, a) = (v.as_weak(), servidor.clone(), abierta.clone());
    c.on_enviar(move || {
        let Some(v) = debil.upgrade() else { return };
        let c = v.global::<Cuenta>();
        if c.get_ocupada() {
            return;
        }
        limpiar(&c);
        let modo = c.get_modo();
        let (nombre, correo) = (c.get_nombre().trim().to_string(), c.get_correo().trim().to_string());
        let contrasena = c.get_contrasena().to_string();
        let errores = revisar(modo, &nombre, &correo, &contrasena);
        c.set_error_nombre(errores[0].into());
        c.set_error_correo(errores[1].into());
        c.set_error_contrasena(errores[2].into());
        if errores.iter().any(|e| !e.is_empty()) {
            return;
        }
        c.set_ocupada(true);
        let (s, a, para) = (s.clone(), a.clone(), correo.clone());
        en_fondo(
            v.as_weak(),
            move || match modo {
                0 => s.entrar(&correo, &contrasena).map(|sesion| {
                    let guardada = guardar(&sesion);
                    poner(&a, Some(sesion.clone()));
                    Some((sesion, guardada))
                }),
                1 => s.crear(&nombre, &correo, &contrasena).map(|_| None),
                _ => s.recuperar(&correo).map(|_| None),
            },
            move |v, r| {
                let c = v.global::<Cuenta>();
                c.set_ocupada(false);
                match r {
                    Ok(Some((sesion, guardada))) => {
                        c.set_contrasena("".into());
                        mostrar(v, Some(&sesion));
                        c.invoke_cerrar();
                        if !guardada {
                            avisar(v, "Sin llavero en este equipo: la sesión se cierra al salir de la app.");
                        }
                    }
                    Ok(None) => {
                        c.set_contrasena("".into());
                        c.set_modo(0);
                        c.set_nota(if modo == 1 {
                            format!("Enviamos un vínculo a {para}. Ábrelo para confirmar tu correo y después entra aquí.").into()
                        } else {
                            format!("Si {para} tiene cuenta, le llega un vínculo para cambiar la contraseña.").into()
                        });
                    }
                    Err(f) => c.set_error(f.texto().into()),
                }
            },
        );
    });

    let (debil, s, a) = (v.as_weak(), servidor.clone(), abierta.clone());
    c.on_salir(move || {
        let Some(v) = debil.upgrade() else { return };
        let Some(sesion) = actual(&a) else { return };
        // En este equipo se cierra siempre, aunque el servidor no conteste.
        poner(&a, None);
        mostrar(&v, None);
        let s = s.clone();
        en_fondo(
            v.as_weak(),
            move || {
                olvidar();
                s.accion("sign-out", &sesion)
            },
            |v, r| {
                avisar(v, match r {
                    Ok(()) => "Cerraste la sesión.",
                    Err(_) => "Cerraste la sesión en este equipo. Sin conexión, el servidor la cierra en 7 días.",
                })
            },
        );
    });

    for (ruta, bien) in [
        ("revoke-other-sessions", "Se cerró la sesión en tus otros equipos."),
        ("delete-user", "Te enviamos un correo. Abre su vínculo para borrar la cuenta."),
    ] {
        let (debil, s, a) = (v.as_weak(), servidor.clone(), abierta.clone());
        let hacer = move || {
            let (Some(v), Some(sesion)) = (debil.upgrade(), actual(&a)) else { return };
            let s = s.clone();
            en_fondo(v.as_weak(), move || s.accion(ruta, &sesion), move |v, r| match r {
                Ok(()) => avisar(v, bien),
                Err(f) => {
                    let aviso = v.global::<crate::Aviso>();
                    aviso.set_es_error(true);
                    aviso.set_texto(f.texto().into());
                }
            });
        };
        if ruta == "delete-user" { c.on_borrar(hacer) } else { c.on_salir_otros(hacer) }
    }
}

fn avisar(v: &Ventana, texto: &str) {
    let a = v.global::<crate::Aviso>();
    a.set_es_error(false);
    a.set_texto(texto.into());
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cookie_de_sesion() {
        let c = |t| galleta(t);
        assert_eq!(c("amplifygen3.session_token=a.b%3D; Path=/; HttpOnly").as_deref(), Some("amplifygen3.session_token=a.b%3D"));
        assert_eq!(c("__Host-amplifygen3.session_token=x; Secure").as_deref(), Some("__Host-amplifygen3.session_token=x"));
        // Al cerrar sesión el servidor la manda vacía.
        assert_eq!(c("amplifygen3.session_token=; Max-Age=0"), None);
        assert_eq!(c("amplifygen3.session_data=x"), None);
    }

    #[test]
    fn revisa_antes_de_enviar() {
        assert_eq!(revisar(0, "", "ana@prueba.mx", "x"), ["", "", ""]);
        assert_eq!(revisar(1, "Ana", "ana@prueba.mx", "doce letras."), ["", "", ""]);
        assert_eq!(revisar(2, "", "ana@prueba.mx", ""), ["", "", ""]);
        assert!(revisar(1, "", "ana@prueba", "corta").iter().all(|e| !e.is_empty()));
        assert!(revisar(0, "", "ana @prueba.mx", "").iter().skip(1).all(|e| !e.is_empty()));
    }

    /// Contra un servidor local: TASARIA_PRUEBA_CUENTA=http://localhost:3901 TASARIA_PRUEBA_CORREO=http://localhost:8925
    #[test]
    fn ciclo_de_una_cuenta() {
        let (Ok(servidor), Ok(correos)) = (std::env::var("TASARIA_PRUEBA_CUENTA"), std::env::var("TASARIA_PRUEBA_CORREO")) else {
            return;
        };
        let s = Servidor { sitio: servidor.clone(), servidor, clave: "hpk_v1.local".into(), registro: true };
        let correo = format!("prueba{}@tasaria.mx", std::process::id());
        let clave = "una clave larga 1";
        let rechazo = |c: &str| Some(Falla::Rechazo(c.into()));
        assert_eq!(s.entrar(&correo, clave).err(), rechazo("INVALID_EMAIL_OR_PASSWORD"));
        s.crear("Ana Prueba", &correo, clave).unwrap();
        assert_eq!(s.entrar(&correo, clave).err(), rechazo("EMAIL_NOT_VERIFIED"));

        let leer = |ruta: String| ureq::get(ruta).call().unwrap().body_mut().read_json::<Value>().unwrap();
        let vinculo = |asunto: &str| {
            std::thread::sleep(Duration::from_secs(1));
            let lista = leer(format!("{correos}/api/v1/search?query=to:{correo}"));
            let m = lista["messages"].as_array().unwrap().iter().find(|m| m["Subject"].as_str().unwrap().contains(asunto)).unwrap();
            let texto = leer(format!("{correos}/api/v1/message/{}", m["ID"].as_str().unwrap()));
            texto["Text"].as_str().unwrap().split_whitespace().find(|p| p.starts_with("http")).unwrap().to_string()
        };
        ureq::get(vinculo("Verifica")).call().unwrap();
        let uno = s.entrar(&correo, clave).unwrap();
        let dos = s.entrar(&correo, clave).unwrap();
        assert_eq!((uno.nombre.as_str(), &uno.correo), ("Ana Prueba", &correo));
        assert!(s.vigente(&uno).unwrap().is_some());

        s.accion("revoke-other-sessions", &uno).unwrap();
        assert!(s.vigente(&dos).unwrap().is_none());
        assert!(s.vigente(&uno).unwrap().is_some());

        s.recuperar(&correo).unwrap();
        let pagina = ureq::get(vinculo("ontraseña")).call().unwrap().body_mut().read_to_string().unwrap();
        assert!(pagina.contains("password") && !pagina.contains("no es válido"));

        s.accion("sign-out", &uno).unwrap();
        assert!(s.vigente(&uno).unwrap().is_none());
        assert_eq!(s.vigente(&Sesion { cookie: format!("{COOKIE}falsa"), ..uno }).unwrap().map(|s| s.correo), None);
    }

    /// Contra el servidor publicado, con una cuenta ya confirmada: TASARIA_PRUEBA_REAL="correo clave"
    #[test]
    fn servidor_publicado() {
        let Ok(datos) = std::env::var("TASARIA_PRUEBA_REAL") else { return };
        let (correo, clave) = datos.split_once(' ').unwrap();
        let s = Servidor::incluido();
        assert_eq!(s.entrar(correo, "no es la clave").err(), Some(Falla::Rechazo("INVALID_EMAIL_OR_PASSWORD".into())));
        let sesion = s.entrar(correo, clave).unwrap();
        assert_eq!(s.vigente(&sesion).unwrap().unwrap().correo, correo);
        s.accion("sign-out", &sesion).unwrap();
        assert!(s.vigente(&sesion).unwrap().is_none());
    }
}
