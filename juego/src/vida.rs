//! Modo Supervivencia: vida, hambre, aire y daño por caídas, lava y falta de comida.
use crate::bloques::*;

pub const MAX: f32 = 20.0;
/// Qué tan dura es la Supervivencia. En Hardcore hay una sola vida.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Dificultad { Pacifico, Facil, #[default] Normal, Dificil, Hardcore }
impl Dificultad {
    pub const TODAS: [Dificultad; 5] = [Dificultad::Pacifico, Dificultad::Facil, Dificultad::Normal, Dificultad::Dificil, Dificultad::Hardcore];
    pub fn nombre(self) -> &'static str { ["Pacífico", "Fácil", "Normal", "Difícil", "Hardcore"][self as usize] }
    pub fn dato(self) -> &'static str { ["Sin enemigos: la vida se recupera sola y no da hambre.", "Los enemigos pegan menos y el hambre no te mata.", "Como Minecraft normal.", "Los enemigos pegan fuerte, son más, y el hambre sí mata.", "Difícil y con una sola vida: si mueres, se acabó ese mundo."][self as usize] }
    pub fn de(n: u8) -> Dificultad { Self::TODAS.get(n as usize).copied().unwrap_or_default() }
    /// Daño de enemigos según la dificultad, con la misma cuenta de Minecraft.
    pub fn dano(self, d: f32) -> f32 { match self { Dificultad::Pacifico => 0.0, Dificultad::Facil => (d * 0.5 + 1.0).min(d), Dificultad::Normal => d, _ => d * 1.5 } }
    /// Cuántos enemigos salen, comparado con lo normal.
    pub fn enemigos(self) -> f32 { [0.0, 0.7, 1.0, 1.35, 1.35][self as usize] }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vida { pub salud: f32, pub hambre: f32, /// Reserva que se gasta antes que las empanadas: depende de lo que se comió.
    pub saciedad: f32, pub aire: f32, cansancio: f32, reloj: f32, reloj_lava: f32, /// Destello rojo al recibir daño.
    pub golpe: f32, pub causa: &'static str }
impl Default for Vida { fn default() -> Self { Vida { salud: MAX, hambre: MAX, saciedad: 5.0, aire: 12.0, cansancio: 0.0, reloj: 0.0, reloj_lava: 0.0, golpe: 0.0, causa: "" } } }

/// Lo que pasó con el jugador en este cuadro.
#[derive(Default, Clone, Copy)]
pub struct Esfuerzo { pub camina: f32, pub corre: bool, pub salta: bool, pub nada: bool, pub caida: f32, pub sin_aire: bool, pub en_lava: bool, pub dif: Dificultad }

/// Cuánta hambre quita cada cosa que se come.
pub fn comida(b: Bloque) -> f32 { match b { CHORIPAN => 12.0, LONGANIZA_ASADA => 7.0, LONGANIZA => 3.0, EMPANADA => 9.0, SOPAIPILLA => 6.0, PAN => 5.0, CURANTO => 14.0, PASTEL_CHOCLO => 12.0, COMPLETO | POROTOS_RIENDAS => 10.0, GUISO_QUINOA | MILCAO => 9.0, HUMITA | KUCHEN => 8.0, PAPAS_FRITAS => 6.0, PEBRE | FRUTILLA | TOMATE | MAIZ => 3.0, PAPA | ZAPALLO | POROTO | QUINOA | AJI | MERKEN => 1.0, CAZUELA => 10.0, CARNE_ASADA => 8.0, POLLO_ASADO => 7.0, PAN_TOSTADO => 7.0, HUEVO_FRITO => 4.0, JUGO | LECHE => 3.0, MATE | CARNE_CRUDA => 2.0, HUEVO | POLLO_CRUDO => 1.0, PARRA => 3.0, NALCA => 2.0, PINON => 4.0, COCHAYUYO => 3.0, RUMPA => 3.0, COPIHUE => 1.0, _ => 0.0 } }

/// Cuánto rinde cada comida después de comerla. Lo cocinado dura mucho más que lo crudo.
fn rinde(b: Bloque) -> f32 { match b { CHORIPAN => 1.8, CARNE_ASADA | POLLO_ASADO | LONGANIZA_ASADA | CAZUELA | CURANTO | PASTEL_CHOCLO | POROTOS_RIENDAS | GUISO_QUINOA => 1.6, EMPANADA | COMPLETO | PAN | PAN_TOSTADO | HUEVO_FRITO | MILCAO | HUMITA | PINON => 1.2, _ => 0.6 } }
/// Segundos que toma comer.
pub const COMER: f32 = 1.61;
impl Vida {
    pub fn con_hambre(&self) -> bool { self.hambre < MAX }
    /// Esfuerzo puntual: pegar, romper o recibir un golpe.
    pub fn cansar(&mut self, n: f32) { self.cansancio += n; }
    pub fn viva(&self) -> bool { self.salud > 0.0 }
    pub fn herir(&mut self, d: f32, causa: &'static str) { if d > 0.0 && self.viva() { self.salud = (self.salud - d).max(0.0); self.golpe = 1.0; self.causa = causa; } }
    /// Come si tiene hambre. Devuelve si se comió.
    pub fn comer(&mut self, b: Bloque) -> bool { let c = comida(b); if c == 0.0 || !self.con_hambre() { return false; } self.hambre = (self.hambre + c).min(MAX); self.saciedad = (self.saciedad + c * rinde(b)).min(self.hambre); true }
    pub fn curar(&mut self, n: f32) { self.salud = (self.salud + n).min(MAX); }
    pub fn pasar(&mut self, dt: f32, e: Esfuerzo) {
        if !self.viva() { return; }
        self.golpe = (self.golpe - dt * 2.5).max(0.0);
        // caer hasta tres bloques no duele
        if e.caida > 13.6 { self.herir(((e.caida * e.caida / 64.0) - 3.0).max(1.0).round(), "Te caíste de muy alto"); }
        // las mismas cuentas que Minecraft: caminar no cansa, correr sí, y cada 4 puntos se gasta uno de reserva o de hambre
        self.cansancio += e.camina * if e.nada { 0.01 } else if e.corre { 0.1 } else { 0.0 } + if e.salta { if e.corre { 0.2 } else { 0.05 } } else { 0.0 };
        if self.cansancio >= 4.0 { self.cansancio -= 4.0; if self.saciedad > 0.0 { self.saciedad = (self.saciedad - 1.0).max(0.0); } else { self.hambre = (self.hambre - 1.0).max(0.0); } }
        self.aire = if e.sin_aire { self.aire - dt } else { (self.aire + dt * 6.0).min(12.0) };
        if self.aire < -1.0 { self.aire = 0.0; self.herir(2.0, "Te quedaste sin aire"); }
        if e.en_lava { self.reloj_lava -= dt; if self.reloj_lava <= 0.0 { self.reloj_lava = 0.5; self.herir(3.0, "La lava no perdona"); } } else { self.reloj_lava = 0.0; }
        if e.dif == Dificultad::Pacifico { self.hambre = (self.hambre + dt).min(MAX); self.cansancio = 0.0; self.curar(dt); }
        // bien comido se recupera; con la guata vacía se debilita, pero el hambre sola no mata
        self.reloj += dt;
        if self.salud < MAX && self.hambre >= MAX && self.saciedad > 0.0 { if self.reloj >= 0.5 { self.reloj = 0.0; self.curar(1.0); self.cansancio += self.saciedad.min(6.0); } }
        else if self.salud < MAX && self.hambre >= 18.0 { if self.reloj >= 4.0 { self.reloj = 0.0; self.curar(1.0); self.cansancio += 6.0; } }
        else if self.hambre <= 0.0 { if self.reloj >= 4.0 { self.reloj = 0.0; if self.salud > match e.dif { Dificultad::Facil | Dificultad::Pacifico => 10.0, Dificultad::Normal => 1.0, _ => 0.0 } { self.herir(1.0, "El hambre te ganó"); } } }
        else { self.reloj = 0.0; }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    fn caer(alto: f32) -> f32 { let mut v = 0.0f32; let mut y = 0.0; while y < alto { v += 32.0 / 240.0; y += v / 240.0; } let mut q = Vida::default(); q.pasar(0.01, Esfuerzo { caida: v, ..Default::default() }); MAX - q.salud }
    #[test]
    fn caidas() { assert_eq!((caer(1.25), caer(2.9)), (0.0, 0.0)); assert!((1.0..=2.0).contains(&caer(4.2)) && (5.0..=9.0).contains(&caer(10.0)) && caer(30.0) >= MAX); }
    #[test]
    fn hambre_comida_y_recuperacion() {
        let mut v = Vida::default();
        for _ in 0..600 * 10 { v.pasar(0.1, Esfuerzo { camina: 0.57, corre: true, ..Default::default() }); }
        assert!(v.hambre == 0.0 && v.salud == 1.0); // diez minutos corriendo sin parar (3,4 km) y sin comer: débil, pero vivo
        assert!(v.comer(EMPANADA) && v.comer(CHORIPAN) && !v.comer(EMPANADA) && !v.comer(ROCA));
        for _ in 0..300 { v.pasar(0.1, Esfuerzo::default()); }
        assert!(v.salud > 5.0);
        // caminar no da hambre; un minuto corriendo gasta la reserva y dos empanaditas, no la barra entera
        let mut v = Vida::default();
        for _ in 0..6000 { v.pasar(0.1, Esfuerzo { camina: 0.43, ..Default::default() }); } assert_eq!(v.hambre, MAX);
        for _ in 0..600 { v.pasar(0.1, Esfuerzo { camina: 0.56, corre: true, ..Default::default() }); } assert!((15.0..=18.0).contains(&v.hambre), "{}", v.hambre);
        let sin = |dif| { let mut v = Vida { hambre: 0.0, saciedad: 0.0, ..Default::default() }; for _ in 0..3000 { v.pasar(0.1, Esfuerzo { dif, ..Default::default() }); } v.salud };
        assert_eq!((sin(Dificultad::Facil), sin(Dificultad::Normal), sin(Dificultad::Hardcore), sin(Dificultad::Pacifico)), (10.0, 1.0, 0.0, MAX));
        let mut v = Vida::default();
        for _ in 0..600 { v.pasar(0.1, Esfuerzo { sin_aire: true, ..Default::default() }); }
        assert!(!v.viva() && v.causa == "Te quedaste sin aire" && !Vida::default().comer(PAN));
    }
}
