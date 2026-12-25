//! Cosas que en la mano, en el suelo y en la bolsa van como un dibujo con grosor, igual que en Minecraft: huevos, puertas, faroles, cables, circuitos…
//! Los demás bloques y muebles se ven en 3D. El dibujo sale solo del modelo: así sirve también con los paquetes de texturas.
use crate::{bloques::*, fauna, muebles::{self, familia, F}, texturas::{self, T}};
use puelche::prelude::*;
use std::sync::LazyLock;

/// Desde dónde se mira para dibujarlo. `None` si va en 3D.
fn desde_arriba(b: Bloque) -> Option<bool> {
    let (f, m) = familia(b)?;
    Some(match f { F::Cable | F::Compuerta | F::Modulo => true, F::Mando if matches!(m, 0 | 5) => false,
        F::Puerta | F::Escala | F::Panel | F::Aplique | F::LamparaTecho | F::Vela | F::Macetero | F::Embudo | F::Cuadro | F::Espejo | F::Guitarra | F::Tetera | F::Mata | F::Antena | F::Campana | F::Cortina => false, _ => return None })
}
static LISTA: LazyLock<Vec<Bloque>> = LazyLock::new(|| (HUEVOS..HUEVOS + fauna::TODAS.len() as Bloque).chain((muebles::PRIMERO..HUEVOS).filter(|b| muebles::existe(*b) && desde_arriba(*b).is_some())).collect());
/// Capa de la textura donde quedó el dibujo de un objeto, si es de los que van planos.
pub fn capa(b: Bloque) -> Option<u32> { static M: LazyLock<std::collections::HashMap<Bloque, u32>> = LazyLock::new(|| LISTA.iter().enumerate().map(|(i, b)| (*b, (texturas::TODAS.len() + i) as u32)).collect()); M.get(&tipo(b)).copied() }
/// Todos los dibujos, en el orden de sus capas. `capas` son las texturas del paquete puesto.
pub fn crear(capas: &[Vec<Color>], lado: usize) -> Vec<Vec<Color>> { LISTA.iter().map(|b| if let Some(e) = huevo_de(*b) { huevo(capas, e) } else { retrato(capas, lado, *b) }).collect() }
fn huevo(capas: &[Vec<Color>], e: fauna::Especie) -> Vec<Color> {
    let (a, b) = fauna::colores(e); let tinta = |q: Color, k: Color| Color::de_vec3(q.vec3().por(k.vec3()));
    capas[T::HuevoSer as usize].iter().zip(&capas[T::HuevoSerManchas as usize]).map(|(x, y)| if y.canales()[3] > 127 { tinta(*y, b) } else { let z = x.canales()[3]; tinta(*x, a).alfa(z as f32 / 255.0) }).collect()
}
fn retrato(capas: &[Vec<Color>], lado: usize, b: Bloque) -> Vec<Color> {
    let arriba = desde_arriba(b).unwrap(); let b = muebles::nuevo(b, 0); let mut ps: Vec<(muebles::Pieza, i32)> = vec![];
    if muebles::es(b, F::Cable) { ps.extend(muebles::cableado(b, 0b110011).iter().map(|q| (*q, 0))); } else { let b = match familia(b) { Some((F::Mando, _)) => con_estado(b, muebles::OTRA), Some((F::Panel, _)) => con_estado(b, 0b1010), Some((F::Mata, _)) => con_estado(b, 3), _ => b }; ps.extend(muebles::piezas(b).0.iter().map(|q| (*q, 0))); if muebles::modo(b) == muebles::Modo::Alto { ps.extend(muebles::piezas(con_estado(b, estado(b) | muebles::OTRA)).0.iter().map(|q| (*q, 16))); } }
    // en dieciseisavos: x hacia la derecha, v hacia arriba en la imagen, w hacia quien mira
    let eje = |p: [i8; 3], s: i32| if arriba { (p[0] as i32, 16 - p[2] as i32, p[1] as i32) } else { (p[0] as i32, p[1] as i32 + s, p[2] as i32) };
    let (mut x0, mut x1, mut y0, mut y1) = (99, -99, 99, -99); for (q, s) in &ps { for p in [q.a, q.b] { let (x, y, _) = eje(p, *s); x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); } }
    let l = lado as i32; let g = l / 32; let k = ((32 * g) / (x1 - x0).max(y1 - y0).max(1)).clamp(1, 3 * g); let (dx, dy) = ((l - (x1 - x0) * k) / 2, (l - (y1 - y0) * k) / 2);
    let mut v: Vec<Option<(i32, Vec3)>> = vec![None; lado * lado];
    for (q, s) in &ps { let (a, b) = (eje(q.a, *s), eje(q.b, *s)); let w = a.2.max(b.2); let t = &capas[q.t as usize];
        for y in a.1.min(b.1) * k..a.1.max(b.1) * k { for x in a.0 * k..b.0 * k { let (i, j) = (x - x0 * k + dx, l - 1 - (y - y0 * k + dy)); if !(0..l).contains(&i) || !(0..l).contains(&j) { continue; }
            // la misma parte del dibujo que se ve en el mueble puesto
            let (u, r) = ((x as f32 + 0.5) / k as f32 / 16.0, (y - s * k) as f32 / k as f32 / 16.0 + 0.5 / k as f32 / 16.0); let (tx, ty) = ((u.rem_euclid(1.0) * l as f32) as usize, (((1.0 - r).rem_euclid(1.0)) * l as f32) as usize); let c = t[ty.min(lado - 1) * lado + tx.min(lado - 1)]; if c.canales()[3] < 107 { continue; }
            let o = &mut v[(j * l + i) as usize]; if o.is_none_or(|o| o.0 <= w) { *o = Some((w, c.vec3())); } } } }
    // luz desde arriba a la izquierda donde hay relieve, y un contorno oscuro como el de los demás objetos
    let en = |i: i32, j: i32| if (0..l).contains(&i) && (0..l).contains(&j) { v[(j * l + i) as usize] } else { None };
    (0..l * l).map(|n| { let (i, j) = (n % l, n / l); match en(i, j) {
        Some((w, c)) => { let baja = |q: Option<(i32, Vec3)>| q.is_none_or(|q| q.0 < w); let e = if baja(en(i - 1, j)) || baja(en(i, j - 1)) { 1.16 } else if baja(en(i + 1, j)) || baja(en(i, j + 1)) { 0.74 } else { 1.0 }; { let q = c * e; Color::de_vec3(v3(q.x.min(1.0), q.y.min(1.0), q.z.min(1.0))) } }
        None => { let c: Vec<Vec3> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|d| en(i + d.0, j + d.1)).map(|q| q.1).collect(); if c.is_empty() { Color::rgba(0, 0, 0, 0) } else { Color::de_vec3(c.iter().fold(Vec3::CERO, |a, b| a + *b) / c.len() as f32 * 0.32) } } } }).collect()
}
#[cfg(test)]
mod pruebas { use super::*; #[test] #[ignore] fn lamina_laminas() { let (c, l) = texturas::capas(None); let mut o = String::new(); for (b, v) in LISTA.iter().zip(crear(&c, l)) { o += &def(*b).nombre.replace(' ', "_"); for c in v { let q = c.canales(); o += &format!(" {:02x}{:02x}{:02x}{:02x}", q[0], q[1], q[2], q[3]); } o += "\n"; } std::fs::write("/tmp/lam.txt", o).unwrap(); } }
