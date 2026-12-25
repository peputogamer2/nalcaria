//! Generación del mundo: cada columna de 16x16 se crea sola, sin mirar a sus vecinas,
//! y el resultado depende únicamente de la semilla.
use crate::{aldeas::{self, Aldea, Zona}, bloques::*};
use puelche::prelude::*;
use std::{collections::HashMap, sync::{Arc, Mutex}};

pub const ANCHO: usize = 16;
pub const ALTO: usize = 240;
pub const MAR: i32 = 64;
/// Nivel del agua en las lagunas de los Andes.
pub const LAGUNA: i32 = 84;
pub type Bloques = Vec<Bloque>;
pub fn indice(x: usize, y: usize, z: usize) -> usize { y * 256 + z * 16 + x }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Bioma { Oceano, Playa, Pradera, DesiertoFlorido, Salar, SelvaValdiviana, BosqueDeLengas, Araucania, Estepa, PatagoniaNevada, Cordillera, Volcan,
    DesiertoAtacama, Altiplano, MatorralCentral, ValleCentral, Chiloe, Arrayanes, CampoDeHielo, MincheMapu, CiudadCesares,
    Andes, ValleLuna, PalmarOcoa, Alerzal, Turbera, Torres, Geiseres, Confin }
impl Bioma {
    /// De vuelta desde su número; lo desconocido es pradera.
    pub fn de(n: u8) -> Bioma { use Bioma::*; const T: [Bioma; 29] = [Oceano, Playa, Pradera, DesiertoFlorido, Salar, SelvaValdiviana, BosqueDeLengas, Araucania, Estepa, PatagoniaNevada, Cordillera, Volcan, DesiertoAtacama, Altiplano, MatorralCentral, ValleCentral, Chiloe, Arrayanes, CampoDeHielo, MincheMapu, CiudadCesares, Andes, ValleLuna, PalmarOcoa, Alerzal, Turbera, Torres, Geiseres, Confin]; T.get(n as usize).copied().unwrap_or(Pradera) }
    pub fn nombre(self) -> &'static str {
        match self { Bioma::Oceano => "Océano", Bioma::Playa => "Playa", Bioma::Pradera => "Pradera", Bioma::DesiertoFlorido => "Desierto florido", Bioma::Salar => "Salar", Bioma::SelvaValdiviana => "Selva valdiviana",
            Bioma::BosqueDeLengas => "Bosque de lengas", Bioma::Araucania => "Araucanía", Bioma::Estepa => "Estepa", Bioma::PatagoniaNevada => "Patagonia nevada", Bioma::Cordillera => "Cordillera", Bioma::Volcan => "Volcán",
            Bioma::DesiertoAtacama => "Desierto de Atacama", Bioma::Altiplano => "Altiplano", Bioma::MatorralCentral => "Matorral central", Bioma::ValleCentral => "Valle central", Bioma::Chiloe => "Chiloé", Bioma::Arrayanes => "Bosque de arrayanes", Bioma::CampoDeHielo => "Campo de hielo", Bioma::MincheMapu => "Minche Mapu", Bioma::CiudadCesares => "Ciudad de los Césares",
            Bioma::Andes => "Los Andes", Bioma::ValleLuna => "Valle de la Luna", Bioma::PalmarOcoa => "Palmar de Ocoa", Bioma::Alerzal => "Alerzal", Bioma::Turbera => "Turbera", Bioma::Torres => "Torres del Paine", Bioma::Geiseres => "Géiseres del Tatio", Bioma::Confin => "El Confín" }
    }
}
#[derive(Clone, Copy)]
pub struct Punto { pub alto: i32, pub bioma: Bioma, pub temp: f32, pub hum: f32, pub(crate) crater: bool, pub(crate) colada: bool, /// Fondo de una laguna de altura: se llena hasta [`LAGUNA`].
    pub(crate) laguna: bool, /// 1 dentro del terreno de un pueblo.
    pub pueblo: f32 }
/// Último pueblo consultado: evita buscarlo de nuevo por cada bloque.
#[derive(Default)]
pub struct Memo(Option<((i32, i32), Option<Arc<Aldea>>)>);
/// Versión actual del generador. Las partidas viejas conservan la suya para que el mapa no cambie.
/// 4: Los Andes, seis biomas más, quebradas, lugares sueltos y mundo más alto.
/// 3: aldeas con la separación de Minecraft, baúles con cosas y pirquenes. Cada mundo sigue con la versión con que nació.
pub const VERSION: u32 = 4;

pub struct Columna { pub b: Bloques, pub tinte: [u16; 256], pub bioma: [Bioma; 256] }

pub struct Generador { pub semilla: u64, pub version: u32, pub(crate) sitios: crate::estructuras::Sitios, aldeas: Mutex<HashMap<(i32, i32), Option<Arc<Aldea>>>>, cont: Ruido, pub(crate) mont: Ruido, pub(crate) detalle: Ruido, clima: Ruido, cueva_a: Ruido, cueva_b: Ruido, pub(crate) rio: Ruido }

