//! Cifrado de los datos: AES-256-GCM con una llave al azar.
//!
//! La llave vive en el llavero del sistema. El archivo la lleva además cifrada con el código de
//! recuperación y, si existe, con la contraseña. Aquí no hay criptografía propia: todo sale de RustCrypto.
use aes_gcm::{
    Aes256Gcm, KeyInit,
    aead::{Aead, Payload},
};
use argon2::{Algorithm, Argon2, Params, Version};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// La 1.0.0 rechaza todo archivo con versión mayor que 1. Con otro número lo tomaría por vacío
/// y lo reemplazaría al guardar.
pub const FORMATO: u32 = 2;
/// Sin I, L, O ni U: no se confunden al copiar a mano.
const LETRAS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const LARGO_CODIGO: usize = 26;
pub const MINIMO_CONTRASENA: usize = 12;

pub type Llave = Zeroizing<[u8; 32]>;

fn al_azar<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0; N];
    getrandom::fill(&mut b).map_err(|e| format!("El sistema no dio datos al azar: {e}"))?;
    Ok(b)
}

pub fn llave_nueva() -> Result<Llave, String> {
    al_azar().map(Zeroizing::new)
}

// ponytail: en hexadecimal el archivo pesa el doble; base64 si llega a pesar varios MB.
fn a_hex(b: &[u8]) -> String {
    const DIGITOS: &[u8; 16] = b"0123456789abcdef";
    let mut hex = Vec::with_capacity(b.len() * 2);
    for x in b {
        hex.extend_from_slice(&[DIGITOS[usize::from(x >> 4)], DIGITOS[usize::from(x & 15)]]);
    }
    String::from_utf8(hex).expect("hexadecimal es ASCII")
}

/// Lo que vale cada carácter; 255 si no es una cifra hexadecimal.
const VALORES: [u8; 256] = {
    let mut t = [255; 256];
    let mut i = 0;
    while i < 16 {
        t[b"0123456789abcdef"[i] as usize] = i as u8;
        t[b"0123456789ABCDEF"[i] as usize] = i as u8;
        i += 1;
    }
    t
};

/// Acepta mayúsculas y minúsculas. Cualquier otro carácter o un largo impar: `None`.
fn de_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    // Sin salir a la mitad: con datos al azar, una decisión por carácter cuesta más que la tabla.
    let mut malos = 0;
    let bytes = s.as_bytes().as_chunks::<2>().0.iter().map(|p| {
        let (a, b) = (VALORES[usize::from(p[0])], VALORES[usize::from(p[1])]);
        malos |= a | b;
        a << 4 | b & 15
    });
    let bytes = bytes.collect();
    // Las cifras valen 15 o menos.
    (malos < 16).then_some(bytes)
}

/// Texto cifrado con su nonce.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Cifrado {
    nonce: String,
    datos: String,
}

impl Cifrado {
    fn nuevo(llave: &[u8; 32], claro: &[u8], contexto: &[u8]) -> Result<Self, String> {
        let nonce: [u8; 12] = al_azar()?;
        let datos = Aes256Gcm::new(&(*llave).into())
            .encrypt(&nonce.into(), Payload { msg: claro, aad: contexto })
            .map_err(|_| "No se pudo cifrar.")?;
        Ok(Cifrado { nonce: a_hex(&nonce), datos: a_hex(&datos) })
    }

    /// `None` si la llave no es, o si algo cambió.
    fn abrir(&self, llave: &[u8; 32], contexto: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let nonce: [u8; 12] = de_hex(&self.nonce)?.try_into().ok()?;
        let datos = de_hex(&self.datos)?;
        Aes256Gcm::new(&(*llave).into()).decrypt(&nonce.into(), Payload { msg: &datos, aad: contexto }).ok().map(Zeroizing::new)
    }
}

/// La llave de datos, cifrada con un secreto de la persona.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Candado {
    sal: String,
    llave: Cifrado,
}

impl Candado {
    /// Los parámetros son fijos: si vinieran del archivo, uno alterado podría pedir memoria sin límite.
    fn derivar(secreto: &str, sal: &[u8]) -> Result<Llave, String> {
        let mut llave = Llave::default();
        let parametros = Params::new(64 * 1024, 3, 1, Some(32)).expect("parámetros válidos");
        Argon2::new(Algorithm::Argon2id, Version::V0x13, parametros)
            .hash_password_into(secreto.as_bytes(), sal, &mut *llave)
            .map_err(|e| format!("No se pudo preparar la llave: {e}"))?;
        Ok(llave)
    }

    fn nuevo(secreto: &str, llave: &Llave, contexto: &str) -> Result<Self, String> {
        let sal: [u8; 16] = al_azar()?;
        let propia = Self::derivar(secreto, &sal)?;
        Ok(Candado { sal: a_hex(&sal), llave: Cifrado::nuevo(&propia, &llave[..], contexto.as_bytes())? })
    }

