//! Herramientas, armas y corazas: qué rompe cada una, cuánto duele, cuánto dura y con qué se hace.
use crate::{bloques::*, muebles::{self, F}};
use puelche::prelude::*;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clase { Picota, Hacha, Pala, Echona, Corvo }
/// (clase, nivel 1 a 5). Van seguidas en el catálogo: cinco clases por cada material.
pub fn util(b: Bloque) -> Option<(Clase, u8)> {
    if !(PICOTA_LENGA..=CORVO_LITIO).contains(&b) { return None; }
    let i = b - PICOTA_LENGA;
    Some(([Clase::Picota, Clase::Hacha, Clase::Pala, Clase::Echona, Clase::Corvo][(i % 5) as usize], (i / 5 + 1) as u8))
}
/// Se gasta con el uso y va de a uno: su «cantidad» es lo que le queda, de 1 a 99.
pub fn se_gasta(b: Bloque) -> bool { util(b).is_some() || coraza(b) > 0.0 || b == CHISPERO }
/// Dónde va una prenda (sombrero, pecho, pantalón, zapatillas) y de qué es (cuero, cobre, hierro, litio).
pub fn prenda(b: Bloque) -> Option<(usize, usize)> {
    Some(match b { MANTA_CUERO => (1, 0), CORAZA_COBRE => (1, 1), CORAZA_HIERRO => (1, 2), CORAZA_LITIO => (1, 3), SOMBRERO_CUERO..=ZAPATILLAS_LITIO => { let i = (b - SOMBRERO_CUERO) as usize; ([0, 2, 3][i % 3], i / 3) } _ => return None })
}
/// Puntos de defensa de cada prenda: los de Minecraft (cuero, cobre, hierro y diamante).
pub fn coraza(b: Bloque) -> f32 { prenda(b).map_or(0.0, |(k, m)| [[1.0, 3.0, 2.0, 1.0], [2.0, 4.0, 3.0, 1.0], [2.0, 6.0, 5.0, 2.0], [3.0, 8.0, 6.0, 3.0]][m][k]) }
pub fn dureza(b: Bloque) -> f32 { if prenda(b).is_some_and(|p| p.1 == 3) { 2.0 } else { 0.0 } }
/// Lo que queda de un golpe después de la ropa. Fórmula de Minecraft Java.
pub fn amortiguar(dano: f32, (d, r): (f32, f32)) -> f32 { dano * (1.0 - (d / 5.0).max(d - 4.0 * dano / (r + 8.0)).min(20.0) / 25.0) }
/// Usos que aguanta.
pub fn aguante(b: Bloque) -> f32 { match util(b) { Some((_, n)) => [59.0, 131.0, 190.0, 250.0, 1561.0][n as usize - 1], None => match prenda(b) { Some((k, m)) => [[55.0, 80.0, 75.0, 65.0], [121.0, 176.0, 165.0, 143.0], [165.0, 240.0, 225.0, 195.0], [363.0, 528.0, 495.0, 429.0]][m][k], None => 64.0 } } }
/// (daño, golpes por segundo)
pub fn golpe(b: Option<Bloque>) -> (f32, f32) {
    match b.and_then(util) {
        Some((Clase::Corvo, n)) => ([4.0, 5.0, 5.5, 6.0, 7.0][n as usize - 1], 1.6),
        Some((Clase::Hacha, n)) => ([7.0, 9.0, 9.0, 9.0, 9.0][n as usize - 1], [0.8, 0.8, 0.85, 0.9, 1.0][n as usize - 1]),
        Some((Clase::Picota, n)) => (1.0 + n as f32, 1.2), Some((Clase::Pala, n)) => (1.5 + n as f32, 1.0), Some((Clase::Echona, _)) => (1.0, 2.0 + 0.4),
        None => (1.0, 4.0),
    }
}
/// Para qué material sirve cada clase, y qué nivel pide un bloque para soltar algo.
fn sirve(b: Bloque) -> (Option<Clase>, u8) {
    let d = def(b);
    match b {
        VETA_CARBON | CALICHE => (Some(Clase::Picota), 1), VETA_COBRE | VETA_LAPIS | VETA_HIERRO => (Some(Clase::Picota), 2), VETA_PLATA | VETA_ORO | CRISTAL => (Some(Clase::Picota), 4), OBSIDIANA => (Some(Clase::Picota), 5),
        ARDIENTE | BASALTO => (Some(Clase::Picota), 1),
        _ => match d.mat { Material::Piedra | Material::Metal => (Some(Clase::Picota), (d.forma == Figura::Cubo) as u8), Material::Madera => (Some(Clase::Hacha), 0), Material::Tierra | Material::Arena | Material::Nieve => (Some(Clase::Pala), 0), Material::Hojas => (Some(Clase::Echona), 0), Material::Vidrio => (None, 0) },
    }
}
/// Segundos que toma romper `b` con lo que se lleva en la mano, y si suelta algo. Mismas proporciones que Minecraft.
pub fn romper(b: Bloque, mano: Option<Bloque>) -> (f32, bool) {
    let (clase, pide) = sirve(b);
    let u = mano.and_then(util);
    let apta = u.is_some_and(|u| Some(u.0) == clase);
    let nivel = if apta { u.unwrap().1 } else { 0 };
    let suelta = nivel >= pide;
    let v = if apta { [2.0, 4.0, 5.0, 6.0, 8.0][nivel as usize - 1] } else { 1.0 };
    (def(b).dureza.max(0.03) * if suelta { 1.5 } else { 5.0 } / v, suelta)
}
/// Lo que cae al romper en Supervivencia: puede no ser el mismo bloque.
pub fn suelta(b: Bloque, z: &mut Azar) -> Vec<(Bloque, u16)> {
    match tipo(b) {
        FUEGO => vec![],
        PASTO | SURCO => vec![(TIERRA, 1)], VETA_CARBON => vec![(CARBON, z.entero(1, 3) as u16)], CRISTAL => vec![(LITIO, 1)], CALICHE => vec![(SALITRE, z.entero(2, 5) as u16)], VETA_LAPIS => vec![(LAPIS, z.entero(2, 5) as u16)],
        // el pasto y los árboles también dan de comer
        HIERBA | COIRON => if z.suerte(0.14) { vec![(SEMILLAS, 1)] } else { vec![] }, HOJAS_ARAUCARIA => if z.suerte(0.22) { vec![(PINON, z.entero(1, 4) as u16)] } else if z.suerte(0.1) { vec![(PALO, 1)] } else { vec![] },
        COPAO => vec![(RUMPA, z.entero(1, 3) as u16)], HUIRO => vec![(COCHAYUYO, 1)], HOJAS_ARRAYAN => if z.suerte(0.1) { vec![(FRUTILLA, 1)] } else { vec![] },
        q if def(q).forma == Figura::Hoja => if z.suerte(0.12) { vec![(PALO, 1)] } else { vec![] },
        q if def(q).forma == Figura::Vidrio => vec![], HIELO | HIELO_AZUL => vec![], TELARANA => vec![(LANA, 1)],
        q => vec![(muebles::cosecha(b).unwrap_or(q), 1)],
    }
}

