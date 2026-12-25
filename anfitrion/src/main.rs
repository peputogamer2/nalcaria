//! App para hostear: elige un mundo, ajusta y enciende. Con `--consola CARPETA` corre sin ventana, para un equipo arrendado.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
use juego_nalcaria::{protocolo::nombre_valido, servidor::{self, Ajustes, Dificultad, Estado, Mango, Modo}};
use puelche::prelude::*;
use std::path::{Path, PathBuf};

use juego_nalcaria::piel;
const COBRE: Color = piel::AMARILLO;
const CREMA: Color = piel::TIZA;
struct Ventana { a: App, pieles: Textura }
impl Juego for Ventana { fn cuadro(&mut self, m: &mut Motor) { m.interfaz.tema = piel::tema(0); self.pieles.usar(2); self.a.cuadro(m); } fn cerrar(&mut self, m: &mut Motor) { self.a.cerrar(m); } }
fn raiz() -> PathBuf { puelche::plataforma::carpeta_datos("Nalcaria").join("servidores") }
fn copiar(a: &Path, b: &Path) -> std::io::Result<()> { std::fs::create_dir_all(b)?; for e in std::fs::read_dir(a)?.flatten() { let (p, q) = (e.path(), b.join(e.file_name())); if p.is_dir() { copiar(&p, &q)?; } else { std::fs::copy(&p, &q)?; } } Ok(()) }
fn carpeta(nombre: &str) -> PathBuf { let base: String = nombre.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect(); let (mut d, mut n) = (raiz().join(&base), 2); while d.exists() { d = raiz().join(format!("{base}-{n}")); n += 1; } d }

