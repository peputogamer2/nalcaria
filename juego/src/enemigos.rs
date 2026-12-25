//! Los que hacen daño: personajes de la mitología chilena, los lanzas de la noche y los dos jefes.
use crate::{bloques::*, fauna::*, genera::Bioma, mundo::Mundo};
use puelche::prelude::*;
use std::f32::consts::TAU;

/// Vida, daño, velocidad, alcance del golpe y pausa entre golpes.
#[derive(Clone, Copy)]
pub struct Fuerza { pub vida: f32, pub dano: f32, pub vel: f32, pub alcance: f32, pub pausa: f32, pub vista: f32 }
pub const MINCHE: u32 = 100;
pub const CESARES: u32 = 101;
/// Dónde espera cada jefe.
pub const TEMPLO: (i32, i32) = (0, -84);
pub const PLAZA: (i32, i32) = (0, 0);

impl Especie {
    pub fn fuerza(self) -> Option<Fuerza> {
        let f = |vida, dano, vel, alcance, pausa, vista| Some(Fuerza { vida, dano, vel, alcance, pausa, vista });
        match self {
            Especie::Lanza => f(20.0, 3.0, 3.1, 1.5, 1.0, 20.0), Especie::TueTue => f(14.0, 3.0, 5.0, 1.3, 1.6, 24.0), Especie::Calchona => f(24.0, 3.0, 2.5, 1.6, 1.0, 20.0), Especie::Chupacabras => f(18.0, 4.0, 3.4, 1.6, 1.0, 22.0),
            Especie::Culebron => f(30.0, 4.0, 2.3, 1.9, 1.2, 18.0), Especie::Trauco => f(26.0, 5.0, 2.2, 1.7, 1.3, 18.0), Especie::Imbunche => f(28.0, 4.0, 2.1, 1.7, 1.1, 18.0), Especie::Anchimallen => f(10.0, 2.0, 3.6, 1.2, 0.8, 22.0),
            Especie::Camahueto => f(40.0, 7.0, 3.0, 2.0, 1.6, 14.0), Especie::Soldado => f(26.0, 5.0, 2.5, 2.0, 1.0, 24.0), Especie::Cherufe => f(160.0, 8.0, 2.0, 3.0, 1.5, 60.0), Especie::CaiCai => f(240.0, 9.0, 8.0, 3.2, 2.0, 90.0),
            _ => None,
        }
    }
    pub fn jefe(self) -> bool { matches!(self, Especie::Cherufe | Especie::CaiCai) }
    pub fn vuela(self) -> bool { matches!(self, Especie::TueTue | Especie::CaiCai) }
    pub fn mato(self) -> &'static str {
        match self { Especie::Lanza => "Te asaltó un lanza", Especie::TueTue => "Oíste al Tue-tué demasiado cerca", Especie::Calchona => "Te encontró la Calchona", Especie::Chupacabras => "El Chupacabras no comía solo cabras", Especie::Culebron => "Despertaste al Culebrón", Especie::Trauco => "Te miró el Trauco", Especie::Imbunche => "El Imbunche cuidaba esa cueva", Especie::Anchimallen => "Te quemó un Anchimallén", Especie::Camahueto => "Te embistió un Camahueto", Especie::Soldado => "Un guardia de los Césares te cerró el paso", Especie::Cherufe => "El Cherufe te convirtió en ceniza", Especie::CaiCai => "Cai Cai Vilú subió las aguas", _ => "Te derrotaron" }
    }
    /// Lo que deja al caer.
    pub fn botin(self, z: &mut Azar) -> Vec<(Bloque, u16)> {
        let n = |z: &mut Azar, a, b| z.entero(a, b) as u16;
        let v = match self {
            Especie::Gallina => vec![(POLLO_CRUDO, 1)], Especie::Oveja => vec![(CARNE_CRUDA, n(z, 1, 3)), (LANA, 1)], Especie::Vaca => vec![(CARNE_CRUDA, n(z, 1, 4)), (CUERO, n(z, 0, 3))], Especie::Chancho => vec![(CARNE_CRUDA, n(z, 1, 4)), (LONGANIZA, n(z, 0, 3))], Especie::Llama => vec![(CARNE_CRUDA, 2), (LANA, 1), (CUERO, 1)],
            Especie::Lanza => vec![(COMPLETO, n(z, 0, 2)), (LINGOTE_PLATA, z.suerte(0.2) as u16)], Especie::TueTue => vec![(LANA, n(z, 0, 2))], Especie::Calchona => vec![(LANA, n(z, 1, 4))], Especie::Chupacabras => vec![(CUERO, n(z, 1, 3))],
            Especie::Culebron => vec![(LINGOTE_ORO, n(z, 0, 3)), (CUERO, 1)], Especie::Trauco => vec![(PALO, n(z, 1, 4)), (HACHA_PIEDRA, if z.suerte(0.15) { 60 } else { 0 })], Especie::Imbunche => vec![(CUERO, 1), (LINGOTE_PLATA, z.suerte(0.35) as u16)],
            Especie::Anchimallen => vec![(CARBON, n(z, 1, 3))], Especie::Camahueto => vec![(CARNE_CRUDA, 3), (LINGOTE_PLATA, n(z, 1, 4))], Especie::Soldado => vec![(LINGOTE_HIERRO, n(z, 0, 3)), (LINGOTE_ORO, z.suerte(0.3) as u16)],
            Especie::Cherufe => vec![(CORAZON_FUEGO, 1), (LINGOTE_ORO, 6), (LITIO, 4)], Especie::CaiCai => vec![(ORO_PULIDO, 12), (LITIO, 12), (CORAZON_FUEGO, 1)], _ => vec![],
        };
        v.into_iter().filter(|q| q.1 > 0).collect()
    }
}
/// Quién puede salir de noche en cada lugar.
pub fn nocturnos(b: Bioma) -> &'static [Especie] {
    use Especie::*;
    match b {
        Bioma::Pradera | Bioma::ValleCentral => &[Calchona, Chupacabras, TueTue, Culebron], Bioma::MatorralCentral => &[Culebron, Chupacabras, TueTue], Bioma::Araucania | Bioma::BosqueDeLengas => &[TueTue, Calchona, Anchimallen],
        Bioma::Chiloe | Bioma::Arrayanes | Bioma::SelvaValdiviana => &[Trauco, TueTue, Camahueto, Trauco], Bioma::Estepa | Bioma::PatagoniaNevada => &[Anchimallen, Calchona], Bioma::DesiertoFlorido | Bioma::DesiertoAtacama | Bioma::Altiplano => &[Chupacabras, Anchimallen], _ => &[],
    }
}
pub(crate) fn figura(e: Especie, s: u64) -> (Modelo, f32) {
    let humano = |piel: u32, torso: u32, pierna: u32, k: f32| -> Modelo {
        let mut m = vec![];
        for q in [-1.0f32, 1.0] {
            let f = if q > 0.0 { std::f32::consts::PI } else { 0.0 };
            m.push(an(pz([q * 0.105, 0.40, 0.0], [0.17, 0.72, 0.19], pierna), [q * 0.105, 0.76, 0.0], Anim::Pata(f))); m.push(an(pz([q * 0.105, 0.05, -0.04], [0.18, 0.10, 0.28], 0x1c1a1a), [q * 0.105, 0.76, 0.0], Anim::Pata(f)));
            m.push(an(pz([q * 0.285, 1.02, 0.0], [0.13, 0.46, 0.15], torso), [q * 0.27, 1.24, 0.0], Anim::Brazo(f + std::f32::consts::PI))); m.push(an(pz([q * 0.285, 0.75, 0.0], [0.11, 0.11, 0.12], piel), [q * 0.27, 1.24, 0.0], Anim::Brazo(f + std::f32::consts::PI)));
        }
        m.push(pz([0.0, 1.02, 0.0], [0.44, 0.54, 0.26], torso));
        if k != 1.0 { for p in &mut m { p.c = p.c * k; p.t = p.t * k; p.piv = p.piv * k; } }
        m
    };
    let b = [0.0, 1.34, 0.0];
    let cab = |c: [f32; 3], t: [f32; 3], k: u32| an(pz(c, t, k), b, Anim::Cabeza);
    match e {
        Especie::Lanza => { // polerón con capucha, gorro y bufanda hasta los ojos
            let ropa = [0x2a2d33, 0x5a1f24, 0x1f3350, 0x3b3f2a][(s % 4) as usize];
            let mut m = humano(0xb67d57, ropa, 0x33373f, 1.0);
            m.extend([cab([0.0, 1.49, 0.0], [0.30, 0.31, 0.29], 0xb67d57), cab([0.0, 1.52, 0.03], [0.37, 0.38, 0.31], ropa), cab([0.0, 1.42, -0.02], [0.32, 0.13, 0.31], 0x15161a), cab([0.0, 1.66, -0.06], [0.33, 0.07, 0.31], 0x15161a), cab([0.0, 1.64, -0.23], [0.26, 0.02, 0.12], 0x15161a), pz([0.0, 0.86, -0.15], [0.26, 0.12, 0.04], 0x1a1b20)]);
            for q in [-1.0, 1.0] { m.push(cab([q * 0.07, 1.54, -0.15], [0.05, 0.03, 0.01], 0xf0f0f0)); m.push(cab([q * 0.07, 1.54, -0.156], [0.02, 0.03, 0.01], 0x111111)); }
            m.push(an(pz([0.285, 0.75, -0.16], [0.02, 0.05, 0.22], 0xc8ced4), [0.27, 1.24, 0.0], Anim::Brazo(0.0)));
            (m, 1.72)
        }
        Especie::TueTue => { // cabeza que vuela con sus orejas
            let o = [0.0, 0.3, 0.0];
            let mut m = vec![pz([0.0, 0.32, 0.0], [0.44, 0.46, 0.42], 0x8d7d6c), pz([0.0, 0.56, 0.04], [0.47, 0.12, 0.44], 0x1c1a1c), pz([0.0, 0.34, 0.20], [0.46, 0.46, 0.08], 0x1c1a1c), pz([0.0, 0.27, -0.25], [0.09, 0.09, 0.12], 0x6d5d4e), pz([0.0, 0.16, -0.215], [0.24, 0.05, 0.02], 0x2a0d0d)];
            for q in [-1.0f32, 1.0] { m.push(pz([q * 0.11, 0.38, -0.215], [0.09, 0.07, 0.02], 0xffc23a)); m.push(an(pz([q * 0.58, 0.40, 0.04], [0.74, 0.04, 0.42], 0x3a2c30), [q * 0.2, o[1] + 0.1, 0.0], Anim::Ala(q))); m.push(an(pz([q * 0.95, 0.40, 0.10], [0.42, 0.03, 0.26], 0x2a2024), [q * 0.2, o[1] + 0.1, 0.0], Anim::Ala(q))); }
            (m, 0.7)
        }
        Especie::Calchona => { let (mut m, _) = modelo(Especie::Oveja, None, s); for p in &mut m { p.color = match p.color { 0xefe8da | 0xe2d8c5 => 0x26222a, _ => 0x6a5a58 }; } for q in [-1.0, 1.0] { m.push(an(pz([q * 0.07, 0.98, -0.72], [0.05, 0.05, 0.03], 0xff4a3a), [0.0, 0.8, -0.45], Anim::Cabeza)); m.push(an(pz([q * 0.13, 0.86, -0.56], [0.05, 0.5, 0.05], 0x141216), [0.0, 0.8, -0.45], Anim::Cabeza)); } (m, 1.1) }
        Especie::Chupacabras => { let mut m = cuadrupedo(&Cuad { pata: 0.42, gp: 0.10, cuerpo: [0.30, 0.34, 0.72], cuello: [0.18, 0.16, 0.18], cab: [0.24, 0.22, 0.26], hocico: 0.14, oreja: [0.07, 0.22], cola: [0.06, 0.4], c: [0x5c6058, 0x7a7d70, 0x4a4e48, 0x565a52] }); for k in 0..6 { m.push(pz([0.0, 0.82, -0.3 + k as f32 * 0.12], [0.03, 0.14, 0.05], 0x2a2c28)); } (m, 1.0) }
        Especie::Culebron => { let mut m = vec![]; for k in 0..7 { let z = -0.5 + k as f32 * 0.36; let g = 0.44 - k as f32 * 0.045; m.push(an(pz([0.0, g * 0.5, z], [g, g, 0.40], if k % 2 == 0 { 0x3f5a2c } else { 0x4f6c36 }), [0.0, 0.2, z], Anim::Cola)); m.push(an(pz([0.0, g + 0.05, z], [0.10, 0.14, 0.34], 0x2a221c), [0.0, 0.2, z], Anim::Cola)); } let q = [0.0, 0.3, -0.6]; m.extend([an(pz([0.0, 0.46, -0.86], [0.46, 0.38, 0.52], 0x4a6632), q, Anim::Cabeza), an(pz([0.0, 0.34, -1.16], [0.34, 0.16, 0.22], 0x5f7a40), q, Anim::Cabeza), an(pz([0.0, 0.72, -0.74], [0.5, 0.18, 0.3], 0x2a221c), q, Anim::Cabeza)]); for w in [-1.0, 1.0] { m.push(an(pz([w * 0.16, 0.56, -1.12], [0.08, 0.07, 0.04], 0xffd23a), q, Anim::Cabeza)); m.push(an(pz([w * 0.10, 0.22, -1.22], [0.04, 0.12, 0.04], 0xf2ecdc), q, Anim::Cabeza)); } (m, 0.95) }
        Especie::Trauco => { let mut m = humano(0x9a7452, 0x5a4a2c, 0x4a3c24, 0.72); let r = |c: [f32; 3], t: [f32; 3], k: u32| an(pz([c[0] * 0.72, c[1] * 0.72, c[2] * 0.72], [t[0] * 0.72, t[1] * 0.72, t[2] * 0.72], k), [0.0, 0.96, 0.0], Anim::Cabeza); m.extend([r([0.0, 1.50, 0.0], [0.34, 0.34, 0.33], 0x9a7452), r([0.0, 1.36, -0.13], [0.32, 0.30, 0.12], 0x3a2c1e), r([0.0, 1.70, 0.0], [0.62, 0.05, 0.62], 0x6a5a34), r([0.0, 1.90, 0.0], [0.30, 0.40, 0.30], 0x7a683c), r([0.0, 2.14, 0.0], [0.14, 0.16, 0.14], 0x7a683c), r([0.0, 1.50, -0.20], [0.08, 0.10, 0.10], 0x845f40)]); for q in [-1.0, 1.0] { m.push(r([q * 0.08, 1.58, -0.17], [0.05, 0.05, 0.01], 0xd8ff5a)); } m.push(an(pz([0.21, 0.52, -0.22], [0.03, 0.03, 0.44], 0x7a5230), [0.19, 0.89, 0.0], Anim::Brazo(0.0))); m.push(an(pz([0.21, 0.56, -0.42], [0.03, 0.16, 0.12], 0x9aa0a8), [0.19, 0.89, 0.0], Anim::Brazo(0.0))); (m, 1.35) }
        Especie::Imbunche => { let mut m = humano(0x8a6a58, 0x6a5044, 0x3a2e28, 1.0); m.extend([cab([0.0, 1.46, 0.02], [0.32, 0.32, 0.30], 0x8a6a58), cab([0.0, 1.62, 0.06], [0.36, 0.14, 0.34], 0x2a2220), cab([0.0, 1.40, -0.15], [0.20, 0.06, 0.02], 0x2a0d0d)]); for q in [-1.0, 1.0] { m.push(cab([q * 0.08, 1.52, -0.135], [0.05, 0.05, 0.02], 0xfff0a0)); m.push(pz([q * 0.16, 1.20, 0.16], [0.10, 0.12, 0.10], 0x5a4438)); } for k in 0..5 { m.push(pz([-0.16 + k as f32 * 0.08, 0.98, -0.14], [0.03, 0.46, 0.02], 0x4a382e)); } (m, 1.65) }
        Especie::Anchimallen => { let mut m = vec![pz([0.0, 0.5, 0.0], [0.34, 0.34, 0.34], 0xffe08a), pz([0.0, 0.5, 0.0], [0.42, 0.22, 0.42], 0xffa030), pz([0.0, 0.5, 0.0], [0.22, 0.46, 0.22], 0xffb840), pz([0.0, 0.26, 0.06], [0.16, 0.16, 0.16], 0xff7a1a), pz([0.0, 0.12, 0.10], [0.09, 0.12, 0.09], 0xe0480c)]; for q in [-1.0, 1.0] { m.push(pz([q * 0.08, 0.54, -0.215], [0.05, 0.07, 0.02], 0x3a1408)); } (m, 0.75) }
        Especie::Camahueto => { let (mut m, _) = modelo(Especie::Vaca, None, 0); for p in &mut m { p.color = match p.color { 0x2c2826 => 0x4a6a5e, 0xf1ece2 => 0x8fb0a0, k => k }; } m.push(an(pz([0.0, 1.62, -1.02], [0.07, 0.07, 0.5], 0xf4f1e4), [0.0, 1.1, -0.65], Anim::Cabeza)); (m, 1.5) }
        Especie::Soldado => { let mut m = humano(0x9fc4c8, 0xc9a23a, 0x6a2430, 1.0); m.extend([cab([0.0, 1.49, 0.0], [0.29, 0.30, 0.28], 0x9fc4c8), cab([0.0, 1.66, 0.0], [0.36, 0.14, 0.40], 0xd9b24a), cab([0.0, 1.76, 0.0], [0.05, 0.12, 0.42], 0xb02a34), cab([0.0, 1.61, 0.0], [0.42, 0.03, 0.56], 0xd9b24a), pz([0.0, 1.06, -0.02], [0.47, 0.46, 0.30], 0xd9b24a), an(pz([0.285, 0.75, -0.2], [0.04, 0.04, 1.5], 0x7a5230), [0.27, 1.24, 0.0], Anim::Brazo(0.0)), an(pz([0.285, 0.75, -1.0], [0.03, 0.10, 0.22], 0xe6eaee), [0.27, 1.24, 0.0], Anim::Brazo(0.0))]); for q in [-1.0, 1.0] { m.push(cab([q * 0.07, 1.53, -0.145], [0.05, 0.04, 0.01], 0xe8ffff)); } (m, 1.8) }
        Especie::Cherufe => { // gigante de roca con grietas de lava
            let mut m = humano(0xff7a1a, 0x2c2628, 0x241f22, 2.1);
            let q = [0.0, 2.8, 0.0]; let c = |c: [f32; 3], t: [f32; 3], k: u32| an(pz(c, t, k), q, Anim::Cabeza);
            m.extend([pz([0.0, 2.2, 0.0], [1.25, 1.1, 0.75], 0x2c2628), pz([0.0, 2.25, -0.39], [0.5, 0.6, 0.03], 0xff8a20), pz([0.0, 2.25, -0.40], [0.2, 0.9, 0.03], 0xffc040), pz([-0.62, 2.62, 0.0], [0.5, 0.5, 0.7], 0x3a3234), pz([0.62, 2.62, 0.0], [0.5, 0.5, 0.7], 0x3a3234), c([0.0, 3.12, -0.05], [0.7, 0.62, 0.62], 0x322b2e), c([0.0, 2.95, -0.37], [0.42, 0.10, 0.03], 0xffb030)]);
            for w in [-1.0, 1.0] { m.push(c([w * 0.17, 3.2, -0.37], [0.14, 0.09, 0.03], 0xffe070)); m.push(c([w * 0.3, 3.55, 0.0], [0.14, 0.4, 0.14], 0x1c181a)); for k in 0..3 { m.push(pz([w * (0.2 + k as f32 * 0.16), 1.85 + k as f32 * 0.3, -0.385], [0.05, 0.34, 0.03], 0xff6a14)); } }
            (m, 3.5)
        }
        Especie::CaiCai => { // la serpiente del mar
            let mut m = vec![];
            for k in 0..12 { let z = 0.2 + k as f32 * 0.86; let g = 1.25 - k as f32 * 0.085; m.push(an(pz([0.0, 1.0, z], [g, g, 0.95], if k % 2 == 0 { 0x1f6a7a } else { 0x2a8494 }), [0.0, 1.0, z - 0.6], Anim::Cola)); m.push(an(pz([0.0, 1.0 - g * 0.42, z], [g * 0.7, g * 0.3, 0.9], 0xbfe6d8), [0.0, 1.0, z - 0.6], Anim::Cola)); m.push(an(pz([0.0, 1.0 + g * 0.66, z], [0.10, 0.5, 0.6], 0x38c0b0), [0.0, 1.0, z - 0.6], Anim::Cola)); }
            let q = [0.0, 1.0, -0.2]; let c = |c: [f32; 3], t: [f32; 3], k: u32| an(pz(c, t, k), q, Anim::Cabeza);
            m.extend([c([0.0, 1.15, -1.0], [1.4, 1.1, 1.5], 0x1c5f70), c([0.0, 0.95, -2.0], [1.0, 0.55, 0.9], 0x267a8a), c([0.0, 0.62, -1.8], [0.9, 0.22, 1.1], 0xbfe6d8), c([0.0, 1.95, -0.8], [0.16, 0.8, 1.1], 0x38c0b0)]);
            for w in [-1.0, 1.0] { m.push(c([w * 0.52, 1.45, -1.72], [0.26, 0.26, 0.08], 0xffe050)); m.push(c([w * 0.55, 1.45, -1.765], [0.10, 0.22, 0.04], 0x101418)); m.push(c([w * 0.9, 1.5, -0.6], [0.5, 0.9, 0.12], 0x38c0b0)); for k in 0..3 { m.push(c([w * (0.18 + k as f32 * 0.13), 0.70, -2.4 + k as f32 * 0.12], [0.07, 0.22, 0.07], 0xf6f2e4)); } }
            (m, 2.4)
        }
        _ => unreachable!(),
    }
}
impl Ser {
    /// Persigue a quien tenga más cerca. Los que vuelan se mueven aquí mismo; el resto sigue con la física de todos.
    pub(crate) fn acechar(&mut self, m: &Mundo, ent: &Entorno, f: Fuerza, dt: f32, z: &mut Azar) -> bool {
        let lejos = |p: &Vec3| (*p - self.p).largo();
        let mas = |v: &mut dyn Iterator<Item = Vec3>| v.filter(|p| lejos(p) < f.vista).min_by(|a, b| lejos(a).total_cmp(&lejos(b)));
        let mut meta = mas(&mut ent.blancos.iter().map(|b| b.1));
        if self.e == Especie::Lanza { if let Some(g) = mas(&mut ent.gente.iter().copied()) { if meta.is_none_or(|j| lejos(&g) < lejos(&j) * 0.8) { meta = Some(g); } } }
        if self.e == Especie::CaiCai { // rodea la plaza y cada tanto se lanza
            let c = v3(PLAZA.0 as f32 + 0.5, 78.0, PLAZA.1 as f32 + 0.5);
            let baja = (self.fase * 0.42).sin() > 0.55;
            let g = self.fase * 0.5;
            let q = match meta { Some(j) if baja && self.dolor <= 0.0 => j + v3(0.0, 0.2, 0.0), _ => c + v3(g.cos() * 22.0, 4.0 * (self.fase * 0.9).sin(), g.sin() * 22.0) };
            let d = q - self.p;
            let v = d / d.largo().max(1.0) * f.vel * if baja { 1.3 } else { 1.0 };
            self.v += (v - self.v) * (1.0 - (-1.8 * dt).exp());
            self.p += self.v * dt;
            let piso = m.superficie(self.p.x.floor() as i32, self.p.z.floor() as i32);
            if piso < 150 { self.p.y = self.p.y.max(piso as f32 - 0.4); }
            self.meta = self.v.x.atan2(-self.v.z);
            let g = (self.meta - self.giro + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
            self.giro += g * (1.0 - (-3.0 * dt).exp()); self.paso += dt * 3.0;
            return true;
        }
        if self.e == Especie::TueTue {
            let piso = m.superficie(self.p.x.floor() as i32, self.p.z.floor() as i32) as f32;
            let q = match meta { Some(j) if self.ataque <= 0.0 && self.dolor <= 0.0 => j + v3(0.0, 1.2, 0.0), Some(j) => j + v3((self.fase * 1.1).cos() * 5.0, 5.0, (self.fase * 1.1).sin() * 5.0), None => self.p + v3(self.fase.sin(), (piso + 7.0 - self.p.y) * 0.3, self.fase.cos()) * 3.0 };
            let d = q - self.p;
            self.v += (d / d.largo().max(1.0) * f.vel - self.v) * (1.0 - (-2.6 * dt).exp());
            let mut c = Caja { pies: self.p, ancho: 0.5, alto: 0.6 };
            c.mover_entre(self.v * dt, 0.0, false, &mut vec![], |a, b, v| m.solidos(a, b, v));
            self.p = c.pies; self.paso += dt * 5.0;
            if self.v.largo() > 0.5 { self.giro = self.v.x.atan2(-self.v.z); }
            return true;
        }
        if self.corre > 0.0 { // arranca con lo robado
            if let Some(j) = meta { if self.reloj <= 0.15 { let d = self.p - j; self.meta = d.x.atan2(-d.z); self.anda = true; self.reloj = 0.16; } }
            return false;
        }
        if let Some(j) = meta { if self.reloj <= 0.15 {
            let d = j - self.p;
            self.meta = d.x.atan2(-d.z); self.anda = v2(d.x, d.z).largo() > f.alcance * 0.7; self.reloj = 0.16;
        } } else if self.reloj < 0.0 && self.e.jefe() { self.meta = z.entre(0.0, TAU); }
        false
    }
}
/// Algo que va por el aire: bola de fuego, chorro de agua o boleadoras.
#[derive(Clone, Copy)]
pub struct Tiro { pub p: Vec3, pub v: Vec3, pub dano: f32, pub clase: u8, pub vida: f32, pub mio: bool, /// Jugador que lo lanzó.
    pub de: u32, pub causa: &'static str }
/// Golpe que recibió un jugador.
#[derive(Clone, Copy)]
pub struct Recibido { pub dano: f32, pub de: Vec3, pub causa: &'static str, pub roba: Option<u32> }

impl Fauna {
    fn uno(&mut self, e: Especie, p: Vec3, z: &mut Azar) { let mut s = Ser::nuevo(e, p, None, None, z); s.id = self.id(); self.seres.push(s); }
    /// Una de cada criatura frente a la cámara, para fotos.
    pub fn fila(&mut self, p: Vec3, giro: f32) {
        let mut z = Azar::nuevo(4);
        let (f, l) = (v3(giro.sin(), 0.0, -giro.cos()), v3(giro.cos(), 0.0, giro.sin()));
        for (i, e) in TODAS.iter().filter(|e| e.fuerza().is_some()).enumerate() { let j = e.jefe(); let d = if j { 13.0 } else { 6.0 }; self.uno(*e, p + f * d + l * if *e == Especie::Cherufe { -6.0 } else if j { 6.0 } else { (i as f32 - 4.5) * 1.35 }, &mut z); let s = self.seres.last_mut().unwrap(); s.giro = giro + std::f32::consts::PI + 0.45; s.meta = s.giro; s.reloj = 99.0; }
    }
    /// Hace aparecer enemigos según la hora, el lugar y la dimensión.
    pub(crate) fn amenazas(&mut self, m: &Mundo, jug: Vec3, z: &mut Azar) {
        // en Pacífico los enemigos se van al tiro
        if !self.peligro { self.seres.retain(|s| s.e.fuerza().is_none() || s.e.jefe()); return; }
        let q = self.cuantos; let hasta = |n: usize| (n as f32 * q).round() as usize;
        let n = self.seres.iter().filter(|s| s.e.fuerza().is_some() && (s.p - jug).largo() < 70.0).count();
        let (jx, jz) = (jug.x as i32, jug.z as i32);
        let (a, r) = (z.entre(0.0, TAU), z.entre(17.0, 42.0));
        let (x, zz) = (jx + (a.cos() * r) as i32, jz + (a.sin() * r) as i32);
        match m.gen.version {
            MINCHE => {
                let t = v3(TEMPLO.0 as f32 + 0.5, 41.0, TEMPLO.1 as f32 + 0.5);
                if self.jefe_vivo && (t - jug).largo() < 46.0 && !self.seres.iter().any(|s| s.e == Especie::Cherufe) { self.uno(Especie::Cherufe, t, z); }
                if n < hasta(7) && z.suerte(0.10 * q) { if let Some(p) = Self::suelo(m, x, zz) { self.uno(if z.suerte(0.6) { Especie::Anchimallen } else { Especie::Imbunche }, p, z); } }
                return;
            }
            CESARES => {
                let t = v3(PLAZA.0 as f32 + 0.5, 84.0, PLAZA.1 as f32 + 0.5);
                if self.jefe_vivo && (t - jug).largo() < 48.0 && !self.seres.iter().any(|s| s.e == Especie::CaiCai) { self.uno(Especie::CaiCai, t, z); }
                if n < hasta(6) && z.suerte(0.09 * q) { if let Some(p) = Self::suelo(m, x, zz).filter(|p| p.y < 72.0) { self.uno(Especie::Soldado, p, z); } }
                return;
            }
            _ => {}
        }
        // cuevas: siempre es de noche
        if jug.y < m.superficie(jx, jz) as f32 - 9.0 {
            if n < hasta(5) && z.suerte(0.07 * q) {
                let (x, zz, y0) = (jx + z.entero(-15, 16), jz + z.entero(-15, 16), jug.y as i32 + z.entero(-4, 5));
                let libre = |y: i32| !solido(m.leer(x, y, zz)) && !liquido(m.leer(x, y, zz));
                if (jx - x).abs() + (jz - zz).abs() > 9 { if let Some(y) = (y0 - 5..y0 + 5).find(|y| opaco(m.leer(x, y - 1, zz)) && libre(*y) && libre(y + 1)) { self.uno(if z.suerte(0.7) { Especie::Imbunche } else { Especie::Chupacabras }, v3(x as f32 + 0.5, y as f32, zz as f32 + 0.5), z); } }
            }
            return;
        }
        if !self.noche || n >= hasta(8) || !z.suerte(0.085 * q) { return; }
        if let Some(a) = m.gen.aldea_cercana(x, zz, 1).filter(|a| a.contiene(x, zz)) {
            // donde hay condominio hay guardias y cámaras: casi no se aparecen
            let tope = if a.barrio { 1 } else { hasta(5) };
            if zz - a.z > crate::aldeas::Z1 || self.seres.iter().filter(|s| s.e == Especie::Lanza).count() >= tope { return; }
            if let Some(p) = Self::vereda(m, x, zz, a.y).filter(|p| m.superficie(p.x as i32, p.z as i32) as f32 <= p.y + 0.5) { self.uno(Especie::Lanza, p, z); }
            return;
        }
        let v = nocturnos(m.bioma(x, zz));
        if v.is_empty() { return; }
        let e = v[z.entero(0, v.len() as i32) as usize];
        if let Some(p) = Self::suelo(m, x, zz) { self.uno(e, if e.vuela() { p + v3(0.0, 7.0, 0.0) } else { p }, z); }
    }
    /// Golpes, tiros y guardias. `blancos` son los jugadores.
    pub(crate) fn pelear(&mut self, m: &Mundo, blancos: &[(u32, Vec3)], dt: f32, z: &mut Azar) {
        // el sol espanta a los de la noche
        if !self.noche && m.gen.version < MINCHE { let humo = &mut self.humos; self.seres.retain(|s| { let fuera = s.e == Especie::Lanza || (s.e.fuerza().is_some() && s.p.y > m.superficie(s.p.x.floor() as i32, s.p.z.floor() as i32) as f32 - 8.0); if fuera { humo.push(s.p); } !fuera }); }
        let vecinos: Vec<(usize, Vec3)> = self.seres.iter().enumerate().filter(|(_, s)| s.vecino.is_some() && !s.dentro).map(|(i, s)| (i, s.p)).collect();
        let mut heridos = vec![];
        for i in 0..self.seres.len() {
            let s = &mut self.seres[i];
            s.ataque -= dt; s.tiro -= dt;
            if let Some(f) = s.e.fuerza() {
                if s.ataque > 0.0 || s.dolor > 0.1 || s.corre > 0.0 { continue; }
                let cerca = |p: Vec3| { let d = p - s.p; v2(d.x, d.z).largo() < f.alcance + if s.e.jefe() { 0.8 } else { 0.0 } && d.y > -2.2 && d.y < s.alto + 0.6 };
                if let Some((k, _)) = blancos.iter().find(|b| cerca(b.1)) {
                    s.ataque = f.pausa;
                    let roba = (s.e == Especie::Lanza && z.suerte(0.45)).then_some(s.id);
                    self.golpes.push((*k, Recibido { dano: f.dano, de: s.p, causa: s.e.mato(), roba }));
                    if roba.is_some() { s.corre = 9.0; }
                } else if s.e == Especie::Lanza { if let Some((k, _)) = vecinos.iter().find(|b| cerca(b.1)) { s.ataque = f.pausa; heridos.push((*k, s.p)); } }
                // los jefes también atacan de lejos
                if s.e.jefe() && s.tiro <= 0.0 { if let Some(b) = blancos.iter().map(|b| b.1).min_by(|a, b| (*a - s.p).largo().total_cmp(&(*b - s.p).largo())).filter(|b| (*b - s.p).largo() < f.vista) {
                    let fuego = s.e == Especie::Cherufe;
                    s.tiro = if s.vida < f.vida * 0.4 { 1.7 } else { 3.0 };
                    let o = s.p + v3(0.0, if fuego { 2.9 } else { 1.0 }, 0.0);
                    for k in -1..=1 { let d = b + v3(0.0, 1.0, 0.0) - o; let l = d.largo().max(1.0); let g = k as f32 * 0.16; let d = v3(d.x * g.cos() - d.z * g.sin(), d.y + l * 0.12, d.x * g.sin() + d.z * g.cos()); self.tiros.push(Tiro { p: o, v: d / l * 15.0, dano: if fuego { 5.0 } else { 4.0 }, clase: !fuego as u8, vida: 4.0, mio: false, de: 0, causa: s.e.mato() }); }
                } }
            }
        }
        for (k, de) in heridos { let s = &mut self.seres[k]; s.dolor = 0.3; s.corre = 3.0; let d = s.p - de; s.meta = d.x.atan2(-d.z); s.anda = true; s.reloj = 2.5; }
        // carabineros y guardias salen detrás de los lanzas
        let lanzas: Vec<(usize, Vec3)> = self.seres.iter().enumerate().filter(|(_, s)| s.e == Especie::Lanza).map(|(i, s)| (i, s.p)).collect();
        if !lanzas.is_empty() { for (i, p) in vecinos {
            if !self.seres[i].vecino.is_some_and(|v| matches!(v.oficio, Some(crate::aldeas::Tipo::Carabineros | crate::aldeas::Tipo::Garita))) { continue; }
            let Some((j, q)) = lanzas.iter().copied().min_by(|a, b| (a.1 - p).largo().total_cmp(&(b.1 - p).largo())).filter(|q| (q.1 - p).largo() < 22.0) else { continue };
            let d = q - p;
            let s = &mut self.seres[i];
            s.meta = d.x.atan2(-d.z); s.anda = true; s.reloj = 0.6; s.corre = 0.4;
            if d.largo() < 1.9 && s.ataque <= 0.0 { s.ataque = 0.9; let dir = d.unitario(); let o = &mut self.seres[j]; o.vida -= 5.0; o.dolor = 0.25; o.v = v3(dir.x * 6.0, 5.0, dir.z * 6.0); }
        }
        let humo = &mut self.humos; self.seres.retain(|s| { let muere = s.e == Especie::Lanza && s.vida <= 0.0; if muere { humo.push(s.p); } !muere }); }
        // lo que va por el aire
        let mut tiros = std::mem::take(&mut self.tiros);
        tiros.retain_mut(|t| {
            t.vida -= dt;
            t.v.y -= if t.clase == 2 { 14.0 } else { 5.0 } * dt;
            let pasos = (t.v.largo() * dt / 0.4).ceil().max(1.0);
            for _ in 0..pasos as i32 {
                t.p += t.v * (dt / pasos);
                if solido(m.leer(t.p.x.floor() as i32, t.p.y.floor() as i32, t.p.z.floor() as i32)) { self.humos.push(t.p); return false; }
                if t.mio {
                    if let Some(i) = self.seres.iter().position(|s| (s.e.fuerza().is_some() || s.e.aguante() > 0) && { let d = t.p - s.p; d.y > -0.2 && d.y < s.alto + 0.2 && v2(d.x, d.z).largo() < (s.alto * 0.36).clamp(0.4, 1.7) }) { let dir = v3(t.v.x, 0.0, t.v.z).unitario(); self.flechados.push((t.de, self.seres[i].id, t.dano, dir)); return false; }
                    if self.pvp { if let Some(b) = blancos.iter().find(|b| b.0 != t.de && { let d = t.p - b.1; d.y > -0.1 && d.y < 1.9 && v2(d.x, d.z).largo() < 0.5 }) { self.golpes.push((b.0, Recibido { dano: t.dano, de: t.p - t.v * 0.1, causa: t.causa, roba: None })); return false; } }
                } else if let Some(b) = blancos.iter().find(|b| { let d = t.p - b.1; d.y > -0.3 && d.y < 2.0 && v2(d.x, d.z).largo() < 0.65 }) { self.golpes.push((b.0, Recibido { dano: t.dano, de: t.p - t.v * 0.1, causa: t.causa, roba: None })); return false; }
            }
            t.vida > 0.0
        });
        tiros.append(&mut self.tiros);
        self.tiros = tiros;
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::{aldeas::Tipo, genera::VERSION};
    fn cargar(version: u32, p: Vec3) -> Mundo { let mut m = Mundo::nuevo(2026, version, None, 7); for _ in 0..4000 { m.cargar_sin_dibujar(p); if (-5..=5).all(|i| (-5..=5).all(|j| m.cargada(p.x as i32 + i * 16, p.z as i32 + j * 16))) { break; } std::thread::sleep(std::time::Duration::from_millis(2)); } m }
    /// De noche los vecinos se acuestan, salen lanzas y los carabineros los persiguen. En el condominio casi no hay.
    #[test]
    fn la_noche_en_el_pueblo() {
        let g = crate::genera::Generador::con_version(2026, VERSION);
        let v: Vec<_> = (-6..7).flat_map(|z| (-6..7).map(move |x| (x, z))).filter_map(|(x, z)| g.aldea(x, z)).filter(|a| a.zona == crate::aldeas::Zona::Centro).collect();
        let mut tope = [0, 0];
        for barrio in [false, true] {
            let a = v.iter().find(|a| a.barrio == barrio).unwrap();
            let p = v3(a.x as f32 - 26.0, a.y as f32 + 1.0, a.z as f32 + 8.0);
            let m = cargar(VERSION, p);
            let mut f = Fauna::nueva(5);
            f.peligro = true;
            for _ in 0..600 { f.actualizar(&m, None, &[(0, p)], 0.05, 0); }
            let gente = f.seres.iter().filter(|s| s.vecino.is_some()).count();
            assert!(gente > 12 && f.seres.iter().all(|s| !s.dormido && s.e != Especie::Lanza), "de día: {gente}");
            f.noche = true;
            let (mut max, mut caidos, mut golpes, mut antes) = (0, 0, 0, 0);
            for _ in 0..20 * 150 {
                f.actualizar(&m, None, &[(0, p)], 0.05, 0);
                let n = f.seres.iter().filter(|s| s.e == Especie::Lanza).count();
                max = max.max(n); if n < antes { caidos += 1; } antes = n; golpes += f.golpes.drain(..).count();
            }
            let fuera = f.seres.iter().filter(|s| s.vecino.is_some_and(|v| !matches!(v.oficio, Some(Tipo::Carabineros | Tipo::Garita))) && !s.dormido).count();
            println!("barrio {barrio}: {gente} vecinos, {fuera} sin acostarse, hasta {max} lanzas, {caidos} detenidos, {golpes} golpes al jugador");
            assert!(fuera * 5 <= gente, "{fuera} de {gente} siguen afuera");
            tope[barrio as usize] = max;
            f.noche = false;
            for _ in 0..600 { f.actualizar(&m, None, &[(0, p)], 0.05, 0); }
            assert!(f.seres.iter().all(|s| !s.dormido && s.e != Especie::Lanza));
        }
        assert!(tope[0] >= 3 && tope[1] <= 1, "{tope:?}");
    }
    /// Los dos jefes aparecen, llegan a pegar y se les puede ganar.
    #[test]
    fn los_jefes_pelean_y_caen() {
        for (v, c, e) in [(MINCHE, TEMPLO, Especie::Cherufe), (CESARES, PLAZA, Especie::CaiCai)] {
            let mut p = v3(c.0 as f32 + 8.5, 0.0, c.1 as f32 + 6.5);
            let m = cargar(v, p);
            p.y = m.superficie(p.x as i32, p.z.floor() as i32) as f32;
            let mut f = Fauna::nueva(5); f.peligro = true;
            let (mut cuerpo, mut tiros) = (0, 0);
            for _ in 0..20 * 60 { f.actualizar(&m, None, &[(0, p)], 0.05, 0); for (_, r) in f.golpes.drain(..) { if r.dano < 6.0 { tiros += 1; } else { cuerpo += 1; } } }
            println!("{e:?}: {cuerpo} golpes de cerca y {tiros} de lejos en un minuto, {} seres", f.seres.len());
            assert!(cuerpo > 0 && tiros > 0);
            let mut n = 0;
            loop { let i = f.seres.iter().position(|s| s.e == e).unwrap(); f.seres[i].dolor = 0.0; n += 1; if let Ok(Some(b)) = f.golpear(i, v3(1.0, 0.0, 0.0), 7.0, 1.0) { assert!(b.len() > 1); break; } assert!(n < 60); }
        }
    }
}
