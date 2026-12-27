//! Pantalla del código de recuperación, del desbloqueo y de la contraseña.
use crate::almacen::{Estado, Falla, SIN_LLAVERO, crear_privado};
use crate::app::{Accion, App};
use crate::pdf::{Pdf, Tinta};
use crate::{Nav, Seguro, Ventana, boveda};
use slint::ComponentHandle;
use std::{
    io::Write,
    path::{Path, PathBuf},
};

/// Qué muestra la pantalla. Los mismos números que `Seguro.modo`.
pub mod modo {
    pub const NADA: i32 = 0;
    pub const CREAR: i32 = 1;
    pub const CERRADO: i32 = 2;
    pub const ILEGIBLE: i32 = 3;
    pub const RESPALDO: i32 = 4;
    pub const CODIGO: i32 = 5;
    pub const CONTRASENA: i32 = 6;
    pub const QUITAR: i32 = 7;
}

impl App {
    fn poner_modo(&self, v: &Ventana, modo: i32) {
        let s = v.global::<Seguro>();
        for limpiar in
            [Seguro::set_fin, Seguro::set_secreto, Seguro::set_nueva, Seguro::set_repetida, Seguro::set_error, Seguro::set_codigo]
        {
            limpiar(&s, "".into());
        }
        self.codigo.take();
        s.set_ver(false);
        s.set_hay_contrasena(self.almacen.borrow().tiene_contrasena());
        if modo == modo::CREAR || modo == modo::CODIGO {
            match boveda::codigo_nuevo() {
                Ok(c) => {
                    s.set_codigo(c.as_str().into());
                    *self.codigo.borrow_mut() = c;
                }
                Err(e) => s.set_error(e.into()),
            }
        }
        if modo == modo::CREAR {
            let a = self.almacen.borrow();
            s.set_sin_llavero(!a.hay_llavero());
            s.set_migra(a.ruta().exists());
        }
        s.set_modo(modo);
        if modo == modo::NADA {
            v.invoke_enfocar();
        }
    }

    /// Al abrir la app: decide si falta algo antes de mostrar los datos.
    pub fn mostrar_seguridad(&self, v: &Ventana, error: Option<String>) {
        let modo = match self.almacen.borrow().estado() {
            Estado::Abierto => modo::NADA,
            Estado::PorCrear => modo::CREAR,
            Estado::Cerrado => modo::CERRADO,
            Estado::Ilegible => modo::ILEGIBLE,
        };
        self.poner_modo(v, modo);
        if let Some(e) = error {
            v.global::<Seguro>().set_error(e.into());
        }
    }

    pub fn pedir_seguridad(&self, v: &Ventana, modo: i32) {
        self.poner_modo(v, modo);
    }

    /// Un respaldo de otro equipo: pide su código o su contraseña.
    pub fn pedir_secreto_del_respaldo(&self, v: &Ventana, ruta: &Path) {
        self.poner_modo(v, modo::RESPALDO);
        *self.respaldo_cerrado.borrow_mut() = Some(ruta.to_path_buf());
    }

    /// Mientras la ventana de guardar está abierta, el código no puede cambiar.
    fn esperando_el_pdf(&self, v: &Ventana) -> bool {
        let espera = self.guardando.get();
        if espera {
            v.global::<Seguro>().set_error("Primero termina de guardar el PDF, o cierra esa ventana.".into());
        }
        espera
    }

    pub fn cancelar_seguridad(&self, v: &Ventana) {
        if self.esperando_el_pdf(v) {
            return;
        }
        // Las tres primeras no se pueden saltar.
        if v.global::<Seguro>().get_modo() > modo::ILEGIBLE {
            self.respaldo_cerrado.take();
            self.poner_modo(v, modo::NADA);
        }
    }

    // ponytail: Argon2id corre aquí y detiene la ventana una fracción de segundo; un hilo si molesta en equipos lentos.
    pub fn aceptar_seguridad(&self, v: &Ventana) {
        if self.esperando_el_pdf(v) {
            return;
        }
        if let Err(e) = self.intentar(v) {
            v.global::<Seguro>().set_error(e.into());
        }
    }

    /// Lo escrito en la pantalla, antes de tocar el archivo.
    fn revisar(&self, s: &Seguro, modo: i32, pide_nueva: bool) -> Result<(), String> {
        if modo == modo::CREAR || modo == modo::CODIGO {
            let codigo = boveda::limpiar_codigo(&self.codigo.borrow());
            let fin = boveda::limpiar_codigo(&s.get_fin());
            if codigo.is_empty() || fin.len() != 4 || !codigo.ends_with(fin.as_str()) {
                return Err("No coincide con los últimos 4 caracteres del código.".into());
            }
        }
        if pide_nueva {
            let nueva = s.get_nueva();
            if nueva.chars().count() < boveda::MINIMO_CONTRASENA {
                return Err(format!("Usa al menos {} caracteres.", boveda::MINIMO_CONTRASENA));
            }
            if nueva != s.get_repetida() {
                return Err("Las contraseñas no son iguales.".into());
            }
        }
        Ok(())
    }

