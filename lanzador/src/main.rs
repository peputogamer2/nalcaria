//! Launcher de Nalcaria: mantiene la última versión al día y deja jugar cualquier otra.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use puelche::prelude::*;
use puelche::red::{self, Espera, Version};
use std::path::PathBuf;

const REPO: &str = "peputogamer2/nalcaria";
const EXE: &str = "Nalcaria.exe";
const COBRE: Color = Color::hex(0xe08a4c);
const CREMA: Color = Color::hex(0xf4ecdc);

fn raiz() -> PathBuf { puelche::plataforma::carpeta_datos("Nalcaria") }
fn ruta(e: &str) -> PathBuf { raiz().join("versiones").join(e).join(EXE) }
fn fecha(f: &str) -> String { match f.split('-').collect::<Vec<_>>()[..] { [a, m, d] => format!("{d}-{m}-{a}"), _ => String::new() } }

struct Lanzador { v: Vec<Version>, puesta: Vec<bool>, sel: usize, eligio: bool, busca: Option<Espera<(Vec<Version>, String)>>, baja: Option<(String, u64, Espera<()>)>, jugar_al_llegar: bool, estado: String, corre: f32, lista: f32, borrar: Option<String>, propio: Option<Espera<bool>>, anfitrion: Option<Espera<PathBuf>> }

/// El launcher se cambia a sí mismo: Windows no deja borrar un programa abierto, pero sí cambiarle el nombre.
fn renovar(v: &Version) -> Result<bool, String> {
    const YO: &str = "Nalcaria-Launcher.exe";
    let (Some(f), true) = (v.archivo(YO), cfg!(windows) && red::comparar(&v.etiqueta, env!("CARGO_PKG_VERSION")).is_gt()) else { return Ok(false) };
    let yo = std::env::current_exe().map_err(|e| e.to_string())?;
    let (nuevo, viejo) = (yo.with_extension("nuevo"), yo.with_extension("viejo"));
    red::bajar_archivo(f, &nuevo)?;
    let _ = std::fs::remove_file(&viejo);
    std::fs::rename(&yo, &viejo).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&nuevo, &yo) { let _ = std::fs::rename(&viejo, &yo); return Err(e.to_string()); }
    Ok(true)
}

