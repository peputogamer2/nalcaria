//! Movimiento en primera persona: caminar, correr, saltar, nadar, agacharse y volar.
use crate::{bloques::*, mundo::Mundo};
use puelche::prelude::*;

pub const ALTO: f32 = 1.8;
/// Todo va en bloques por tick, a 20 ticks por segundo, con los números y el orden de Minecraft Java:
/// se suma la aceleración, se mueve chocando y recién ahí actúan el roce y la gravedad.
pub const TICK: f32 = 0.05;
const SALTO: f32 = 0.42;
const GRAVEDAD: f32 = 0.08;
const ROCE_AIRE: f32 = 0.91;
#[derive(Clone)]
pub struct Jugador { pub caja: Caja, /// Cuántas veces el tamaño normal.
    pub tam: f32, pub v: Vec3, pub giro: f32, pub inc: f32, pub vuela: bool, pub suelo: bool, pub en_agua: bool, pub ojos_en_agua: bool, pub agachado: bool, pub corre: bool, ojo: f32, pub paso: f32, ultimo_salto: f32, pub velocidad_vuelo: f32, pub auto_salto: bool, pub en_lava: bool, acum: f32, antes: Vec3, ojo_antes: f32, sim: Vec3, pide_salto: bool, espera_salto: u8, roza: bool, cae: f32, pub nadando: bool,
    /// Vaivén al caminar: cuánto, y cuánto en el tick anterior.
    bob: (f32, f32), paso_antes: f32, solidos: Vec<Solido>,
    /// Solo en modo Libre.
    pub puede_volar: bool }
/// Teclas ya traducidas a intenciones; separarlo del teclado permite probarlo.
#[derive(Default, Clone, Copy)]
pub struct Orden { pub lado: f32, pub frente: f32, pub salto: bool, pub salto_nuevo: bool, pub abajo: bool, pub correr: bool, pub volar: bool, pub vuelo_libre: bool, /// Comiendo: se camina a un quinto y no se corre.
    pub usa: bool }
#[derive(Default, Debug, PartialEq, Clone, Copy)]
pub struct Suceso { pub paso: bool, pub aterriza: f32, pub entra_agua: bool, /// Bloques que cayó, al tocar suelo.
    pub cayo: f32, pub salto: bool }