/// Qué pide, qué entrega y junto a qué hay que estar.
#[derive(Clone, Debug)]
pub struct Receta { pub de: Vec<(Bloque, u16)>, pub da: Bloque, pub n: u16, pub junto: Option<F> }
fn madera(b: Bloque) -> bool { matches!(b, TABLAS_ARAUCARIA | TABLAS_LENGA | TABLAS_ULMO | TABLAS_ALERCE) }
/// Lo que sirve para cubrir un ingrediente: cualquier tabla vale por otra.
pub fn vale(pide: Bloque, hay: Bloque) -> bool { pide == hay || (pide == TABLAS_LENGA && madera(hay)) }
pub static UTILES: LazyLock<Vec<Receta>> = LazyLock::new(|| {
    let mut v = vec![];
    let r = |de: &[(Bloque, u16)], da, n, junto| Receta { de: de.to_vec(), da, n, junto };
    v.push(r(&[(TABLAS_LENGA, 2)], PALO, 4, None));
    v.push(r(&[(CARBON, 1), (PALO, 1)], muebles::mueble(F::Aplique, 2), 4, None));
    for (k, m) in [TABLAS_LENGA, ROCA, LINGOTE_COBRE, LINGOTE_HIERRO, LITIO].into_iter().enumerate() {
        for (c, (n, palos)) in [(3, 2), (3, 2), (1, 2), (2, 2), (2, 1)].into_iter().enumerate() { v.push(r(&[(m, n), (PALO, palos)], PICOTA_LENGA + k as u16 * 5 + c as u16, 99, None)); }
    }
    // un juego de ropa por material: 5 + 8 + 7 + 4, como en Minecraft
    for (k, m) in [CUERO, LINGOTE_COBRE, LINGOTE_HIERRO, LITIO].into_iter().enumerate() { let k = k as u16; for (n, da) in [(5, SOMBRERO_CUERO + k * 3), (8, [MANTA_CUERO, CORAZA_COBRE, CORAZA_HIERRO, CORAZA_LITIO][k as usize]), (7, PANTALON_CUERO + k * 3), (4, ZAPATILLAS_CUERO + k * 3)] { v.push(r(&[(m, n)], da, 99, None)); } }
    v.push(r(&[(CUERO, 3), (LANA, 1)], PELOTA, 1, None));
    v.push(r(&[(TABLAS_LENGA, 3), (PALO, 3)], muebles::mueble(F::Fogon, 0), 1, None));
    v.extend([
        r(&[(PAN, 1), (LONGANIZA_ASADA, 1), (PEBRE, 1)], CHORIPAN, 2, None), r(&[(PAN, 1), (LONGANIZA_ASADA, 1)], CHORIPAN, 1, None), r(&[(CARNE_CRUDA, 1), (AJI, 1)], LONGANIZA, 2, None), r(&[(CARNE_CRUDA, 1), (MERKEN, 1)], LONGANIZA, 3, None),
        r(&[(ESCAMA_MAR, 1), (OBSIDIANA, 4), (LITIO, 4)], UMBRAL_CONFIN, 1, None),
        r(&[(ROCA, 3), (CUERO, 1), (LANA, 1)], BOLEADORAS, 8, None), r(&[(ROCA, 3), (LINGOTE_PLATA, 1), (LANA, 1)], BOLEADORAS, 24, None),
        r(&[(ROCA, 8)], muebles::mueble(F::Horno, 0), 1, None), r(&[(LINGOTE_HIERRO, 3)], BALDE, 1, None), r(&[(LINGOTE_HIERRO, 1), (ROCA, 1)], CHISPERO, 99, None),
        r(&[(SALITRE, 5), (ARENA, 4)], TRONADURA, 1, None), r(&[(TRONADURA, 9), (LINGOTE_HIERRO, 4)], TRONADURA_CHUQUI, 1, None),
        // la grande pide el segundo corazón, el que deja Cai Cai Vilú
        r(&[(CORAZON_FUEGO, 1), (TRONADURA_CHUQUI, 9), (ORO_PULIDO, 16), (LITIO, 32)], FURIA_CHERUFE, 1, None), r(&[(LINGOTE_ORO, 4)], ORO_PULIDO, 1, None), r(&[(ORO_PULIDO, 1)], LINGOTE_ORO, 4, None),
        r(&[(OBSIDIANA, 4), (LINGOTE_PLATA, 2), (LITIO, 1)], UMBRAL_MINCHE, 1, None), r(&[(CORAZON_FUEGO, 1), (ORO_PULIDO, 2), (LAPIS, 4)], UMBRAL_CESARES, 1, None),
    ]);
    // en el horno de barro
    for (de, da) in [(VETA_COBRE, LINGOTE_COBRE), (VETA_HIERRO, LINGOTE_HIERRO), (VETA_PLATA, LINGOTE_PLATA), (VETA_ORO, LINGOTE_ORO)] { v.push(r(&[(de, 1), (CARBON, 1)], da, 1, Some(F::Horno))); v.push(r(&[(de, 8), (CARBON, 1)], da, 8, Some(F::Horno))); }
    v.push(r(&[(TRONCO_LENGA, 1), (TABLAS_LENGA, 1)], CARBON, 1, Some(F::Horno)));
    // la cocina: todo lo que hacen los aparatos también se puede hacer desde el taller
    for (f, a, n, b, k) in muebles::PROCESOS { v.push(r(&[(*a, *n)], *b, *k, Some(*f))); }
    // todo lo de antes, con un solo ingrediente
    v.extend(RECETAS.iter().map(|x| Receta { de: vec![(x.0, x.1)], da: x.2, n: x.3, junto: None }));
    v
});
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn la_ropa_protege_como_en_minecraft() {
        let total = |m: usize| (0..4).map(|k| { let b = if k == 1 { [MANTA_CUERO, CORAZA_COBRE, CORAZA_HIERRO, CORAZA_LITIO][m] } else { SOMBRERO_CUERO + m as u16 * 3 + [0, 0, 1, 2][k] }; assert_eq!(prenda(b), Some((k, m))); coraza(b) }).sum::<f32>();
        assert_eq!([0, 1, 2, 3].map(total), [7.0, 10.0, 15.0, 20.0]);
        assert!((amortiguar(10.0, (20.0, 8.0)) - 3.0).abs() < 0.01 && (amortiguar(4.0, (15.0, 0.0)) - 4.0 * (1.0 - 13.0 / 25.0)).abs() < 0.01);
    }
    #[test]
    fn herramientas_en_orden() {
        assert_eq!((util(PICOTA_LENGA), util(CORVO_LITIO), util(HACHA_COBRE), util(ROCA)), (Some((Clase::Picota, 1)), Some((Clase::Corvo, 5)), Some((Clase::Hacha, 3)), None));
        assert!(!romper(ROCA, None).1 && romper(ROCA, Some(PICOTA_LENGA)).1 && !romper(VETA_HIERRO, Some(PICOTA_LENGA)).1 && romper(VETA_HIERRO, Some(PICOTA_PIEDRA)).1 && !romper(OBSIDIANA, Some(PICOTA_HIERRO)).1);
        assert!(romper(TRONCO_LENGA, None).1 && romper(TRONCO_LENGA, Some(HACHA_PIEDRA)).0 < romper(TRONCO_LENGA, None).0 / 3.0);
        assert!((romper(TIERRA, None).0 - 0.7).abs() < 0.15); // como la tierra de Minecraft: 0,75 s
    }
    /// Desde las manos vacías se puede llegar a todo lo necesario para el final.
    #[test]
    fn el_juego_se_puede_terminar() {
        let mut z = Azar::nuevo(1);
        let mut hay: std::collections::HashSet<Bloque> = [CORAZON_FUEGO, CUERO, LANA].into(); // del jefe y de los animales
        let mundo = [PASTO, TIERRA, ROCA, ARENA, TRONCO_LENGA, HIERBA, VETA_CARBON, VETA_COBRE, VETA_HIERRO, VETA_PLATA, VETA_ORO, CRISTAL, OBSIDIANA, VETA_LAPIS];
        for _ in 0..30 {
            let utiles: Vec<Option<Bloque>> = [None].into_iter().chain(hay.iter().copied().filter(|b| util(*b).is_some()).map(Some)).collect();
            for b in mundo { if utiles.iter().any(|u| romper(b, *u).1) { for _ in 0..30 { hay.extend(suelta(b, &mut z).into_iter().map(|q| q.0)); } } }
            let nuevos: Vec<Bloque> = UTILES.iter().filter(|r| r.junto.is_none_or(|f| hay.contains(&muebles::mueble(f, 0))) && r.de.iter().all(|d| hay.iter().any(|h| vale(d.0, *h)))).map(|r| r.da).collect();
            hay.extend(nuevos);
        }
        hay.insert(ESCAMA_MAR); assert!(hay.contains(&LITIO)); for b in [UMBRAL_MINCHE, UMBRAL_CESARES, SOMBRERO_LITIO, ZAPATILLAS_COBRE, CORVO_LITIO, CORAZA_LITIO] { assert!(hay.contains(&b), "no se puede hacer {}", def(b).nombre); }
    }
}