struct App { lista: Vec<Ajustes>, sel: usize, puerto: String, max: f32, radio: f32, mango: Option<Mango>, estado: Estado, reloj: f32, orden: String, aviso: String, propios: Option<Vec<(PathBuf, String)>>, borrar: bool, corre: f32, ip: String, admin: String }
impl App {
    fn nueva() -> App { let mut a = App { lista: vec![], sel: 0, puerto: String::new(), max: 12.0, radio: 8.0, mango: None, estado: Estado::default(), reloj: 0.0, orden: String::new(), aviso: String::new(), propios: None, borrar: false, corre: 0.0, ip: servidor::mi_ip().map_or("sin red".into(), |i| i.to_string()), admin: String::new() }; a.leer(); if a.lista.is_empty() { a.crear("Mi servidor", None); } a }
    fn leer(&mut self) {
        let mut v: Vec<PathBuf> = std::fs::read_dir(raiz()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("servidor.txt").is_file()).collect();
        v.sort();
        self.lista = v.into_iter().map(Ajustes::leer).collect(); self.sel = self.sel.min(self.lista.len().saturating_sub(1)); self.elegir(self.sel);
    }
    fn elegir(&mut self, i: usize) { self.sel = i; self.borrar = false; if let Some(a) = self.lista.get(i) { self.puerto = a.puerto.to_string(); self.max = a.max as f32; self.radio = a.radio as f32; self.admin = a.admins.join(", "); } }
    fn crear(&mut self, nombre: &str, copia: Option<&Path>) {
        let d = carpeta(nombre);
        let r = (|| -> std::io::Result<()> { if let Some(o) = copia { copiar(o, &d)?; } std::fs::create_dir_all(&d)?; let mut a = Ajustes::en(d.clone()); a.nombre = nombre.into(); if copia.is_some() { a.modo = servidor::modo_de(&d); } a.guardar() })();
        if let Err(e) = r { self.aviso = format!("No se pudo crear: {e}"); }
        self.leer(); if let Some(i) = self.lista.iter().position(|a| a.dir == d) { self.elegir(i); }
    }
    /// Pasa lo escrito en los campos a los ajustes y los guarda.
    fn anotar(&mut self) -> Result<Ajustes, String> {
        let p: u16 = self.puerto.trim().parse().ok().filter(|p| *p >= 1024).ok_or("El puerto tiene que ser un número entre 1024 y 65535")?;
        let a = self.lista.get_mut(self.sel).ok_or("Crea un servidor primero")?;
        a.puerto = p; a.max = self.max as usize; a.radio = self.radio as i32; a.nombre = if a.nombre.trim().is_empty() { "Mi servidor".into() } else { a.nombre.trim().replace('\n', " ") };
        a.admins = self.admin.split([',', ' ']).map(|s| s.trim().to_lowercase()).filter(|s| nombre_valido(s)).collect();
        a.guardar().map_err(|e| format!("No se pudo guardar: {e}"))?;
        Ok(a.clone())
    }
}
impl Juego for App {
    fn cuadro(&mut self, m: &mut Motor) {
        self.reloj -= m.dt;
        if self.reloj < 0.0 { self.reloj = 0.25; if let Some(g) = &self.mango { self.estado = g.mirar(); if !g.andando() { self.mango = None; self.aviso = "El servidor se detuvo".into(); } } }
        let t = m.pintor.tamano();
        let anda = self.mango.is_some();
        m.limpiar(Color::hex(0x16261f));
        m.pintor.degradado(rect(0.0, 0.0, t.x, t.y), Color::hex(0x24403a), Color::hex(0x14241e));
        // izquierda: servidores
        m.ui().panel(rect(6.0, 6.0, 262.0, t.y - 12.0)); m.ui().panel(rect(276.0, 6.0, 376.0, t.y - 12.0));
        m.pintor.texto_peso("Nalcaria", v2(28.0, 26.0), 20.0, 1.0, CREMA, Alinear::Izquierda); m.pintor.texto(concat!("Servidor ", env!("CARGO_PKG_VERSION")), v2(30.0, 56.0), 9.0, CREMA.alfa(0.6), Alinear::Izquierda);
        let mut elige = None;
        for (i, a) in self.lista.iter().enumerate().take(((t.y - 260.0) / 52.0) as usize) {
            let r = rect(20.0, 90.0 + i as f32 * 52.0, 230.0, 46.0);
            let mut u = m.ui(); let (_, c) = u.ficha(&format!("s{i}"), r, i == self.sel);
            u.p.circulo(v2(r.x + 17.0, r.y + 23.0), 4.5, if anda && i == self.sel { Color::hex(0x5fd08a) } else { Color::hex(0x5a666c) });
            u.titulo(&a.nombre, v2(r.x + 32.0, r.y + 16.0), 10.4, Alinear::Izquierda);
            if c && !anda { elige = Some(i); }
        }
        if let Some(i) = elige { let _ = self.anotar(); self.elegir(i); }
        if !anda {
            if m.ui().boton("Nuevo servidor", rect(20.0, t.y - 148.0, 230.0, 42.0), Estilo::Normal) { let _ = self.anotar(); self.crear("Servidor nuevo", None); }
            if m.ui().boton("Usar un mundo mío", rect(20.0, t.y - 98.0, 230.0, 38.0), Estilo::Normal) { let _ = self.anotar(); self.propios = Some(servidor::mundos_propios()); }
            if let Some(a) = self.lista.get(self.sel) { let d = a.dir.clone(); if m.ui().boton(if self.borrar { "¿Seguro? Se borra el mundo" } else { "Borrar este" }, rect(20.0, t.y - 52.0, 230.0, 34.0), if self.borrar { Estilo::Peligro } else { Estilo::Fantasma }) { if self.borrar { if let Err(e) = std::fs::remove_dir_all(&d) { self.aviso = format!("No se pudo borrar: {e}"); } self.borrar = false; self.sel = 0; self.leer(); } else { self.borrar = true; } } }
        }
        // centro: ajustes
        let (x, w) = (300.0, 330.0);
        if let Some(a) = self.lista.get_mut(self.sel) {
            let mut u = m.ui();
            if anda {
                u.titulo(&a.nombre, v2(x, 32.0), 16.0, Alinear::Izquierda);
                u.etiqueta(&format!("{} de {} jugando · {:.1} ms por vuelta · {} columnas", self.estado.gente.len(), a.max, self.estado.ms, self.estado.columnas), v2(x, 62.0), 9.0, Alinear::Izquierda);
                u.titulo("Dirección", v2(x, 98.0), 11.0, Alinear::Izquierda);
                let r = rect(x, 118.0, w, 44.0); u.hueco(r); u.p.texto_peso(&format!("{}:{}", self.ip, a.puerto), v2(r.x + r.w / 2.0, r.y + 16.0), 12.5, 0.7, COBRE, Alinear::Centro);
                let col = u.e.tema.apagado;
                u.p.parrafo("Quienes estén en tu misma red lo ven solo, en Multijugador. Para amigos de otras casas, abre el puerto en tu router (TCP) y dales tu dirección pública; si tu compañía no lo permite, sirve arrendar un servidor.", v2(x, 174.0), 8.8, w, col);
                u.titulo("Conectados", v2(x, 262.0), 11.0, Alinear::Izquierda);
                if self.estado.gente.is_empty() { u.etiqueta("Todavía no entra nadie", v2(x, 288.0), 9.0, Alinear::Izquierda); }
                let mut o = None;
                for (i, n) in self.estado.gente.iter().enumerate().take(((t.y - 400.0) / 34.0) as usize) { let y = 284.0 + i as f32 * 34.0; u.p.texto(n, v2(x + 4.0, y + 9.0), 10.0, CREMA, Alinear::Izquierda); if u.boton("Admin", rect(x + w - 146.0, y, 70.0, 28.0), Estilo::Fantasma) { o = Some(format!("admin {n}")); } if u.boton("Echar", rect(x + w - 70.0, y, 70.0, 28.0), Estilo::Fantasma) { o = Some(format!("echar {n}")); } }
                if let (Some(o), Some(g)) = (o, &self.mango) { let _ = g.ordenes.send(o); }
            } else {
                u.titulo("Ajustes", v2(x, 32.0), 16.0, Alinear::Izquierda);
                u.etiqueta("Nombre", v2(x, 66.0), 9.0, Alinear::Izquierda); u.campo("nombre", rect(x, 82.0, w, 38.0), &mut a.nombre, "Mi servidor", 32);
                u.etiqueta("Puerto", v2(x, 130.0), 9.0, Alinear::Izquierda); u.campo("puerto", rect(x, 146.0, 100.0, 38.0), &mut self.puerto, "25700", 5);
                u.etiqueta("Clave (opcional)", v2(x + 114.0, 130.0), 9.0, Alinear::Izquierda); u.campo("clave", rect(x + 114.0, 146.0, w - 114.0, 38.0), &mut a.clave, "Sin clave", 30);
                const M: [Modo; 3] = [Modo::Supervivencia, Modo::Exploracion, Modo::Libre]; let mut i = M.iter().position(|q| *q == a.modo).unwrap_or(0); if u.opcion("Modo", rect(x, 196.0, w, 40.0), &["Supervivencia", "Exploración", "Libre"], &mut i) { a.modo = M[i]; }
                u.interruptor("Los jugadores pueden pegarse", rect(x, 242.0, w, 28.0), &mut a.pvp);
                let v = Dificultad::TODAS; let mut i = v.iter().position(|q| *q == a.dif).unwrap_or(0); if u.opcion("Dificultad", rect(x, 274.0, w, 38.0), &v.iter().map(|d| d.nombre()).collect::<Vec<_>>(), &mut i) { a.dif = v[i]; }
                u.deslizador("Jugadores", rect(x, 322.0, w, 34.0), &mut self.max, 1.0, 60.0, 1.0, |v| format!("{v:.0}"));
                u.deslizador("Distancia que se ve", rect(x, 372.0, w, 34.0), &mut self.radio, 4.0, 14.0, 1.0, |v| format!("{:.0} bloques", v * 16.0));
                u.etiqueta("Administradores (nombres separados por coma)", v2(x, 416.0), 9.0, Alinear::Izquierda); u.campo("admins", rect(x, 430.0, w, 36.0), &mut self.admin, "mateo, …", 120);
            }
        }
        if m.ui().boton(if anda { "Guardar y apagar" } else { "Encender servidor" }, rect(x, t.y - 92.0, w, 54.0), if anda { Estilo::Peligro } else { Estilo::Principal }) {
            self.aviso.clear();
            if let Some(mut g) = self.mango.take() { g.parar(); self.estado = g.mirar(); self.aviso = "Apagado y guardado".into(); }
            else { match self.anotar().and_then(servidor::iniciar) { Ok(g) => { self.mango = Some(g); self.reloj = 0.0; } Err(e) => self.aviso = e } }
        }
        if !self.aviso.is_empty() { m.pintor.texto(&self.aviso, v2(x, t.y - 28.0), 9.0, COBRE, Alinear::Izquierda); }
        // derecha: registro y órdenes
        let r = rect(660.0, 6.0, t.x - 666.0, t.y - 12.0);
        m.ui().panel(r); m.ui().hueco(rect(r.x + 14.0, r.y + 38.0, r.w - 28.0, r.h - 96.0)); m.ui().titulo("Registro", v2(r.x + 20.0, r.y + 18.0), 11.0, Alinear::Izquierda);
        let z = rect(r.x + 16.0, r.y + 44.0, r.w - 32.0, r.h - 104.0);
        if z.contiene(m.mouse()) { self.corre = (self.corre + m.entrada.rueda * 3.0).clamp(0.0, self.estado.registro.len() as f32); }
        m.pintor.recortar(Some(z));
        let mut y = z.abajo() - 18.0;
        for l in self.estado.registro.iter().rev().skip(self.corre as usize) { if y < z.y - 20.0 { break; } m.pintor.texto(l, v2(z.x + 4.0, y), 9.0, if l.starts_with('<') { CREMA } else { CREMA.alfa(0.68) }, Alinear::Izquierda); y -= 19.0; }
        m.pintor.recortar(None);
        if anda { let ok = m.ui().campo("orden", rect(z.x, r.abajo() - 52.0, z.w, 38.0), &mut self.orden, "Orden: ayuda, lista, dia, echar NOMBRE, decir TEXTO…", 160); if ok && !self.orden.trim().is_empty() { if let Some(g) = &self.mango { let _ = g.ordenes.send(std::mem::take(&mut self.orden)); } m.interfaz.enfocar("orden"); } }
        else { m.ui().etiqueta("Enciéndelo para ver quién entra y dar órdenes", v2(r.x + r.w / 2.0, r.abajo() - 34.0), 9.0, Alinear::Centro); }
        // elegir un mundo propio: se copia, el original no se toca
        if let Some(v) = self.propios.clone() {
            m.pintor.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x0a1418).alfa(0.7));
            let c = rect(t.x / 2.0 - 220.0, 60.0, 440.0, t.y - 120.0);
            m.ui().panel(c); m.ui().titulo("¿Qué mundo quieres hostear?", v2(t.x / 2.0, c.y + 22.0), 13.0, Alinear::Centro); m.ui().etiqueta("Se hace una copia: el tuyo queda igual", v2(t.x / 2.0, c.y + 48.0), 9.0, Alinear::Centro);
            if v.is_empty() { m.ui().etiqueta("No hay mundos guardados en este equipo", v2(t.x / 2.0, c.y + 120.0), 10.0, Alinear::Centro); }
            for (i, (d, n)) in v.iter().enumerate().take(((c.h - 150.0) / 50.0) as usize) { if m.ui().boton(n, rect(c.x + 30.0, c.y + 76.0 + i as f32 * 50.0, 380.0, 42.0), Estilo::Normal) { self.propios = None; self.crear(n, Some(d)); } }
            if m.ui().boton("Cancelar", rect(c.x + 30.0, c.abajo() - 58.0, 380.0, 40.0), Estilo::Fantasma) || m.entrada.pulsada(Tecla::Escape) { self.propios = None; }
        }
    }
    fn cerrar(&mut self, _m: &mut Motor) { if let Some(mut g) = self.mango.take() { g.parar(); } else { let _ = self.anotar(); } }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(String::as_str) == Some("--consola") { servidor::consola(a.get(2).map_or_else(|| PathBuf::from("servidor"), PathBuf::from)); return; }
    puelche::ejecutar(Config { titulo: "Nalcaria Servidor".into(), ancho: 1120, alto: 640, sonido: false, ..Default::default() }, |m| { m.pintor.cambiar_letra(Some(piel::LETRA))?; Ok(Ventana { a: App::nueva(), pieles: Textura::arreglo(piel::L, &(0..piel::PIEZAS).map(piel::dibujar).collect::<Vec<_>>()) }) });
}