    fn abrir(&self, secreto: &str, contexto: &str) -> Option<Llave> {
        let propia = Self::derivar(secreto, &de_hex(&self.sal)?).ok()?;
        let clara = self.llave.abrir(&propia, contexto.as_bytes())?;
        clara.as_slice().try_into().ok().map(Zeroizing::new)
    }
}

/// Todo lo que el archivo lleva sin cifrar. Va autenticado con los datos.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cabecera {
    version: u32,
    /// Con este nombre se guarda la llave en el llavero.
    pub id: String,
    codigo: Candado,
    contrasena: Option<Candado>,
}

impl Cabecera {
    pub fn nueva(llave: &Llave, codigo: &str, contrasena: Option<&str>) -> Result<Self, String> {
        let id = a_hex(&al_azar::<16>()?);
        let codigo = leer_codigo(codigo).ok_or("El código no es válido.")?;
        let mut c =
            Cabecera { version: FORMATO, codigo: Candado::nuevo(&codigo, llave, &format!("codigo {id}"))?, id, contrasena: None };
        c.poner_contrasena(llave, contrasena)?;
        Ok(c)
    }

    pub fn tiene_contrasena(&self) -> bool {
        self.contrasena.is_some()
    }

    pub fn poner_contrasena(&mut self, llave: &Llave, contrasena: Option<&str>) -> Result<(), String> {
        self.contrasena = match contrasena {
            Some(c) if c.chars().count() < MINIMO_CONTRASENA => {
                return Err(format!("Usa al menos {MINIMO_CONTRASENA} caracteres."));
            }
            Some(c) => Some(Candado::nuevo(c, llave, &format!("contrasena {}", self.id))?),
            None => None,
        };
        Ok(())
    }

    pub fn abrir_contrasena(&self, secreto: &str) -> Option<Llave> {
        self.contrasena.as_ref()?.abrir(secreto, &format!("contrasena {}", self.id))
    }

    /// Acepta el código o la contraseña.
    pub fn abrir(&self, secreto: &str) -> Option<Llave> {
        leer_codigo(secreto)
            .and_then(|c| self.codigo.abrir(&c, &format!("codigo {}", self.id)))
            .or_else(|| self.abrir_contrasena(secreto))
    }
}

/// El archivo completo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sobre {
    #[serde(flatten)]
    pub cabecera: Cabecera,
    contenido: Cifrado,
}

impl Sobre {
    pub fn nuevo(cabecera: &Cabecera, llave: &Llave, claro: &[u8]) -> Result<Self, String> {
        let contexto = serde_json::to_vec(cabecera).map_err(|e| e.to_string())?;
        Ok(Sobre { cabecera: cabecera.clone(), contenido: Cifrado::nuevo(llave, claro, &contexto)? })
    }

    pub fn abrir(&self, llave: &Llave) -> Option<Zeroizing<Vec<u8>>> {
        self.contenido.abrir(llave, &serde_json::to_vec(&self.cabecera).ok()?)
    }
}

/// 130 bits al azar, en grupos: `ABCDE-FGHJK-MNPQR-STVWX-YZ0123`.
pub fn codigo_nuevo() -> Result<Zeroizing<String>, String> {
    let azar = Zeroizing::new(al_azar::<LARGO_CODIGO>()?);
    let mut s = Zeroizing::new(String::with_capacity(LARGO_CODIGO + 4));
    for (i, b) in azar.iter().enumerate() {
        if i > 0 && i % 5 == 0 && i < 25 {
            s.push('-');
        }
        s.push(LETRAS[usize::from(b & 31)] as char);
    }
    Ok(s)
}

/// Quita guiones y espacios, y corrige las letras que se confunden.
pub fn limpiar_codigo(texto: &str) -> Zeroizing<String> {
    let mut s = Zeroizing::new(String::with_capacity(texto.len()));
    s.extend(texto.chars().filter(|c| !c.is_whitespace() && *c != '-').map(|c| match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    }));
    s
}

fn leer_codigo(texto: &str) -> Option<Zeroizing<String>> {
    let s = limpiar_codigo(texto);
    (s.len() == LARGO_CODIGO && s.bytes().all(|b| LETRAS.contains(&b))).then_some(s)
}

/// Dónde vive la llave entre una sesión y otra. Las pruebas usan uno en memoria.
pub trait Llavero {
    fn disponible(&self) -> bool;
    fn leer(&self, id: &str) -> Option<Llave>;
    fn guardar(&self, id: &str, llave: &Llave) -> bool;
    /// Verdadero si la llave ya no está.
    fn borrar(&self, id: &str) -> bool;
}

/// Administrador de credenciales en Windows, Llavero en macOS y Secret Service en Linux.
pub struct Sistema;