impl Lanzador {
    fn nuevo() -> Lanzador {
        // sin internet se usa la última lista conocida
        let v = std::fs::read_to_string(raiz().join("versiones.json")).ok().and_then(|t| red::leer_versiones(&t, REPO).ok()).unwrap_or_default();
        let mut l = Lanzador { v: vec![], puesta: vec![], sel: 0, eligio: false, busca: None, baja: None, jugar_al_llegar: false, estado: String::new(), corre: 0.0, lista: 0.0, borrar: None, propio: None, anfitrion: None };
        if let Ok(y) = std::env::current_exe() { let _ = std::fs::remove_file(y.with_extension("viejo")); }
        l.poner(v); l.buscar(); l
    }
    fn buscar(&mut self) { self.estado = "Buscando versiones nuevas…".into(); self.busca = Some(Espera::nueva(|| red::versiones(REPO, &raiz()))); }
    /// Junta lo publicado con lo que ya está instalado, por si algo se retira de GitHub.
    fn poner(&mut self, mut v: Vec<Version>) {
        let antes = self.v.get(self.sel).map(|v| v.etiqueta.clone());
        v.retain(|v| v.archivo(EXE).is_some());
        for d in std::fs::read_dir(raiz().join("versiones")).into_iter().flatten().flatten() {
            let n = d.file_name().to_string_lossy().into_owned();
            if ruta(&n).is_file() && !v.iter().any(|x| x.etiqueta == n) { v.push(Version { etiqueta: n, notas: String::new(), fecha: String::new(), archivos: vec![] }); }
        }
        v.sort_by(|a, b| red::comparar(&b.etiqueta, &a.etiqueta));
        self.sel = if self.eligio { antes.and_then(|e| v.iter().position(|v| v.etiqueta == e)).unwrap_or(0) } else { 0 };
        self.v = v; self.revisar();
    }
    /// Abre la app de servidores de la versión elegida; la primera vez hay que bajarla.
    fn hostear(&mut self) {
        const SRV: &str = "Nalcaria-Servidor.exe";
        if self.anfitrion.is_some() { return; }
        let Some(v) = self.v.get(self.sel) else { return };
        let p = ruta(&v.etiqueta).with_file_name(SRV);
        if p.is_file() { self.abrir(&p); return; }
        let Some(f) = v.archivo(SRV).cloned() else { self.estado = "Los servidores existen desde la 0.6.0".into(); return };
        self.estado = "Bajando la app de servidores…".into();
        self.anfitrion = Some(Espera::nueva(move || red::bajar_archivo(&f, &p).map(|_| p)));
    }
    fn abrir(&mut self, p: &std::path::Path) { self.estado = match std::process::Command::new(p).current_dir(raiz()).spawn() { Ok(_) => String::new(), Err(e) => format!("No se pudo abrir: {e}") }; }
    fn revisar(&mut self) { self.puesta = self.v.iter().map(|v| ruta(&v.etiqueta).is_file()).collect(); }
    fn bajar(&mut self, i: usize) {
        if self.baja.is_some() { return; }
        let Some((e, f)) = self.v.get(i).and_then(|v| Some((v.etiqueta.clone(), v.archivo(EXE)?.clone()))) else { return };
        let (p, tam) = (ruta(&e), f.tam);
        self.baja = Some((e, tam, Espera::nueva(move || red::bajar_archivo(&f, &p))));
    }
    fn jugar(&mut self, i: usize, m: &mut Motor) {
        let e = &self.v[i].etiqueta;
        let mut c = std::process::Command::new(ruta(e));
        // Una versión vieja no entiende los mundos nuevos: juega en su propia carpeta para no dañarlos.
        if i > 0 { let d = raiz().join("antiguas").join(e); let _ = std::fs::create_dir_all(&d); c.env("APPDATA", d); }
        match c.current_dir(raiz()).spawn() { Ok(_) => m.salir(), Err(e) => self.estado = format!("No se pudo abrir: {e}") }
    }
    fn pasos(&mut self, m: &mut Motor) {
        if let Some(r) = self.anfitrion.as_ref().and_then(|a| a.lista()) { self.anfitrion = None; match r { Ok(p) => self.abrir(&p), Err(e) => self.estado = e } }
        if let Some(r) = self.busca.as_ref().and_then(|b| b.lista()) {
            self.busca = None;
            match r {
                Ok((v, t)) => { let _ = std::fs::write(raiz().join("versiones.json"), t); if let (Some(n), None) = (v.first().cloned(), &self.propio) { self.propio = Some(Espera::nueva(move || renovar(&n))); } self.estado = if v.is_empty() { "Todavía no hay versiones publicadas".into() } else { String::new() }; self.poner(v); if self.puesta.first() == Some(&false) { self.bajar(0); } } // la última siempre queda lista
                Err(e) => self.estado = e,
            }
        }
        // ya hay un launcher nuevo en su lugar: abrirlo, si no se está bajando un juego
        if self.baja.is_none() { if let Some(r) = self.propio.as_ref().and_then(|p| p.lista()) { self.propio = None; if let (Ok(true), Ok(y)) = (r, std::env::current_exe()) { let y = if y.extension().is_some_and(|e| e == "viejo") { y.with_extension("exe") } else { y }; if std::process::Command::new(y).spawn().is_ok() { m.salir(); } } } }
        if let Some((e, r)) = self.baja.as_ref().and_then(|b| Some((b.0.clone(), b.2.lista()?))) {
            self.baja = None; self.revisar();
            match r { Ok(()) => { self.estado.clear(); if std::mem::take(&mut self.jugar_al_llegar) { if let Some(i) = self.v.iter().position(|v| v.etiqueta == e) { self.jugar(i, m); } } } Err(x) => { self.estado = x; self.jugar_al_llegar = false; } }
        }
    }
}

