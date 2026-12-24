//! Generación del mundo: cada columna de 16x16 se crea sola, sin mirar a sus vecinas,
//! y el resultado depende únicamente de la semilla.
use crate::bloques::*;
use puelche::prelude::*;

pub const ANCHO: usize = 16;
pub const ALTO: usize = 192;
pub const MAR: i32 = 64;
pub type Bloques = Vec<Bloque>;
pub fn indice(x: usize, y: usize, z: usize) -> usize { y * 256 + z * 16 + x }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Bioma { Oceano, Playa, Pradera, DesiertoFlorido, Salar, SelvaValdiviana, BosqueDeLengas, Araucania, Estepa, PatagoniaNevada, Cordillera, Volcan }
impl Bioma {
    pub fn nombre(self) -> &'static str {
        match self { Bioma::Oceano => "Océano", Bioma::Playa => "Playa", Bioma::Pradera => "Pradera", Bioma::DesiertoFlorido => "Desierto florido", Bioma::Salar => "Salar", Bioma::SelvaValdiviana => "Selva valdiviana",
            Bioma::BosqueDeLengas => "Bosque de lengas", Bioma::Araucania => "Araucanía", Bioma::Estepa => "Estepa", Bioma::PatagoniaNevada => "Patagonia nevada", Bioma::Cordillera => "Cordillera", Bioma::Volcan => "Volcán" }
    }
}
#[derive(Clone, Copy)]
pub struct Punto { pub alto: i32, pub bioma: Bioma, pub temp: f32, pub hum: f32, crater: bool }

pub struct Columna { pub b: Bloques, pub tinte: [u16; 256], pub bioma: [Bioma; 256] }

pub struct Generador { pub semilla: u64, cont: Ruido, mont: Ruido, detalle: Ruido, clima: Ruido, cueva_a: Ruido, cueva_b: Ruido, rio: Ruido }

impl Generador {
    pub fn nuevo(semilla: u64) -> Generador {
        let r = |k: u64| Ruido::nuevo(revolver(semilla).wrapping_add(k));
        Generador { semilla, cont: r(1), mont: r(2), detalle: r(3), clima: r(4), cueva_a: r(5), cueva_b: r(6), rio: r(7) }
    }
    /// Cono volcánico cercano: (altura extra, está en el cráter, cercanía 0..1).
    fn volcan(&self, x: f32, z: f32) -> (f32, bool, f32) {
        const G: f32 = 620.0;
        let (gx, gz) = ((x / G).floor() as i32, (z / G).floor() as i32);
        let h = hash2(self.semilla ^ 0x70C4, gx, gz);
        if h % 100 >= 45 { return (0.0, false, 0.0); }
        let f = |s: u32| (h >> s & 1023) as f32 / 1023.0;
        let (cx, cz, r) = ((gx as f32 + 0.25 + 0.5 * f(8)) * G, (gz as f32 + 0.25 + 0.5 * f(18)) * G, 85.0 + 40.0 * f(28));
        let d = ((x - cx).powi(2) + (z - cz).powi(2)).sqrt() + self.detalle.d2(x / 30.0, z / 30.0) * 6.0;
        if d > r { return (0.0, false, 0.0); }
        let k = 1.0 - d / r;
        let alto = r * 0.92;
        if d < 13.0 { (alto * (1.0 - 13.0 / r).powf(1.7) - (13.0 - d) * 1.3, d < 9.0, k) } else { (alto * k.powf(1.7), false, k) }
    }
    /// Altura y bioma de un punto del mapa.
    pub fn punto(&self, xi: i32, zi: i32) -> Punto {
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
        // ríos: serpientes angostas donde el ruido cruza el cero
        let r = self.rio.capas2(x / 420.0, z / 420.0, 3).abs();
        let cauce = suave(0.045, 0.012, r) * suave(120.0, 84.0, h) * tierra;
        h = mezcla(h, MAR as f32 - 4.0, cauce);
        let (vh, crater, cerca) = self.volcan(x, z);
        let volcan = cerca * tierra;
        h += vh * tierra;
        let alto = (h as i32).clamp(6, ALTO as i32 - 14);
        let borde = self.detalle.d2(x / 22.0, z / 22.0) * 0.04; // límites irregulares entre biomas
        let (t, u) = (temp + borde, hum - borde);
        let bioma = if alto < MAR - 1 { Bioma::Oceano }
            else if volcan > 0.1 { Bioma::Volcan }
            else if alto as f32 > 116.0 + t * 18.0 + borde * 90.0 { Bioma::Cordillera }
            else if alto <= MAR + 2 && (c < 0.12 || cauce > 0.1) { Bioma::Playa }
            else if salar > 0.6 { Bioma::Salar }
            else if t > 0.12 && u < 0.02 { Bioma::DesiertoFlorido }
            else if t < -0.32 { Bioma::PatagoniaNevada }
            else if u > 0.2 { if t < -0.08 { Bioma::BosqueDeLengas } else { Bioma::SelvaValdiviana } }
            else if t < -0.1 { if u < -0.08 { Bioma::Estepa } else { Bioma::BosqueDeLengas } }
            else if u > 0.0 || t < 0.0 { Bioma::Araucania }
            else { Bioma::Pradera };
        Punto { alto, bioma, temp, hum, crater: crater && tierra > 0.9 }
    }
    fn tinte(p: &Punto) -> u16 {
        let seco = suave(0.15, -0.35, p.hum);
        let frio = suave(0.0, -0.45, p.temp);
        let v = v3(0.45, 0.58, 0.31).mezcla(v3(0.70, 0.64, 0.38), seco).mezcla(v3(0.44, 0.55, 0.45), frio * 0.8).mezcla(v3(0.33, 0.50, 0.28), suave(0.15, 0.45, p.hum) * 0.8);
        color565(v)
    }
    /// Las bocas de cueva solo se abren en ciertas zonas, así los bosques no quedan llenos de hoyos.
    fn boca(&self, x: i32, z: i32) -> f32 { self.rio.d2(x as f32 / 70.0 + 300.0, z as f32 / 70.0) }