impl Generador {
    pub fn nuevo(semilla: u64) -> Generador { Self::con_version(semilla, VERSION) }
    pub fn con_version(semilla: u64, version: u32) -> Generador {
        let r = |k: u64| Ruido::nuevo(revolver(semilla).wrapping_add(k));
        Generador { semilla, version, sitios: Mutex::default(), aldeas: Mutex::default(), cont: r(1), mont: r(2), detalle: r(3), clima: r(4), cueva_a: r(5), cueva_b: r(6), rio: r(7) }
    }
    /// Cono volcánico cercano: (altura extra, está en el cráter, cercanía 0..1).
    fn volcan(&self, x: f32, z: f32) -> (f32, bool, f32, bool) {
        const G: f32 = 620.0;
        let (gx, gz) = ((x / G).floor() as i32, (z / G).floor() as i32);
        let h = hash2(self.semilla ^ 0x70C4, gx, gz);
        if h % 100 >= 45 { return (0.0, false, 0.0, false); }
        let f = |s: u32| (h >> s & 1023) as f32 / 1023.0;
        let (cx, cz, r) = ((gx as f32 + 0.25 + 0.5 * f(8)) * G, (gz as f32 + 0.25 + 0.5 * f(18)) * G, 85.0 + 40.0 * f(28));
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt() + self.detalle.d2(x / 30.0, z / 30.0) * 6.0;
        if d > r { return (0.0, false, 0.0, false); }
        // colada: un río de lava angosto que baja serpenteando por la ladera
        let ang = (z - cz).atan2(x - cx) - f(38) * std::f32::consts::TAU + (d * 0.07).sin() * 0.22;
        let ang = (ang + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let colada = self.version > 1 && ang.abs() * d < 2.4 && (12.0..r * 0.72).contains(&d);
        let k = 1.0 - d / r;
        let alto = r * 0.92;
        if d < 13.0 { (alto * (1.0 - 13.0 / r).powf(1.7) - (13.0 - d) * 1.3, d < 9.0, k, colada) } else { (alto * k.powf(1.7), false, k, colada) }
    }
    fn celda(&self) -> i32 { if self.version < 3 { aldeas::CELDA } else { 544 } }
    /// El pueblo de una celda de la grilla, si hay. Solo depende de la semilla.
    pub fn aldea(&self, gx: i32, gz: i32) -> Option<Arc<Aldea>> {
        if self.version < 2 || self.version >= 100 { return None; }
        if let Some(a) = self.aldeas.lock().unwrap().get(&(gx, gz)) { return a.clone(); }
        let h = hash2(self.semilla ^ 0xA1DE, gx, gz);
        let g = self.celda();
        // cada 34 trozos de 16 bloques, al azar dentro de su casilla, igual que en Minecraft
        let en = |s: u32| if self.version < 3 { g * 9 / 20 + (h >> s & 63) as i32 * g / 640 } else { 170 + (h >> s & 63) as i32 * 13 / 4 };
        let (x, z) = (gx * g + en(8), gz * g + en(20));
        let r = (|| {
            if self.version < 3 && h % 100 >= 78 { return None; }
            let c = self.crudo(x, z);
            // en bosques cerrados, salares y hielos no se funda nada
            if self.version > 2 && matches!(c.bioma, Bioma::SelvaValdiviana | Bioma::BosqueDeLengas | Bioma::CampoDeHielo | Bioma::Salar | Bioma::Arrayanes | Bioma::Alerzal | Bioma::Turbera | Bioma::Torres | Bioma::Andes | Bioma::ValleLuna | Bioma::Geiseres) { return None; }
            let zona = aldeas::zona_de(c.bioma)?;
            let (mut min, mut max, mut suma) = (999, 0, 0);
            for (dx, dz) in [(0, 0), (-40, -50), (0, -50), (40, -50), (-40, 0), (40, 0), (-40, 50), (0, 50), (40, 50)] { let p = self.crudo(x + dx, z + dz); if matches!(p.bioma, Bioma::Volcan | Bioma::Andes | Bioma::Torres) { return None; } min = min.min(p.alto); max = max.max(p.alto); suma += p.alto; }
            let media = suma / 9;
            if min < MAR - 9 || max - min > 34 || media < MAR - 1 { return None; }
            let costa = zona != Zona::Norte && media <= MAR + 20;
            Some(Arc::new(Aldea::nueva(x, z, if costa { MAR + 2 } else { media.max(MAR + 2) }, c.bioma, costa, h)))
        })();
        self.aldeas.lock().unwrap().insert((gx, gz), r.clone());
        r
    }
    fn aldea_en(&self, x: i32, z: i32, m: &mut Memo) -> Option<Arc<Aldea>> {
        let c = (x.div_euclid(self.celda()), z.div_euclid(self.celda()));
        match &m.0 { Some((k, a)) if *k == c => a.clone(), _ => { let a = self.aldea(c.0, c.1); m.0 = Some((c, a.clone())); a } }
    }
    /// Pueblo más cercano a un punto, mirando las celdas vecinas.
    pub fn aldea_cercana(&self, x: i32, z: i32, celdas: i32) -> Option<Arc<Aldea>> {
        let c = (x.div_euclid(self.celda()), z.div_euclid(self.celda()));
        (-celdas..=celdas).flat_map(|j| (-celdas..=celdas).map(move |i| (i, j))).filter_map(|(i, j)| self.aldea(c.0 + i, c.1 + j)).min_by_key(|a| { let (dx, dz) = ((a.x - x) as i64, (a.z - z) as i64); dx * dx + dz * dz })
    }
    /// Altura y bioma de un punto del mapa, con los pueblos ya considerados.
    pub fn punto(&self, x: i32, z: i32) -> Punto { self.punto_con(x, z, &mut Memo::default()) }
    fn punto_con(&self, x: i32, z: i32, m: &mut Memo) -> Punto {
        if self.version >= 100 { return crate::dimension::punto(self, x, z); }
        let mut p = self.crudo(x, z);
        if self.version < 2 { return p; }
        if let Some(a) = self.aldea_en(x, z, m) {
            let h = a.altura(x, z, p.alto as f32) as i32;
            p.pueblo = a.plano(x, z);
            if h != p.alto || p.pueblo > 0.5 {
                p.alto = h.clamp(6, self.tope()); p.colada = false; p.laguna = false;
                p.bioma = if p.alto < MAR - 1 { Bioma::Oceano } else { a.bioma };
            }
        }
        p
    }
    pub(crate) fn cont_en(&self, x: f32, z: f32) -> f32 { self.cont.capas2(x, z, 3) * 1.4 }
    /// Lo más alto que llega el suelo: los mundos de antes conservan su techo.
    fn tope(&self) -> i32 { if self.version < 4 { 178 } else { ALTO as i32 - 12 } }
    /// Los cuernos de granito: tres torres juntas, en algunas casillas de la Patagonia. (altura extra, cercanía)
    fn torres(&self, x: f32, z: f32) -> (f32, f32) {
        const G: f32 = 760.0; let (gx, gz) = ((x / G).floor() as i32, (z / G).floor() as i32); let h = hash2(self.semilla ^ 0x7033, gx, gz); if h % 100 >= 60 { return (0.0, 0.0); }
        let f = |s: u32| (h >> s & 1023) as f32 / 1023.0; let (cx, cz) = ((gx as f32 + 0.25 + 0.5 * f(8)) * G, (gz as f32 + 0.25 + 0.5 * f(18)) * G);
        let d = v2(x - cx, z - cz).largo(); if d > 120.0 { return (0.0, 0.0); }
        let n = self.detalle.d2(x / 13.0, z / 13.0); let mut a = 26.0 * suave(120.0, 40.0, d);
        for (k, (dx, dz, alto, r)) in [(0.0f32, 0.0f32, 104.0f32, 15.0f32), (30.0, 9.0, 88.0, 13.0), (-29.0, 14.0, 76.0, 13.0), (8.0, 42.0, 48.0, 17.0)].into_iter().enumerate() { let e = v2(x - cx - dx, (z - cz - dz) * if k % 2 == 0 { 1.25 } else { 1.0 }).largo() + n * 3.5; a = a.max(26.0 + (alto + n * 6.0) * suave(r, r * 0.55, e)); }
        (a, suave(120.0, 78.0, d))
    }
    fn crudo(&self, xi: i32, zi: i32) -> Punto {
        let (x, z) = (xi as f32 + 0.5, zi as f32 + 0.5);
        let c = self.cont.capas2(x / 620.0, z / 620.0, 5) * 1.5 + 0.12;
        let temp = self.clima.capas2(x / 780.0 + 40.0, z / 780.0, 3) * 1.5;
        let hum = self.clima.capas2(x / 640.0 - 90.0, z / 640.0 + 55.0, 3) * 1.5;
        let tierra = suave(-0.08, 0.16, c);
        let base = if c < 0.0 { mezcla(-2.0, -34.0, suave(0.0, -0.55, c)) } else { 1.5 + 11.0 * suave(0.0, 0.5, c) };
        let zona = suave(0.02, 0.5, self.mont.capas2(x / 900.0 + 7.0, z / 900.0, 2) * 1.5);
        let lomas = self.detalle.capas2(x / 130.0, z / 130.0, 4);
        let salar = suave(0.18, 0.3, temp) * suave(-0.22, -0.34, hum) * tierra * (1.0 - zona);
        let mut h = MAR as f32 + base + lomas * (4.0 + 9.0 * tierra) * (1.0 - 0.96 * salar);
        if zona > 0.0 && tierra > 0.0 {
            h += (self.mont.crestas2(x / 330.0, z / 330.0, 5) * 1.25 - 0.18).max(0.0) * 104.0 * zona * tierra;
        }
        let v2 = self.version > 1;
        // altiplano: meseta alta y pareja; dunas en el desierto absoluto
        let meseta = if v2 { suave(0.06, 0.2, temp) * suave(0.06, -0.06, hum) * suave(0.02, 0.14, zona) * tierra } else { 0.0 };
        if meseta > 0.0 { h = mezcla(h, MAR as f32 + 44.0 + lomas * 9.0, meseta * 0.93); }
        let duna = if v2 { suave(0.12, 0.22, temp) * suave(-0.12, -0.24, hum) * tierra * (1.0 - zona) * (1.0 - salar) } else { 0.0 };
        if duna > 0.0 { h += (1.0 - (self.detalle.d2(x / 58.0 + 9.0, z / 34.0)).abs() * 1.6).max(0.0).powi(2) * 15.0 * duna; }
        // ríos: serpientes angostas donde el ruido cruza el cero
        let r = self.rio.capas2(x / 420.0, z / 420.0, 3).abs();
        let cauce = suave(0.045, 0.012, r) * suave(120.0, 84.0, h) * tierra;
        h = mezcla(h, MAR as f32 - 4.0, cauce);
        let (vh, crater, cerca, colada) = self.volcan(x, z);
        let volcan = cerca * tierra;
        h += vh * tierra;
        // la cordillera grande: un cordón largo de norte a sur, con cumbres que pasan los 200 metros
        let v4 = self.version > 3; let (mut andes, mut torre, mut luna) = (0.0, 0.0, 0.0); let mut laguna = false;
        if v4 {
            let eje = (self.mont.capas2(x / 1700.0 + 31.0, z / 5200.0 + 4.0, 2) * 1.5 + self.detalle.d2(x / 210.0, z / 210.0) * 0.05).abs();
            andes = suave(0.21, 0.09, eje) * tierra * (1.0 - cerca);
            if andes > 0.0 {
                // valles anchos y planos entre cordones filudos: el ruido torcido evita que todo quede redondo
                let (wx, wz) = (x + self.detalle.d2(x / 150.0, z / 150.0 + 40.0) * 44.0, z + self.detalle.d2(x / 150.0 + 70.0, z / 150.0) * 44.0);
                let c = self.mont.crestas2(wx / 380.0 + 11.0, wz / 460.0, 4); let alza = ((c - 0.34) / 0.52).clamp(0.0, 1.15);
                let filo = self.mont.crestas2(wx / 96.0 + 5.0, wz / 96.0, 3); let grano = self.detalle.d2(x / 17.0, z / 17.0);
                let mut q = LAGUNA as f32 + 3.0 + (lomas + 0.5).max(0.0) * 6.0 + alza.powf(1.22) * 112.0 + (filo - 0.30) * 52.0 * suave(0.10, 0.55, alza) + grano * 3.0 * suave(0.1, 0.3, alza);
                // la roca se quiebra en paredones y repisas
                let paso = 15.0 + self.detalle.d2(x / 90.0, z / 90.0 + 9.0) * 5.0; let k = q / paso; let f = k.fract(); let pared = suave(0.14, 0.40, alza) * 0.72; q = mezcla(q, (k.floor() + suave(0.52, 0.80, f) * 0.86 + f * 0.14) * paso, pared);
                h = mezcla(h, q, andes); if andes > 0.93 { h = h.max(LAGUNA as f32 + 1.0); }
                let hoya = suave(0.16, 0.46, self.rio.d2(x / 120.0 + 17.0, z / 120.0)) * suave(0.10, 0.0, alza) * suave(0.95, 0.995, andes);
                if hoya > 0.06 { h = (LAGUNA as f32 + 0.9 - hoya * 13.0).min(h); laguna = (h as i32) < LAGUNA; }
            }
            let (t, k) = self.torres(x, z); let frio = suave(-0.10, -0.22, temp) * suave(0.10, -0.02, hum) * tierra * (1.0 - andes); if t > 0.0 && frio > 0.0 { h = h.min(MAR as f32 + 34.0) + t * frio; torre = k * frio; }
            // sal y greda talladas por el viento
            luna = duna * suave(0.16, 0.34, self.rio.d2(x / 340.0 + 20.0, z / 340.0)); if luna > 0.0 { h += (self.mont.crestas2(x / 62.0, z / 40.0, 3) - 0.35).max(0.0) * 46.0 * luna; }
        }
        let alto = (h as i32).clamp(6, self.tope());
        let borde = self.detalle.d2(x / 22.0, z / 22.0) * 0.04; // límites irregulares entre biomas
        let (t, u) = (temp + borde, hum - borde);
        let bioma = if alto < MAR - 1 { Bioma::Oceano }
            else if volcan > 0.1 { Bioma::Volcan }
            else if andes > 0.42 && alto > MAR + 8 { Bioma::Andes }
            else if torre > 0.35 { Bioma::Torres }
            else if luna > 0.45 { Bioma::ValleLuna }
            else if v4 && meseta > 0.5 && self.rio.d2(x / 190.0 + 33.0, z / 190.0) > 0.40 { Bioma::Geiseres }
            else if v4 && alto > MAR + 2 && u > 0.2 && t < 0.0 && t > -0.30 && self.rio.d2(x / 230.0 + 12.0, z / 230.0 + 5.0) > 0.30 { if t < -0.12 { Bioma::Turbera } else { Bioma::Alerzal } }
            else if v4 && alto > MAR + 2 && u <= 0.2 && u > -0.12 && t > -0.03 && t <= 0.12 && self.rio.d2(x / 240.0 + 77.0, z / 240.0) > 0.38 { Bioma::PalmarOcoa }
            else if alto as f32 > 116.0 + t * 18.0 + borde * 90.0 { Bioma::Cordillera }
            else if alto <= MAR + 2 && (c < 0.12 || cauce > 0.1) { Bioma::Playa }
            else if salar > 0.6 { Bioma::Salar }
            else if v2 && meseta > 0.5 { Bioma::Altiplano }
            else if v2 && t > 0.12 && u < -0.15 { Bioma::DesiertoAtacama }
            else if t > 0.12 && u < 0.02 { Bioma::DesiertoFlorido }
            else if v2 && t < -0.32 && u > 0.03 { Bioma::CampoDeHielo }
            else if t < -0.32 { Bioma::PatagoniaNevada }
            else if v2 && u > 0.2 && t > -0.08 && self.rio.d2(x / 210.0 + 60.0, z / 210.0) > 0.42 { Bioma::Arrayanes }
            else if v2 && u > 0.2 && t > -0.08 && t < 0.1 { Bioma::Chiloe }
            else if v2 && u <= 0.2 && u > -0.12 && t > -0.03 { if self.rio.d2(x / 260.0, z / 260.0 + 90.0) > 0.0 { Bioma::ValleCentral } else { Bioma::MatorralCentral } }
            else if u > 0.2 { if t < -0.08 { Bioma::BosqueDeLengas } else { Bioma::SelvaValdiviana } }
            else if t < -0.1 { if u < -0.08 { Bioma::Estepa } else { Bioma::BosqueDeLengas } }
            else if u > 0.0 || t < 0.0 { Bioma::Araucania }
            else { Bioma::Pradera };
        Punto { alto, bioma, temp, hum, crater: crater && tierra > 0.9, colada: colada && tierra > 0.9, laguna, pueblo: 0.0 }
    }
    fn tinte(p: &Punto) -> u16 {
        let seco = suave(0.15, -0.35, p.hum);
        let frio = suave(0.0, -0.45, p.temp);
        let v = v3(0.45, 0.58, 0.31).mezcla(v3(0.70, 0.64, 0.38), seco).mezcla(v3(0.44, 0.55, 0.45), frio * 0.8).mezcla(v3(0.33, 0.50, 0.28), suave(0.15, 0.45, p.hum) * 0.8);
        color565(v)
    }
    /// Las bocas de cueva solo se abren en ciertas zonas, así los bosques no quedan llenos de hoyos.
    fn boca(&self, x: i32, z: i32) -> f32 { self.rio.d2(x as f32 / 70.0 + 300.0, z as f32 / 70.0) }

    /// Pirquén abandonado: una galería chica con vigas, rieles y un baúl en cada punta. Uno por casilla de 112 bloques, a veces.
    fn pirquen(&self, cx: i32, cz: i32, puntos: &[Punto; 256], b: &mut [Bloque]) {
        const G: i32 = 112;
        let (ox, oz) = (cx * 16, cz * 16);
        for gz in (oz - 30).div_euclid(G)..=(oz + 45).div_euclid(G) { for gx in (ox - 30).div_euclid(G)..=(ox + 45).div_euclid(G) {
            let h = hash2(self.semilla ^ 0x9149, gx, gz);
            if h % 100 >= 62 { continue; }
            let (px, pz, py, de_x) = (gx * G + 30 + (h >> 8 & 31) as i32, gz * G + 30 + (h >> 16 & 31) as i32, 16 + (h >> 24 & 15) as i32, h >> 40 & 1 == 1);
            let baul = crate::muebles::mueble(crate::muebles::F::Baul, (h >> 44 & 3) as u16);
            for z in 0..16 { for x in 0..16 {
                let (dx, dz) = (ox + x - px, oz + z - pz); let (l, w) = if de_x { (dx, dz) } else { (dz, dx) };
                // la galería principal, y un ramal a cada lado
                let ramal = (l - 7).abs() <= 1 && (1..=13).contains(&w) || (l + 9).abs() <= 1 && (-11..=-1).contains(&w);
                if !(l.abs() <= 23 && w.abs() <= 1 || ramal) || puntos[(z * 16 + x) as usize].alto < py + 9 { continue; }
                let (l, w) = if w.abs() > 1 { (w, if w > 0 { l - 7 } else { l + 9 }) } else { (l, w) };
                let k = hash2(h, ox + x, oz + z);
                let i = |y: i32| indice(x as usize, y as usize, z as usize);
                for y in 0..3 { b[i(py + y)] = AIRE; }
                if !solido(b[i(py - 1)]) { b[i(py - 1)] = TABLAS_ULMO; } else if k % 5 < 2 { b[i(py - 1)] = RIPIO; }
                if l.rem_euclid(6) == 3 { if w.abs() == 1 { b[i(py)] = TRONCO_ULMO; b[i(py + 1)] = TRONCO_ULMO; } b[i(py + 2)] = TABLAS_ULMO; }
                else if w == 0 { if k % 7 > 0 { b[i(py)] = if de_x == (dx.abs() > dz.abs() || dz.abs() <= 1) { RIEL_CRUZADO } else { RIEL }; } if l.rem_euclid(12) == 0 { b[i(py + 2)] = FAROL; } }
                else if k % 23 == 0 { b[i(py + 2)] = TELARANA; }
                if w == 1 && (l == 21 || l == -21) { b[i(py)] = crate::muebles::nuevo(baul, (h >> 50 & 3) as u16); }
                if w == -1 && k % 11 == 0 && py > 4 { b[i(py + 3)] = [VETA_CARBON, VETA_COBRE, VETA_HIERRO, VETA_PLATA, VETA_ORO][[0, 0, 1, 1, 2, 2, 3, 4][(k >> 9 & 7) as usize]]; }
            } }
        } }
    }
    pub fn columna(&self, cx: i32, cz: i32) -> Columna {
        if self.version >= 100 { return crate::dimension::columna(self, cx, cz); }
        let (ox, oz) = (cx * 16, cz * 16);
        let mut memo = Memo::default();
        let puntos: [Punto; 256] = std::array::from_fn(|i| self.punto_con(ox + (i % 16) as i32, oz + (i / 16) as i32, &mut memo));
        let max = puntos.iter().map(|p| p.alto).max().unwrap();
        let mut b = vec![AIRE; 256 * ALTO];
        // Cuevas: se calculan cada 4 bloques y se interpolan; 40 veces menos trabajo que bloque a bloque.
        let ny = max as usize / 4 + 2;
        let mut red = vec![[0f32; 3]; 25 * ny];
        for j in 0..ny { for k in 0..5 { for i in 0..5 {
            let (x, y, z) = ((ox + i as i32 * 4) as f32, j as f32 * 4.0, (oz + k as i32 * 4) as f32);
            red[j * 25 + k * 5 + i] = [self.cueva_a.capas3(x / 62.0, y / 40.0, z / 62.0, 2), self.cueva_b.capas3(x / 62.0, y / 40.0, z / 62.0, 2), self.cueva_a.d3(x / 84.0 + 50.0, y / 46.0, z / 84.0)];
        } } }
        // por cada pilar se mezcla una sola vez a lo ancho; después cada bloque solo mezcla a lo alto y a lo hondo
        let mut pilar = vec![[[0f32; 3]; 2]; ny];
        let v4 = self.version > 3;
        let tajo: Vec<Option<(f32, i32)>> = if v4 { (0..256).map(|i| if puntos[i].pueblo > 0.0 || puntos[i].alto <= MAR + 2 { None } else { crate::estructuras::quebrada(self, ox + (i % 16) as i32, oz + (i / 16) as i32) }).collect() } else { vec![] };
        // lo empinado se ve pelado: roca a la vista donde el suelo sube más de dos bloques por paso
        let empinado = |x: usize, z: usize| { let q = |x: usize, z: usize| puntos[z * 16 + x].alto; let (x0, x1, z0, z1) = (x.saturating_sub(1), (x + 1).min(15), z.saturating_sub(1), (z + 1).min(15)); ((q(x1, z) - q(x0, z)).abs() as f32 / (x1 - x0) as f32).max((q(x, z1) - q(x, z0)).abs() as f32 / (z1 - z0) as f32) };
        let mut az = Azar::nuevo(hash2(self.semilla ^ 0xB10C, cx, cz));
        for z in 0..16 { for x in 0..16 {
            let p = &puntos[z * 16 + x];
            let (wx, wz, h) = (ox + x as i32, oz + z as i32, p.alto);
            let boca = self.boca(wx, wz) > 0.28 && h > MAR + 3 && p.pueblo == 0.0;
            let ruido = self.detalle.d2(wx as f32 / 9.0, wz as f32 / 9.0);
            let fondo = 3 + (ruido * 1.6) as i32;
            let nieve = 124.0 + p.temp * 40.0 + ruido * 5.0;
            // en lo empinado la lava cubre también el escalón: si no, la colada se ve como cubos sueltos
            let salto = if p.colada && p.bioma == Bioma::Volcan { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(i, k)| { let (a, b) = (x as i32 + i, z as i32 + k); if (0..16).contains(&a) && (0..16).contains(&b) { let q = &puntos[(b * 16 + a) as usize]; (q.alto, q.colada) } else { let q = self.punto_con(wx + i, wz + k, &mut memo); (q.alto, q.colada) } }).filter(|q| q.1).map(|q| h - q.0).max().unwrap_or(0).clamp(1, 24) } else { 1 };
            let pendiente = if v4 { empinado(x, z) } else { 0.0 };
            { let (i, k, u) = (x / 4, z / 4, (x % 4) as f32 / 4.0); for (j, p) in pilar.iter_mut().enumerate() { let q = |a: usize, c: usize| &red[j * 25 + (k + c) * 5 + i + a]; for c in 0..2 { let (a, b) = (q(0, c), q(1, c)); p[c] = std::array::from_fn(|n| mezcla(a[n], b[n], u)); } } }
            let hondo = (z % 4) as f32 / 4.0;
            for y in 0..=h {
                let prof = h - y;
                let mut q = if y <= (hash2(self.semilla, wx, wz ^ y) % 3) as i32 { CIMIENTO } else {
                    match p.bioma {
                        Bioma::Volcan => if p.crater && prof < 3 { if self.version > 1 || prof == 0 { LAVA } else { BASALTO } } else if p.colada && prof < salto.max(2) { if prof < salto { LAVA } else { BASALTO } } else if prof < 2 && ruido > 0.1 { CENIZA } else { BASALTO },
                        Bioma::Andes => { // pasto y ripio abajo, roca en bandas en lo empinado, nieve en las repisas de arriba y hielo azul en las hoyas altas
                            let linea = 131.0 + p.temp * 22.0 + ruido * 9.0; let al = h as f32;
                            let roca = { let b = (y as f32 + ruido * 3.0 + (wx as f32 * 0.021).sin() * 9.0 + (wz as f32 * 0.017).cos() * 7.0) as i32; match b.rem_euclid(46) { 0..=2 => GREDA_ROJA, 3..=5 => GREDA, 17..=23 => GRANITO, 31..=33 => BASALTO, _ => ROCA } };
                            if p.laguna { if prof < 2 { RIPIO } else { ROCA } }
                            else if al > linea && pendiente < 1.6 + suave(linea, linea + 45.0, al) * 2.2 { if prof < 3 { NIEVE } else { roca } }
                            else if al > linea - 16.0 && pendiente < 1.2 && self.rio.d2(wx as f32 / 60.0, wz as f32 / 60.0) > 0.25 { if prof < 5 { HIELO_AZUL } else { roca } }
                            else if pendiente > 1.7 { roca }
                            else if al < 122.0 + ruido * 8.0 { if prof == 0 { if ruido > 0.62 { RIPIO } else { PASTO } } else if prof < 3 { TIERRA } else { roca } }
                            else if prof == 0 && ruido > -0.1 { RIPIO } else { roca } }
                        Bioma::Torres => if h > MAR + 58 { if y > MAR + 96 + (ruido * 5.0) as i32 { BASALTO } else { GRANITO } } else if pendiente > 2.2 { GRANITO } else if prof == 0 { if h > MAR + 40 || ruido > 0.5 { RIPIO } else { PASTO } } else if prof < 4 { TIERRA } else { ROCA },
                        Bioma::ValleLuna => if prof == 0 && (pendiente < 0.9 && ruido > 0.1) { SAL } else if prof < 40 { match (y + (ruido * 1.6) as i32).rem_euclid(13) { 0..=4 => GREDA_ROJA, 5..=8 => GREDA, 9 | 10 => GREDA_CLARA, _ => GREDA_ROJA } } else { ROCA },
                        Bioma::Geiseres => if prof == 0 { if ruido > 0.62 && pendiente < 1.0 { FUMAROLA } else if ruido > 0.25 { SAL } else if ruido > -0.2 { RIPIO } else { GREDA_CLARA } } else if prof < 4 { GREDA_CLARA } else { ROCA },
                        Bioma::Turbera => if prof < 5 { if prof == 0 && ruido < -0.45 { MUSGO } else { TURBA } } else { ROCA },
                        Bioma::Alerzal if prof == 0 => if ruido > 0.1 { MUSGO } else { PASTO },
                        Bioma::Cordillera => if prof < 2 && h as f32 > nieve { NIEVE } else if prof < 2 && ruido > 0.45 { RIPIO } else { ROCA },
                        _ if prof > fondo => if matches!(p.bioma, Bioma::DesiertoFlorido | Bioma::DesiertoAtacama) && prof < 26 { if (y + (ruido * 2.0) as i32).rem_euclid(9) < 3 { GREDA_CLARA } else { GREDA } } else if y < 22 && ruido > 0.0 { BASALTO } else { ROCA },
                        Bioma::Oceano => if h < MAR - 14 && ruido > 0.0 { RIPIO } else { ARENA },
                        Bioma::Playa => if p.temp < -0.2 { RIPIO } else { ARENA },
                        Bioma::Salar => SAL,
                        Bioma::DesiertoFlorido => if h > MAR + 16 { GREDA } else { ARENA },
                        Bioma::DesiertoAtacama => if prof < 9 && ruido > -0.5 { ARENA } else { GREDA_CLARA },
                        Bioma::Altiplano => if prof == 0 { if ruido > 0.5 { RIPIO } else { PASTO } } else { TIERRA },
                        Bioma::CampoDeHielo => if prof < 1 && ruido > 0.2 { NIEVE } else { HIELO_AZUL },
                        Bioma::PatagoniaNevada => if prof == 0 { NIEVE } else { TIERRA },
                        Bioma::SelvaValdiviana if prof == 0 && ruido > 0.55 => MUSGO,
                        _ => if prof == 0 { PASTO } else { TIERRA },
                    }
                };
                let techo = if boca { 0 } else if p.pueblo > 0.0 { 14 } else { 5 };
                if y > 2 && prof >= techo && (h > MAR + 1 || prof > 8) {
                    let (j, v) = (y as usize / 4, (y % 4) as f32 / 4.0); let (a, b) = (&pilar[j], &pilar[j + 1]);
                    let m: [f32; 3] = std::array::from_fn(|n| mezcla(mezcla(a[0][n], b[0][n], v), mezcla(a[1][n], b[1][n], v), hondo));
                    let ancho = 0.075 + 0.03 * suave(60.0, 20.0, y as f32);
                    let tubo = m[0] * m[0] + m[1] * m[1] < ancho * ancho;
                    let sala = m[2] > mezcla(0.42, 0.62, suave(20.0, 62.0, y as f32));
                    if tubo || sala { q = if self.version > 1 { if y <= 9 { LAVA } else { AIRE } } else if y <= 5 { LAVA } else { AIRE }; }
                }
                if let Some(Some((e, fondo))) = tajo.get(z * 16 + x) { // más angosta abajo; en el fondo corre agua o lava
                    let k = (y - fondo) as f32 / (h - fondo).max(1) as f32; if y > *fondo && *e > (1.0 - k) * 0.62 - 0.02 { q = if y <= 10 { LAVA } else { AIRE }; }
                }
                b[indice(x, y as usize, z)] = q;
            }
            // pozas de la turbera y lagunas de los Andes no se dibujan aparte: basta con hundir un bloque
            if p.bioma == Bioma::Turbera && ruido < -0.62 && h > MAR && pendiente < 0.6 { b[indice(x, h as usize, z)] = AGUA; }
            if p.laguna { for y in h + 1..=LAGUNA { b[indice(x, y as usize, z)] = AGUA; } }
            for y in h + 1..=MAR { b[indice(x, y as usize, z)] = if y == MAR && p.temp < -0.42 { HIELO } else { AGUA }; }
        } }
        // Vetas: caminatas cortas al azar dentro de la roca.
        for (que, veces, techo, largo) in [(VETA_CARBON, 13, 110, 14), (VETA_COBRE, 10, 90, 12), (VETA_LAPIS, 4, 34, 9), (RIPIO, 4, 80, 40), (CRISTAL, 2, 40, 5)] {
            for _ in 0..veces {
                let (mut x, mut y, mut z) = (az.entero(0, 16), az.entero(4, techo), az.entero(0, 16));
                for _ in 0..largo {
                    if (0..16).contains(&x) && (0..16).contains(&z) && (3..ALTO as i32).contains(&y) {
                        let i = indice(x as usize, y as usize, z as usize);
                        if matches!(b[i], ROCA | BASALTO | GREDA) { b[i] = que; }
                    }
                    match az.entero(0, 6) { 0 => x += 1, 1 => x -= 1, 2 => y += 1, 3 => y -= 1, 4 => z += 1, _ => z -= 1 }
                }
            }
        }
        // Minerales de la Supervivencia. Con su propio azar, para no mover nada de lo anterior.
        if self.version > 1 {
            let mut az = Azar::nuevo(hash2(self.semilla ^ 0x0E0, cx, cz));
            let seco = puntos[136].bioma == Bioma::DesiertoAtacama || puntos[136].bioma == Bioma::DesiertoFlorido;
            for (que, veces, bajo, techo, largo) in [(VETA_HIERRO, 12, 4, 74, 10), (VETA_PLATA, 4, 4, 36, 8), (VETA_ORO, 3, 4, 30, 8), (OBSIDIANA, 3, 4, 13, 12), (CALICHE, if seco { 5 } else { 0 }, 58, 96, 26)] {
                for _ in 0..veces {
                    let (mut x, mut y, mut z) = (az.entero(0, 16), az.entero(bajo, techo), az.entero(0, 16));
                    for _ in 0..largo {
                        if (0..16).contains(&x) && (0..16).contains(&z) && (3..ALTO as i32).contains(&y) { let i = indice(x as usize, y as usize, z as usize); if matches!(b[i], ROCA | BASALTO | GREDA | GREDA_CLARA) { b[i] = que; } }
                        match az.entero(0, 6) { 0 => x += 1, 1 => x -= 1, 2 => y += 1, 3 => y -= 1, 4 => z += 1, _ => z -= 1 }
                    }
                }
            }
        }
        // Hongos de luz en el suelo de las cuevas.
        for _ in 0..26 {
            let (x, z, y0) = (az.entero(0, 16) as usize, az.entero(0, 16) as usize, az.entero(6, 60) as usize);
            for y in y0..(y0 + 8).min((puntos[z * 16 + x].alto - 6).max(0) as usize) {
                if b[indice(x, y, z)] == AIRE && matches!(b[indice(x, y - 1, z)], ROCA | BASALTO) { b[indice(x, y, z)] = HONGO; break; }
            }
        }
        // Plantas pequeñas.
        for z in 0..16 { for x in 0..16 {
            let p = &puntos[z * 16 + x];
            let h = p.alto as usize;
            let (s, v) = (b[indice(x, h, z)], az.f32());
            let parche = self.detalle.d2((ox + x as i32) as f32 / 26.0 + 80.0, (oz + z as i32) as f32 / 26.0);
            let flor = |n: f32| if n < 0.33 { ANANUCA } else if n < 0.66 { SUSPIRO } else { TOPA };
            let cual = flor((parche * 1.7 + 0.5 + v * 0.2).rem_euclid(1.0));
            let q = match (p.bioma, s) {
                (Bioma::Oceano, ARENA | RIPIO) if h as i32 <= MAR - 5 && parche > 0.15 && v < 0.35 => HUIRO,
                (Bioma::Pradera, PASTO) => if v < 0.26 { HIERBA } else if v < 0.32 + 0.12 * parche.max(0.0) { cual } else { continue },
                (Bioma::Araucania, PASTO) => if v < 0.2 { HIERBA } else if v < 0.23 { TOPA } else { continue },
                (Bioma::SelvaValdiviana, PASTO | MUSGO) => if v < 0.2 { HELECHO } else if v < 0.28 { NALCA } else if v < 0.4 { HIERBA } else { continue },
                (Bioma::BosqueDeLengas, PASTO) => if v < 0.1 { HIERBA } else if v < 0.16 { HELECHO } else { continue },
                (Bioma::Estepa, PASTO) => if v < 0.34 { COIRON } else { continue },
                (Bioma::DesiertoFlorido, ARENA | GREDA) => if parche > 0.12 && v < 0.42 { cual } else if v < 0.03 { COIRON } else { continue },
                (Bioma::PalmarOcoa, PASTO) => if v < 0.24 { COIRON } else if v < 0.32 { HIERBA } else if v < 0.35 { cual } else { continue },
                (Bioma::Alerzal, PASTO | MUSGO) => if v < 0.26 { HELECHO } else if v < 0.32 { NALCA } else if v < 0.36 { COPIHUE } else if v < 0.38 { HONGO } else { continue },
                (Bioma::Turbera, TURBA | MUSGO) => if v < 0.16 { COIRON } else if v < 0.22 { HELECHO } else { continue },
                (Bioma::Torres, PASTO) => if v < 0.3 { COIRON } else if v < 0.33 { TOPA } else { continue },
                (Bioma::Andes, PASTO) => if p.laguna { continue } else if v < 0.20 { COIRON } else if v < 0.26 { HIERBA } else if v < 0.27 + 0.10 * parche.max(0.0) { cual } else { continue },
                (Bioma::Andes, RIPIO) => if p.laguna { continue } else if v < 0.05 { COIRON } else if v < 0.075 { LLARETA } else { continue },
                (Bioma::Geiseres, RIPIO) => if v < 0.08 { COIRON } else { continue },
                (Bioma::Altiplano, PASTO) => if v < 0.3 { COIRON } else if v < 0.31 { LLARETA } else { continue },
                (Bioma::MatorralCentral, PASTO) => if v < 0.22 { COIRON } else if v < 0.3 { HIERBA } else if v < 0.33 { cual } else { continue },
                (Bioma::ValleCentral, PASTO) => if parche > 0.12 && p.pueblo == 0.0 { if (ox + x as i32).rem_euclid(3) == 0 { continue } else { if parche > 0.5 { TRIGO } else { PARRA } } } else if v < 0.22 { HIERBA } else if v < 0.26 { cual } else { continue },
                (Bioma::Chiloe, PASTO) => if v < 0.3 { HIERBA } else if v < 0.36 { NALCA } else if v < 0.41 { CHILCO } else { continue },
                (Bioma::Arrayanes, PASTO) => if v < 0.16 { HELECHO } else if v < 0.24 { COPIHUE } else if v < 0.28 { CHILCO } else { continue },
                _ => continue,
            };
            // el huiro crece bajo el agua en varias alturas
            if q == HUIRO { for y in h + 1..(h + 2 + (v * 14.0) as usize).min(MAR as usize - 1) { b[indice(x, y, z)] = HUIRO; } } else if b[indice(x, h + 1, z)] == AIRE { b[indice(x, h + 1, z)] = q; }
        } }
        self.arboles(cx, cz, &mut b, &mut memo);
        if self.version > 1 { let mut vistos = vec![]; for (x, z) in [(0, 0), (15, 0), (0, 15), (15, 15)] { if let Some(a) = self.aldea_en(ox + x, oz + z, &mut memo) { if !vistos.contains(&(a.x, a.z)) { vistos.push((a.x, a.z)); aldeas::construir(&a, cx, cz, &mut b); } } } }
        if self.version > 2 { self.pirquen(cx, cz, &puntos, &mut b); }
        if v4 { crate::estructuras::construir(self, cx, cz, &puntos, &mut b); }
        // Nieve caída: gruesa donde se junta contra un escalón, delgada en lo plano y sobre los árboles.
        for z in 0..16 { for x in 0..16 {
            let p = &puntos[z * 16 + x];
            if p.alto <= MAR || self.version < 2 || !crate::clima::nieva(p.bioma, p.alto) || matches!(p.bioma, Bioma::Volcan) { continue; }
            let Some(y) = (p.alto as usize..(p.alto as usize + 40).min(ALTO - 2)).rev().find(|y| b[indice(x, *y, z)] != AIRE) else { continue };
            let s = b[indice(x, y, z)];
            let hoja = def(s).forma == Figura::Hoja;
            if liquido(s) || !(hoja || crate::muebles::sostiene(s)) || (p.pueblo > 0.0 && y as i32 != p.alto) { continue; }
            let (wx, wz) = (ox + x as i32, oz + z as i32);
            let ola = self.detalle.d2(wx as f32 / 13.0 + 31.0, wz as f32 / 13.0) * 1.6 + 1.6;
            let pared = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|d| { let (a, c) = (x as i32 + d.0, z as i32 + d.1); (0..16).contains(&a) && (0..16).contains(&c) && puntos[(c * 16 + a) as usize].alto > p.alto });
            let n = if hoja || p.pueblo > 0.0 { 1 } else { ola.max(1.0) as u16 + if pared { 3 } else { 0 } };
            b[indice(x, y + 1, z)] = crate::clima::capa(n);
        } }
        Columna { b, tinte: std::array::from_fn(|i| Self::tinte(&puntos[i])), bioma: std::array::from_fn(|i| puntos[i].bioma) }
    }

    fn arboles(&self, cx: i32, cz: i32, b: &mut Bloques, memo: &mut Memo) {
        const PASO: i32 = 5;
        const M: i32 = 7; // radio máximo de una copa
        let (ox, oz) = (cx * 16, cz * 16);
        for gz in (oz - M).div_euclid(PASO)..=(oz + 15 + M).div_euclid(PASO) { for gx in (ox - M).div_euclid(PASO)..=(ox + 15 + M).div_euclid(PASO) {
            let h = hash2(self.semilla ^ 0xA7B0, gx, gz);
            let (x, z) = (gx * PASO + (h % 4) as i32, gz * PASO + (h >> 8 & 3) as i32);
            let suerte = (h >> 16 & 1023) as f32 / 1023.0;
            if suerte > 0.75 { continue; }
            let p = self.punto_con(x, z, memo);
            if p.pueblo > 0.25 && p.alto < MAR + 30 { continue; }
            let claro = self.detalle.d2(x as f32 / 60.0 - 40.0, z as f32 / 60.0);
            let prob = match p.bioma { Bioma::SelvaValdiviana => 0.7, Bioma::BosqueDeLengas => 0.55 + claro * 0.3, Bioma::Araucania => 0.24 + claro * 0.25, Bioma::Pradera => 0.045 + claro * 0.06, Bioma::PatagoniaNevada => 0.09 + claro * 0.15, Bioma::DesiertoFlorido => 0.07, Bioma::Playa if p.temp > 0.05 => 0.05, Bioma::Estepa => 0.012,
                Bioma::DesiertoAtacama => 0.006, Bioma::Altiplano => 0.02, Bioma::MatorralCentral => 0.17 + claro * 0.2, Bioma::ValleCentral => 0.025, Bioma::Chiloe => 0.12 + claro * 0.3, Bioma::Arrayanes => 0.72, Bioma::PalmarOcoa => 0.20 + claro * 0.16, Bioma::Alerzal => 0.34, Bioma::Turbera => 0.05, Bioma::Torres if p.alto < MAR + 38 => 0.10 + claro * 0.2, Bioma::Andes if p.alto < 120 && !p.laguna => 0.11 + claro * 0.34, _ => continue };
            if v4_tajo(self, x, z) { continue; }
            if suerte > prob || p.alto <= MAR || (self.boca(x, z) > 0.26 && p.alto > MAR + 3) { continue; }
            let mut a = Azar::nuevo(h ^ 0x51);
            let mut poner = |px: i32, py: i32, pz: i32, q: Bloque, firme: bool| {
                let (lx, lz) = (px - ox, pz - oz);
                if (0..16).contains(&lx) && (0..16).contains(&lz) && (1..ALTO as i32).contains(&py) {
                    let i = indice(lx as usize, py as usize, lz as usize);
                    if b[i] == AIRE || def(b[i]).forma == Figura::Planta || (firme && def(b[i]).forma == Figura::Hoja) { b[i] = q; }
                }
            };
            let y = p.alto + 1;
            // disco de hojas con borde irregular
            let disco = |poner: &mut dyn FnMut(i32, i32, i32, Bloque, bool), a: &mut Azar, y: i32, r: f32, q: Bloque, q2: Bloque| {
                let n = r.ceil() as i32;
                for dz in -n..=n { for dx in -n..=n { if ((dx * dx + dz * dz) as f32).sqrt() + a.f32() * 0.9 <= r + 0.3 { poner(x + dx, y, z + dz, if a.suerte(0.22) { q2 } else { q }, false); } } }
            };
            match p.bioma {
                Bioma::DesiertoFlorido => { for i in 0..a.entero(2, 6) { poner(x, y + i, z, COPAO, true); } if a.suerte(0.4) { poner(x + 1, y + 1, z, COPAO, true); poner(x + 1, y + 2, z, COPAO, true); } }
                Bioma::Playa => { // palma: tronco liso y hojas en estrella
                    let t = a.entero(7, 11);
                    for i in 0..t { poner(x, y + i, z, TRONCO_LENGA, true); }
                    for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] { for k in 0..=4 { if dx != 0 && dz != 0 && k > 3 { continue; } poner(x + dx * k, y + t - [0, 0, 0, 1, 2][k as usize], z + dz * k, HOJAS_ULMO, false); } }
                }
                Bioma::Araucania => { // copa de paraguas en pisos, con el tronco desnudo
                    let t = a.entero(11, 17);
                    for i in 0..t { poner(x, y + i, z, TRONCO_ARAUCARIA, true); }
                    let pisos = a.entero(2, 5);
                    for k in 0..pisos { let r = 4.6 - k as f32 * 0.35 - a.f32() * 0.6; disco(&mut poner, &mut a, y + t - k * 2, r * if k == 0 { 0.7 } else { 1.0 }, HOJAS_ARAUCARIA, HOJAS_ARAUCARIA); }
                    disco(&mut poner, &mut a, y + t + 1, 1.6, HOJAS_ARAUCARIA, HOJAS_ARAUCARIA);
                }
                Bioma::DesiertoAtacama | Bioma::Altiplano => { // tamarugo y queñoa: bajos, torcidos y anchos
                    let t = a.entero(2, 5);
                    for i in 0..t { poner(x, y + i, z, TRONCO_QUILLAY, true); }
                    disco(&mut poner, &mut a, y + t, 2.8, HOJAS_ESPINO, HOJAS_QUILLAY); disco(&mut poner, &mut a, y + t + 1, 1.7, HOJAS_ESPINO, HOJAS_QUILLAY);
                }
                Bioma::MatorralCentral | Bioma::ValleCentral | Bioma::PalmarOcoa if (h >> 33 & 7) < if p.bioma == Bioma::PalmarOcoa { 7 } else { 2 } => { // palma chilena: tronco grueso y corona pareja
                    let t = a.entero(9, 15);
                    for i in 0..t { for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] { if i < t - 4 || (dx, dz) == (0, 0) { poner(x + dx, y + i, z + dz, TRONCO_PALMA, true); } } }
                    for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] { for k in 0..=5 { if dx != 0 && dz != 0 && k > 3 { continue; } poner(x + dx * k, y + t + [0, 1, 1, 0, -1, -2][k as usize], z + dz * k, HOJAS_PALMA, false); } }
                    poner(x, y + t + 1, z, HOJAS_PALMA, false);
                }
                Bioma::MatorralCentral | Bioma::ValleCentral | Bioma::PalmarOcoa => { // quillay o espino
                    let espino = h >> 36 & 1 == 0;
                    let (t, r) = if espino { (a.entero(2, 4), 2.6) } else { (a.entero(4, 7), 3.1) };
                    let (q, q2) = if espino { (HOJAS_ESPINO, HOJAS_ESPINO) } else { (HOJAS_QUILLAY, HOJAS_QUILLAY) };
                    for i in 0..t { poner(x, y + i, z, TRONCO_QUILLAY, true); }
                    for k in 0..if espino { 2 } else { 4 } { disco(&mut poner, &mut a, y + t - 1 + k, r - (k as f32 - 1.0).abs() * 0.7, q, q2); }
                }
                Bioma::Arrayanes => { // varios troncos color canela que nacen juntos
                    for (dx, dz) in [(0i32, 0i32), (1, 1), (-1, 1)] { let t = a.entero(6, 11); for i in 0..t { let s = i / 4; poner(x + dx * (1 + s) / 2 + dx, y + i, z + dz, TRONCO_ARRAYAN, true); } }
                    for k in 0..4 { let r = [3.4, 3.9, 3.2, 2.0][k as usize]; disco(&mut poner, &mut a, y + 7 + k, r, HOJAS_ARRAYAN, HOJAS_ARRAYAN); }
                }
                Bioma::BosqueDeLengas | Bioma::PatagoniaNevada | Bioma::Estepa | Bioma::Torres | Bioma::Turbera | Bioma::Andes => {
                    let t = a.entero(6, 11);
                    let (q, q2) = if a.suerte(0.7) { (HOJAS_LENGA, HOJAS_COIHUE) } else { (HOJAS_COIHUE, HOJAS_LENGA) };
                    for i in 0..t { poner(x, y + i, z, TRONCO_LENGA, true); }
                    // copas inclinadas por el viento
                    let (vx, r) = (a.entero(0, 2), a.entre(2.3, 3.3));
                    for k in 0..5 { let f = [1.4, 0.0, 0.7, -0.6, 0.3][k as usize] + 0.6; if f > 0.5 || k < 4 { let rr = (r * [0.55, 0.95, 1.05, 0.85, 0.5][k as usize]).max(1.0); let n = rr.ceil() as i32; for dz in -n..=n { for dx in -n..=n { if ((dx * dx + dz * dz) as f32).sqrt() + a.f32() * 0.8 <= rr + 0.3 { poner(x + dx + vx * (k < 3) as i32, y + t + 1 - k, z + dz, if a.suerte(0.2) { q2 } else { q }, false); } } } } }
                }
                Bioma::Alerzal => { // los más viejos del bosque: tronco de tres por tres y la copa recién arriba
                    let t = a.entero(28, 43);
                    for i in -1..t { for dz in -1..=1i32 { for dx in -1..=1i32 { if i < t - 7 - (dx * dz).abs() * 9 || (dx, dz) == (0, 0) { poner(x + dx, y + i, z + dz, TRONCO_ALERCE, true); } } } }
                    for (dx, dz) in [(-2, 0), (2, 1), (0, 2), (1, -2), (-2, 1), (0, -2)] { for i in -1..a.entero(1, 6) { poner(x + dx, y + i, z + dz, TRONCO_ALERCE, true); } }
                    let mut k = 0; while k < t - 15 { let r = 1.3 + k as f32 * 0.2; disco(&mut poner, &mut a, y + t - k, r.min(5.6), HOJAS_ALERCE, HOJAS_ALERCE); k += if k < 5 { 1 } else { 2 }; }
                    disco(&mut poner, &mut a, y + t + 1, 0.8, HOJAS_ALERCE, HOJAS_ALERCE);
                }
                Bioma::SelvaValdiviana if h >> 30 & 7 < 2 => { // alerce gigante de tronco doble
                    let t = a.entero(19, 29);
                    for i in 0..t { for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] { if i < t - 3 || (dx, dz) == (0, 0) { poner(x + dx, y + i, z + dz, TRONCO_ALERCE, true); } } }
                    for (dx, dz) in [(-1, 0), (2, 1), (0, 2), (1, -1)] { for i in 0..a.entero(1, 4) { poner(x + dx, y + i, z + dz, TRONCO_ALERCE, true); } }
                    let mut k = 0;
                    while k < t - 8 { let r = 1.2 + k as f32 * 0.17; disco(&mut poner, &mut a, y + t - k, r.min(4.6), HOJAS_ALERCE, HOJAS_ALERCE); k += if k < 4 { 1 } else { 2 }; }
                    disco(&mut poner, &mut a, y + t + 1, 0.8, HOJAS_ALERCE, HOJAS_ALERCE);
                }
                _ => { // ulmo redondo, a veces florido
                    let t = a.entero(6, 11);
                    let q2 = if a.suerte(0.55) { HOJAS_FLOR } else { HOJAS_ULMO };
                    let r = a.entre(2.8, 4.0);
                    for i in 0..t { poner(x, y + i, z, TRONCO_ULMO, true); }
                    let n = r.ceil() as i32;
                    for dy in -n..=n { for dz in -n..=n { for dx in -n..=n {
                        if ((dx * dx + dz * dz) as f32 + (dy * dy) as f32 * 1.7).sqrt() + a.f32() * 0.8 < r + 0.2 { poner(x + dx, y + t + dy, z + dz, if a.suerte(0.3) { q2 } else { HOJAS_ULMO }, false); }
                    } } }
                }
            }
        } }
    }

    /// Busca tierra firme agradable cerca del origen para empezar.
    pub fn inicio(&self) -> Vec3 {
        if self.version >= 100 { return crate::dimension::inicio(self); }
        // de la versión 2 en adelante se parte junto a un pueblo; mejor si es del centro
        if self.version > 1 {
            let mut v: Vec<_> = (-5..=5).flat_map(|z| (-5..=5).map(move |x| (x, z))).filter_map(|(x, z)| self.aldea(x, z)).collect();
            v.sort_by_key(|a| (a.x.pow(2) + a.z.pow(2)) as i64 + if a.zona == Zona::Centro && a.costa { 0 } else { 900_000 });
            if let Some(a) = v.first() { let (x, z) = if a.zona == Zona::Centro { (a.x - 25, a.z + 30) } else { (a.x - 21, a.z - 35) }; return v3(x as f32 + 0.5, a.y as f32 + 1.0, z as f32 + 0.5); }
        }
        self.inicio_libre()
    }
    /// Un lugar bonito en plena naturaleza, lejos de los pueblos.
    pub fn inicio_libre(&self) -> Vec3 {
        let mut mejor = (f32::MIN, (8, 8));
        for r in 0..60i32 { for k in 0..(r * 2).max(1) {
            let a = k as f32 / (r * 2).max(1) as f32 * std::f32::consts::TAU;
            let (x, z) = ((a.cos() * r as f32 * 24.0) as i32, (a.sin() * r as f32 * 24.0) as i32);
            let p = self.punto(x, z);
            let s = match p.bioma { Bioma::Pradera | Bioma::Araucania => 3.0, Bioma::BosqueDeLengas | Bioma::DesiertoFlorido => 1.5, Bioma::Oceano | Bioma::Volcan => -9.0, _ => 0.0 } - r as f32 * 0.03 - ((p.alto - MAR - 8).abs() as f32) * 0.03 - (self.boca(x, z) > 0.2) as i32 as f32 * 3.0 - (self.version > 1 && self.aldea_cercana(x, z, 1).is_some_and(|a| (a.x - x).abs() < 130 && (a.z - z).abs() < 140)) as i32 as f32 * 20.0;
            if s > mejor.0 { mejor = (s, (x, z)); }
        } }
        let (x, z) = mejor.1;
        v3(x as f32 + 0.5, self.punto(x, z).alto as f32 + 1.0, z as f32 + 0.5)
    }
}
fn v4_tajo(g: &Generador, x: i32, z: i32) -> bool { g.version > 3 && crate::estructuras::quebrada(g, x, z).is_some() }
pub fn color565(v: Vec3) -> u16 { ((v.x.clamp(0.0, 1.0) * 31.0) as u16) << 11 | ((v.y.clamp(0.0, 1.0) * 63.0) as u16) << 5 | (v.z.clamp(0.0, 1.0) * 31.0) as u16 }

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn la_misma_semilla_da_el_mismo_mundo() {
        let (a, b) = (Generador::nuevo(42), Generador::nuevo(42));
        for c in [(0, 0), (-5, 9), (100, -77)] { assert!(a.columna(c.0, c.1).b == b.columna(c.0, c.1).b); }
        assert!(a.columna(0, 0).b != Generador::nuevo(43).columna(0, 0).b);
    }
    #[test]
    fn hay_variedad_de_biomas_montanas_cuevas_arboles_y_mar() {
        let mut vistos = std::collections::HashMap::new();
        let (mut max, n) = (0, 160);
        for s in [1u64, 2, 3] { let g = Generador::nuevo(s); for z in -n..n { for x in -n..n { let p = g.crudo(x * 25, z * 25); *vistos.entry(p.bioma.nombre()).or_insert(0) += 1; max = max.max(p.alto); } } }
        let total: i32 = vistos.values().sum();
        for (k, v) in &vistos { println!("{k:20} {:5.1} %", *v as f32 * 100.0 / total as f32); }
        println!("altura máxima {max}");
        assert!(vistos.len() == 26 && max > 195, "faltan biomas: {vistos:?} max {max}");
        assert!(vistos.values().all(|v| *v * 900 > total), "algún bioma es demasiado raro: {vistos:?}");
        let g = Generador::nuevo(7);
        let (mut cueva, mut roca, mut arbol, mut agua) = (0, 0, 0, 0);
        for cz in -14..14 { for cx in -14..14 {
            let c = g.columna(cx * 3, cz * 3);
            for y in 6..50 { for i in 0..256 { let q = c.b[y * 256 + i]; if q == AIRE || q == HONGO { cueva += 1 } else { roca += 1 } } }
            arbol += c.b.iter().filter(|b| def(**b).nombre.starts_with("Tronco")).count();
            agua += c.b.iter().filter(|b| **b == AGUA).count();
        } }
        let k = cueva as f32 / (cueva + roca) as f32;
        println!("cuevas {:.1} %, troncos {arbol}, agua {agua}", k * 100.0);
        assert!(k > 0.02 && k < 0.25 && arbol > 500 && agua > 1000);
    }
    #[test]
    fn hay_pueblos_de_cada_zona_y_completos() {
        let mut n = HashMap::new();
        for s in 1..5u64 {
            let g = Generador::nuevo(s);
            for z in -7..7 { for x in -7..7 { if let Some(a) = g.aldea(x, z) {
                *n.entry(format!("{:?} costa {}", a.zona, a.costa)).or_insert(0) += 1;
                for t in [aldeas::Tipo::Iglesia, aldeas::Tipo::Municipalidad, aldeas::Tipo::Carabineros, aldeas::Tipo::Bomberos, aldeas::Tipo::Liceo, aldeas::Tipo::Posta, aldeas::Tipo::Plaza, aldeas::Tipo::Almacen] { assert!(a.obras.iter().any(|o| o.tipo == t), "falta {t:?}"); }
                // en la calle principal se puede caminar
                for k in 0..20 { let (x, z) = if a.zona == Zona::Centro { (a.x - 25, a.z - 50 + k * 5) } else { (a.x - 21, a.z - 50 + k * 5) }; let c = g.columna(x >> 4, z >> 4); for y in 1..4 { assert!(!solido(c.b[indice((x & 15) as usize, (a.y + y) as usize, (z & 15) as usize)]), "tapado {:?} {k} {y}", a.zona); } assert!(opaco(c.b[indice((x & 15) as usize, a.y as usize, (z & 15) as usize)])); }
            } } }
            let q = g.inicio_libre(); assert!(q.y > MAR as f32 && !g.aldea_cercana(q.x as i32, q.z as i32, 1).is_some_and(|a| a.contiene(q.x as i32, q.z as i32)));
            let p = g.inicio(); assert!(g.aldea_cercana(p.x as i32, p.z as i32, 1).is_some_and(|a| a.contiene(p.x as i32, p.z as i32)));
        }
        println!("PUEBLOS {n:?}");
        assert!(["Norte", "Centro", "Sur", "Patagonia"].iter().all(|z| n.keys().any(|k| k.starts_with(z))));
    }
    /// La lava que baja por un volcán queda unida de arriba a abajo, aunque la ladera sea un barranco.
    #[test]
    fn la_colada_no_se_corta() {
        let g = Generador::nuevo(911562752); let mut n = 0; let mut peor = (0, [0; 3]);
        for x in (-1600..1600).step_by(3) { for z in (-1600..1600).step_by(3) {
            let p = g.punto(x, z); if !p.colada || p.bioma != Bioma::Volcan || n > 40 { continue; }
            for (i, k) in [(1, 0), (0, 1), (-1, 0), (0, -1)] { let q = g.punto(x + i, z + k); let d = p.alto - q.alto; if !q.colada || d < 2 { continue; }
                n += 1; if d > peor.0 { peor = (d, [x, p.alto, z]); }
                let c = g.columna(x >> 4, z >> 4); for y in q.alto + 1..=p.alto { assert_eq!(c.b[indice((x & 15) as usize, y as usize, (z & 15) as usize)], LAVA, "hueco en {x} {y} {z}"); } }
        } }
        println!("{n} saltos, el mayor {peor:?}"); assert!(n > 5);
    }
    #[test]
    fn los_mundos_viejos_no_cambian() { // salvo que la roca ardiente de las cuevas ahora es lava
        let g = Generador::con_version(42, 1);
        let mut h = 7u64;
        for c in [(0, 0), (-5, 9), (100, -77), (33, 12), (-60, 41), (7, -90)] { for b in g.columna(c.0, c.1).b.into_iter().take(256 * 192) { h = revolver(h ^ if b == LAVA { ARDIENTE } else { b } as u64); } }
        assert_eq!(h, 4271242713238605234);
    }
    #[test]
    #[ignore] // herramienta: lista un lugar típico de cada bioma para sacar fotos
    fn lugares() {
        let g = Generador::nuevo(2026);
        for z in -6..6 { for x in -6..6 { if let Some(a) = g.aldea(x, z) { println!("LUGAR pueblo {:?} {} {} {} y{} costa {} barrio {}", a.zona, a.nombre, a.x, a.z, a.y, a.costa, a.barrio); } } }
        let mut m: std::collections::HashMap<&str, (i32, i32, i32)> = Default::default();
        for z in -60..60 { for x in -60..60 { let (x, z) = (x * 40, z * 40); let b = g.punto(x, z).bioma; let n = (0..60).filter(|k| { let a = *k as f32 * 0.5236; let r = 12.0 * (1 + k / 12) as f32; g.punto(x + (a.cos() * r) as i32, z + (a.sin() * r) as i32).bioma == b }).count() as i32; let e = m.entry(b.nombre()).or_insert((0, 0, 0)); if n > e.0 { *e = (n, x, z); } } }
        let mut mejor = (0, 0, 0, 0);
        for cz in -20..20 { for cx in -20..20 { let c = g.columna(cx, cz); for y in 12..45 { let n = (0..5).map(|k| (0..256).filter(|i| c.b[(y + k) * 256 + i] == AIRE).count()).sum::<usize>() + 40 * (0..256).filter(|i| c.b[y * 256 + i] == HONGO).count(); if n > mejor.0 && c.b[indice(8, y + 1, 8)] == AIRE { mejor = (n, cx * 16 + 8, y, cz * 16 + 8); } } } }
        println!("LUGAR cueva: {} {} {}", mejor.1, mejor.2, mejor.3);
        for (k, v) in m { println!("LUGAR {k}: {} {} ({}) h{}", v.1, v.2, v.0, g.punto(v.1, v.2).alto); }
    }
}