fn logo(p: &mut Pintor, c: Vec2) {
    p.circulo(c, 34.0, Color::hex(0x17303a));
    p.circulo(c + v2(9.0, -9.0), 9.0, Color::hex(0xf2c063));
    p.triangulo(c + v2(-27.0, 14.0), c + v2(-6.0, -17.0), c + v2(15.0, 14.0), Color::hex(0x4c8f86));
    p.triangulo(c + v2(-5.0, 14.0), c + v2(11.0, -5.0), c + v2(27.0, 14.0), COBRE);
    p.triangulo(c + v2(-11.0, -9.6), c + v2(-6.0, -17.0), c + v2(-1.0, -9.6), CREMA);
    p.anillo(c, 34.0, 3.0, CREMA);
}
/// Cordillera al atardecer, dibujada con franjas.
fn fondo(p: &mut Pintor, t: Vec2) {
    p.degradado(rect(0.0, 0.0, t.x, t.y), Color::hex(0x24404e), Color::hex(0xc9835a));
    p.circulo(v2(t.x * 0.74, t.y * 0.58), 46.0, Color::hex(0xf6d08a));
    for (k, (alto, c)) in [(0.56, 0x54707a), (0.70, 0x35525c), (0.84, 0x1a3038)].into_iter().enumerate() {
        let f = |x: f32| { let q = x * (0.0055 + k as f32 * 0.0016) + k as f32 * 9.0; t.y * alto - ((q.sin() * 0.5 + (q * 2.3).sin() * 0.3 + (q * 5.1).sin() * 0.12).abs()) * (130.0 - k as f32 * 30.0) };
        let mut x = 0.0;
        while x < t.x { p.poligono4([v2(x, f(x)), v2(x + 9.0, f(x + 9.0)), v2(x + 9.0, t.y), v2(x, t.y)], Color::hex(c)); x += 9.0; }
    }
}