    pub fn columna(&self, cx: i32, cz: i32) -> Columna {
        let (ox, oz) = (cx * 16, cz * 16);
        let puntos: [Punto; 256] = std::array::from_fn(|i| self.punto(ox + (i % 16) as i32, oz + (i / 16) as i32));
        let max = puntos.iter().map(|p| p.alto).max().unwrap();
        let mut b = vec![AIRE; 256 * ALTO];
        // Cuevas: se calculan cada 4 bloques y se interpolan; 40 veces menos trabajo que bloque a bloque.
        let ny = max as usize / 4 + 2;
        let mut red = vec![[0f32; 3]; 25 * ny];
        for j in 0..ny { for k in 0..5 { for i in 0..5 {
            let (x, y, z) = ((ox + i as i32 * 4) as f32, j as f32 * 4.0, (oz + k as i32 * 4) as f32);
            red[j * 25 + k * 5 + i] = [self.cueva_a.capas3(x / 62.0, y / 40.0, z / 62.0, 2), self.cueva_b.capas3(x / 62.0, y / 40.0, z / 62.0, 2), self.cueva_a.d3(x / 84.0 + 50.0, y / 46.0, z / 84.0)];
        } } }
        let muestra = |x: usize, y: usize, z: usize| -> [f32; 3] {
            let (i, j, k) = (x / 4, y / 4, z / 4);
            let (u, v, w) = ((x % 4) as f32 / 4.0, (y % 4) as f32 / 4.0, (z % 4) as f32 / 4.0);
            let q = |a: usize, b: usize, c: usize| red[(j + b) * 25 + (k + c) * 5 + i + a];
            std::array::from_fn(|n| mezcla(mezcla(mezcla(q(0, 0, 0)[n], q(1, 0, 0)[n], u), mezcla(q(0, 1, 0)[n], q(1, 1, 0)[n], u), v), mezcla(mezcla(q(0, 0, 1)[n], q(1, 0, 1)[n], u), mezcla(q(0, 1, 1)[n], q(1, 1, 1)[n], u), v), w))
        };
        let mut az = Azar::nuevo(hash2(self.semilla ^ 0xB10C, cx, cz));
        for z in 0..16 { for x in 0..16 {
            let p = &puntos[z * 16 + x];
            let (wx, wz, h) = (ox + x as i32, oz + z as i32, p.alto);
            let boca = self.boca(wx, wz) > 0.28 && h > MAR + 3;
            let ruido = self.detalle.d2(wx as f32 / 9.0, wz as f32 / 9.0);
            let fondo = 3 + (ruido * 1.6) as i32;
            let nieve = 124.0 + p.temp * 40.0 + ruido * 5.0;
            for y in 0..=h {
                let prof = h - y;
                let mut q = if y <= (hash2(self.semilla, wx, wz ^ y) % 3) as i32 { CIMIENTO } else {
                    match p.bioma {
                        Bioma::Volcan => if p.crater && prof == 0 { ARDIENTE } else if prof < 2 && ruido > 0.1 { CENIZA } else { BASALTO },
                        Bioma::Cordillera => if prof < 2 && h as f32 > nieve { NIEVE } else if prof < 2 && ruido > 0.45 { RIPIO } else { ROCA },
                        _ if prof > fondo => if p.bioma == Bioma::DesiertoFlorido && prof < 26 { if (y + (ruido * 2.0) as i32).rem_euclid(9) < 3 { GREDA_CLARA } else { GREDA } } else if y < 22 && ruido > 0.0 { BASALTO } else { ROCA },
                        Bioma::Oceano => if h < MAR - 14 && ruido > 0.0 { RIPIO } else { ARENA },
                        Bioma::Playa => if p.temp < -0.2 { RIPIO } else { ARENA },
                        Bioma::Salar => SAL,
                        Bioma::DesiertoFlorido => if h > MAR + 16 { GREDA } else { ARENA },
                        Bioma::PatagoniaNevada => if prof == 0 { NIEVE } else { TIERRA },
                        Bioma::SelvaValdiviana if prof == 0 && ruido > 0.55 => MUSGO,
                        _ => if prof == 0 { PASTO } else { TIERRA },
                    }
                };
                if y > 2 {
                    let m = muestra(x, y as usize, z);
                    let techo = if boca { 0 } else { 5 };
                    let ancho = 0.075 + 0.03 * suave(60.0, 20.0, y as f32);
                    let tubo = m[0] * m[0] + m[1] * m[1] < ancho * ancho;
                    let sala = m[2] > mezcla(0.42, 0.62, suave(20.0, 62.0, y as f32));
                    if (tubo || sala) && prof >= techo && (h > MAR + 1 || prof > 8) { q = if y <= 5 { ARDIENTE } else { AIRE }; }
                }
                b[indice(x, y as usize, z)] = q;
            }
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
                _ => continue,
            };
            // el huiro crece bajo el agua en varias alturas
            if q == HUIRO { for y in h + 1..(h + 2 + (v * 14.0) as usize).min(MAR as usize - 1) { b[indice(x, y, z)] = HUIRO; } } else if b[indice(x, h + 1, z)] == AIRE { b[indice(x, h + 1, z)] = q; }
        } }
        self.arboles(cx, cz, &mut b);
        Columna { b, tinte: std::array::from_fn(|i| Self::tinte(&puntos[i])), bioma: std::array::from_fn(|i| puntos[i].bioma) }
    }

    fn arboles(&self, cx: i32, cz: i32, b: &mut Bloques) {
        const PASO: i32 = 5;
        const M: i32 = 7; // radio máximo de una copa
        let (ox, oz) = (cx * 16, cz * 16);
        for gz in (oz - M).div_euclid(PASO)..=(oz + 15 + M).div_euclid(PASO) { for gx in (ox - M).div_euclid(PASO)..=(ox + 15 + M).div_euclid(PASO) {
            let h = hash2(self.semilla ^ 0xA7B0, gx, gz);
            let (x, z) = (gx * PASO + (h % 4) as i32, gz * PASO + (h >> 8 & 3) as i32);
            let suerte = (h >> 16 & 1023) as f32 / 1023.0;
            if suerte > 0.75 { continue; }
            let p = self.punto(x, z);
            let claro = self.detalle.d2(x as f32 / 60.0 - 40.0, z as f32 / 60.0);
            let prob = match p.bioma { Bioma::SelvaValdiviana => 0.7, Bioma::BosqueDeLengas => 0.55 + claro * 0.3, Bioma::Araucania => 0.24 + claro * 0.25, Bioma::Pradera => 0.045 + claro * 0.06, Bioma::PatagoniaNevada => 0.09 + claro * 0.15, Bioma::DesiertoFlorido => 0.07, Bioma::Playa if p.temp > 0.05 => 0.05, Bioma::Estepa => 0.012, _ => continue };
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
                Bioma::BosqueDeLengas | Bioma::PatagoniaNevada | Bioma::Estepa => {
                    let t = a.entero(6, 11);
                    let (q, q2) = if a.suerte(0.7) { (HOJAS_LENGA, HOJAS_COIHUE) } else { (HOJAS_COIHUE, HOJAS_LENGA) };
                    for i in 0..t { poner(x, y + i, z, TRONCO_LENGA, true); }
                    // copas inclinadas por el viento
                    let (vx, r) = (a.entero(0, 2), a.entre(2.3, 3.3));
                    for k in 0..5 { let f = [1.4, 0.0, 0.7, -0.6, 0.3][k as usize] + 0.6; if f > 0.5 || k < 4 { let rr = (r * [0.55, 0.95, 1.05, 0.85, 0.5][k as usize]).max(1.0); let n = rr.ceil() as i32; for dz in -n..=n { for dx in -n..=n { if ((dx * dx + dz * dz) as f32).sqrt() + a.f32() * 0.8 <= rr + 0.3 { poner(x + dx + vx * (k < 3) as i32, y + t + 1 - k, z + dz, if a.suerte(0.2) { q2 } else { q }, false); } } } } }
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
        let mut mejor = (f32::MIN, (8, 8));
        for r in 0..60i32 { for k in 0..(r * 2).max(1) {
            let a = k as f32 / (r * 2).max(1) as f32 * std::f32::consts::TAU;
            let (x, z) = ((a.cos() * r as f32 * 24.0) as i32, (a.sin() * r as f32 * 24.0) as i32);
            let p = self.punto(x, z);
            let s = match p.bioma { Bioma::Pradera | Bioma::Araucania => 3.0, Bioma::BosqueDeLengas | Bioma::DesiertoFlorido => 1.5, Bioma::Oceano | Bioma::Volcan => -9.0, _ => 0.0 } - r as f32 * 0.03 - ((p.alto - MAR - 8).abs() as f32) * 0.03 - (self.boca(x, z) > 0.2) as i32 as f32 * 3.0;
            if s > mejor.0 { mejor = (s, (x, z)); }
        } }
        let (x, z) = mejor.1;
        v3(x as f32 + 0.5, self.punto(x, z).alto as f32 + 1.0, z as f32 + 0.5)
    }
}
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
        for s in [1u64, 2, 3] { let g = Generador::nuevo(s); for z in -n..n { for x in -n..n { let p = g.punto(x * 25, z * 25); *vistos.entry(p.bioma.nombre()).or_insert(0) += 1; max = max.max(p.alto); } } }
        let total: i32 = vistos.values().sum();
        for (k, v) in &vistos { println!("{k:20} {:5.1} %", *v as f32 * 100.0 / total as f32); }
        println!("altura máxima {max}");
        assert!(vistos.len() == 12 && max > 140, "faltan biomas: {vistos:?} max {max}");
        assert!(vistos.values().all(|v| *v * 200 > total), "algún bioma es demasiado raro: {vistos:?}");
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
    #[ignore] // herramienta: lista un lugar típico de cada bioma para sacar fotos
    fn lugares() {
        let g = Generador::nuevo(2026);
        let mut m: std::collections::HashMap<&str, (i32, i32, i32)> = Default::default();
        for z in -60..60 { for x in -60..60 { let (x, z) = (x * 40, z * 40); let b = g.punto(x, z).bioma; let n = (0..60).filter(|k| { let a = *k as f32 * 0.5236; let r = 12.0 * (1 + k / 12) as f32; g.punto(x + (a.cos() * r) as i32, z + (a.sin() * r) as i32).bioma == b }).count() as i32; let e = m.entry(b.nombre()).or_insert((0, 0, 0)); if n > e.0 { *e = (n, x, z); } } }
        let mut mejor = (0, 0, 0, 0);
        for cz in -20..20 { for cx in -20..20 { let c = g.columna(cx, cz); for y in 12..45 { let n = (0..5).map(|k| (0..256).filter(|i| c.b[(y + k) * 256 + i] == AIRE).count()).sum::<usize>() + 40 * (0..256).filter(|i| c.b[y * 256 + i] == HONGO).count(); if n > mejor.0 && c.b[indice(8, y + 1, 8)] == AIRE { mejor = (n, cx * 16 + 8, y, cz * 16 + 8); } } } }
        println!("LUGAR cueva: {} {} {}", mejor.1, mejor.2, mejor.3);
        for (k, v) in m { println!("LUGAR {k}: {} {} ({}) h{}", v.1, v.2, v.0, g.punto(v.1, v.2).alto); }
    }
}
