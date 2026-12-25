//! Launcher de Nalcaria: mantiene la última versión al día y deja jugar cualquier otra.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use puelche::prelude::*;
use puelche::red::{self, Espera, Version};
use std::path::PathBuf;
#[path = "../../juego/src/piel.rs"]
mod piel;

const REPO: &str = "peputogamer2/nalcaria";
const EXE: &str = "Nalcaria.exe";
const ORO: Color = piel::AMARILLO;
const TIZA: Color = piel::TIZA;
const GRIS: Color = Color::hex(0xc4d2c6);

fn raiz() -> PathBuf { puelche::plataforma::carpeta_datos("Nalcaria") }
fn ruta(e: &str) -> PathBuf { raiz().join("versiones").join(e).join(EXE) }
fn fecha(f: &str) -> String { match f.split('-').collect::<Vec<_>>()[..] { [a, m, d] => format!("{d}-{m}-{a}"), _ => String::new() } }

struct Lanzador { v: Vec<Version>, puesta: Vec<bool>, sel: usize, eligio: bool, busca: Option<Espera<(Vec<Version>, String)>>, baja: Option<(String, u64, Espera<()>)>, jugar_al_llegar: bool, estado: String, borrar: Option<String>, propio: Option<Espera<bool>>, anfitrion: Option<Espera<PathBuf>> }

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
        let mut l = Lanzador { v: vec![], puesta: vec![], sel: 0, eligio: false, busca: None, baja: None, jugar_al_llegar: false, estado: String::new(), borrar: None, propio: None, anfitrion: None };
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
    p.circulo(c, 34.0, Color::hex(0x1b2f28)); p.circulo(c + v2(9.0, -9.0), 9.0, ORO);
    p.triangulo(c + v2(-27.0, 14.0), c + v2(-6.0, -17.0), c + v2(15.0, 14.0), Color::hex(0x5f9a86));
    p.triangulo(c + v2(-5.0, 14.0), c + v2(11.0, -5.0), c + v2(27.0, 14.0), Color::hex(0xb5603c));
    p.triangulo(c + v2(-11.0, -9.6), c + v2(-6.0, -17.0), c + v2(-1.0, -9.6), TIZA); p.anillo(c, 34.0, 3.0, TIZA);
}
/// La cordillera al amanecer, pintada píxel a píxel con las mismas reglas de las texturas del juego.
fn paisaje() -> Textura {
    const W: i32 = 320; const H: i32 = 180; let n = Ruido::nuevo(41); let mut p = vec![Color::NEGRO; (W * H) as usize];
    let c = |k: u32| Color::hex(k).vec3(); let trama = |x: i32, y: i32| [0.0, 0.5, 0.125, 0.625, 0.75, 0.25, 0.875, 0.375, 0.1875, 0.6875, 0.0625, 0.5625, 0.9375, 0.4375, 0.8125, 0.3125][((y & 3) * 4 + (x & 3)) as usize] - 0.5f32;
    let cielo = [0x2c4a6e, 0x3f6285, 0x5f82a0, 0x8fa5b4, 0xc9b9a8, 0xf0c896, 0xf7dcae].map(c);
    for y in 0..H { for x in 0..W { let t = (y as f32 / 118.0 * 6.0 + trama(x, y)).clamp(0.0, 6.0).round() as usize; let mut q = cielo[t]; let d = v2(x as f32 - 214.0, y as f32 - 82.0).largo(); if d < 13.0 { q = c(0xfff4d0); } else if d < 17.0 + trama(x, y) * 4.0 { q = c(0xfbe3b0); }
        // tres cordones: cada uno con su cara al sol, su sombra y su nieve
        for (k, (base, alto, paso, col)) in [(104.0f32, 62.0f32, 58.0f32, [0x7b8fa6u32, 0x93a5b6, 0xe9eef0, 0xc3cfd8]), (124.0, 66.0, 44.0, [0x4c6072, 0x66788a, 0xf2f1ea, 0xaebccb]), (146.0, 30.0, 30.0, [0x2f4a44, 0x3d5c50, 0x3d5c50, 0x2f4a44])].into_iter().enumerate() {
            let o = k as f32 * 37.0; let f = |x: f32| base - (n.crestas2(x / paso + o, o, 4) - 0.25).max(0.0) * alto; let h = f(x as f32); if (y as f32) < h { continue; }
            let sol = f(x as f32 + 2.0) > f(x as f32 - 2.0) - n.d2(x as f32 / 5.0, y as f32 / 5.0) * 2.4; let nieve = (y as f32) < base - alto * 0.30 + n.d2(x as f32 / 6.0, y as f32 / 9.0) * 9.0 && k < 2;
            q = c(col[match (nieve, sol) { (true, true) => 2, (true, false) => 3, (false, true) => 1, _ => 0 }]); let niebla = ((y as f32 - h) / 46.0).clamp(0.0, 1.0) * [0.5, 0.36, 0.0][k]; q = q.mezcla(c(0xf0d2a8), ((niebla * 5.0 + trama(x, y)).round() / 5.0).clamp(0.0, 1.0)); }
        let suelo = 157.0 + n.capas2(x as f32 / 60.0, 3.0, 3) * 9.0; if y as f32 > suelo { q = c([0x1c332c, 0x24403a][(n.d2(x as f32 / 4.0, y as f32 / 3.0) > 0.1) as usize]); }
        p[(y * W + x) as usize] = Color::de_vec3(q); } }
    // alerces en primer plano
    let mut z = Azar::nuevo(8); for _ in 0..34 { let (x, h) = (z.entero(0, W), z.entero(16, 42)); let y0 = 163 + z.entero(0, 14); for i in 0..h { let w = ((i as f32 / h as f32) * 6.5 + (i % 4) as f32 * 0.7) as i32; for d in -w..=w { let (a, b) = (x + d, y0 - h + i); if (0..W).contains(&a) && (0..H).contains(&b) { p[(b * W + a) as usize] = Color::hex(if d > w / 3 { 0x274a40 } else { 0x14282a }); } } } }
    Textura::rgba(W, H, &p, puelche::grafico::Filtro::Pixelado)
}

