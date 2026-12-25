//! Modo Supervivencia: vida, hambre, aire y daño por caídas, lava y falta de comida.
use crate::bloques::*;

pub const MAX: f32 = 20.0;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vida { pub salud: f32, pub hambre: f32, pub aire: f32, cansancio: f32, reloj: f32, reloj_lava: f32, /// Destello rojo al recibir daño.
    pub golpe: f32, pub causa: &'static str }
impl Default for Vida { fn default() -> Self { Vida { salud: MAX, hambre: MAX, aire: 12.0, cansancio: 0.0, reloj: 0.0, reloj_lava: 0.0, golpe: 0.0, causa: "" } } }

/// Lo que pasó con el jugador en este cuadro.
#[derive(Default, Clone, Copy)]
pub struct Esfuerzo { pub camina: f32, pub corre: bool, pub salta: bool, pub nada: bool, pub caida: f32, pub sin_aire: bool, pub en_lava: bool }

/// Cuánta hambre quita cada cosa que se come.
pub fn comida(b: Bloque) -> f32 { match b { EMPANADA => 9.0, SOPAIPILLA => 6.0, PAN => 5.0, CURANTO => 14.0, PASTEL_CHOCLO => 12.0, COMPLETO | POROTOS_RIENDAS => 10.0, GUISO_QUINOA | MILCAO => 9.0, HUMITA | KUCHEN => 8.0, PAPAS_FRITAS => 6.0, PEBRE | FRUTILLA | TOMATE | MAIZ => 3.0, PAPA | ZAPALLO | POROTO | QUINOA | AJI | MERKEN => 1.0, CAZUELA => 10.0, CARNE_ASADA => 8.0, POLLO_ASADO => 7.0, PAN_TOSTADO => 7.0, HUEVO_FRITO => 4.0, JUGO | LECHE => 3.0, MATE | CARNE_CRUDA => 2.0, HUEVO | POLLO_CRUDO => 1.0, PARRA => 3.0, NALCA => 2.0, PINON => 4.0, COCHAYUYO => 3.0, RUMPA => 3.0, COPIHUE => 1.0, _ => 0.0 } }

impl Vida {
    pub fn viva(&self) -> bool { self.salud > 0.0 }
    pub fn herir(&mut self, d: f32, causa: &'static str) { if d > 0.0 && self.viva() { self.salud = (self.salud - d).max(0.0); self.golpe = 1.0; self.causa = causa; } }
    /// Come si tiene hambre. Devuelve si se comió.
    pub fn comer(&mut self, b: Bloque) -> bool { let c = comida(b); if c == 0.0 || self.hambre >= MAX - 0.5 { return false; } self.hambre = (self.hambre + c).min(MAX); self.cansancio = 0.0; true }
    pub fn curar(&mut self, n: f32) { self.salud = (self.salud + n).min(MAX); }
    pub fn pasar(&mut self, dt: f32, e: Esfuerzo) {
        if !self.viva() { return; }
        self.golpe = (self.golpe - dt * 2.5).max(0.0);
        // caer hasta tres bloques no duele
        if e.caida > 13.6 { self.herir(((e.caida * e.caida / 64.0) - 3.0).max(1.0).round(), "Te caíste de muy alto"); }
        self.cansancio += dt * 0.006 + e.camina * if e.corre { 0.034 } else if e.nada { 0.02 } else { 0.007 } + e.salta as i32 as f32 * 0.05;
        if self.cansancio >= 1.0 { self.cansancio -= 1.0; self.hambre = (self.hambre - 1.0).max(0.0); }
        self.aire = if e.sin_aire { self.aire - dt } else { (self.aire + dt * 6.0).min(12.0) };
        if self.aire < -1.0 { self.aire = 0.0; self.herir(2.0, "Te quedaste sin aire"); }
        if e.en_lava { self.reloj_lava -= dt; if self.reloj_lava <= 0.0 { self.reloj_lava = 0.5; self.herir(3.0, "La lava no perdona"); } } else { self.reloj_lava = 0.0; }
        // bien comido se recupera; con la guata vacía se debilita, pero el hambre sola no mata
        self.reloj += dt;
        if self.reloj > 3.5 {
            self.reloj = 0.0;
            if self.hambre >= 15.0 && self.salud < MAX { self.salud = (self.salud + 1.0).min(MAX); self.cansancio += 0.45; }
            else if self.hambre <= 0.0 && self.salud > 2.0 { self.herir(1.0, "El hambre te ganó"); }
        }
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
        assert!(v.hambre == 0.0 && v.salud == 2.0); // diez minutos corriendo sin comer: débil, pero vivo
        assert!(v.comer(EMPANADA) && v.comer(EMPANADA) && !v.comer(ROCA));
        for _ in 0..300 { v.pasar(0.1, Esfuerzo::default()); }
        assert!(v.salud > 5.0);
        let mut v = Vida::default();
        for _ in 0..600 { v.pasar(0.1, Esfuerzo { sin_aire: true, ..Default::default() }); }
        assert!(!v.viva() && v.causa == "Te quedaste sin aire" && !Vida::default().comer(PAN));
    }
}
