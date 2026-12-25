//! Actualizaciones: revisa GitHub al abrir. En Android descarga la versión nueva y pide instalarla; en PC lo hace el launcher.
use puelche::red::{self, Archivo, Espera, Version};
use std::path::PathBuf;

pub const REPO: &str = "peputogamer2/nalcaria";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub struct Actualizador { busca: Option<Espera<Vec<Version>>>, /// Versiones más nuevas que esta, la última primero.
    pub nuevas: Vec<Version>, baja: Option<(Espera<()>, u64)>, instala: Option<Espera<()>>, listo: bool, espera_permiso: bool, sin_foco: bool, pub aviso: String }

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
    fn archivo(&self) -> Option<Archivo> { self.nuevas.first()?.archivo("Nalcaria.apk").cloned() }
    pub fn descargar(&mut self) {
        if self.baja.is_some() || self.listo { return; }
        let Some(f) = self.archivo() else { return };
        self.aviso.clear();
        let t = f.tam;
        self.baja = Some((Espera::nueva(move || { let p = apk(); if red::en_disco(&p) == f.tam && !f.sha.is_empty() && red::huella(&p)? == f.sha { return Ok(()); } red::bajar_archivo(&f, &p) }), t));
    }
    #[cfg(target_os = "android")]
    fn abrir_instalador() -> Result<(), String> { puelche::plataforma::instalar(&apk()) }
    #[cfg(not(target_os = "android"))]
    fn abrir_instalador() -> Result<(), String> { Err("Abre el launcher para actualizar".into()) }
    /// Botón «Actualizar»: baja si falta y luego abre la confirmación de Android.
    pub fn instalar(&mut self) { if !self.listo { self.descargar(); } else if self.instala.is_none() { self.aviso.clear(); self.instala = Some(Espera::nueva(Self::abrir_instalador)); } }
    pub fn actualizar(&mut self, tactil: bool, foco: bool) {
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
    pub fn avance(&self) -> Option<f32> { self.baja.as_ref().map(|(_, t)| (red::en_disco(&red::parcial(&apk())) as f32 / (*t).max(1) as f32).min(1.0)) }
}
