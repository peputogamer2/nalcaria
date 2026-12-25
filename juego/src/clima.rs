//! El tiempo: frentes que pasan según la semilla y el reloj de la partida, lluvia o nieve según el lugar, y nieve que se junta en el suelo.
use crate::{bloques::*, genera::{Bioma, MAR}, muebles::{self, mueble, F}, mundo::Mundo};
use puelche::prelude::*;

/// Lado del mapa de alturas que evita que llueva bajo techo.
pub const LADO: i32 = 32;
/// Cuánto dura cada tramo del pronóstico, en segundos.
const TRAMO: f32 = 210.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pronostico { Auto, Despejado, Lluvia, Tormenta }
/// Qué tan cargado viene el cielo, de 0 a 1. Solo depende de la semilla y la hora: igual para todos en un mismo mundo.
pub fn frente(semilla: u64, t: f32) -> f32 {
    let (i, f) = ((t / TRAMO).floor(), (t / TRAMO).fract());
    let v = |k: i32| (hash2(semilla ^ 0xC11A, k, 7) % 1000) as f32 / 999.0;
    let k = i as i32;
    // los mundos nuevos parten despejados
    if k < 1 { return mezcla(0.0, v(1), f * f * (3.0 - 2.0 * f)); }
    mezcla(v(k), v(k + 1), f * f * (3.0 - 2.0 * f))
}
/// Desde qué carga empieza a precipitar en cada zona. Sobre 1 no llueve nunca.
fn umbral(b: Bioma) -> f32 {
    use Bioma::*;
    match b { Turbera | Alerzal | Chiloe | SelvaValdiviana | CampoDeHielo => 0.42, Arrayanes | PatagoniaNevada => 0.48, Araucania | BosqueDeLengas | Cordillera | Oceano | Andes | Torres => 0.54, Pradera | Playa | Volcan => 0.62, PalmarOcoa | ValleCentral | Estepa => 0.66, MatorralCentral => 0.7, Altiplano | Geiseres => 0.78, DesiertoFlorido => 0.86, DesiertoAtacama | Salar | MincheMapu | CiudadCesares | Confin | ValleLuna => 2.0 }
}
/// ¿Cae nieve en vez de lluvia?
pub fn nieva(b: Bioma, y: i32) -> bool { matches!(b, Bioma::PatagoniaNevada | Bioma::CampoDeHielo) || y > if matches!(b, Bioma::BosqueDeLengas | Bioma::Estepa | Bioma::Torres | Bioma::Turbera) { MAR + 34 } else if b == Bioma::Andes { 130 } else { MAR + 56 } }
pub fn capas(b: Bloque) -> u16 { if muebles::es(b, F::Nevada) { (estado(b) >> 2) + 1 } else { 0 } }
/// Capa de nieve de `n` octavos de bloque.
pub fn capa(n: u16) -> Bloque { con_estado(mueble(F::Nevada, 0), (n.clamp(1, 8) - 1) << 2) }

