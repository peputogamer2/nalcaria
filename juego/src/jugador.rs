//! Movimiento en primera persona: caminar, correr, saltar, nadar, agacharse y volar.
use crate::{bloques::*, mundo::Mundo};
use puelche::prelude::*;

pub const ALTO: f32 = 1.8;
/// Impulso de salto: sube 1,25 bloques, lo justo para un escalón con holgura.
const SALTO: f32 = 9.1;
#[derive(Clone)]
pub struct Jugador { pub caja: Caja, pub v: Vec3, pub giro: f32, pub inc: f32, pub vuela: bool, pub suelo: bool, pub en_agua: bool, pub ojos_en_agua: bool, pub agachado: bool, pub corre: bool, ojo: f32, pub paso: f32, ultimo_salto: f32, pub velocidad_vuelo: f32, pub auto_salto: bool, pub en_lava: bool, borde: f32, quiere_salto: f32, solidos: Vec<Solido>,
    /// Solo en modo Libre.
    pub puede_volar: bool }
/// Teclas ya traducidas a intenciones; separarlo del teclado permite probarlo.
#[derive(Default, Clone, Copy)]
pub struct Orden { pub lado: f32, pub frente: f32, pub salto: bool, pub salto_nuevo: bool, pub abajo: bool, pub correr: bool, pub volar: bool, pub vuelo_libre: bool }
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Suceso { pub paso: bool, pub aterriza: f32, pub entra_agua: bool }

