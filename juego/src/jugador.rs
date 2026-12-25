//! Movimiento en primera persona: caminar, correr, saltar, nadar, agacharse y volar.
use crate::{bloques::*, mundo::Mundo};
use puelche::prelude::*;

pub const ALTO: f32 = 1.75;
#[derive(Clone)]
pub struct Jugador { pub caja: Caja, pub v: Vec3, pub giro: f32, pub inc: f32, pub vuela: bool, pub suelo: bool, pub en_agua: bool, pub ojos_en_agua: bool, pub agachado: bool, pub corre: bool, ojo: f32, pub paso: f32, ultimo_salto: f32, pub velocidad_vuelo: f32, pub auto_salto: bool }
/// Teclas ya traducidas a intenciones; separarlo del teclado permite probarlo.
#[derive(Default, Clone, Copy)]
pub struct Orden { pub lado: f32, pub frente: f32, pub salto: bool, pub salto_nuevo: bool, pub abajo: bool, pub correr: bool, pub volar: bool }
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Suceso { pub paso: bool, pub aterriza: f32, pub entra_agua: bool }

impl Jugador {
    pub fn nuevo(p: Vec3) -> Jugador { Jugador { caja: Caja { pies: p, ancho: 0.6, alto: ALTO }, v: Vec3::CERO, giro: 0.0, inc: 0.0, vuela: false, suelo: false, en_agua: false, ojos_en_agua: false, agachado: false, corre: false, ojo: 1.6, paso: 0.0, ultimo_salto: 9.0, velocidad_vuelo: 11.0, auto_salto: false } }
    pub fn ojo(&self) -> Vec3 { self.caja.pies + v3(0.0, self.ojo, 0.0) }
    pub fn dir(&self) -> Vec3 { Vec3::desde_angulos(self.giro, self.inc) }
    pub fn mover(&mut self, m: &Mundo, o: Orden, dt: f32) -> Suceso {
        let mut s = Suceso::default();
        let p = self.caja.pies;
        if !m.cargada(p.x.floor() as i32, p.z.floor() as i32) { return s; }
        let leer = |q: Vec3| m.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
        let antes_agua = self.en_agua;
        self.en_agua = leer(p + v3(0.0, 0.55, 0.0)) == AGUA || leer(p + v3(0.0, 0.55, 0.0)) == HUIRO;
        self.ojos_en_agua = matches!(leer(self.ojo() + v3(0.0, 0.16, 0.0)), AGUA | HUIRO);
        s.entra_agua = self.en_agua && !antes_agua && self.v.y < -3.0;
        self.ultimo_salto += dt;
        if o.salto_nuevo { if self.ultimo_salto < 0.3 { self.vuela = !self.vuela; self.v.y = 0.0; self.ultimo_salto = 9.0; } else { self.ultimo_salto = 0.0; } }
        if o.volar { self.vuela = !self.vuela; self.v.y = 0.0; }
        self.agachado = o.abajo && !self.vuela && !self.en_agua;
        self.corre = o.correr && o.frente > 0.0 && !self.agachado;
        let frente = v3(self.giro.sin(), 0.0, -self.giro.cos());
        let lado = v3(self.giro.cos(), 0.0, self.giro.sin());
        let mut d = frente * o.frente + lado * o.lado;
        if d.largo() > 1.0 { d = d.unitario(); }
        let vel = if self.vuela { self.velocidad_vuelo * if self.corre { 2.6 } else { 1.0 } } else if self.en_agua { if self.corre { 4.2 } else { 2.9 } } else if self.agachado { 1.7 } else if self.corre { 6.6 } else { 4.4 };
        // en el aire se controla menos que en el suelo
        let agarre = if self.vuela { 7.0 } else if self.en_agua { 5.0 } else if self.suelo { 13.0 } else { 3.5 };
        let k = 1.0 - (-agarre * dt).exp();
        self.v.x += (d.x * vel - self.v.x) * k;
        self.v.z += (d.z * vel - self.v.z) * k;
        if self.vuela {
            let y = (o.salto as i32 - o.abajo as i32) as f32 * self.velocidad_vuelo * 0.8 * if self.corre { 1.8 } else { 1.0 };
            self.v.y += (y - self.v.y) * k;
        } else if self.en_agua {
            let y = if o.salto { 3.6 } else if o.abajo { -3.6 } else { -0.9 };
            self.v.y += (y - self.v.y) * (1.0 - (-4.0 * dt).exp());
        } else {
            self.v.y = (self.v.y - 27.0 * dt).max(-58.0);
            if o.salto && self.suelo { self.v.y = 8.6; self.suelo = false; }
        }
        let caida = self.v.y;
        let mut delta = self.v * dt;
        let sol = |x: i32, y: i32, z: i32| solido(m.leer(x, y, z));
        if self.agachado && self.suelo { // agachado no se cae de los bordes
            for e in [v3(delta.x, 0.0, 0.0), v3(0.0, 0.0, delta.z)] {
                let mut c = self.caja; c.pies += e - v3(0.0, 0.1, 0.0);
                if !c.choca(&sol) { if e.x != 0.0 { delta.x = 0.0; self.v.x = 0.0; } if e.z != 0.0 { delta.z = 0.0; self.v.z = 0.0; } }
            }
        }
        let c = self.caja.mover(delta, sol);
        // salir del agua: un empujón al topar con la orilla
        if self.en_agua && c.pared && o.salto { self.v.y = self.v.y.max(7.0); }
        if c.suelo || c.techo { self.v.y = 0.0; }
        // salto automático: solo si al frente hay exactamente un escalón con espacio arriba
        if self.auto_salto && c.pared && c.suelo && !self.vuela && !self.en_agua && !self.agachado && d.largo() > 0.3 {
            let u = d.unitario();
            let mut arriba = self.caja;
            arriba.pies.y = self.caja.pies.y.floor() + 1.05;
            let recto = !arriba.choca(&sol);
            arriba.pies += u * 0.45;
            if recto && !arriba.choca(&sol) { self.v.y = 8.6; }
        }
        if c.suelo && !self.suelo && caida < -7.0 { s.aterriza = -caida; }
        if c.suelo && self.vuela && o.abajo { self.vuela = false; }
        self.suelo = c.suelo;
        let n = v2(self.caja.pies.x - p.x, self.caja.pies.z - p.z).largo();
        if n < 1e-4 * dt { self.v.x *= 0.5; self.v.z *= 0.5; }
        if self.suelo && !self.vuela { let a = self.paso; self.paso += n; if (a / 2.1) as i32 != (self.paso / 2.1) as i32 { s.paso = true; } }
        let meta = if self.agachado { 1.36 } else { 1.6 };
        self.ojo += (meta - self.ojo) * (1.0 - (-14.0 * dt).exp());
        s
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Mundo sin ventana ni mallas: solo carga columnas y espera.
    fn mundo() -> (Mundo, Jugador) {
        let mut m = Mundo::nuevo(777, None, 3);
        let j = Jugador::nuevo(m.gen.inicio());
        for _ in 0..400 { m.cargar_sin_dibujar(j.caja.pies); std::thread::sleep(std::time::Duration::from_millis(2)); if m.estado().0 > 25 { break; } }
        (m, j)
    }
    fn correr(m: &Mundo, j: &mut Jugador, o: Orden, seg: f32) { for _ in 0..(seg * 60.0) as i32 { j.mover(m, o, 1.0 / 60.0); } }
    #[test]
    fn se_para_salta_y_vuela() {
        let (m, mut j) = mundo();
        j.caja.pies.y += 4.0;
        correr(&m, &mut j, Orden::default(), 3.0);
        assert!(j.suelo);
        let y = j.caja.pies.y;
        let mut tope = y;
        j.mover(&m, Orden { salto: true, ..Default::default() }, 1.0 / 60.0);
        for _ in 0..60 { j.mover(&m, Orden::default(), 1.0 / 60.0); tope = tope.max(j.caja.pies.y); }
        assert!(tope - y > 1.1 && tope - y < 1.6, "salto de {}", tope - y); // sube un bloque, no dos
        j.mover(&m, Orden { volar: true, ..Default::default() }, 1.0 / 60.0);
        correr(&m, &mut j, Orden { salto: true, ..Default::default() }, 2.0);
        assert!(j.vuela && j.caja.pies.y > y + 10.0);
        let alto = j.caja.pies.y;
        correr(&m, &mut j, Orden::default(), 3.0);
        assert!((j.caja.pies.y - alto).abs() < 2.0); // flota sin caerse
    }
    #[test]
    fn salto_automatico_sube_cerros() {
        let recorrido = |auto: bool| { let (m, mut j) = mundo(); j.auto_salto = auto; correr(&m, &mut j, Orden::default(), 1.0); let p = j.caja.pies; let mut max = 0f32; for k in 0..8 { j.caja.pies = p; j.giro = k as f32 * 0.7854; correr(&m, &mut j, Orden { frente: 1.0, ..Default::default() }, 4.0); max += v2(j.caja.pies.x - p.x, j.caja.pies.z - p.z).largo(); } max };
        let (sin, con) = (recorrido(false), recorrido(true));
        assert!(con > sin + 8.0, "con {con} sin {sin}");
    }
    #[test]
    fn nunca_queda_dentro_de_un_bloque() {
        let (m, mut j) = mundo();
        let mut z = Azar::nuevo(3);
        for _ in 0..200 {
            let o = Orden { lado: z.entre(-1.0, 1.0), frente: z.entre(-1.0, 1.0), salto: z.suerte(0.5), abajo: z.suerte(0.2), correr: z.suerte(0.5), ..Default::default() };
            correr(&m, &mut j, o, 0.2);
            assert!(!j.caja.choca(&|x, y, z| solido(m.leer(x, y, z))), "atascado en {:?}", j.caja.pies);
        }
    }
}