struct Ventana { l: Lanzador, fondo: Textura, pieles: Textura, rod: puelche::ui::Rodillo, rod2: puelche::ui::Rodillo, alto: f32 }
fn abrir_carpeta(n: &str) { let d = raiz().join(n); let _ = std::fs::create_dir_all(&d); let _ = std::process::Command::new(if cfg!(windows) { "explorer" } else { "xdg-open" }).arg(d).spawn(); }
impl Juego for Ventana {
    fn cuadro(&mut self, m: &mut Motor) {
        let l = &mut self.l; l.pasos(m);
        m.interfaz.mando = true; m.interfaz.tema = piel::tema(0); self.pieles.usar(2);
        let t = m.pintor.tamano(); m.limpiar(Color::hex(0x14282a));
        let k = (t.x / 320.0).max(t.y / 180.0); m.pintor.imagen(&self.fondo, rect((t.x - 320.0 * k) / 2.0, t.y - 180.0 * k, 320.0 * k, 180.0 * k), rect(0.0, 0.0, 1.0, 1.0), 0.0, Color::BLANCO);
        // ---- izquierda: jugar, y con qué versión
        let r = rect(24.0, 24.0, 372.0, t.y - 48.0); m.ui().panel(r); let (x, w) = (r.x + 28.0, r.w - 56.0);
        logo(&mut m.pintor, v2(r.x + 66.0, r.y + 64.0)); m.pintor.texto_peso("Nalcaria", v2(r.x + 114.0, r.y + 42.0), 28.0, 1.0, TIZA, Alinear::Izquierda);
        let dato = if !l.estado.is_empty() { l.estado.clone() } else if l.sel == 0 && l.puesta.first() == Some(&true) { "Estás al día".into() } else { "Un mundo de cubos del sur del mundo".into() };
        m.pintor.texto(&dato, v2(r.x + 115.0, r.y + 82.0), 9.0, if l.estado.is_empty() { GRIS } else { ORO }, Alinear::Izquierda);
        let q = rect(x, r.y + 116.0, w, 68.0); let i = l.sel;
        if let Some((e, tam, _)) = &l.baja {
            let k = (red::en_disco(&red::parcial(&ruta(e))) as f32 / (*tam).max(1) as f32).min(1.0); m.ui().hueco(q);
            m.pintor.texto_peso(&format!("Bajando la {} · {:.0} %", e.trim_start_matches('v'), k * 100.0), v2(q.centro().x, q.y + 16.0), 11.0, 0.6, TIZA, Alinear::Centro); m.ui().avance(rect(q.x + 16.0, q.y + 40.0, q.w - 32.0, 16.0), k);
        } else if let Some(v) = l.v.get(i) {
            let t = if l.puesta[i] { format!("Jugar {}", v.numero()) } else { format!("Bajar y jugar {}", v.numero()) };
            if m.ui().boton(&t, q, Estilo::Principal) { if l.puesta[i] { l.jugar(i, m); } else { l.jugar_al_llegar = true; l.bajar(i); } }
        } else { m.ui().hueco(q); m.ui().etiqueta(if l.busca.is_some() { "Buscando versiones…" } else { "Sin versiones: revisa tu internet" }, q.centro() - v2(0.0, 5.0), 10.0, Alinear::Centro); }
        if m.ui().boton(if l.anfitrion.is_some() { "Bajando la app de servidores…" } else { "Abrir un servidor para mis amigos" }, rect(x, q.abajo() + 12.0, w, 46.0), Estilo::Normal) { l.hostear(); }
        let y = q.abajo() + 78.0; m.ui().titulo("Versiones", v2(x, y), 11.5, Alinear::Izquierda);
        if l.busca.is_none() && m.ui().boton("Buscar nuevas", rect(x + w - 124.0, y - 12.0, 124.0, 34.0), Estilo::Fantasma) { l.buscar(); }
        let z = rect(x, y + 28.0, w, r.abajo() - 82.0 - y - 28.0); m.ui().hueco(z); let z = z.crecer(-6.0); let n = l.v.len();
        let baja = m.rodar(&mut self.rod, z, 54.0, n as f32 * 60.0 - 6.0); m.pintor.recortar(Some(z)); m.interfaz.corte = Some(z);
        for i in 0..n {
            let q = rect(z.x, z.y + i as f32 * 60.0 - baja, z.w - 12.0, 54.0); if !q.toca(&z) { continue; }
            let (e, n, f) = (l.v[i].etiqueta.clone(), l.v[i].numero().to_string(), fecha(&l.v[i].fecha)); let quitable = l.puesta[i] && l.baja.is_none(); let mut u = m.ui();
            let (_, c) = u.ficha(&e, if quitable { rect(q.x, q.y, q.w - 88.0, q.h) } else { q }, i == l.sel);
            u.titulo(&n, v2(q.x + 14.0, q.y + 12.0), 11.5, Alinear::Izquierda); let d = match (i, l.puesta[i]) { (0, _) => "la última", (_, true) => "instalada", _ => "sin bajar" };
            u.etiqueta(&if f.is_empty() { d.to_string() } else { format!("{f} · {d}") }, v2(q.x + 14.0, q.y + 33.0), 8.6, Alinear::Izquierda);
            if quitable { let seguro = l.borrar.as_ref() == Some(&e); if u.boton(if seguro { "¿Seguro?" } else { "Quitar" }, rect(q.derecha() - 82.0, q.y + 9.0, 82.0, 36.0), if seguro { Estilo::Peligro } else { Estilo::Fantasma }) { if seguro { if let Err(x) = std::fs::remove_file(ruta(&e)) { l.estado = format!("No se pudo quitar: {x}"); } l.borrar = None; l.revisar(); break; } l.borrar = Some(e.clone()); } }
            if c { l.sel = i; l.eligio = true; self.rod2 = Default::default(); l.borrar = None; }
        }
        m.interfaz.corte = None; m.pintor.recortar(None);
        let y = r.abajo() - 68.0; let an = (w - 12.0) / 2.0;
        if m.ui().boton("Mis capturas", rect(x, y, an, 44.0), Estilo::Normal) { abrir_carpeta("capturas"); }
        if m.ui().boton("Mis texturas", rect(x + an + 12.0, y, an, 44.0), Estilo::Normal) { abrir_carpeta("texturas"); }
        // ---- derecha: qué trae la versión elegida
        let r = rect(420.0, 24.0, t.x - 444.0, ((t.y - 48.0) * 0.66).max(360.0)); m.ui().panel(r); let Some(v) = l.v.get(l.sel) else { m.ui().titulo("Novedades", v2(r.x + 30.0, r.y + 32.0), 16.0, Alinear::Izquierda); return };
        m.ui().titulo(&format!("Qué trae la {}", v.numero()), v2(r.x + 30.0, r.y + 32.0), 16.0, Alinear::Izquierda);
        if l.sel > 0 { m.ui().etiqueta("Las versiones anteriores guardan sus mundos aparte", v2(r.x + 30.0, r.y + 58.0), 9.0, Alinear::Izquierda); }
        let z = rect(r.x + 24.0, r.y + 78.0, r.w - 48.0, r.h - 102.0); m.ui().hueco(z); let z = z.crecer(-14.0);
        let baja = m.rodar(&mut self.rod2, z, 0.0, self.alto.max(z.h)); m.pintor.recortar(Some(z)); let mut y = z.y + 2.0 - baja;
        for q in if v.notas.trim().is_empty() { "Sin notas para esta versión." } else { &v.notas }.lines() {
            let q = q.trim();
            if let Some(x) = q.strip_prefix("- ").or(q.strip_prefix("* ")) { m.pintor.caja(rect(z.x + 6.0, y + 3.0, 5.0, 5.0), ORO); y += m.pintor.parrafo(x, v2(z.x + 24.0, y), 10.2, z.w - 44.0, TIZA) + 9.0; }
            else if !q.is_empty() { y += m.pintor.parrafo(q.trim_start_matches(['#', ' ']), v2(z.x + 4.0, y), 10.6, z.w - 24.0, GRIS) + 9.0; }
        }
        m.pintor.recortar(None); self.alto = y + baja - z.y;
    }
}
fn main() { puelche::ejecutar(Config { titulo: "Nalcaria Launcher".into(), ancho: 1080, alto: 680, sonido: false, ..Default::default() }, |m| { m.pintor.cambiar_letra(Some(piel::LETRA))?; Ok(Ventana { l: Lanzador::nuevo(), fondo: paisaje(), pieles: Textura::arreglo(piel::L, &(0..piel::PIEZAS).map(piel::dibujar).collect::<Vec<_>>()), rod: Default::default(), rod2: Default::default(), alto: 0.0 }) }); }
