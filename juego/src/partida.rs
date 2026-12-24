//! Una partida en curso: mundo, jugador, bolsa, hora y lo que pasa al romper y colocar.
use crate::{bloques::*, dibujo::*, genera::{Generador, MAR}, guardado::*, inventario::*, jugador::*, mundo::Mundo, sonidos::Sonidos, Opciones};
use puelche::prelude::*;
use std::path::PathBuf;

const DIA: f32 = 1200.0; // un día completo dura 20 minutos
const ALCANCE: f32 = 6.0;

pub struct Partida {
    pub mundo: Mundo, pub jug: Jugador, pub bolsa: Bolsa, pub hora: f32, pub libre: bool, pub nombre: String, pub semilla: u64, pub menu: bool, pub lista: bool,
    pub mira: Option<Impacto>, pub progreso: f32, picando: [i32; 3], espera: f32, chispas: Vec<Chispa>, azar: Azar, pub golpe: f32, pub reloj: f32, guardado: f32, sol_directo: bool, mar: f32, reloj_mar: f32, pub cambio_mano: f32, dir: Option<PathBuf>, pub fov: f32, reloj_golpe: f32,
}
impl Partida {
    pub fn nueva(dir: Option<PathBuf>, nombre: String, semilla: u64, libre: bool) -> Partida {
        let mundo = Mundo::nuevo(semilla, dir.clone(), 8);
        let jug = Jugador::nuevo(mundo.gen.inicio());
        Partida { mundo, jug, bolsa: if libre { Bolsa::libre() } else { Bolsa::vacia() }, hora: 0.36, libre, nombre, semilla, menu: false, lista: false, mira: None, progreso: 0.0, picando: [0; 3], espera: 0.0, chispas: vec![], azar: Azar::nuevo(semilla), golpe: 0.0, reloj: 0.0, guardado: 0.0, sol_directo: true, mar: 0.0, reloj_mar: 0.0, cambio_mano: 9.0, dir, fov: 75.0, reloj_golpe: 0.0 }
    }
    /// Paisaje vivo que se ve detrás del menú.
    pub fn de_menu() -> Partida {
        let mut p = Partida::nueva(None, String::new(), 2026, true);
        let g = Generador::nuevo(2026);
        // busca una costa con cerros cerca: es la vista más linda
        let mut mejor = (f32::MIN, (0, 0));
        for z in -14..14 { for x in -14..14 { let (x, z) = (x * 60, z * 60); let q = g.punto(x, z); if q.alto < MAR || q.alto > MAR + 16 { continue; }
            let (mut mar, mut alto, mut v) = (0.0f32, 0.0f32, std::collections::HashSet::new());
            for k in 0..16 { let a = k as f32 * 0.3927; for r in [35.0, 70.0, 105.0] { let e = g.punto(x + (a.cos() * r) as i32, z + (a.sin() * r) as i32); mar += (e.alto < MAR) as i32 as f32 / 48.0; alto = alto.max(e.alto as f32); v.insert(e.bioma as u8); } }
            let s = v.len() as f32 + (alto - 64.0) * 0.05 - (mar - 0.35).abs() * 6.0; if s > mejor.0 { mejor = (s, (x, z)); } } }
        let (x, z) = mejor.1;
        p.jug.caja.pies = v3(x as f32, g.punto(x, z).alto as f32 + 19.0, z as f32);
        p.menu = true; p.hora = 0.32;
        p
    }
    pub fn cargar(dir: PathBuf) -> Partida {
        let f = Ficha::leer(&dir.join("mundo.txt"));
        let mut p = Partida::nueva(Some(dir), f.texto("nombre").unwrap_or("Mundo").into(), f.num("semilla", 1), f.num("libre", true));
        let n = |k: &str, d: f32| { let v: f32 = f.num(k, d); if v.is_finite() { v } else { d } };
        let q = p.jug.caja.pies;
        p.jug.caja.pies = v3(n("x", q.x), n("y", q.y), n("z", q.z));
        p.jug.giro = n("giro", 0.0); p.jug.inc = n("inclinacion", 0.0); p.jug.vuela = f.num("vuela", false); p.hora = n("hora", 0.36).rem_euclid(1.0); p.reloj = n("jugado", 0.0);
        if let Some(t) = f.texto("bolsa") { p.bolsa = Bolsa::de_texto(t); p.bolsa.mano = f.num("mano", 0usize).min(8); }
        p
    }
    pub fn guardar(&mut self) {
        let Some(d) = self.dir.clone() else { return };
        // lo que esté en el cursor vuelve a la bolsa: no se pierde al cerrar con el inventario abierto
        if let Some((b, n)) = self.bolsa.cursor.take() { let r = self.bolsa.agregar(b, n); if r > 0 && !self.libre { self.bolsa.cursor = Some((b, r)); } }
        self.mundo.guardar();
        let mut f = Ficha::default();
        let j = &self.jug;
        f.poner("nombre", &self.nombre); f.poner("semilla", self.semilla); f.poner("libre", self.libre);
        for (k, v) in [("x", j.caja.pies.x), ("y", j.caja.pies.y), ("z", j.caja.pies.z), ("giro", j.giro), ("inclinacion", j.inc), ("hora", self.hora), ("jugado", self.reloj)] { f.poner(k, v); }
        f.poner("vuela", j.vuela); f.poner("bolsa", self.bolsa.a_texto()); f.poner("mano", self.bolsa.mano);
        if let Err(e) = f.guardar(&d.join("mundo.txt")) { eprintln!("No se pudo guardar la partida: {e}"); }
    }
    pub fn camara(&self, op: &Opciones) -> Camara {
        let mut c = Camara { ojo: self.jug.ojo(), giro: self.jug.giro, inclinacion: self.jug.inc, fov: self.fov.to_radians(), cerca: 0.07, lejos: 900.0 };
        if op.balanceo && !self.menu && !self.jug.vuela { let a = self.jug.paso * std::f32::consts::PI / 2.1; let v = v2(self.jug.v.x, self.jug.v.z).largo().min(5.0) / 5.0; c.ojo += c.derecha() * (a.sin() * 0.035 * v) + v3(0.0, -(a.cos().abs()) * 0.045 * v, 0.0); }
        c
    }
    fn chispear(&mut self, dib: &Dibujante, c: [i32; 3], b: Bloque, n: usize) {
        let d = def(b);
        let col = [dib.medios[d.lado as usize], dib.medios[d.arriba as usize]].map(|q| if d.tinte { Color::de_vec3(q.vec3().por(v3(0.55, 0.78, 0.4))) } else { q });
        for _ in 0..n {
            let z = &mut self.azar;
            let r = v3(z.f32(), z.f32(), z.f32());
            let k = z.entre(0.8, 1.15);
            let c0 = Color::de_vec3(col[z.entero(0, 2) as usize].vec3() * k);
            self.chispas.push(Chispa { p: v3(c[0] as f32, c[1] as f32, c[2] as f32) + r, v: (r - v3(0.5, 0.2, 0.5)) * 3.6 + v3(0.0, 1.4, 0.0), vida: z.entre(0.4, 0.9), tam: z.entre(0.03, 0.075), c: c0 });
        }
    }
    pub fn actualizar(&mut self, m: &mut Motor, dib: &Dibujante, son: &mut Sonidos, op: &Opciones, control: bool, activa: bool) {
        let dt = m.dt;
        self.mundo.actualizar(self.jug.caja.pies, dt, &dib.ind);
        if self.menu { self.lista = true; self.jug.giro += dt * 0.035; self.jug.inc = -0.13; self.fov = 65.0; return; }
        if !self.lista {
            if self.mundo.avance(self.jug.caja.pies, 3) < 1.0 { return; }
            self.lista = true;
            // si el lugar quedó tapado (o es un mundo nuevo), subir hasta encontrar espacio
            let sol = |x: i32, y: i32, z: i32| solido(self.mundo.leer(x, y, z));
            while self.jug.caja.choca(&sol) && self.jug.caja.pies.y < 190.0 { self.jug.caja.pies.y = self.jug.caja.pies.y.floor() + 1.0; }
            m.rendimiento.reiniciar();
        }
        self.mover_chispas(dt);
        let cam = self.camara(op);
        m.audio.oyente(cam.ojo, cam.derecha());
        if !activa { son.callar(&m.audio); return; }
        self.reloj += dt;
        self.hora = (self.hora + dt / DIA).fract();
        self.guardado += dt;
        if self.guardado > 60.0 { self.guardado = 0.0; self.guardar(); }
        let e = &m.entrada;
        let mut o = Orden::default();
        if control {
            let s = 0.0022 * op.sens;
            self.jug.giro = (self.jug.giro + e.mov.x * s).rem_euclid(std::f32::consts::TAU);
            self.jug.inc = (self.jug.inc - e.mov.y * s).clamp(-1.55, 1.55);
            o = Orden { lado: e.eje(Tecla::A, Tecla::D), frente: e.eje(Tecla::S, Tecla::W), salto: e.baja(Tecla::Espacio), salto_nuevo: e.pulsada(Tecla::Espacio), abajo: e.baja(Tecla::Mayus), correr: e.baja(Tecla::Control) || e.baja(Tecla::R), volar: e.pulsada(Tecla::F) };
            let antes = self.bolsa.mano;
            if e.rueda != 0.0 { self.bolsa.mano = (self.bolsa.mano as i32 - e.rueda.signum() as i32).rem_euclid(9) as usize; }
            for i in 0..9 { if e.pulsada(Tecla::TODAS[Tecla::N1 as usize + i]) { self.bolsa.mano = i; } }
            if self.bolsa.mano != antes { self.cambio_mano = 0.0; m.audio.tocar(&son.encima, Bus::Interfaz, 0.8, 1.0); }
        }
        let s = self.jug.mover(&self.mundo, o, dt);
        let p = self.jug.caja.pies;
        let bajo = self.mundo.leer(p.x.floor() as i32, (p.y - 0.1).floor() as i32, p.z.floor() as i32);
        if (s.paso || s.aterriza > 0.0) && bajo != AIRE { son.tocar(&m.audio, def(bajo).mat, p, if s.aterriza > 0.0 { (s.aterriza * 0.05).min(0.8) } else if self.jug.agachado { 0.1 } else { 0.26 }); }
        if s.entra_agua { m.audio.tocar(&son.chapuzon, Bus::Efectos, 0.6, 1.0); self.chispear(dib, [p.x as i32, MAR + 1, p.z as i32], AGUA, 26); }
        let meta = op.fov * if self.jug.corre && v2(self.jug.v.x, self.jug.v.z).largo() > 5.0 { 1.09 } else { 1.0 } * if self.jug.ojos_en_agua { 0.94 } else { 1.0 };
        self.fov += (meta - self.fov) * (1.0 - (-9.0 * dt).exp());
        self.golpe = (self.golpe - dt * 4.5).max(0.0);
        self.cambio_mano += dt;
        self.apuntar(m, dib, son, control, dt);
        self.escuchar(m, son, dt);
    }
    fn escuchar(&mut self, m: &Motor, son: &mut Sonidos, dt: f32) {
        self.reloj_mar -= dt;
        let p = self.jug.ojo();
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if self.reloj_mar < 0.0 {
            self.reloj_mar = 0.4;
            // hay cielo si alguna de varias columnas cercanas está despejada
            self.sol_directo = [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)].iter().filter(|d| (y..y + 40).all(|k| { let b = self.mundo.leer(x + d.0, k, z + d.1); !opaco(b) })).count() >= 1 || y > 100;
            let n = (0..24).filter(|k| { let a = *k as f32 * 0.7854; let r = [8.0, 18.0, 30.0][k / 8]; self.mundo.leer(x + (a.cos() * r) as i32, MAR, z + (a.sin() * r) as i32) == AGUA }).count();
            self.mar = n as f32 / 24.0 * suave(40.0, 5.0, (p.y - MAR as f32).abs());
        }
        son.ambiente(&m.audio, p, self.sol_directo, self.jug.ojos_en_agua, self.mar.sqrt(), hora(self.hora).dia, self.mundo.bioma(x, z), dt);
    }
    fn mover_chispas(&mut self, dt: f32) {
        for c in &mut self.chispas {
            c.v.y -= 14.0 * dt; c.vida -= dt;
            let q = c.p + c.v * dt;
            if solido(self.mundo.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32)) { c.v = c.v * -0.15; } else { c.p = q; }
            c.tam *= 1.0 - dt * 0.7;
        }
        self.chispas.retain(|c| c.vida > 0.0);
    }
    fn apuntar(&mut self, m: &mut Motor, dib: &Dibujante, son: &mut Sonidos, control: bool, dt: f32) {
        self.mira = rayo(self.jug.ojo(), self.jug.dir(), ALCANCE, |x, y, z| tocable(self.mundo.leer(x, y, z)));
        self.espera -= dt;
        let e = &m.entrada;
        let Some(i) = self.mira.filter(|_| control) else { self.progreso = 0.0; return };
        let [x, y, z] = i.celda;
        let b = self.mundo.leer(x, y, z);
        let centro = v3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        if e.boton_pulsado(Boton::Medio) { if self.libre { self.bolsa.traer(b, MAX); self.cambio_mano = 0.0; } else if let Some(k) = self.bolsa.p[..9].iter().position(|p| p.is_some_and(|q| q.0 == b)) { self.bolsa.mano = k; self.cambio_mano = 0.0; } }
        if (e.boton(Boton::Izquierdo) || e.boton_pulsado(Boton::Izquierdo)) && def(b).dureza >= 0.0 {
            if self.picando != i.celda { self.picando = i.celda; self.progreso = 0.0; self.reloj_golpe = 0.0; }
            let nuevo = e.boton_pulsado(Boton::Izquierdo);
            let rompe = if self.libre { nuevo || self.espera <= 0.0 } else {
                self.progreso += dt / (def(b).dureza * if self.jug.ojos_en_agua { 2.0 } else { 1.0 }).max(0.04);
                self.reloj_golpe -= dt;
                if self.reloj_golpe <= 0.0 { self.reloj_golpe = 0.24; self.golpe = 1.0; son.tocar(&m.audio, def(b).mat, centro, 0.3); self.chispear(dib, i.celda, b, 2); }
                self.progreso >= 1.0
            };
            if rompe {
                // si toca el mar, el espacio se llena de agua en vez de quedar un hueco seco
                let agua = y <= MAR && [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]].iter().any(|d| matches!(self.mundo.leer(x + d[0], y + d[1], z + d[2]), AGUA | HUIRO));
                self.mundo.poner(&[(i.celda, if agua { AGUA } else { AIRE })]);
                self.chispear(dib, i.celda, b, 22);
                son.tocar(&m.audio, def(b).mat, centro, 0.85);
                if !self.libre && self.bolsa.agregar(b, 1) == 0 { m.audio.tocar(&son.tomar, Bus::Efectos, 0.25, 1.0); }
                self.progreso = 0.0; self.golpe = 1.0; self.espera = if nuevo { 0.32 } else { 0.14 };
            }
        } else { self.progreso = 0.0; }
        if e.boton_pulsado(Boton::Derecho) || (e.boton(Boton::Derecho) && self.espera <= 0.0) {
            let Some(q) = self.bolsa.actual() else { return };
            let c = if reemplazable(b) { i.celda } else { [x + i.cara[0], y + i.cara[1], z + i.cara[2]] };
            let ahi = self.mundo.leer(c[0], c[1], c[2]);
            let planta = def(q).forma == Figura::Planta;
            let apoyo = !planta || opaco(self.mundo.leer(c[0], c[1] - 1, c[2])) || (q == HUIRO && self.mundo.leer(c[0], c[1] - 1, c[2]) == HUIRO);
            if !reemplazable(ahi) || q == ahi || !apoyo || (solido(q) && self.jug.caja.toca_celda(c)) || !(1..crate::genera::ALTO as i32 - 1).contains(&c[1]) { return; }
            self.mundo.poner(&[(c, q)]);
            son.tocar(&m.audio, def(q).mat, v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), 0.7);
            if !self.libre { self.bolsa.gastar(); }
            self.golpe = 1.0; self.espera = if e.boton_pulsado(Boton::Derecho) { 0.32 } else { 0.16 };
        }
    }
    pub fn dibujar(&mut self, m: &mut Motor, dib: &mut Dibujante, op: &Opciones, cal: Calidad) {
        let cam = self.camara(op);
        dib.cuadro(m.tamano(), &self.mundo, &cam, &hora(self.hora), cal, m.tiempo as f32, self.jug.ojos_en_agua && !self.menu, self.sol_directo, &self.chispas);
        if self.menu { return; }
        // Contorno del bloque apuntado: solo las aristas de las caras que miran a la cámara
        if let Some(i) = self.mira {
            let t = m.tamano();
            let vp = cam.matriz_local(t.0 as f32 / t.1 as f32);
            let s = m.pintor.tamano();
            let o = v3(i.celda[0] as f32, i.celda[1] as f32, i.celda[2] as f32) - cam.ojo;
            let b = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]);
            let e = if def(b).forma == Figura::Planta { 0.15 } else { -0.003 };
            let pr = |p: Vec3| { let k = &vp.0; let w = k[3] * p.x + k[7] * p.y + k[11] * p.z + k[15]; let q = vp.punto(p); (w > 0.05).then(|| v2((q.x / w * 0.5 + 0.5) * s.x, (0.5 - q.y / w * 0.5) * s.y)) };
            let esq = |k: usize| o + v3(if k & 1 > 0 { 1.0 - e } else { e }, if k & 2 > 0 { 1.0 - e } else { e }, if k & 4 > 0 { 1.0 - e } else { e });
            let ve = |eje: usize, lado: usize| { let v = [o.x, o.y, o.z][eje]; if lado == 1 { v + 1.0 < 0.0 } else { v > 0.0 } };
            for eje in 0..3 { for a in 0..4usize {
                let (u, w) = ((eje + 1) % 3, (eje + 2) % 3);
                let k = (a & 1) << u | (a >> 1) << w;
                if !(ve(u, a & 1) || ve(w, a >> 1)) { continue; }
                if let (Some(p), Some(q)) = (pr(esq(k)), pr(esq(k | 1 << eje))) { m.pintor.linea(p, q, 1.8, Color::rgba(255, 244, 224, 170)); }
            } }
        }
    }
}