pub struct Clima {
    pub fijo: Pronostico,
    /// Lo que cae ahora donde está el jugador, de 0 a 1, y cuánto se cubrió el cielo.
    pub fuerza: f32, pub nubes: f32, pub nieve: bool,
    /// Fogonazo de un relámpago que se apaga.
    pub rayo: f32, trueno: f32, proximo: f32,
    /// Altura y tipo (0 lluvia, 1 nieve, 2 nada) de cada columna alrededor. Se rellena por franjas.
    pub mapa: Vec<f32>, pub origen: (i32, i32), fila: i32, reloj: f32, pub version: u32,
}
impl Default for Clima { fn default() -> Self { Clima { fijo: Pronostico::Auto, fuerza: 0.0, nubes: 0.0, nieve: false, rayo: 0.0, trueno: 0.0, proximo: 12.0, mapa: vec![], origen: (0, 0), fila: 0, reloj: 0.0, version: 0 } } }
impl Clima {
    /// Avanza el tiempo. Devuelve `true` cuando hay que tocar un trueno.
    pub fn pasar(&mut self, m: &mut Mundo, p: Vec3, t: f32, dt: f32, z: &mut Azar) -> bool {
        let (x, y, zz) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        let b = m.bioma(x, zz);
        let carga = match self.fijo { Pronostico::Auto => frente(m.gen.semilla, t), Pronostico::Despejado => 0.0, Pronostico::Lluvia => 0.78, Pronostico::Tormenta => 1.0 };
        let u = umbral(b);
        let k = 1.0 - (-dt * 0.35).exp();
        self.fuerza += (suave(u, u + 0.22, carga) - self.fuerza) * k;
        self.nubes += (suave(u - 0.22, u + 0.1, carga) - self.nubes) * k;
        if self.fuerza < 0.004 { self.fuerza = 0.0; }
        self.nieve = nieva(b, y);
        self.medir(m, x, zz);
        self.nevar(m, x, zz, dt, z);
        // tormenta eléctrica: el trueno llega un poco después de la luz
        self.rayo = (self.rayo - dt * 3.2).max(0.0);
        let mut suena = false;
        if self.trueno > 0.0 { self.trueno -= dt; suena = self.trueno <= 0.0; }
        if self.fuerza > 0.85 && !self.nieve { self.proximo -= dt; if self.proximo < 0.0 { self.proximo = z.entre(9.0, 34.0); self.rayo = 1.0; self.trueno = z.entre(0.5, 2.6); } }
        suena
    }
    /// Servidor: solo junta y derrite nieve cerca de un jugador.
    pub fn solo_nieve(&mut self, m: &mut Mundo, p: Vec3, t: f32, dt: f32, z: &mut Azar) {
        let (x, zz) = (p.x.floor() as i32, p.z.floor() as i32);
        let u = umbral(m.bioma(x, zz));
        self.fuerza = suave(u, u + 0.22, frente(m.gen.semilla, t));
        self.nevar(m, x, zz, dt, z);
    }
    fn medir(&mut self, m: &Mundo, x: i32, z: i32) {
        if self.fuerza <= 0.0 { self.mapa.clear(); return; }
        let nuevo = self.mapa.is_empty() || (x - self.origen.0 - LADO / 2).abs() > 3 || (z - self.origen.1 - LADO / 2).abs() > 3;
        if nuevo { self.origen = (x - LADO / 2, z - LADO / 2); self.mapa.resize((LADO * LADO * 4) as usize, 0.0); self.fila = 0; }
        // completo al moverse; si no, dos franjas por cuadro para notar los techos nuevos
        for _ in 0..if nuevo { LADO } else { 2 } {
            let j = self.fila;
            self.fila = (self.fila + 1) % LADO;
            for i in 0..LADO {
                let (a, b) = (self.origen.0 + i, self.origen.1 + j);
                let h = m.superficie(a, b);
                let bi = m.bioma(a, b);
                let k = ((j * LADO + i) * 4) as usize;
                self.mapa[k] = h as f32;
                self.mapa[k + 1] = if umbral(bi) > 1.0 { 2.0 } else { nieva(bi, h) as i32 as f32 };
            }
        }
        self.version = self.version.wrapping_add(1);
    }
    /// Junta o derrite nieve. Todo un lote en una sola columna del mapa, para rehacer una malla y no veinte.
    fn nevar(&mut self, m: &mut Mundo, x: i32, z: i32, dt: f32, az: &mut Azar) {
        self.reloj += dt;
        if self.reloj < 1.6 { return; }
        self.reloj = 0.0;
        let (cx, cz) = ((x >> 4) + az.entero(-2, 3), (z >> 4) + az.entero(-2, 3));
        if !m.cargada(cx * 16, cz * 16) { return; }
        let mut v = vec![];
        for _ in 0..70 {
            let (a, b) = (cx * 16 + az.entero(0, 16), cz * 16 + az.entero(0, 16));
            let bi = m.bioma(a, b);
            let mut y = m.superficie(a, b);
            if capas(m.leer(a, y - 1, b)) > 0 { y -= 1; }
            let (aqui, bajo) = (m.leer(a, y, b), m.leer(a, y - 1, b));
            let n = capas(aqui);
            if nieva(bi, y) {
                if self.fuerza < 0.15 { continue; }
                // de a poco y sin tapar puertas ni cultivos: hasta media cuadra de alto
                let tope = 2 + (hash2(m.gen.semilla ^ 0x9E, a >> 1, b >> 1) % 3) as u16;
                if n == 0 && (aqui == AIRE || matches!(aqui, HIERBA | COIRON)) && (muebles::sostiene(bajo) || def(bajo).forma == Figura::Hoja) && !liquido(bajo) { v.push(([a, y, b], capa(1))); }
                else if n > 0 && n < tope { v.push(([a, y, b], capa(n + 1))); }
            } else if n > 0 { v.push(([a, y, b], if n > 1 { capa(n - 1) } else { AIRE })); }
        }
        v.sort_by_key(|c| c.0); v.dedup_by_key(|c| c.0);
        if !v.is_empty() { m.poner(&v); }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn el_tiempo_cambia_y_parte_despejado() {
        assert!(frente(5, 1.0) < 0.05);
        let v: Vec<f32> = (0..4000).map(|i| frente(5, i as f32 * 10.0)).collect();
        assert!(v.windows(2).all(|w| (w[0] - w[1]).abs() < 0.12)); // sin saltos
        let llueve = |b: Bioma| v.iter().filter(|c| **c > umbral(b)).count() as f32 / v.len() as f32;
        assert!(llueve(Bioma::DesiertoAtacama) == 0.0 && llueve(Bioma::Chiloe) > llueve(Bioma::MatorralCentral) + 0.1 && llueve(Bioma::Pradera) > 0.1, "{} {}", llueve(Bioma::Chiloe), llueve(Bioma::Pradera));
    }
    #[test]
    fn capas_de_nieve() { for n in 1..=8 { assert_eq!(capas(capa(n)), n); assert_eq!(muebles::piezas(capa(n)).0[0].b[1], n as i8 * 2); } assert_eq!(capas(NIEVE), 0); }
}