impl Llavero for Sistema {
    fn disponible(&self) -> bool {
        let r = keyring::Entry::new("tasaria", "comprobacion").and_then(|e| e.get_secret());
        matches!(r, Ok(_) | Err(keyring::Error::NoEntry))
    }
    fn leer(&self, id: &str) -> Option<Llave> {
        let b = Zeroizing::new(keyring::Entry::new("tasaria", id).and_then(|e| e.get_secret()).ok()?);
        b.as_slice().try_into().ok().map(Zeroizing::new)
    }
    fn guardar(&self, id: &str, llave: &Llave) -> bool {
        keyring::Entry::new("tasaria", id).and_then(|e| e.set_secret(&llave[..])).is_ok()
            // Se comprueba: sin la llave, la app no abre sola.
            && self.leer(id).is_some_and(|l| *l == **llave)
    }
    fn borrar(&self, id: &str) -> bool {
        let r = keyring::Entry::new("tasaria", id).and_then(|e| e.delete_credential());
        matches!(r, Ok(()) | Err(keyring::Error::NoEntry))
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;

    #[test]
    fn el_codigo_se_lee_como_lo_escribe_la_gente() {
        let c = codigo_nuevo().unwrap();
        assert_eq!((c.len(), c.matches('-').count()), (30, 4));
        assert_ne!(*c, *codigo_nuevo().unwrap());
        let suelto = c.to_lowercase().replace('-', " ").replace('0', "o").replace('1', "l");
        assert_eq!(*leer_codigo(&suelto).unwrap(), c.replace('-', ""));
        assert!(leer_codigo(&c[1..]).is_none() && leer_codigo("ñ").is_none());
    }

    #[test]
    fn abre_con_codigo_o_contrasena_y_nada_mas() {
        let (llave, codigo) = (llave_nueva().unwrap(), codigo_nuevo().unwrap());
        assert!(Cabecera::nueva(&llave, &codigo, Some("corta")).is_err());
        let c = Cabecera::nueva(&llave, &codigo, Some("una frase larga")).unwrap();
        assert_eq!(c.abrir(&codigo).unwrap(), llave);
        assert_eq!(c.abrir("una frase larga").unwrap(), llave);
        assert!(c.abrir("otra frase larga").is_none() && c.abrir(&codigo_nuevo().unwrap()).is_none());
        assert!(c.abrir_contrasena(&codigo).is_none());

        // Cada guardado usa otro nonce; cambiar cualquier parte impide abrir.
        let (a, b) = (Sobre::nuevo(&c, &llave, b"hola").unwrap(), Sobre::nuevo(&c, &llave, b"hola").unwrap());
        assert_ne!(a.contenido.nonce, b.contenido.nonce);
        assert_eq!(**a.abrir(&llave).unwrap(), *b"hola");
        let mut d = a.clone();
        let otro = if d.contenido.datos.starts_with('0') { "1" } else { "0" };
        d.contenido.datos.replace_range(..1, otro);
        assert!(d.abrir(&llave).is_none());
        let mut d = a.clone();
        d.cabecera.contrasena = None;
        assert!(d.abrir(&llave).is_none(), "la cabecera también va autenticada");
        assert!(a.abrir(&llave_nueva().unwrap()).is_none());
    }

    #[test]
    fn hex_acepta_mayusculas_y_rechaza_lo_demas() {
        assert_eq!(a_hex(&[0x0a, 0xff, 0x7f]), "0aff7f");
        assert_eq!(de_hex("00ff7F").unwrap(), [0, 255, 127]);
        assert_eq!(de_hex(&a_hex(&(0..=255).collect::<Vec<u8>>())).unwrap(), (0..=255).collect::<Vec<u8>>());
        assert!(de_hex("abc").is_none() && de_hex("0g").is_none() && de_hex(" 1").is_none() && de_hex("éé").is_none());
        assert!(de_hex("0é").is_none() && de_hex("é0").is_none() && de_hex("").is_some_and(|v| v.is_empty()));
        // Un solo carácter malo se nota en cualquier lugar de un texto largo.
        let largo = "a7".repeat(100);
        assert!((0..200).all(|i| { let mut t = largo.clone(); t.replace_range(i..=i, "g"); de_hex(&t).is_none() }));
        // Cada par de caracteres ASCII: vale si son dígitos hexadecimales, en mayúscula o minúscula.
        for a in 0u8..128 {
            for b in 0u8..128 {
                let s = format!("{}{}", a as char, b as char);
                let esperado = (a as char).to_digit(16).zip((b as char).to_digit(16)).map(|(x, y)| vec![(x * 16 + y) as u8]);
                assert_eq!(de_hex(&s), esperado, "{s}");
            }
        }
    }

    /// Toca el llavero real: se corre a mano con `cargo test --release llavero_real -- --ignored`.
    #[test]
    #[ignore]
    fn llavero_real() {
        let (id, llave) = (format!("prueba-{}", std::process::id()), llave_nueva().unwrap());
        assert!(Sistema.disponible() && Sistema.leer(&id).is_none());
        assert!(Sistema.guardar(&id, &llave));
        assert_eq!(Sistema.leer(&id).unwrap(), llave);
        assert!(Sistema.borrar(&id) && Sistema.leer(&id).is_none() && Sistema.borrar(&id));
    }
}
