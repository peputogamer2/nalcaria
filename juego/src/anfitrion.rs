//! Hostear mundos desde el launcher: elegir uno, encenderlo, invitar y ver quién entra.
use crate::{invitar::Casas, piel, protocolo::nombre_valido, servidor::{self, Ajustes, Dificultad, Estado, Mango, Modo}};
use puelche::{prelude::*, ui::Rodillo};
use std::path::{Path, PathBuf};

const GRIS: Color = Color::hex(0xc4d2c6);
fn raiz() -> PathBuf { puelche::plataforma::carpeta_datos("Nalcaria").join("servidores") }
fn copiar(a: &Path, b: &Path) -> std::io::Result<()> { std::fs::create_dir_all(b)?; for e in std::fs::read_dir(a)?.flatten() { let (p, q) = (e.path(), b.join(e.file_name())); if p.is_dir() { copiar(&p, &q)?; } else { std::fs::copy(&p, &q)?; } } Ok(()) }
fn carpeta(nombre: &str) -> PathBuf { let base: String = nombre.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect(); let (mut d, mut n) = (raiz().join(&base), 2); while d.exists() { d = raiz().join(format!("{base}-{n}")); n += 1; } d }

pub struct Anfitrion { lista: Vec<Ajustes>, sel: usize, puerto: String, max: f32, radio: f32, admin: String, mango: Option<Mango>, casas: Option<Casas>, estado: Estado, reloj: f32, orden: String, aviso: String, propios: Option<Vec<(PathBuf, String)>>, borrar: bool, mas: bool, corre: f32, rod: Rodillo, rod2: Rodillo }
impl Default for Anfitrion { fn default() -> Self { Self::nuevo() } }
impl Anfitrion {
    pub fn nuevo() -> Anfitrion { let mut a = Anfitrion { lista: vec![], sel: 0, puerto: String::new(), max: 12.0, radio: 8.0, admin: String::new(), mango: None, casas: None, estado: Estado::default(), reloj: 0.0, orden: String::new(), aviso: String::new(), propios: None, borrar: false, mas: false, corre: 0.0, rod: Default::default(), rod2: Default::default() }; a.leer(); if a.lista.is_empty() { a.crear("Mi servidor", None); } a }
    pub fn encendido(&self) -> bool { self.mango.is_some() }
    pub fn gente(&self) -> usize { self.estado.gente.len() }
    fn leer(&mut self) { let mut v: Vec<PathBuf> = std::fs::read_dir(raiz()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("servidor.txt").is_file()).collect(); v.sort(); self.lista = v.into_iter().map(Ajustes::leer).collect(); self.sel = self.sel.min(self.lista.len().saturating_sub(1)); self.elegir(self.sel); }
    fn elegir(&mut self, i: usize) { self.sel = i; self.borrar = false; self.aviso.clear(); if let Some(a) = self.lista.get(i) { self.puerto = a.puerto.to_string(); self.max = a.max as f32; self.radio = a.radio as f32; self.admin = a.admins.join(", "); } }
    fn crear(&mut self, nombre: &str, copia: Option<&Path>) {
        let d = carpeta(nombre);
        let r = (|| -> std::io::Result<()> { if let Some(o) = copia { copiar(o, &d)?; } std::fs::create_dir_all(&d)?; let mut a = Ajustes::en(d.clone()); a.nombre = nombre.into(); if copia.is_some() { a.modo = servidor::modo_de(&d); } a.guardar() })();
        self.leer(); if let Some(i) = self.lista.iter().position(|a| a.dir == d) { self.elegir(i); } if let Err(e) = r { self.aviso = format!("No se pudo crear: {e}"); }
    }
    /// Pasa lo escrito en los campos a los ajustes y los guarda.
    fn anotar(&mut self) -> Result<Ajustes, String> {
        let p: u16 = self.puerto.trim().parse().ok().filter(|p| *p >= 1024).ok_or("El puerto tiene que ser un número entre 1024 y 65535")?; let a = self.lista.get_mut(self.sel).ok_or("Crea un servidor primero")?;
        a.puerto = p; a.max = self.max as usize; a.radio = self.radio as i32; a.nombre = if a.nombre.trim().is_empty() { "Mi servidor".into() } else { a.nombre.trim().replace('\n', " ") };
        a.admins = self.admin.split([',', ' ']).map(|s| s.trim().to_lowercase()).filter(|s| nombre_valido(s)).collect(); a.guardar().map_err(|e| format!("No se pudo guardar: {e}"))?; Ok(a.clone())
    }
    pub fn apagar(&mut self) { self.casas = None; if let Some(mut g) = self.mango.take() { g.parar(); self.estado = g.mirar(); self.aviso = "Apagado y guardado".into(); } else { let _ = self.anotar(); } }
    /// Lo que corre aunque no se esté mirando esta pantalla.
    pub fn andar(&mut self, dt: f32) {
        if let Some(c) = &mut self.casas { c.andar(dt); } self.reloj -= dt; if self.reloj > 0.0 { return; } self.reloj = 0.25;
        if let Some(g) = &self.mango { self.estado = g.mirar(); if !g.andando() { self.mango = None; self.casas = None; self.aviso = if self.estado.error.is_empty() { "El servidor se detuvo".into() } else { self.estado.error.clone() }; } }
    }
    /// Dibuja la pantalla en `z`. Devuelve `true` si se quiere volver.
    pub fn cuadro(&mut self, m: &mut Motor, z: Rect) -> bool {
        let anda = self.encendido(); let bl = rect(z.x, z.y, 280.0, z.h); let ce = rect(bl.derecha() + 14.0, z.y, z.w - bl.w - 14.0, z.h); m.ui().panel(bl); m.ui().panel(ce);
        // ---- izquierda: tus servidores
        let (x, w) = (bl.x + 20.0, bl.w - 40.0); let vuelve = m.ui().boton("Volver", rect(x, bl.y + 20.0, 100.0, 44.0), Estilo::Normal); m.ui().titulo("Servidores", v2(x + 114.0, bl.y + 35.0), 13.5, Alinear::Izquierda);
        let l = rect(x, bl.y + 80.0, w, bl.h - 80.0 - if anda { 20.0 } else { 178.0 }); m.ui().hueco(l); let l = l.crecer(-6.0); let n = self.lista.len(); let y = m.rodar(&mut self.rod, l, 50.0, n as f32 * 56.0 - 6.0); let mut elige = None; m.pintor.recortar(Some(l)); m.interfaz.corte = Some(l);
        for i in 0..n { let r = rect(l.x, l.y + i as f32 * 56.0 - y, l.w - 10.0, 50.0); if !r.toca(&l) { continue; } let on = anda && i == self.sel; let mut u = m.ui(); let (_, c) = u.ficha(&format!("servidor{i}"), r, i == self.sel); u.p.circulo(v2(r.x + 17.0, r.y + 25.0), 5.0, Color::hex(if on { 0x7fd48a } else { 0x8a978e })); let s = crate::pantallas::cabe(u.p, &self.lista[i].nombre, 11.0, r.w - 44.0); u.titulo(&s, v2(r.x + 32.0, r.y + 19.0), 11.0, Alinear::Izquierda); if c && !anda { elige = Some(i); } }
        m.interfaz.corte = None; m.pintor.recortar(None); if let Some(i) = elige { let _ = self.anotar(); self.elegir(i); }
        if !anda {
            let y = bl.abajo() - 166.0; if m.ui().boton("Usar un mundo mío", rect(x, y, w, 46.0), Estilo::Normal) { let _ = self.anotar(); self.propios = Some(servidor::mundos_propios()); }
            if m.ui().boton("Crear uno nuevo", rect(x, y + 52.0, w, 46.0), Estilo::Normal) { let _ = self.anotar(); self.crear("Servidor nuevo", None); }
            if let Some(a) = self.lista.get(self.sel) { let d = a.dir.clone(); if m.ui().boton(if self.borrar { "¿Borrar su mundo para siempre?" } else { "Borrar" }, rect(x, y + 104.0, w, 42.0), if self.borrar { Estilo::Peligro } else { Estilo::Fantasma }) { if self.borrar { let r = std::fs::remove_dir_all(&d); self.sel = 0; self.leer(); if let Err(e) = r { self.aviso = format!("No se pudo borrar: {e}"); } } else { self.borrar = true; } } }
        }
        // ---- derecha
        let c = rect(ce.x + 28.0, ce.y + 24.0, ce.w - 56.0, ce.h - 48.0); let pie = c.abajo() - 56.0;
        if anda { self.andando(m, rect(c.x, c.y, c.w, c.h - 74.0)); } else { self.ajustes(m, rect(c.x, c.y, c.w, c.h - 74.0)); }
        let aviso = self.aviso.clone(); let ab = if aviso.is_empty() { c.w } else { c.w * 0.5 }; if !aviso.is_empty() { m.pintor.parrafo(&aviso, v2(c.x + ab + 18.0, pie + 14.0), 10.0, c.w - ab - 18.0, piel::AMARILLO); }
        if !self.lista.is_empty() && m.ui().boton(if anda { "Guardar y apagar" } else { "Encender" }, rect(c.x, pie, ab, 56.0), if anda { Estilo::Peligro } else { Estilo::Principal }) && self.propios.is_none() {
            m.interfaz.soltar_foco(); if anda { self.apagar(); } else { self.aviso.clear(); match self.anotar().and_then(|a| servidor::iniciar(a.clone()).map(|g| (a, g))) { Ok((a, g)) => { let mut c = Casas::nueva(g.puerto, &a.direccion); if a.otras && a.direccion.trim().is_empty() { c.abrir(); } self.casas = Some(c); self.mango = Some(g); self.reloj = 0.0; self.corre = 0.0; } Err(e) => self.aviso = e } }
        }
        self.elegir_mundo(m); vuelve && self.propios.is_none()
    }
    fn ajustes(&mut self, m: &mut Motor, z: Rect) {
        let mas = self.mas; let Some(a) = self.lista.get_mut(self.sel) else { return }; let w = (z.w - 28.0) / 2.0; let (x, x2) = (z.x, z.x + w + 28.0); let mut u = m.ui();
        let eti = |u: &mut puelche::ui::Ui, s: &str, x: f32, y: f32| u.etiqueta(s, v2(x, y), 9.4, Alinear::Izquierda);
        eti(&mut u, "Nombre", x, z.y); u.campo("nombre-srv", rect(x, z.y + 16.0, w, 46.0), &mut a.nombre, "Mi servidor", 32); eti(&mut u, "Clave para entrar (opcional)", x2, z.y); u.campo("clave-srv", rect(x2, z.y + 16.0, w, 46.0), &mut a.clave, "Sin clave", 30);
        const M: [Modo; 3] = [Modo::Supervivencia, Modo::Exploracion, Modo::Libre]; let mut i = M.iter().position(|q| *q == a.modo).unwrap_or(0); eti(&mut u, "Cómo se juega", x, z.y + 78.0); if u.opcion("Modo srv", rect(x, z.y + 94.0, w, 46.0), &["Supervivencia", "Exploración", "Libre"], &mut i) { a.modo = M[i]; }
        let v = Dificultad::TODAS; let mut i = v.iter().position(|q| *q == a.dif).unwrap_or(0); eti(&mut u, "Dificultad", x2, z.y + 78.0); if u.opcion("Dificultad srv", rect(x2, z.y + 94.0, w, 46.0), &v.iter().map(|d| d.nombre()).collect::<Vec<_>>(), &mut i) { a.dif = v[i]; }
        u.interruptor("Jugar con otras casas", rect(x, z.y + 156.0, w, 44.0), &mut a.otras); u.p.parrafo("Al encender le pide permiso a tu router y te da un código para mandarle a tus amigos.", v2(x, z.y + 204.0), 9.2, w, GRIS);
        u.interruptor("Los jugadores se pueden pegar", rect(x2, z.y + 156.0, w, 44.0), &mut a.pvp); u.interruptor("Más ajustes", rect(x2, z.y + 202.0, w, 44.0), &mut self.mas);
        if !mas { return; } let y = z.y + 262.0;
        eti(&mut u, "Dirección propia (dominio, túnel o VPN)", x, y); u.campo("propia", rect(x, y + 16.0, w, 46.0), &mut a.direccion, "mi-servidor.cl", 80); eti(&mut u, "Administradores, separados por coma", x2, y); u.campo("admins", rect(x2, y + 16.0, w, 46.0), &mut self.admin, "mateo, …", 120);
        u.deslizador("Jugadores", rect(x, y + 80.0, w, 40.0), &mut self.max, 1.0, 60.0, 1.0, |v| format!("{v:.0}")); u.deslizador("Distancia que se ve", rect(x2, y + 80.0, w, 40.0), &mut self.radio, 4.0, 14.0, 1.0, |v| format!("{:.0} bloques", v * 16.0));
        eti(&mut u, "Puerto", x, y + 140.0); u.campo("puerto", rect(x, y + 156.0, 130.0, 46.0), &mut self.puerto, "25700", 5); u.interruptor("Comandos para administradores", rect(x2, y + 156.0, w, 44.0), &mut a.comandos);
    }
    fn andando(&mut self, m: &mut Motor, z: Rect) {
        let Some(a) = self.lista.get(self.sel) else { return }; let w = (z.w * 0.5 - 14.0).floor(); let n = crate::pantallas::cabe(&m.pintor, &a.nombre, 16.0, w); m.ui().titulo(&n, v2(z.x, z.y + 2.0), 16.0, Alinear::Izquierda);
        m.ui().etiqueta(&format!("Encendido · {} de {} jugando · {:.1} ms", self.estado.gente.len(), a.max, self.estado.ms), v2(z.x, z.y + 30.0), 9.4, Alinear::Izquierda); if let Some(c) = &mut self.casas { c.panel(m, z.x, z.y + 62.0, w); }
        let x = z.x + w + 28.0; let w = z.w - w - 28.0; m.ui().titulo("Jugando ahora", v2(x, z.y + 6.0), 12.0, Alinear::Izquierda); let g = rect(x, z.y + 28.0, w, 142.0); m.ui().hueco(g); let g = g.crecer(-6.0); let gente = self.estado.gente.clone(); let mut o = None;
        if gente.is_empty() { m.ui().etiqueta("Todavía no entra nadie", g.centro() - v2(0.0, 5.0), 10.0, Alinear::Centro); }
        let mut rod = self.rod2; crate::pantallas::renglones(m, &mut rod, g, 40.0, gente.len(), |m, i, r| { let n = &gente[i]; let mut u = m.ui(); u.p.texto(n, v2(r.x + 8.0, r.y + 15.0), 11.0, piel::TIZA, Alinear::Izquierda); if u.boton(&format!("Admin{}", " ".repeat(i)), rect(r.derecha() - 172.0, r.y, 84.0, 40.0), Estilo::Fantasma) { o = Some(format!("admin {n}")); } if u.boton(&format!("Echar{}", " ".repeat(i)), rect(r.derecha() - 84.0, r.y, 84.0, 40.0), Estilo::Fantasma) { o = Some(format!("echar {n}")); } }); self.rod2 = rod;
        let q = rect(x, z.y + 206.0, w, z.h - 206.0 - 54.0); m.ui().titulo("Lo que va pasando", v2(x, z.y + 184.0), 12.0, Alinear::Izquierda); m.ui().hueco(q); let q = q.crecer(-8.0); if q.contiene(m.mouse()) { self.corre = (self.corre + m.entrada.rueda * 3.0).clamp(0.0, self.estado.registro.len() as f32); }
        m.pintor.recortar(Some(q)); let mut y = q.abajo() - 16.0; for l in self.estado.registro.iter().rev().skip(self.corre as usize) { if y < q.y - 20.0 { break; } m.pintor.texto(l, v2(q.x + 4.0, y), 9.4, if l.starts_with('<') { piel::TIZA } else { GRIS }, Alinear::Izquierda); y -= 19.0; } m.pintor.recortar(None);
        let ok = m.ui().campo("orden", rect(x, z.abajo() - 46.0, w, 46.0), &mut self.orden, "Escribe un comando: ayuda, dia, dar…", 160); if ok && !self.orden.trim().is_empty() { o = Some(std::mem::take(&mut self.orden)); m.interfaz.enfocar("orden"); } if let (Some(o), Some(g)) = (o, &self.mango) { let _ = g.ordenes.send(o); }
    }
    /// Elegir un mundo propio: se copia, el original no se toca.
    fn elegir_mundo(&mut self, m: &mut Motor) {
        let Some(v) = self.propios.clone() else { return }; let t = m.pintor.tamano(); m.pintor.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x0a1418).alfa(0.8)); let c = rect(t.x / 2.0 - 230.0, 60.0, 460.0, t.y - 120.0); m.ui().panel(c);
        m.ui().titulo("¿Qué mundo quieres compartir?", v2(t.x / 2.0, c.y + 28.0), 13.0, Alinear::Centro); m.ui().etiqueta("Se hace una copia: el tuyo queda igual", v2(t.x / 2.0, c.y + 54.0), 9.4, Alinear::Centro); if v.is_empty() { m.ui().etiqueta("No hay mundos guardados en este equipo", v2(t.x / 2.0, c.y + 130.0), 10.0, Alinear::Centro); }
        for (i, (d, n)) in v.iter().enumerate().take(((c.h - 160.0) / 52.0) as usize) { if m.ui().boton(n, rect(c.x + 30.0, c.y + 80.0 + i as f32 * 52.0, 400.0, 46.0), Estilo::Normal) { self.propios = None; self.crear(n, Some(d)); return; } }
        if m.ui().boton("Cancelar", rect(c.x + 30.0, c.abajo() - 70.0, 400.0, 46.0), Estilo::Fantasma) || m.entrada.pulsada(Tecla::Escape) { self.propios = None; }
    }
}