impl Jugador {
    pub fn nuevo(p: Vec3) -> Jugador { Jugador { caja: Caja { pies: p, ancho: 0.6, alto: ALTO }, v: Vec3::CERO, giro: 0.0, inc: 0.0, vuela: false, suelo: false, en_agua: false, ojos_en_agua: false, agachado: false, corre: false, ojo: 1.62, paso: 0.0, ultimo_salto: 9.0, velocidad_vuelo: 11.0, auto_salto: false, en_lava: false, borde: 0.0, quiere_salto: 0.0, solidos: vec![], puede_volar: true } }
    pub fn ojo(&self) -> Vec3 { self.caja.pies + v3(0.0, self.ojo, 0.0) }
    /// Empujón de un golpe: medio impulso propio, 8 m/s hacia atrás y un saltito.
    pub fn empujar(&mut self, de: Vec3, k: f32) {
        let d = self.caja.pies - de; let d = v3(d.x, 0.0, d.z); let d = if d.largo() > 0.01 { d.unitario() } else { Vec3::CERO };
        self.v = v3(self.v.x * 0.5 + d.x * 8.0 * k, if self.suelo { 7.2 } else { self.v.y.max(2.0) }, self.v.z * 0.5 + d.z * 8.0 * k); self.suelo = false; self.vuela = false;
    }
    pub fn dir(&self) -> Vec3 { Vec3::desde_angulos(self.giro, self.inc) }
    /// Avanza en pasos cortos y parejos: se siente igual a 30 o a 144 cuadros por segundo.
    pub fn mover(&mut self, m: &Mundo, mut o: Orden, dt: f32) -> Suceso {
        let n = (dt * 120.0).ceil().clamp(1.0, 14.0);
        let mut r = Suceso::default();
        for _ in 0..n as i32 {
            let s = self.un_paso(m, o, dt / n);
            r.paso |= s.paso; r.entra_agua |= s.entra_agua; r.aterriza = r.aterriza.max(s.aterriza);
            o.salto_nuevo = false; o.volar = false;
        }
        r
    }
    fn un_paso(&mut self, m: &Mundo, o: Orden, dt: f32) -> Suceso {
        let mut s = Suceso::default();
        let p = self.caja.pies;
        if !m.cargada(p.x.floor() as i32, p.z.floor() as i32) { return s; }
        let leer = |q: Vec3| m.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
        let antes_agua = self.en_agua;
        // moja solo hasta donde llega el líquido, que baja con la corriente
        let dentro = |q: Vec3, f: Bloque| { let b = leer(q); (tipo(b) == f && (tipo(leer(q + v3(0.0, 1.0, 0.0))) == f || q.y - q.y.floor() < crate::fluidos::altura(b))) || (f == AGUA && b == HUIRO) };
        self.en_agua = dentro(p + v3(0.0, 0.4, 0.0), AGUA);
        self.ojos_en_agua = dentro(self.ojo() + v3(0.0, 0.1, 0.0), AGUA);
        s.entra_agua = self.en_agua && !antes_agua && self.v.y < -3.0;
        self.en_lava = dentro(p + v3(0.0, 0.1, 0.0), LAVA) || dentro(p + v3(0.0, 1.0, 0.0), LAVA);
        self.ultimo_salto += dt;
        if !self.puede_volar { self.vuela = false; }
        if o.salto_nuevo && self.puede_volar { if self.ultimo_salto < 0.3 { self.vuela = !self.vuela; self.v.y = 0.0; self.ultimo_salto = 9.0; } else { self.ultimo_salto = 0.0; } }
        if o.volar && self.puede_volar { self.vuela = !self.vuela; self.v.y = 0.0; }
        self.agachado = o.abajo && !self.vuela && !self.en_agua;
        self.corre = o.correr && o.frente > 0.0 && !self.agachado;
        let frente = v3(self.giro.sin(), 0.0, -self.giro.cos());
        let lado = v3(self.giro.cos(), 0.0, self.giro.sin());
        let mut d = frente * o.frente + lado * o.lado;
        if d.largo() > 1.0 { d = d.unitario(); }
        // nadar de verdad: con la cabeza bajo el agua y corriendo se avanza hacia donde se mira
        let bucea = self.ojos_en_agua && self.corre && !self.vuela; let en_red = leer(p + v3(0.0, 0.2, 0.0)) == TELARANA || leer(p + v3(0.0, 1.0, 0.0)) == TELARANA;
        // Volar hacia donde se mira: para subir basta mirar arriba y avanzar.
        let mira_y = if o.vuelo_libre && self.vuela && self.inc.abs() > 0.2 { self.inc.sin() * o.frente } else { 0.0 };
        let vel = if self.vuela { self.velocidad_vuelo * if self.corre { 2.0 } else { 1.0 } } else if en_red { 0.65 } else if self.en_lava { 0.9 } else if self.en_agua { if bucea { 5.6 * self.inc.cos() } else if self.corre { 2.6 } else { 2.0 } } else if self.agachado { 1.295 } else if self.corre { 5.612 } else { 4.317 };
        let hielo = self.suelo && matches!(leer(p - v3(0.0, 0.2, 0.0)), HIELO | HIELO_AZUL);
        // En el suelo se responde al instante; en el aire se conserva el impulso y solo se corrige.
        let agarre = if self.vuela { if d.largo() > 0.05 { 6.0 } else { 9.0 } } else if self.en_agua || self.en_lava { 4.5 } else if hielo { 2.3 } else if self.suelo { 12.1 } else { 1.9 };
        let k = 1.0 - (-agarre * dt).exp();
        self.v.x += (d.x * vel - self.v.x) * k;
        self.v.z += (d.z * vel - self.v.z) * k;
        if (self.en_agua || self.en_lava) && !self.vuela { let c = m.corriente(p.x.floor() as i32, (p.y + 0.1).floor() as i32, p.z.floor() as i32); self.v += c * (dt * if self.en_agua { 6.0 } else { 2.0 }); }
        // Margen al dejar un borde, y memoria del salto apretado justo antes de tocar el suelo.
        self.borde = if self.suelo { 0.09 } else { self.borde - dt };
        self.quiere_salto = if o.salto_nuevo { 0.12 } else { self.quiere_salto - dt };
        if self.vuela {
            let y = ((o.salto as i32 - o.abajo as i32) as f32 * 8.5 + mira_y * self.velocidad_vuelo) * if self.corre { 1.7 } else { 1.0 };
            self.v.y += (y - self.v.y) * (1.0 - (-8.0 * dt).exp());
        } else if self.en_agua || self.en_lava {
            let f = if self.en_lava { 0.45 } else { 1.0 };
            let y = if bucea { self.inc.sin() * 5.6 + o.salto as i32 as f32 * 2.0 } else if o.salto { 2.8 } else if o.abajo { -3.0 } else { -1.0 } * f;
            self.v.y += (y - self.v.y) * (1.0 - (-4.0 * dt).exp());
        } else {
            if en_red && self.v.y < -1.0 { self.v.y = -1.0; }
            self.v.y = ((self.v.y - 32.0 * dt) * (-0.4 * dt).exp()).max(-60.0);
            if (o.salto && self.suelo) || (self.quiere_salto > 0.0 && self.borde > 0.0) {
                self.v.y = SALTO; self.suelo = false; self.borde = 0.0; self.quiere_salto = 0.0;
                if self.corre { self.v += frente * 4.0; } // correr y saltar da un envión
            }
        }
        let caida = self.v.y;
        let mut delta = self.v * dt;
        if self.agachado && self.suelo { // agachado no se cae de los bordes
            for e in [v3(delta.x, 0.0, 0.0), v3(0.0, 0.0, delta.z)] {
                let mut c = self.caja; c.pies += e - v3(0.0, 0.1, 0.0);
                if !m.toca(&c) { if e.x != 0.0 { delta.x = 0.0; self.v.x = 0.0; } if e.z != 0.0 { delta.z = 0.0; self.v.z = 0.0; } }
            }
        }
        // escala de mano: se sube avanzando o saltando, y se baja despacio
        let trepa = !self.vuela && [0.1, 0.9].iter().any(|h| crate::muebles::es(leer(self.caja.pies + v3(0.0, *h, 0.0)), crate::muebles::F::Escala));
        if trepa { let y = if o.salto || o.frente > 0.1 { 2.35 } else if self.agachado { 0.0 } else { -3.0 }; self.v.y = if y > 0.0 { y } else { self.v.y.max(y) }; delta.y = self.v.y * dt; }
        let mut sv = std::mem::take(&mut self.solidos);
        let c = self.caja.mover_entre(delta, if self.vuela { 0.0 } else { 0.6 }, self.suelo, &mut sv, |a, b, v| m.solidos(a, b, v));
        self.solidos = sv;
        // al subir un escalón la vista acompaña de a poco, sin saltar
        let sube = self.caja.pies.y - p.y - delta.y.max(0.0);
        if self.suelo && sube > 0.05 { self.ojo = (self.ojo - sube).max(0.6); }
        // salir del agua: un empujón al topar con la orilla
        if self.en_agua && c.pared && o.salto { self.v.y = self.v.y.max(7.0); }
        if c.suelo && caida < -4.0 && !self.agachado && crate::muebles::es(leer(self.caja.pies - v3(0.0, 0.2, 0.0)), crate::muebles::F::Elastica) { self.v.y = (-caida * 0.92).clamp(9.5, 19.0); self.suelo = false; return s; }
        if c.suelo || c.techo { self.v.y = 0.0; }
        // salto automático: solo si al frente hay exactamente un escalón con espacio arriba
        if self.auto_salto && c.pared && c.suelo && !self.vuela && !self.en_agua && !self.agachado && d.largo() > 0.3 {
            let u = d.unitario();
            let mut arriba = self.caja;
            arriba.pies.y += 1.05;
            let recto = !m.toca(&arriba);
            arriba.pies += u * 0.45;
            if recto && !m.toca(&arriba) { self.v.y = SALTO; }
        }
        if c.suelo && !self.suelo && caida < -7.0 && !trepa { s.aterriza = -caida; }
        if c.suelo && self.vuela && o.abajo { self.vuela = false; }
        self.suelo = c.suelo;
        let n = v2(self.caja.pies.x - p.x, self.caja.pies.z - p.z).largo();
        if n < 1e-4 * dt { self.v.x *= 0.5; self.v.z *= 0.5; }
        if self.suelo && !self.vuela { let a = self.paso; self.paso += n; if (a / 2.1) as i32 != (self.paso / 2.1) as i32 { s.paso = true; } }
        let meta = if self.agachado { 1.27 } else { 1.62 };
        self.ojo += (meta - self.ojo) * (1.0 - (-14.0 * dt).exp());
        s
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Mundo sin ventana ni mallas: solo carga columnas y espera.
    fn mundo() -> (Mundo, Jugador) {
        let mut m = Mundo::nuevo(777, 1, None, 3);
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
        assert!(tope - y > 1.15 && tope - y < 1.35, "salto de {}", tope - y); // sube un bloque, no dos
        j.mover(&m, Orden { volar: true, ..Default::default() }, 1.0 / 60.0);
        correr(&m, &mut j, Orden { salto: true, ..Default::default() }, 2.0);
        assert!(j.vuela && j.caja.pies.y > y + 10.0);
        let alto = j.caja.pies.y;
        correr(&m, &mut j, Orden::default(), 3.0);
        assert!((j.caja.pies.y - alto).abs() < 2.0); // flota sin caerse
    }
    #[test]
    fn en_exploracion_no_se_vuela() {
        let (m, mut j) = mundo();
        j.puede_volar = false; j.vuela = true;
        for i in 0..200 { j.mover(&m, Orden { volar: i % 7 == 0, salto: true, salto_nuevo: i % 5 == 0, ..Default::default() }, 1.0 / 60.0); assert!(!j.vuela); }
    }
    #[test]
    fn se_siente_igual_a_cualquier_fps() {
        let distancia = |fps: f32| { let (m, mut j) = mundo(); j.caja.pies.y = 185.0; j.vuela = true; let q = j.caja.pies; for _ in 0..(fps * 2.0) as i32 { j.mover(&m, Orden { frente: 1.0, ..Default::default() }, 1.0 / fps); } (j.caja.pies - q).largo() };
        let (a, b) = (distancia(30.0), distancia(144.0));
        assert!((a - b).abs() < 0.3 && a > 18.0, "{a} {b}");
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
            assert!(!m.toca(&j.caja), "atascado en {:?}", j.caja.pies);
        }
    }
}