impl Jugador {
    pub fn nuevo(p: Vec3) -> Jugador { Jugador { tam: 1.0, caja: Caja { pies: p, ancho: 0.6, alto: ALTO }, v: Vec3::CERO, giro: 0.0, inc: 0.0, vuela: false, suelo: false, en_agua: false, ojos_en_agua: false, agachado: false, corre: false, ojo: 1.62, paso: 0.0, ultimo_salto: 9.0, velocidad_vuelo: 11.0, auto_salto: false, en_lava: false, acum: 0.0, antes: p, ojo_antes: 1.62, sim: p, pide_salto: false, espera_salto: 0, roza: false, cae: 0.0, nadando: false, bob: (0.0, 0.0), paso_antes: 0.0, solidos: vec![], puede_volar: true } }
    /// Cambia de tamaño si hay espacio; al crecer se corre un poco si hace falta. Devuelve si pudo.
    pub fn cambiar_tamano(&mut self, t: f32, m: &Mundo) -> bool { let mut c = Caja { pies: self.caja.pies, ancho: 0.6 * t, alto: ALTO * t }; if t > self.tam && !c.liberar(1.2 * t, &mut vec![], |a, b, v| m.solidos(a, b, v)) { return false; } self.caja = c; self.tam = t; self.ojo = 1.62 * t; self.ojo_antes = self.ojo; true }
    fn entre(&self) -> f32 { if self.sim == self.caja.pies { (self.acum / TICK).min(1.0) } else { 1.0 } }
    /// Dónde se ve parado, suavizado entre el tick anterior y el último.
    pub fn a_la_vista(&self) -> Vec3 { let k = self.entre(); if k >= 1.0 || (self.antes - self.caja.pies).largo() > 6.0 { self.caja.pies } else { self.antes + (self.caja.pies - self.antes) * k } }
    pub fn ojo(&self) -> Vec3 { let k = self.entre(); self.a_la_vista() + v3(0.0, self.ojo_antes + (self.ojo - self.ojo_antes) * k, 0.0) }
    /// (fase, tamaño) del vaivén de la cámara al caminar.
    pub fn vaiven(&self) -> (f32, f32) { let k = self.entre(); ((self.paso_antes + (self.paso - self.paso_antes) * k) * 0.6 * std::f32::consts::PI, self.bob.0 + (self.bob.1 - self.bob.0) * k) }
    /// Empujón de un golpe: la mitad de lo que se traía, 0,4 hacia atrás y 0,4 hacia arriba.
    pub fn empujar(&mut self, de: Vec3, k: f32) {
        let d = self.caja.pies - de; let d = v3(d.x, 0.0, d.z); let d = if d.largo() > 0.01 { d.unitario() } else { Vec3::CERO };
        self.v = v3(self.v.x * 0.5 + d.x * 8.0 * k, if self.suelo { (self.v.y * 0.5 + 8.0).min(8.0) } else { self.v.y }, self.v.z * 0.5 + d.z * 8.0 * k); self.suelo = false; self.vuela = false;
    }
    pub fn dir(&self) -> Vec3 { Vec3::desde_angulos(self.giro, self.inc) }
    /// Avanza los ticks que correspondan; entre medio la vista se interpola, así se siente igual a 30 o a 144 cuadros por segundo.
    pub fn mover(&mut self, m: &Mundo, o: Orden, dt: f32) -> Suceso {
        // si algo lo movió por fuera (portal, asiento, reaparecer) no se dibuja el viaje
        if self.sim != self.caja.pies { self.antes = self.caja.pies; self.sim = self.caja.pies; self.cae = 0.0; }
        self.ultimo_salto += dt;
        if !self.puede_volar { self.vuela = false; }
        if o.salto_nuevo && self.puede_volar { if self.ultimo_salto < 0.35 { self.vuela = !self.vuela; self.v.y = 0.0; self.ultimo_salto = 9.0; } else { self.ultimo_salto = 0.0; } }
        if o.volar && self.puede_volar { self.vuela = !self.vuela; self.v.y = 0.0; }
        // un toque más corto que un tick también cuenta
        self.pide_salto |= o.salto_nuevo;
        self.acum = (self.acum + dt).min(TICK * 6.0);
        let mut r = Suceso::default();
        while self.acum >= TICK {
            self.acum -= TICK;
            self.antes = self.caja.pies; self.ojo_antes = self.ojo; self.paso_antes = self.paso; self.bob.0 = self.bob.1;
            let s = self.tick(m, o);
            self.sim = self.caja.pies;
            r.paso |= s.paso; r.entra_agua |= s.entra_agua; r.salto |= s.salto; r.aterriza = r.aterriza.max(s.aterriza); r.cayo = r.cayo.max(s.cayo);
        }
        r
    }
    fn tick(&mut self, m: &Mundo, o: Orden) -> Suceso {
        let mut s = Suceso::default();
        let p = self.caja.pies;
        if !m.cargada(p.x.floor() as i32, p.z.floor() as i32) { return s; }
        let mut v = self.v * TICK;
        let leer = |q: Vec3| m.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
        // moja solo hasta donde llega el líquido, que baja con la corriente
        let dentro = |q: Vec3, f: Bloque| { let b = leer(q); (tipo(b) == f && (tipo(leer(q + v3(0.0, 1.0, 0.0))) == f || q.y - q.y.floor() < crate::fluidos::altura(b))) || (f == AGUA && b == HUIRO) };
        let antes_agua = self.en_agua;
        self.en_agua = dentro(p + v3(0.0, 0.4 * self.tam, 0.0), AGUA);
        self.ojos_en_agua = dentro(p + v3(0.0, self.ojo + 0.1, 0.0), AGUA);
        self.en_lava = dentro(p + v3(0.0, 0.1, 0.0), LAVA) || dentro(p + v3(0.0, 1.0, 0.0), LAVA);
        s.entra_agua = self.en_agua && !antes_agua && v.y < -0.15;
        let liquido = (self.en_agua || self.en_lava) && !self.vuela;
        if liquido { v += m.corriente(p.x.floor() as i32, (p.y + 0.1).floor() as i32, p.z.floor() as i32) * if self.en_agua { 0.014 } else { 0.0023 }; }
        for e in [&mut v.x, &mut v.y, &mut v.z] { if e.abs() < 0.003 { *e = 0.0; } }
        self.agachado = o.abajo && !self.vuela && !self.en_agua;
        // se corre solo hacia adelante, y chocar de frente corta la carrera
        self.corre = o.correr && o.frente > 0.6 && !self.agachado && !o.usa && !self.roza;
        self.nadando = self.corre && self.en_agua && !self.vuela && (self.nadando || self.ojos_en_agua);
        let mira = self.dir();
        let (adelante, lado) = (v3(self.giro.sin(), 0.0, -self.giro.cos()), v3(self.giro.cos(), 0.0, self.giro.sin()));
        // salto: 0,42 hacia arriba, y corriendo además un envión de 0,2
        let quiere = o.salto || std::mem::take(&mut self.pide_salto);
        if quiere && !self.vuela {
            if liquido { v.y += 0.04; }
            else if self.suelo && self.espera_salto == 0 { v.y = SALTO * self.tam.max(1.0).sqrt(); if self.corre { v += adelante * 0.2; } self.espera_salto = 10; s.salto = true; }
        }
        if o.salto { self.espera_salto = self.espera_salto.saturating_sub(1); } else { self.espera_salto = 0; }
        if liquido && o.abajo { v.y -= 0.04; }
        let paso = self.tam.sqrt();
        let k = 0.98 * if self.agachado { 0.3 } else { 1.0 } * if o.usa { 0.2 } else { 1.0 };
        let mut d = (adelante * o.frente + lado * o.lado) * k;
        if d.largo() > 1.0 { d = d.unitario(); }
        let sube = [0.1, 0.9].iter().any(|h| crate::muebles::es(leer(p + v3(0.0, *h, 0.0)), crate::muebles::F::Escala)) && !self.vuela;
        let bajo = leer(p - v3(0.0, 0.5, 0.0));
        let resbala = match bajo { HIELO => 0.98, HIELO_AZUL => 0.989, _ => 0.6 };
        let roce = if self.suelo { resbala * ROCE_AIRE } else { ROCE_AIRE };
        if self.vuela {
            let f = 0.05 * self.velocidad_vuelo / 11.0;
            v += d * (f * if self.corre { 2.0 } else { 1.0 });
            v.y += (o.salto as i32 - o.abajo as i32) as f32 * 0.15;
            if o.vuelo_libre && self.inc.abs() > 0.2 { v.y += self.inc.sin() * o.frente * f * if self.corre { 6.0 } else { 3.0 }; }
        } else if liquido {
            // nadando se sigue la mirada, también hacia arriba y hacia abajo
            if self.nadando { let y = mira.y; if y <= 0.0 || o.salto || dentro(p + v3(0.0, 0.9, 0.0), AGUA) { v.y += (y - v.y) * if y < -0.2 { 0.085 } else { 0.06 }; } }
            v += d * 0.02;
        } else { v += d * paso * if self.suelo { 0.1 * if self.corre { 1.3 } else { 1.0 } * 0.1627714 / (roce * roce * roce) } else if self.corre { 0.026 } else { 0.02 }; }
        if sube { v.x = v.x.clamp(-0.15, 0.15); v.z = v.z.clamp(-0.15, 0.15); v.y = v.y.max(if self.agachado { 0.0 } else { -0.15 }); }
        let mut delta = v;
        let en_red = leer(p + v3(0.0, 0.2, 0.0)) == TELARANA || leer(p + v3(0.0, 1.0, 0.0)) == TELARANA;
        if en_red && !self.vuela { delta = v3(v.x * 0.25, v.y * 0.05, v.z * 0.25); v = Vec3::CERO; }
        if self.agachado && self.suelo { // agachado no se cae de los bordes
            for e in [v3(delta.x, 0.0, 0.0), v3(0.0, 0.0, delta.z)] {
                let mut c = self.caja; c.pies += e - v3(0.0, 0.1, 0.0);
                if !m.toca(&c) { if e.x != 0.0 { delta.x = 0.0; } if e.z != 0.0 { delta.z = 0.0; } }
            }
        }
        let mut sv = std::mem::take(&mut self.solidos);
        let c = self.caja.mover_entre(delta, if self.vuela { 0.0 } else { 0.6 * self.tam.max(1.0) }, self.suelo, &mut sv, |a, b, v| m.solidos(a, b, v));
        self.solidos = sv;
        let real = self.caja.pies - p;
        // lo que se topó pierde su velocidad, y solo en ese eje
        if (real.x - delta.x).abs() > 1e-4 { v.x = 0.0; }
        if (real.z - delta.z).abs() > 1e-4 { v.z = 0.0; }
        self.roza = c.pared && (real.x - delta.x).abs() + (real.z - delta.z).abs() > 0.6 * v2(delta.x, delta.z).largo();
        let cayendo = delta.y;
        if self.vuela || liquido || sube || en_red { self.cae = 0.0; } else if real.y < 0.0 { self.cae -= real.y; }
        let rebota = c.suelo && cayendo < -0.2 && !self.agachado && crate::muebles::es(leer(self.caja.pies - v3(0.0, 0.2, 0.0)), crate::muebles::F::Elastica);
        if rebota { v.y = -v.y; self.cae = 0.0; } else if c.suelo || c.techo { v.y = 0.0; }
        if c.suelo { if !self.suelo && cayendo < -0.3 && !sube { s.aterriza = -cayendo / TICK; s.cayo = self.cae; } self.cae = 0.0; }
        if c.suelo && self.vuela && o.abajo { self.vuela = false; }
        self.suelo = c.suelo && !rebota;
        if sube && (c.pared || quiere) { v.y = 0.2; }
        // roce y gravedad, después de moverse
        if self.vuela { v.y *= 0.6; v.x *= ROCE_AIRE; v.z *= ROCE_AIRE; }
        else if liquido {
            let f = if self.en_lava { 0.5 } else if self.corre { 0.9 } else { 0.8 };
            v.x *= f; v.z *= f; v.y *= if self.en_lava { 0.5 } else { 0.8 };
            v.y -= if self.en_lava { 0.02 } else if self.nadando { 0.0 } else { 0.005 };
            // topar con la orilla da un empujón para salir
            if c.pared { let mut q = self.caja; q.pies += v3(v.x, v.y + 0.6, v.z); if !m.toca(&q) { v.y = 0.3; } }
        } else { v.y = (v.y - GRAVEDAD) * 0.98; v.x *= roce; v.z *= roce; }
        // salto automático: solo si al frente hay exactamente un escalón con espacio arriba
        if self.auto_salto && c.pared && c.suelo && !self.vuela && !liquido && !self.agachado && d.largo() > 0.3 {
            let u = d.unitario();
            let mut arriba = self.caja;
            arriba.pies.y += 1.05;
            let recto = !m.toca(&arriba);
            arriba.pies += u * 0.45;
            if recto && !m.toca(&arriba) { v.y = SALTO; }
        }
        self.v = v / TICK;
        let n = v2(real.x, real.z).largo();
        if self.suelo && !self.vuela { let a = self.paso; self.paso += n; if (a * 0.6) as i32 != (self.paso * 0.6) as i32 { s.paso = true; } }
        self.bob.1 += (if self.suelo && !self.vuela { n.min(0.1) } else { 0.0 } - self.bob.1) * 0.4;
        self.ojo += (if self.agachado { 1.27 } else { 1.62 } * self.tam - self.ojo) * 0.5;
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
        j.mover(&m, Orden { salto: true, salto_nuevo: true, ..Default::default() }, 1.0 / 60.0);
        for _ in 0..60 { j.mover(&m, Orden::default(), 1.0 / 60.0); tope = tope.max(j.caja.pies.y); }
        assert!(tope - y > 1.15 && tope - y < 1.35, "salto de {}", tope - y); // sube un bloque, no dos
        j.mover(&m, Orden { volar: true, ..Default::default() }, 1.0 / 60.0);
        correr(&m, &mut j, Orden { salto: true, ..Default::default() }, 2.0);
        assert!(j.vuela && j.caja.pies.y > y + 10.0);
        let alto = j.caja.pies.y;
        correr(&m, &mut j, Orden::default(), 3.0);
        assert!((j.caja.pies.y - alto).abs() < 2.0); // flota sin caerse
    }
    /// Velocidades y alturas conocidas de Minecraft, medidas sobre una losa plana.
    #[test]
    fn se_mueve_como_minecraft() {
        let (m, c) = crate::mundo::pruebas::listo();
        let nuevo = || { let mut j = Jugador::nuevo(v3(c[0] as f32 + 0.5, 120.0, c[2] as f32 + 8.5)); j.puede_volar = false; j.suelo = true; j };
        let ir = |o: Orden, n: usize| { let mut j = nuevo(); for _ in 0..n { j.tick(&m, o); } let a = j.caja.pies.z; j.tick(&m, o); (a - j.caja.pies.z) / TICK };
        let f = Orden { frente: 1.0, ..Default::default() };
        let cerca = |a: f32, b: f32, q: &str| assert!((a - b).abs() < 0.02, "{q}: {a} en vez de {b}");
        cerca(ir(f, 30), 4.317, "caminar"); cerca(ir(Orden { correr: true, ..f }, 30), 5.612, "correr"); cerca(ir(Orden { abajo: true, ..f }, 30), 1.295, "agachado");
        // salto: 1,252 bloques de alto y 12 ticks en el aire
        let mut j = nuevo(); let mut alto = 0f32; let mut n = 0;
        j.tick(&m, Orden { salto: true, ..Default::default() }); while !j.suelo { alto = alto.max(j.caja.pies.y - 120.0); j.tick(&m, Orden::default()); n += 1; }
        cerca(alto, 1.252, "salto"); assert_eq!(n, 11);
        // correr y saltar sin parar: 7,127 bloques por segundo
        let mut j = nuevo(); let o = Orden { correr: true, salto: true, ..f }; for _ in 0..24 { j.tick(&m, o); } let z = j.caja.pies.z; for _ in 0..24 { j.tick(&m, o); } let v = (z - j.caja.pies.z) / 1.2;
        assert!((7.0..7.25).contains(&v), "saltando {v}");
        // y se detiene igual: suelta la tecla y resbala un poco menos de medio bloque
        let mut j = nuevo(); for _ in 0..30 { j.tick(&m, f); } let a = j.caja.pies.z; for _ in 0..20 { j.tick(&m, Orden::default()); } cerca(a - j.caja.pies.z, 0.2585, "frenar");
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
        assert!((a - b).abs() < 0.6 && a > 15.0, "{a} {b}");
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
