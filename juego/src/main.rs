//! Nalcaria: un mundo de cubos original inspirado en los paisajes de Chile, sobre el motor Puelche.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments)]
mod bloques; mod dibujo; mod genera; mod guardado; mod inventario; mod jugador; mod malla; mod mundo; mod partida; mod pantallas; mod sonidos; mod texturas;

use dibujo::*;
use guardado::Ficha;
use partida::Partida;
use puelche::{ejecutar, prelude::*};

puelche::usar_gpu_dedicada!();

/// Ajustes del jugador, guardados en `opciones.txt`.
#[derive(Clone)]
pub struct Opciones { pub radio: f32, pub fov: f32, pub sens: f32, pub general: f32, pub musica: f32, pub efectos: f32, pub sombras: bool, pub auto: bool, pub completa: bool, pub suavizar: bool, pub balanceo: bool, pub nivel: f32 }
impl Opciones {
    fn leer() -> Opciones {
        let f = Ficha::leer(&guardado::raiz().join("opciones.txt"));
        let n = |k: &str, d: f32, a: f32, b: f32| { let v: f32 = f.num(k, d); if v.is_finite() { v.clamp(a, b) } else { d } };
        Opciones { radio: n("radio", 12.0, 4.0, 24.0), fov: n("fov", 75.0, 50.0, 110.0), sens: n("sensibilidad", 1.0, 0.1, 3.0), general: n("general", 0.8, 0.0, 1.0), musica: n("musica", 0.55, 0.0, 1.0), efectos: n("efectos", 0.9, 0.0, 1.0),
            sombras: f.num("sombras", true), auto: f.num("automatico", true), completa: f.num("completa", false), suavizar: f.num("suavizar", true), balanceo: f.num("balanceo", true), nivel: n("nivel", 0.6, 0.0, 1.0) }
    }
    pub fn guardar(&self) {
        let mut f = Ficha::default();
        for (k, v) in [("radio", self.radio), ("fov", self.fov), ("sensibilidad", self.sens), ("general", self.general), ("musica", self.musica), ("efectos", self.efectos), ("nivel", self.nivel)] { f.poner(k, v); }
        for (k, v) in [("sombras", self.sombras), ("automatico", self.auto), ("completa", self.completa), ("suavizar", self.suavizar), ("balanceo", self.balanceo)] { f.poner(k, v); }
        if let Err(e) = f.guardar(&guardado::raiz().join("opciones.txt")) { eprintln!("No se pudieron guardar las opciones: {e}"); }
    }
    pub fn aplicar(&self, m: &mut Motor) {
        m.audio.volumen_general(self.general);
        m.audio.volumen(Bus::Musica, self.musica);
        for b in [Bus::Efectos, Bus::Ambiente, Bus::Interfaz] { m.audio.volumen(b, self.efectos); }
        if m.ventana.es_completa() != self.completa { m.ventana.pantalla_completa(self.completa); }
        m.rendimiento.automatico = self.auto;
        if !self.auto { m.rendimiento.escala = 1.0; }
    }
    pub fn calidad(&self, m: &Motor) -> (i32, Calidad) {
        let n = m.rendimiento.nivel;
        let r = if self.auto { (6.0 + n * 14.0) as i32 } else { self.radio as i32 };
        let s = self.sombras && (!self.auto || n > 0.15);
        (r, Calidad { escala: if self.auto { m.rendimiento.escala } else { 1.0 }, sombras: s, lado_sombra: if self.auto && n < 0.45 { 1024 } else { 2048 }, suavizar: self.suavizar, nubes: true })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pantalla { Inicio, Mundos, Nuevo, Opciones, Jugando, Pausa, Inventario }

pub struct Vista { semilla: u64, x: f32, z: f32, hora: f32, giro: f32, inc: f32, alto: f32, archivo: String }
pub struct App { pub dib: Dibujante, pub son: sonidos::Sonidos, pub op: Opciones, pub pantalla: Pantalla, pub vuelve: Pantalla, pub partida: Partida, pub form: pantallas::Formulario, pub info: bool, pub aviso: (String, f32), vista: Option<Vista>, pub medir: Option<(f32, u32)> }

impl App {
    pub fn avisar(&mut self, s: impl Into<String>) { self.aviso = (s.into(), 2.6); }
    fn atajos(&mut self, m: &mut Motor) {
        if m.entrada.pulsada(Tecla::F11) { self.op.completa = !self.op.completa; self.op.aplicar(m); self.op.guardar(); }
        if m.entrada.pulsada(Tecla::F3) { self.info = !self.info; }
        if m.entrada.pulsada(Tecla::F2) {
            let d = guardado::raiz().join("capturas");
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            if std::fs::create_dir_all(&d).is_ok() { m.capturar(d.join(format!("nalcaria-{n}.png"))); self.avisar("Captura guardada en la carpeta «capturas»"); }
        }
    }
    /// Va al menú principal guardando lo que haya abierto.
    pub fn al_menu(&mut self, m: &mut Motor) {
        self.partida.guardar();
        self.son.callar(&m.audio);
        self.partida = Partida::de_menu();
        self.pantalla = Pantalla::Inicio;
    }
}

impl Juego for App {
    fn cuadro(&mut self, m: &mut Motor) {
        self.atajos(m);
        let jugando = self.pantalla == Pantalla::Jugando;
        // perder el foco pausa el juego, para no volver con el personaje en el fondo del mar
        if jugando && !m.entrada.foco && self.vista.is_none() && self.medir.is_none() { self.pantalla = Pantalla::Pausa; }
        let lista = self.partida.lista;
        m.ventana.capturar_mouse(self.pantalla == Pantalla::Jugando && lista && self.vista.is_none());
        let (radio, cal) = self.op.calidad(m);
        self.partida.mundo.cambiar_radio(if self.partida.menu { radio.min(12) } else { radio });
        if lista && jugando && m.rendimiento.cuadro(m.dt) { self.op.nivel = m.rendimiento.nivel; }
        let activa = self.pantalla == Pantalla::Jugando || self.pantalla == Pantalla::Inventario;
        self.partida.actualizar(m, &self.dib, &mut self.son, &self.op, self.pantalla == Pantalla::Jugando, activa);
        if let Some(v) = &self.vista { let p = &mut self.partida; p.hora = v.hora; let y = p.mundo.superficie(v.x as i32, v.z as i32).max(65) as f32; p.jug.caja.pies = v3(v.x + 0.5, y + v.alto, v.z + 0.5); p.jug.vuela = true; p.jug.v = Vec3::CERO; p.jug.giro = v.giro.to_radians(); p.jug.inc = v.inc.to_radians(); }
        self.partida.dibujar(m, &mut self.dib, &self.op, cal);
        match self.pantalla {
            Pantalla::Jugando if !lista => pantallas::cargando(self, m),
            Pantalla::Jugando => { if self.vista.is_none() { pantallas::hud(self, m); } self.controles(m); }
            Pantalla::Inventario => { pantallas::hud(self, m); pantallas::inventario(self, m); }
            Pantalla::Pausa => pantallas::pausa(self, m),
            Pantalla::Opciones => pantallas::opciones(self, m),
            _ => pantallas::inicio(self, m),
        }
        if self.info { pantallas::info(self, m); }
        pantallas::aviso(self, m);
        if let Some(v) = &self.vista { if lista && self.partida.mundo.estado().1 == 0 { self.form.espera += 1; if self.form.espera == 40 { m.capturar(v.archivo.clone()); } if self.form.espera > 41 { m.salir(); } } }
        if let Some((t, n)) = &mut self.medir { if lista { *t += m.dt; *n += 1; self.partida.jug.giro += m.dt * 0.3; self.partida.jug.caja.pies.z -= m.dt * 14.0; if *t > 12.0 { let (c, _, b) = self.partida.mundo.estado(); println!("{:.0} fps promedio · {c} columnas · {:.0} MB de mallas · {} triángulos en {} llamadas · {}", *n as f32 / *t, b as f32 / 1e6, self.dib.cuenta.0, self.dib.cuenta.1, m.video); m.salir(); } } }
    }
    fn cerrar(&mut self, _m: &mut Motor) { if self.vista.is_none() && self.medir.is_none() { self.partida.guardar(); self.op.guardar(); } }
}
impl App {
    fn controles(&mut self, m: &mut Motor) {
        if m.entrada.pulsada(Tecla::Escape) { self.pantalla = Pantalla::Pausa; self.partida.guardar(); }
        if m.entrada.pulsada(Tecla::E) || m.entrada.pulsada(Tecla::I) { self.pantalla = Pantalla::Inventario; self.form.busca.clear(); self.form.baja = 0.0; }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    // nalcaria --vista SEMILLA X Z HORA GIRO INCLINACION ALTO archivo.png   (imagen de un lugar)
    let vista = (a.get(1).map(String::as_str) == Some("--vista") && a.len() >= 10).then(|| Vista { semilla: a[2].parse().unwrap_or(1), x: num(3), z: num(4), hora: num(5), giro: num(6), inc: num(7), alto: num(8), archivo: a[9].clone() });
    let medir = a.get(1).map(String::as_str) == Some("--medir");
    let c = Config { titulo: "Nalcaria".into(), sonido: vista.is_none() && !medir, sincronia: !medir && vista.is_none(), ..Default::default() };
    ejecutar(c, |m| {
        let mut op = Opciones::leer();
        if vista.is_some() { op.auto = false; op.radio = std::env::var("RADIO").ok().and_then(|r| r.parse().ok()).unwrap_or(12.0); op.sombras = true; op.completa = false; }
        if medir { op.auto = false; op.radio = if a.len() > 2 { num(2) } else { 12.0 }; }
        let son = sonidos::Sonidos::nuevos();
        m.interfaz.sonido_clic = Some(son.clic.clone());
        m.interfaz.sonido_encima = Some(son.encima.clone());
        m.audio.musica(Some(son.musica()));
        m.rendimiento.nivel = op.nivel;
        op.aplicar(m);
        let mut app = App { dib: Dibujante::nuevo()?, son, op, pantalla: Pantalla::Inicio, vuelve: Pantalla::Inicio, partida: Partida::de_menu(), form: Default::default(), info: false, aviso: (String::new(), 0.0), vista, medir: medir.then_some((0.0, 0)) };
        if let Some(v) = &app.vista { app.partida = Partida::nueva(None, "Vista".into(), v.semilla, true); app.partida.jug.caja.pies = v3(v.x, 100.0, v.z); app.pantalla = Pantalla::Jugando; }
        if medir { app.partida = Partida::nueva(None, "Medir".into(), 11, true); app.partida.jug.caja.pies.y += 25.0; app.partida.jug.vuela = true; app.pantalla = Pantalla::Jugando; }
        Ok(app)
    });
}