impl Juego for Lanzador {
    fn cuadro(&mut self, m: &mut Motor) {
        self.pasos(m);
        m.interfaz.mando = true;
        let t = m.pintor.tamano();
        m.limpiar(Color::hex(0x1c2b33));
        fondo(&mut m.pintor, t);
        m.pintor.caja(rect(0.0, 0.0, 400.0, t.y), Color::hex(0x0e1c22).alfa(0.92));
        m.pintor.caja(rect(400.0, 0.0, 2.0, t.y), COBRE);
        logo(&mut m.pintor, v2(80.0, 72.0));
        m.pintor.texto_peso("Nalcaria", v2(128.0, 52.0), 28.0, 1.0, CREMA, Alinear::Izquierda);
        m.pintor.texto("Launcher", v2(130.0, 94.0), 9.5, CREMA.alfa(0.7), Alinear::Izquierda);
        // botón principal
        let r = rect(36.0, 136.0, 328.0, 62.0);
        let i = self.sel;
        if let Some((e, tam, _)) = &self.baja {
            let k = (red::en_disco(&red::parcial(&ruta(e))) as f32 / (*tam).max(1) as f32).min(1.0);
            m.pintor.caja_redonda(r, 10.0, Color::hex(0x203038));
            m.pintor.caja_redonda(rect(r.x, r.y, (r.w * k).max(20.0), r.h), 10.0, COBRE.alfa(0.55));
            m.pintor.texto_peso(&format!("Descargando {} · {:.0} %", e.trim_start_matches('v'), k * 100.0), v2(r.x + r.w / 2.0, r.y + 24.0), 11.0, 0.7, CREMA, Alinear::Centro);
        } else if let Some(v) = self.v.get(i) {
            let t = format!("{} {}", if self.puesta[i] { "Jugar" } else { "Descargar y jugar" }, v.numero());
            if m.ui().boton(&t, r, Estilo::Principal) { if self.puesta[i] { self.jugar(i, m); } else { self.jugar_al_llegar = true; self.bajar(i); } }
        } else { m.pintor.texto(if self.busca.is_some() { "Buscando versiones…" } else { "Sin versiones por ahora" }, v2(r.x + r.w / 2.0, r.y + 24.0), 11.0, CREMA.alfa(0.7), Alinear::Centro); }
        // lista de versiones
        m.ui().titulo("Versiones", v2(36.0, 226.0), 12.5, Alinear::Izquierda);
        let z = rect(28.0, 250.0, 344.0, t.y - 250.0 - 104.0);
        if z.contiene(m.mouse()) { self.lista -= m.entrada.rueda * 48.0; }
        self.lista = self.lista.clamp(0.0, (self.v.len() as f32 * 62.0 - z.h).max(0.0));
        m.pintor.recortar(Some(z));
        for i in 0..self.v.len() {
            let r = rect(36.0, z.y + 4.0 + i as f32 * 62.0 - self.lista, 328.0, 54.0);
            if !r.toca(&z) { continue; }
            let (e, n, f) = (self.v[i].etiqueta.clone(), self.v[i].numero().to_string(), fecha(&self.v[i].fecha));
            let mut u = m.ui();
            let q = rect(r.derecha() - 86.0, r.y + 13.0, 76.0, 28.0);
            let quitable = self.puesta[i] && self.baja.is_none();
            let dentro = z.contiene(u.mouse) || u.en.con_mando;
            let (s, c) = if dentro && !(quitable && q.contiene(u.mouse)) { u.zona(&e, r) } else { (false, false) };
            u.p.caja_redonda(r, 9.0, Color::hex(if s { 0x2f444f } else { 0x203038 }));
            if i == self.sel { u.p.borde(r, 9.0, 2.0, COBRE); }
            u.titulo(&n, v2(r.x + 16.0, r.y + 11.0), 11.5, Alinear::Izquierda);
            let d = match (i, self.puesta[i]) { (0, true) => "la última · instalada", (0, false) => "la última", (_, true) => "instalada", _ => "sin descargar" };
            u.etiqueta(&if f.is_empty() { d.to_string() } else { format!("{f} · {d}") }, v2(r.x + 16.0, r.y + 33.0), 8.2, Alinear::Izquierda);
            if quitable { let seguro = self.borrar.as_ref() == Some(&e); if u.boton(if seguro { "¿Seguro?" } else { "Quitar" }, q, if seguro { Estilo::Peligro } else { Estilo::Fantasma }) && dentro { if seguro { if let Err(x) = std::fs::remove_file(ruta(&e)) { self.estado = format!("No se pudo quitar: {x}"); } self.borrar = None; self.revisar(); } else { self.borrar = Some(e); } } }
            if c { self.sel = i; self.eligio = true; self.corre = 0.0; self.borrar = None; }
        }
        m.pintor.recortar(None);
        if self.sel > 0 { m.pintor.parrafo("Las versiones anteriores guardan sus mundos aparte, para no dañar los nuevos.", v2(36.0, t.y - 94.0), 8.2, 328.0, CREMA.alfa(0.6)); }
        if !self.estado.is_empty() { m.pintor.texto(&self.estado, v2(36.0, t.y - 58.0), 8.4, COBRE, Alinear::Izquierda); }
        if self.busca.is_none() && m.ui().boton("Buscar actualizaciones", rect(36.0, t.y - 44.0, 200.0, 32.0), Estilo::Fantasma) { self.buscar(); }
        if m.ui().boton("Mis capturas", rect(240.0, t.y - 44.0, 124.0, 32.0), Estilo::Fantasma) { let d = raiz().join("capturas"); let _ = std::fs::create_dir_all(&d); let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn(); }
        // novedades de la versión elegida
        let r = rect(430.0, 28.0, t.x - 460.0, t.y - 120.0);
        if m.ui().boton(if self.anfitrion.is_some() { "Bajando…" } else { "Abrir un servidor para jugar con amigos" }, rect(430.0, t.y - 78.0, t.x - 460.0, 48.0), Estilo::Normal) { self.hostear(); }
        m.ui().panel(r);
        let Some(v) = self.v.get(self.sel) else { m.ui().titulo("Novedades", v2(r.x + 28.0, r.y + 26.0), 16.0, Alinear::Izquierda); return };
        m.ui().titulo(&format!("Novedades de la {}", v.numero()), v2(r.x + 28.0, r.y + 26.0), 16.0, Alinear::Izquierda);
        let z = rect(r.x + 20.0, r.y + 66.0, r.w - 40.0, r.h - 86.0);
        if z.contiene(m.mouse()) { self.corre -= m.entrada.rueda * 48.0; }
        m.pintor.recortar(Some(z));
        let mut y = z.y + 4.0 - self.corre;
        for l in if v.notas.trim().is_empty() { "Sin notas para esta versión." } else { &v.notas }.lines() {
            let l = l.trim();
            if let Some(x) = l.strip_prefix("- ").or(l.strip_prefix("* ")) { m.pintor.circulo(v2(z.x + 13.0, y + 6.0), 2.6, COBRE); y += m.pintor.parrafo(x, v2(z.x + 28.0, y), 10.2, z.w - 40.0, CREMA) + 9.0; }
            else if !l.is_empty() { y += m.pintor.parrafo(l.trim_start_matches(['#', ' ']), v2(z.x + 8.0, y), 10.6, z.w - 20.0, CREMA.alfa(0.9)) + 9.0; }
        }
        m.pintor.recortar(None);
        self.corre = self.corre.clamp(0.0, (y + self.corre - z.y - z.h).max(0.0));
    }
}
fn main() { puelche::ejecutar(Config { titulo: "Nalcaria Launcher".into(), ancho: 1040, alto: 640, sonido: false, ..Default::default() }, |_| Ok(Lanzador::nuevo())); }