    fn intentar(&self, v: &Ventana) -> Result<(), String> {
        let s = v.global::<Seguro>();
        let modo = s.get_modo();
        let (secreto, nueva) = (s.get_secreto(), s.get_nueva());
        let pide_nueva = modo == modo::CONTRASENA || (modo == modo::CREAR && s.get_sin_llavero());
        self.revisar(&s, modo, pide_nueva)?;
        let aviso = match modo {
            modo::CREAR => {
                let codigo = self.codigo.borrow().clone();
                let r = self.almacen.borrow_mut().crear(&codigo, pide_nueva.then_some(nueva.as_str()));
                // El llavero respondió, pero no guardó: aparece la contraseña.
                r.inspect_err(|e| s.set_sin_llavero(s.get_sin_llavero() || e == SIN_LLAVERO))?;
                self.cargar(v);
                ""
            }
            modo::CERRADO => {
                let recordada = self.almacen.borrow_mut().desbloquear(&secreto)?;
                self.cargar(v);
                if recordada { "" } else { "Este equipo no recuerda la llave. Crea una contraseña en Ajustes > Seguridad." }
            }
            modo::RESPALDO => {
                let ruta = self.respaldo_cerrado.borrow().clone().ok_or("Elige el respaldo otra vez.")?;
                let datos = self.almacen.borrow().leer_respaldo(&ruta, Some(&secreto)).map_err(|f| match f {
                    Falla::PideSecreto => "Escribe el código o la contraseña.".into(),
                    Falla::Otra(e) => e,
                })?;
                self.respaldo_cerrado.take();
                self.poner_modo(v, modo::NADA);
                self.confirmar_restaurar(v, datos);
                return Ok(());
            }
            modo::CODIGO => {
                let codigo = self.codigo.borrow().clone();
                self.almacen.borrow_mut().cambiar_codigo(&codigo, &secreto)?;
                "Código nuevo activo. El anterior solo abre respaldos anteriores."
            }
            modo::CONTRASENA => {
                self.almacen.borrow_mut().cambiar_contrasena(&secreto, Some(&nueva))?;
                "Contraseña activa. Se pide al abrir Tasaria."
            }
            modo::QUITAR => {
                self.almacen.borrow_mut().cambiar_contrasena(&secreto, None)?;
                "Contraseña quitada"
            }
            _ => return Ok(()),
        };
        self.poner_modo(v, modo::NADA);
        if !aviso.is_empty() {
            self.avisar(v, aviso, false);
        }
        Ok(())
    }

    /// El diálogo ya preguntó si reemplaza el archivo elegido.
    pub fn guardar_hoja(&self, v: &Ventana, elegida: &Path) {
        let ruta = match elegida.extension() {
            Some(e) if e.eq_ignore_ascii_case("pdf") => {
                // Uno nuevo: conservar el anterior dejaría también sus permisos.
                let _ = std::fs::remove_file(elegida);
                elegida.to_path_buf()
            }
            // Con otro nombre, el diálogo no preguntó: no se reemplaza nada.
            _ => PathBuf::from(format!("{}.pdf", elegida.display())),
        };
        let r = crear_privado(&ruta, false).and_then(|mut f| f.write_all(&hoja(&self.codigo.borrow())));
        self.avisar_exportado(v, r.map(|()| ruta).map_err(|e| format!("No se pudo guardar el PDF: {e}")));
    }

    pub fn pedir_empezar(&self, v: &Ventana) {
        let texto =
            "Tasaria abre vacía. El archivo que no se pudo abrir se queda en la carpeta de datos, por si encuentras el código.";
        self.preguntar(v, "¿Empezar de nuevo?", texto, "Empezar de nuevo", Accion::Empezar);
    }

    pub fn empezar_de_nuevo(&self, v: &Ventana) {
        let r = self.almacen.borrow_mut().empezar_de_nuevo();
        match r {
            Ok(_) => self.mostrar_seguridad(v, None),
            Err(e) => v.global::<Seguro>().set_error(e.into()),
        }
        v.global::<Nav>().set_ajustes(false);
    }
}

/// La hoja para imprimir. Lleva el código en claro.
fn hoja(codigo: &str) -> Vec<u8> {
    let mut p = Pdf::sin_marca("Código de recuperación de Tasaria");
    p.parrafo(
        "Este código abre tus datos si cambias de equipo, si falla el llavero del sistema o si olvidas tu contraseña.",
        Tinta::Negra,
    );
    p.subtitulo(codigo);
    p.subtitulo("Cuídalo");
    p.parrafo("Guarda esta hoja fuera del equipo donde usas Tasaria. Quien tenga el código y una copia de tu archivo puede leer tus datos.", Tinta::Negra);
    p.parrafo("Si pierdes el código, crea otro en Ajustes > Seguridad mientras Tasaria abra. El código anterior solo abre los respaldos que hiciste con él.", Tinta::Negra);
    p.parrafo(
        "Sin este código y sin acceso al equipo, nadie puede recuperar los datos. Los autores de Tasaria no guardan una copia.",
        Tinta::Aviso,
    );
    p.terminar("El código no usa las letras I, L, O ni U. Al escribirlo puedes omitir los guiones y usar minúsculas.")
}
