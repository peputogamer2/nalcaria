//! Actualizaciones: revisa GitHub al abrir. En Android baja solo el juego y se reinicia, sin instalar otro APK (ver
//! `android/cargador.c`); el APK completo se pide solo si cambió la parte fija. En PC lo hace el launcher.
use puelche::red::{self, Archivo, Espera, Version};
use std::path::PathBuf;

pub const REPO: &str = "peputogamer2/nalcaria";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub struct Actualizador { busca: Option<Espera<Vec<Version>>>, /// Versiones más nuevas que esta, la última primero.
    pub nuevas: Vec<Version>, baja: Option<(Espera<()>, u64)>, instala: Option<Espera<()>>, listo: bool, espera_permiso: bool, sin_foco: bool, vivo: f32, pub aviso: String }

/// El archivo que reemplaza al juego en este aparato.
const PIEZA: &str = if cfg!(target_arch = "aarch64") { "juego-arm64-b1.so" } else if cfg!(target_arch = "arm") { "juego-armv7-b1.so" } else { "juego-x64-b1.so" };
fn motor() -> PathBuf { crate::guardado::raiz().join("motor") }
fn apk() -> PathBuf { crate::guardado::raiz().join("actualizacion").join("Nalcaria.apk") }

impl Actualizador {
    pub fn revisar(&mut self) {
        let d = crate::guardado::raiz();
        self.busca = Some(Espera::nueva(move || {
            let (mut v, _) = red::versiones(REPO, &d)?;
            v.retain(|v| red::comparar(&v.etiqueta, VERSION).is_gt());
            if v.is_empty() { let _ = std::fs::remove_dir_all(apk().parent().unwrap()); } // ya se instaló: no ocupar espacio
            Ok(v)
        }));
    }
    /// La pieza suelta si la versión la trae; si no, el APK completo.
    fn archivo(&self) -> Option<(Archivo, PathBuf)> {
        let v = self.nuevas.first()?;
        if let Some(a) = v.archivo(PIEZA) { return Some((a.clone(), motor().join(format!("juego-{}.so", v.numero())))); }
        v.archivo("Nalcaria.apk").map(|a| (a.clone(), apk()))
    }
    /// Se puede actualizar sin salir del juego ni instalar nada.
    pub fn directa(&self) -> bool { self.archivo().is_some_and(|a| a.0.nombre == PIEZA) }
    pub fn lista(&self) -> bool { self.listo }
    pub fn descargar(&mut self) {
        if self.baja.is_some() || self.listo { return; }
        let Some((f, p)) = self.archivo() else { return };
        self.aviso.clear();
        let t = f.tam;
        self.baja = Some((Espera::nueva(move || { if red::en_disco(&p) == f.tam && !f.sha.is_empty() && red::huella(&p)? == f.sha { return Ok(()); } red::bajar_archivo(&f, &p) }), t));
    }
    #[cfg(target_os = "android")]
    fn abrir_instalador(pieza: Option<(String, PathBuf)>) -> Result<(), String> {
        let Some((v, p)) = pieza else { return puelche::plataforma::instalar(&apk()) };
        activar(&v, &p)?;
        puelche::plataforma::reiniciar()
    }
    #[cfg(not(target_os = "android"))]
    fn abrir_instalador(_: Option<(String, PathBuf)>) -> Result<(), String> { Err("Abre el launcher para actualizar".into()) }
    /// Botón «Actualizar»: baja si falta y luego abre la confirmación de Android.
    pub fn instalar(&mut self) { if !self.listo { self.descargar(); } else if self.instala.is_none() { self.aviso.clear(); let q = self.archivo().filter(|a| a.0.nombre == PIEZA).map(|a| (self.nuevas[0].numero().to_string(), a.1)); self.instala = Some(Espera::nueva(move || Self::abrir_instalador(q))); } }
    pub fn actualizar(&mut self, tactil: bool, foco: bool, dt: f32) {
        // a los diez segundos se da por buena la versión cargada, y se borran las piezas viejas
        if self.vivo < 10.0 && tactil { self.vivo += dt; if self.vivo >= 10.0 { let _ = std::fs::remove_file(motor().join("intentos")); limpiar(); } }
        if let Some(r) = self.busca.as_ref().and_then(|b| b.lista()) { self.busca = None; if let Ok(v) = r { self.nuevas = v; if tactil { self.descargar(); } } } // sin internet se juega igual, sin molestar
        if let Some(r) = self.baja.as_ref().and_then(|b| b.0.lista()) { self.baja = None; match r { Ok(()) => self.listo = true, Err(e) => self.aviso = e } }
        if let Some(r) = self.instala.as_ref().and_then(|b| b.lista()) {
            self.instala = None;
            match r { Ok(()) => {} Err(e) if e == "permiso" => { self.espera_permiso = true; self.aviso = "Autoriza a Nalcaria y vuelve al juego".into(); } Err(e) => self.aviso = e }
        }
        // al volver de la pantalla de permisos sigue solo, sin tocar de nuevo
        if !foco { self.sin_foco = true; } else if self.sin_foco { self.sin_foco = false; if self.espera_permiso { self.espera_permiso = false; self.instalar(); } }
    }
    /// Avance de la descarga, de 0 a 1.
    pub fn avance(&self) -> Option<f32> { self.baja.as_ref().map(|(_, t)| (self.archivo().map_or(0, |a| red::en_disco(&red::parcial(&a.1))) as f32 / (*t).max(1) as f32).min(1.0)) }
}

/// Deja anotado qué cargar la próxima vez. Se escribe aparte y se renombra: nunca queda a medias.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
fn activar(v: &str, p: &std::path::Path) -> Result<(), String> {
    let (d, n) = (motor(), p.file_name().and_then(|n| n.to_str()).ok_or("nombre raro")?);
    let _ = std::fs::remove_file(d.join("intentos"));
    let t = d.join("activa.nueva");
    std::fs::write(&t, format!("{v} {n}\n")).and_then(|_| std::fs::rename(&t, d.join("activa"))).map_err(|e| format!("No se pudo activar la versión nueva: {e}"))
}
fn limpiar() {
    let d = motor();
    let activa = std::fs::read_to_string(d.join("activa")).unwrap_or_default();
    let usa = activa.split_whitespace().nth(1).unwrap_or("").to_string();
    let vieja = activa.split(' ').next().is_none_or(|v| !red::comparar(v, VERSION).is_ge());
    if let Ok(l) = std::fs::read_dir(&d) { for f in l.flatten() { let n = f.file_name().to_string_lossy().into_owned(); if n.ends_with(".so") && (n != usa || vieja) && !red::comparar(n.trim_start_matches("juego-").trim_end_matches(".so"), VERSION).is_gt() { let _ = std::fs::remove_file(f.path()); } } }
}
