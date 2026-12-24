//! El aviso de versiones nuevas: la única vez que Tasaria usa internet, y solo si la persona lo pide.
//! Pregunta a GitHub cuál es la última versión publicada. No envía nada de la persona, no descarga y no instala.
use std::time::Duration;

const ULTIMA: &str = "https://api.github.com/repos/Se7en19/tasaria/releases/latest";

/// "1.4.0" o "v1.4.0" como números. Cualquier otra forma no cuenta.
fn numeros(version: &str) -> Option<[u32; 3]> {
    let mut partes = version.strip_prefix('v').unwrap_or(version).split('.').map(|n| n.parse().ok());
    let n = [partes.next()??, partes.next()??, partes.next()??];
    partes.next().is_none().then_some(n)
}

/// La versión publicada, si es posterior a la instalada. Se arma con los números: nunca repite el texto recibido.
pub fn posterior(publicada: &str, instalada: &str) -> Option<String> {
    let nueva = numeros(publicada)?;
    (nueva > numeros(instalada)?).then(|| nueva.map(|n| n.to_string()).join("."))
}

/// Todo lo que llega se trata como hostil: certificado válido, sin redirecciones, con límite de tiempo y de tamaño.
/// `solo_https` es falso únicamente en las pruebas, que usan un servidor local.
fn pedir(url: &str, solo_https: bool) -> Option<String> {
    // Falla si ya se puso antes: es el mismo. rustls marca `ring` como anticuado por no traer claves
    // poscuánticas; `aws-lc-rs` complica compilar para Windows y aquí solo viaja un número de versión.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .https_only(solo_https)
        // GitHub contesta directo. Seguir una redirección llevaría la consulta a otro servidor.
        .max_redirects(0)
        .max_response_header_size(32 * 1024)
        .user_agent("Tasaria")
        .build()
        .into();
    let mut respuesta = agente.get(url).call().ok()?;
    if respuesta.status() != 200 {
        return None;
    }
    let cuerpo = respuesta.body_mut().with_config().limit(512 * 1024).read_to_string().ok()?;
    let release: serde_json::Value = serde_json::from_str(&cuerpo).ok()?;
    release["tag_name"].as_str().map(String::from)
}

/// La etiqueta de la última versión, o `None` si no se pudo consultar. Las pruebas no usan la red.
pub fn ultima() -> Option<String> {
    if cfg!(test) { None } else { pedir(ULTIMA, true) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_avisa_de_una_posterior() {
        assert_eq!(posterior("v1.4.0", "1.3.0"), Some("1.4.0".into()));
        assert_eq!(posterior("v1.10.0", "1.9.9"), Some("1.10.0".into()));
        for otra in ["v1.3.0", "v1.2.9", "v2", "v2.0.0.1", "v2.0.0-beta", "<b>9.9.9</b>", ""] {
            assert_eq!(posterior(otra, "1.3.0"), None, "{otra}");
        }
    }

    /// Usa la red: `cargo test --release github_real -- --ignored`.
    #[test]
    #[ignore]
    fn github_real() {
        assert!(pedir(ULTIMA, true).as_deref().and_then(numeros).is_some());
    }

    /// Un servidor local que contesta una vez y devuelve lo que recibió.
    fn servidor(respuesta: Vec<u8>) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", s.local_addr().unwrap());
        let hilo = std::thread::spawn(move || {
            let (mut c, _) = s.accept().unwrap();
            let mut recibido = Vec::new();
            let mut b = [0; 1024];
            while !recibido.ends_with(b"\r\n\r\n") {
                let n = c.read(&mut b).unwrap();
                recibido.extend(&b[..n]);
            }
            // La app puede cortar antes de recibir todo.
            let _ = c.write_all(&respuesta);
            String::from_utf8(recibido).unwrap()
        });
        (url, hilo)
    }

    fn http(estado: &str, extra: &str, cuerpo: &str) -> Vec<u8> {
        format!("HTTP/1.1 {estado}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}", cuerpo.len()).into_bytes()
    }

    #[test]
    fn la_consulta_solo_envia_lo_declarado() {
        let (url, hilo) = servidor(http("200 OK", "", r#"{"tag_name":"v9.9.9"}"#));
        assert_eq!(pedir(&url, false), Some("v9.9.9".into()));
        let mut lineas: Vec<String> = hilo.join().unwrap().trim_end().lines().map(str::to_lowercase).collect();
        lineas.sort();
        let host = format!("host: {}", url.trim_start_matches("http://").trim_end_matches('/'));
        // Ni versión, ni sistema, ni identificador. Si falla, revisa también el aviso de privacidad.
        assert_eq!(lineas, ["accept: */*", "get / http/1.1", &host, "user-agent: tasaria"]);
    }

    #[test]
    fn resiste_respuestas_hostiles() {
        let bueno = r#"{"tag_name":"v9.9.9"}"#;
        let (otro, _hilo) = servidor(http("200 OK", "", bueno));
        let casos = [
            ("redirección", http("302 Found", &format!("Location: {otro}\r\n"), bueno)),
            ("error", http("500 Error", "", bueno)),
            ("cuerpo enorme", http("200 OK", "", &format!(r#"{{"tag_name":"v9.9.9","body":"{}"}}"#, "a".repeat(600 * 1024)))),
            ("cabecera enorme", http("200 OK", &format!("X: {}\r\n", "a".repeat(100 * 1024)), bueno)),
            ("JSON anidado", http("200 OK", "", &"[".repeat(100_000))),
            ("otro tipo", http("200 OK", "", r#"{"tag_name":{"a":1}}"#)),
            ("sin etiqueta", http("200 OK", "", "[]")),
            ("no es HTTP", b"\x00\xff\xfe basura\r\n\r\n".to_vec()),
            ("vacío", Vec::new()),
        ];
        for (caso, respuesta) in casos {
            let (url, _hilo) = servidor(respuesta);
            assert_eq!(pedir(&url, false), None, "{caso}");
        }
        // Sin cifrado no hay consulta.
        let (url, _hilo) = servidor(http("200 OK", "", bueno));
        assert_eq!(pedir(&url, true), None);
        // Un texto con intención de engañar nunca llega a la pantalla.
        for texto in ["v9.9.9 https://malo.example", "v9.9.9\n", "v99999999999.0.0", "v-1.0.0", "v9.9.\u{202e}9"] {
            assert_eq!(posterior(texto, "1.3.0"), None, "{texto:?}");
        }
    }

    /// Usa la red: certificados vencidos, de otro nombre o sin autoridad, y cifrados viejos.
    #[test]
    #[ignore]
    fn certificados_malos_real() {
        // Un servidor que acepta y nunca contesta: la consulta termina sola.
        let mudo = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let inicio = std::time::Instant::now();
        assert_eq!(pedir(&format!("http://{}/", mudo.local_addr().unwrap()), false), None);
        assert!(inicio.elapsed() < Duration::from_secs(10));
        // Primero, que el sitio de pruebas responde: así un fallo de red no parece un acierto.
        let agente: ureq::Agent = ureq::Agent::config_builder().https_only(true).build().into();
        assert!(agente.get("https://badssl.com/").call().is_ok());
        for sitio in ["expired", "wrong.host", "self-signed", "untrusted-root", "tls-v1-0", "rc4", "null"] {
            let e = agente.get(format!("https://{sitio}.badssl.com/")).call().unwrap_err();
            println!("{sitio}: {e}");
        }
    }
}
