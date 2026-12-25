//! Los otros mundos: la Minche Mapu, bajo los volcanes; la Ciudad de los Césares, en su isla; y el Confín, sobre el vacío.
use crate::{bloques::*, dibujo::Hora, enemigos::*, genera::*};
use puelche::prelude::*;

const LAVA_A: i32 = 26;
fn lejos(x: i32, z: i32, c: (i32, i32)) -> f32 { v2((x - c.0) as f32, (z - c.1) as f32).largo() }
pub fn punto(g: &Generador, x: i32, z: i32) -> Punto {
    if g.version == CONFIN { let (a, _) = isla(g, x, z); return Punto { alto: a, bioma: Bioma::Confin, temp: 0.0, hum: -0.4, crater: false, colada: false, laguna: false, pueblo: 0.0 }; }
    let (fx, fz) = (x as f32, z as f32);
    let n = g.detalle.capas2(fx / 95.0, fz / 95.0, 4);
    let (alto, bioma, temp) = if g.version == MINCHE {
        let c = g.mont.crestas2(fx / 150.0, fz / 150.0, 4);
        let mut h = 29.0 + n * 17.0 + (c - 0.62).max(0.0) * 120.0;
        // calzada desde la llegada hasta el templo: siempre hay camino
        let k = (-fz / 84.0).clamp(0.0, 1.0);
        let calzada = suave(9.0, 3.5, fx.abs()) * suave(10.0, 2.0, fz) * suave(-96.0, -84.0, fz);
        h = mezcla(h, 34.0 + 6.0 * k, calzada);
        h = mezcla(h, 34.0, suave(18.0, 9.0, lejos(x, z, (0, 0))));
        h = mezcla(h, 40.0, suave(36.0, 26.0, lejos(x, z, TEMPLO)));
        (h.round() as i32, Bioma::MincheMapu, 0.5)
    } else {
        let d = lejos(x, z, PLAZA) + n * 14.0;
        let h = if d < 104.0 { 66.0 } else { mezcla(66.0, 46.0 + n * 6.0, suave(104.0, 140.0, d)) };
        (h.round() as i32, Bioma::CiudadCesares, 0.05)
    };
    Punto { alto: alto.clamp(5, 150), bioma, temp, hum: 0.2, crater: false, colada: false, laguna: false, pueblo: 0.0 }
}
/// Superficie y fondo de las islas del Confín en un punto; superficie 0 es puro vacío.
fn isla(g: &Generador, x: i32, z: i32) -> (i32, i32) {
    let (fx, fz) = (x as f32, z as f32); let n = g.detalle.capas2(fx / 34.0, fz / 34.0, 3);
    let d = lejos(x, z, (0, 0)) + n * 9.0;
    if d < 60.0 { let k = 1.0 - d / 60.0; return (76 + (n * 3.0 * suave(8.0, 20.0, d)) as i32 + (suave(0.0, 0.25, k) * 3.0) as i32, 76 - (k.powf(0.55) * 40.0 + (n + 0.6) * 5.0) as i32); }
    // las islas de afuera empiezan después de un buen trecho de nada
    let k = g.cont_en(fx / 62.0, fz / 62.0) - mezcla(0.9, 0.30, suave(96.0, 150.0, d)); if k <= 0.0 { return (0, 0); }
    let y = 78 + (g.detalle.d2(fx / 170.0, fz / 170.0) * 16.0) as i32; (y + (n * 3.0) as i32 + (k * 9.0) as i32, y - (k * 46.0) as i32 - 2)
}
fn confin(g: &Generador, cx: i32, cz: i32) -> Columna {
    let (ox, oz) = (cx * 16, cz * 16); let mut b = vec![AIRE; 256 * ALTO]; let i0 = inicio(g); let (ix, iz) = (i0.x.floor() as i32, i0.z.floor() as i32);
    for z in 0..16usize { for x in 0..16usize {
        let (wx, wz) = (ox + x as i32, oz + z as i32); let (h, bajo) = isla(g, wx, wz);
        let mut pon = |y: i32, q: Bloque| if (1..ALTO as i32).contains(&y) { b[indice(x, y as usize, z)] = q; };
        let k = hash2(g.semilla ^ 0xC0F, wx, wz);
        for y in bajo..=h { if h > 0 { pon(y, if h - y > 6 && hash2(k, y >> 1, 0) % 61 == 0 { OBSIDIANA } else { PIEDRA_CONFIN }); } }
        if h > 0 && lejos(wx, wz, (0, 0)) > 12.0 && k % 420 == 0 && cristales().iter().all(|c| lejos(wx, wz, (c[0], c[2])) > 6.0) && lejos(wx, wz, (ix, iz)) > 9.0 { for y in 1..=3 + (k >> 9) as i32 % 5 { pon(h + y, HUESO); } pon(h + 4 + (k >> 9) as i32 % 5, HONGO); } // espinas de hueso
        for (i, c) in cristales().iter().enumerate() { let d = v2((wx - c[0]) as f32, (wz - c[2]) as f32).largo(); let r = 2.2 + (i % 3) as f32 * 0.7; if d < r { for y in 60..c[1] { pon(y, if d > r - 1.0 && (y + i as i32) % 9 == 0 { ORO_PULIDO } else { OBSIDIANA }); } if d < 0.5 { pon(c[1], CRISTAL_LUNA); } else if d < 1.5 { pon(c[1], CERCO); } } }
        let d = lejos(wx, wz, (0, 0)); if d < 6.4 { for y in h + 1..h + 8 { pon(y, AIRE); } pon(h, if d > 5.4 { ORO_PULIDO } else if d < 2.0 { OBSIDIANA } else { SILLAR }); }
        if wz == iz + 5 && (wx - ix).abs() <= 1 { for y in 1..=3 { pon(h + y, if wx == ix && y < 3 { UMBRAL_CONFIN } else { SILLAR }); } }
    } }
    Columna { b, tinte: [color565(v3(0.42, 0.36, 0.55)); 256], bioma: [Bioma::Confin; 256] }
}
pub fn inicio(g: &Generador) -> Vec3 { let (x, z) = if g.version == MINCHE { (0, 0) } else if g.version == CONFIN { (0, 46) } else { (0, 92) }; v3(x as f32 + 0.5, punto(g, x, z).alto as f32 + 1.0, z as f32 + 0.5) }
pub fn columna(g: &Generador, cx: i32, cz: i32) -> Columna {
    if g.version == CONFIN { return confin(g, cx, cz); }
    let (ox, oz) = (cx * 16, cz * 16);
    let mut b = vec![AIRE; 256 * ALTO];
    let mut az = Azar::nuevo(hash2(g.semilla ^ 0xD1 ^ (g.version as u64) << 20, cx, cz));
    let minche = g.version == MINCHE;
    let p: [Punto; 256] = std::array::from_fn(|i| punto(g, ox + (i % 16) as i32, oz + (i / 16) as i32));
    let i0 = inicio(g);
    let (ix, iz) = (i0.x.floor() as i32, i0.z.floor() as i32);
    for z in 0..16usize { for x in 0..16usize {
        let (wx, wz, h) = (ox + x as i32, oz + z as i32, p[z * 16 + x].alto);
        let mut pon = |y: i32, q: Bloque| if (0..ALTO as i32).contains(&y) { b[indice(x, y as usize, z)] = q; };
        let r = g.detalle.d2(wx as f32 / 8.0, wz as f32 / 8.0);
        for y in 0..=h { pon(y, if y < 2 { CIMIENTO } else if minche { if h - y < 2 { if r > 0.45 { ARDIENTE } else if r < -0.3 { CENIZA } else { BASALTO } } else { BASALTO } } else if y == h { if h >= 65 { PASTO } else { ARENA } } else if h - y < 4 { TIERRA } else { ROCA }); }
        if minche {
            for y in h + 1..=LAVA_A { pon(y, LAVA); }
            // agujas de basalto
            let q = hash2(g.semilla ^ 0xA6, wx >> 1, wz >> 1);
            if q % 170 == 0 && lejos(wx, wz, (0, 0)) > 14.0 && wx.abs() > 6 && lejos(wx, wz, TEMPLO) > 34.0 { for y in h..h + 5 + (q >> 9) as i32 % 16 { pon(y, BASALTO); } }
            let d = lejos(wx, wz, TEMPLO);
            if d < 25.0 { pon(h, if d < 5.0 { ARDIENTE } else if (wx + wz) & 1 == 0 { SILLAR } else { BASALTO }); }
            // doce pilares alrededor de la arena: sirven para cubrirse
            for k in 0..12 { let t = k as f32 * std::f32::consts::TAU / 12.0 + 0.26; let (px, pz) = (TEMPLO.0 as f32 + t.cos() * 17.0, TEMPLO.1 as f32 + t.sin() * 17.0); if (wx as f32 - px).abs() < 1.1 && (wz as f32 - pz).abs() < 1.1 { let alto = 5 + (k * 5) % 4; for y in 1..=alto { pon(h + y, OBSIDIANA); } pon(h + alto + 1, ARDIENTE); } }
            if wx.abs() == 4 && wz < -10 && wz > -58 && wz.rem_euclid(8) == 0 { pon(h + 1, SILLAR); pon(h + 2, FAROL); }
        } else {
            for y in h + 1..=64 { pon(y, AGUA); }
            let d = lejos(wx, wz, PLAZA);
            if d < 100.0 { ciudad(wx, wz, h, d, g.semilla, &mut pon); }
        }
        // umbral de regreso
        if wz == iz + 5 && (wx - ix).abs() <= 1 { let u = if minche { UMBRAL_MINCHE } else { UMBRAL_CESARES }; for y in 1..=3 { pon(h + y, if wx == ix && y < 3 { u } else { SILLAR }); } }
    } }
    let vetas: &[(Bloque, i32, i32, i32)] = if minche { &[(VETA_ORO, 9, 60, 9), (VETA_PLATA, 9, 60, 9), (CRISTAL, 9, 60, 6), (VETA_HIERRO, 8, 60, 10), (OBSIDIANA, 7, 40, 16)] } else { &[(VETA_ORO, 10, 60, 10), (CRISTAL, 5, 55, 6), (VETA_LAPIS, 5, 55, 8)] };
    for (que, veces, techo, largo) in vetas { for _ in 0..*veces {
        let (mut x, mut y, mut z) = (az.entero(0, 16), az.entero(4, *techo), az.entero(0, 16));
        for _ in 0..*largo {
            if (0..16).contains(&x) && (0..16).contains(&z) && y > 2 { let i = indice(x as usize, y as usize, z as usize); if matches!(b[i], ROCA | BASALTO) { b[i] = *que; } }
            match az.entero(0, 6) { 0 => x += 1, 1 => x -= 1, 2 => y += 1, 3 => y -= 1, 4 => z += 1, _ => z -= 1 }
        }
    } }
    let v = if minche { v3(0.35, 0.22, 0.18) } else { v3(0.36, 0.60, 0.34) };
    Columna { b, tinte: [color565(v); 256], bioma: std::array::from_fn(|i| p[i].bioma) }
}
/// Calles cada 20 bloques, casas de oro y una plaza redonda al centro.
fn ciudad(x: i32, z: i32, h: i32, d: f32, semilla: u64, pon: &mut impl FnMut(i32, Bloque)) {
    if d < 31.0 {
        pon(h, if (27.0..29.0).contains(&d) || (8.0..9.0).contains(&d) { ORO_PULIDO } else if (x + z) & 3 == 0 { SILLAR } else { BALDOSA });
        for k in 0..8 { let t = k as f32 * std::f32::consts::FRAC_PI_4 + 0.39; let (px, pz) = ((t.cos() * 19.0).round() as i32, (t.sin() * 19.0).round() as i32); if (x - px).abs() <= 1 && (z - pz).abs() <= 1 { for y in 1..=6 { pon(h + y, if y == 6 { ORO_PULIDO } else { SILLAR }); } if x == px && z == pz { pon(h + 7, FAROL); } } }
        return;
    }
    let (cx, cz) = ((x + 10).div_euclid(20), (z + 10).div_euclid(20));
    let (u, w) = ((x + 10).rem_euclid(20), (z + 10).rem_euclid(20));
    if u < 5 || w < 5 { pon(h, if u == 0 || u == 4 || w == 0 || w == 4 { SILLAR } else { LAJA }); if (u == 0 || u == 4) && w == 12 { pon(h + 1, SILLAR); pon(h + 2, FAROL); } return; }
    // la manzana entera tiene que caer fuera de la plaza y dentro de la isla
    let c = v2((cx * 20 + 2) as f32, (cz * 20 + 2) as f32).largo();
    if !(43.0..84.0).contains(&c) { return; }
    let s = hash2(semilla ^ 0xC5A2, cx, cz);
    if s % 6 == 0 { if u == 12 && w == 12 { for y in 1..5 { pon(h + y, TRONCO_ARRAYAN); } } if (u - 12).abs() + (w - 12).abs() < 4 { for y in 4..7 { if !(u == 12 && w == 12 && y == 4) { pon(h + y, HOJAS_ARRAYAN); } } } return; }
    let alto = 5 + (s >> 7) as i32 % 3 * 4;
    let (a, b) = (6, 18);
    if u < a || u > b || w < a || w > b { return; }
    let borde = u == a || u == b || w == a || w == b;
    let esquina = (u == a || u == b) && (w == a || w == b);
    pon(h, BALDOSA);
    for y in 1..=alto {
        let piso = y % 4 == 0;
        if esquina || (borde && piso) { pon(h + y, ORO_PULIDO); }
        else if borde { let puerta = w == a && (u == 12) && y <= 2; let vent = y % 4 == 2 && ((u + w) % 3 == 0); if !puerta { pon(h + y, if vent { VIDRIO } else { ESTUCO_BLANCO }); } }
        else if piso && !(y == 4 && u == b - 1 && (a + 2..a + 7).contains(&w)) { pon(h + y, TABLAS_ALERCE); }
    }
    // escalera de bloques junto a la pared: sube al primer piso
    if u == b - 1 && (a + 1..a + 5).contains(&w) { for y in 1..=a + 5 - w { pon(h + y, TABLAS_ALERCE); } }
    let k = (u - a).min(b - u).min(w - a).min(b - w);
    for y in 0..=k { pon(h + alto + 1 + y, if y == k { ORO_PULIDO } else { AIRE }); }
}
/// Cielo y luz propios de cada dimensión.
pub fn cielo(version: u32, t: f32) -> Option<Hora> {
    match version {
        MINCHE => { let k = 0.9 + 0.1 * (t * 1.7).sin(); Some(Hora { sol: v3(0.0, -1.0, 0.0), al_luz: v3(0.3, 0.9, 0.3).unitario(), c_luz: v3(0.50, 0.24, 0.13) * k, c_amb: v3(0.40, 0.24, 0.20) * k, alto: v3(0.05, 0.012, 0.012), bajo: v3(0.34, 0.09, 0.035) * k, ocaso: Vec3::CERO, nube: v3(0.18, 0.06, 0.05), dia: 0.25, cubre: 0.0, bruma: 0.45 }) }
        CESARES => Some(Hora { sol: v3(0.35, 0.30, 0.88).unitario(), al_luz: v3(0.45, 0.62, 0.64).unitario(), c_luz: v3(0.92, 0.72, 0.42), c_amb: v3(0.48, 0.47, 0.50), alto: v3(0.30, 0.40, 0.62), bajo: v3(0.96, 0.78, 0.52), ocaso: v3(0.45, 0.24, 0.06), nube: v3(1.0, 0.86, 0.68), dia: 1.0, cubre: 0.0, bruma: 0.35 }),
        CONFIN => { let k = 0.94 + 0.06 * (t * 0.6).sin(); Some(Hora { sol: v3(0.2, -0.9, 0.3), al_luz: v3(0.35, 0.86, 0.36).unitario(), c_luz: v3(0.50, 0.47, 0.58) * k, c_amb: v3(0.38, 0.37, 0.45) * k, alto: v3(0.015, 0.008, 0.035), bajo: v3(0.20, 0.09, 0.30) * k, ocaso: Vec3::CERO, nube: v3(0.16, 0.08, 0.24), dia: 0.1, cubre: 0.0, bruma: 0.12 }) }
        _ => None,
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn se_llega_caminando_al_jefe() {
        for v in [MINCHE, CESARES, CONFIN] { for semilla in [1, 2026, 77] {
            let g = Generador::con_version(semilla, v);
            let i = inicio(&g);
            let fin = if v == MINCHE { TEMPLO } else { PLAZA };
            // anchura: se puede ir de la llegada a la arena subiendo de a un bloque y sin pisar lava ni agua
            let (a, bajo) = (|x: i32, z: i32| punto(&g, x, z).alto, if v == MINCHE { LAVA_A } else { 64 });
            let mut visto = std::collections::HashSet::from([(i.x as i32, i.z as i32)]);
            let mut cola = std::collections::VecDeque::from([(i.x as i32, i.z as i32)]);
            let mut llega = false;
            while let Some((x, z)) = cola.pop_front() { if lejos(x, z, fin) < 6.0 { llega = true; break; } for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let q = (x + dx, z + dz); if q.0.abs() < 130 && q.1.abs() < 130 && a(q.0, q.1) >= bajo && a(q.0, q.1) - a(x, z) <= 1 && visto.insert(q) { cola.push_back(q); } } }
            assert!(llega, "dimensión {v}, semilla {semilla}");
            let c = g.columna((i.x as i32) >> 4, (i.z as i32) >> 4);
            let u = g.columna(0, (i.z as i32 + 5) >> 4);
            assert!(c.b[indice(0, i.y as usize, i.z as usize & 15)] == AIRE && u.b.contains(&if v == MINCHE { UMBRAL_MINCHE } else if v == CONFIN { UMBRAL_CONFIN } else { UMBRAL_CESARES }));
            if v == CONFIN { for c in cristales() { let q = g.columna(c[0] >> 4, c[2] >> 4); assert_eq!(q.b[indice((c[0] & 15) as usize, c[1] as usize, (c[2] & 15) as usize)], CRISTAL_LUNA); } }
        } }
    }
}
