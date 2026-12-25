//! Los que hacen daño: personajes de la mitología chilena, los lanzas de la noche y los dos jefes.
use crate::{bloques::*, fauna::*, genera::Bioma, mundo::Mundo};
use puelche::prelude::*;
use std::f32::consts::TAU;

/// Vida, daño, velocidad, alcance del golpe y pausa entre golpes.
#[derive(Clone, Copy)]
pub struct Fuerza { pub vida: f32, pub dano: f32, pub vel: f32, pub alcance: f32, pub pausa: f32, pub vista: f32 }
pub const MINCHE: u32 = 100;
pub const CESARES: u32 = 101;
pub const CONFIN: u32 = 102;
/// Dónde espera cada jefe.
pub const TEMPLO: (i32, i32) = (0, -84);
pub const PLAZA: (i32, i32) = (0, 0);
/// Los seis cristales que curan al Piuchén: encima de cada pilar del Confín.
pub fn cristales() -> [[i32; 3]; 6] { std::array::from_fn(|k| { let a = k as f32 * TAU / 6.0 + 0.3; [(a.cos() * 34.0).round() as i32, 92 + [0, 9, 4, 14, 7, 11][k], (a.sin() * 34.0).round() as i32] }) }
/// Lo que alguien tira de lejos: clase, daño, rapidez, cuántos a la vez, pausa y alcance.
fn dispara(e: Especie, herido: bool) -> Option<(u8, f32, f32, i32, f32, f32)> {
    Some(match e { Especie::Cherufe => (0, 5.0, 15.0, 3, if herido { 1.7 } else { 3.0 }, 60.0), Especie::CaiCai => (1, 4.0, 15.0, 3, if herido { 1.7 } else { 3.0 }, 90.0), Especie::Piuchen => (3, 6.0, 19.0, if herido { 5 } else { 3 }, if herido { 2.4 } else { 3.6 }, 90.0), Especie::Brujo => (0, 4.0, 14.0, 1, 2.6, 18.0), _ => return None })
}

impl Especie {
    pub fn fuerza(self) -> Option<Fuerza> {
        let f = |vida, dano, vel, alcance, pausa, vista| Some(Fuerza { vida, dano, vel, alcance, pausa, vista });
        match self {
            Especie::Lanza => f(20.0, 3.0, 3.1, 1.5, 1.0, 20.0), Especie::TueTue => f(14.0, 3.0, 5.0, 1.3, 1.6, 24.0), Especie::Calchona => f(24.0, 3.0, 2.5, 1.6, 1.0, 20.0), Especie::Chupacabras => f(18.0, 4.0, 3.4, 1.6, 1.0, 22.0),
            Especie::Culebron => f(30.0, 4.0, 2.3, 1.9, 1.2, 18.0), Especie::Trauco => f(26.0, 5.0, 2.2, 1.7, 1.3, 18.0), Especie::Imbunche => f(28.0, 4.0, 2.1, 1.7, 1.1, 18.0), Especie::Anchimallen => f(10.0, 2.0, 3.6, 1.2, 0.8, 22.0),
            Especie::Camahueto => f(40.0, 7.0, 3.0, 2.0, 1.6, 14.0), Especie::Soldado => f(26.0, 5.0, 2.5, 2.0, 1.0, 24.0), Especie::Cherufe => f(160.0, 8.0, 2.0, 3.0, 1.5, 60.0), Especie::CaiCai => f(240.0, 9.0, 8.0, 3.2, 2.0, 90.0),
            Especie::Viuda => f(22.0, 4.0, 2.6, 1.6, 1.2, 26.0), Especie::Brujo => f(20.0, 3.0, 2.3, 1.5, 1.4, 24.0), Especie::Basilisco => f(16.0, 4.0, 2.9, 1.5, 1.0, 20.0), Especie::Minero => f(26.0, 5.0, 2.2, 1.8, 1.2, 20.0),
            Especie::Cuero => f(24.0, 5.0, 3.4, 1.8, 1.3, 16.0), Especie::Colocolo => f(8.0, 2.0, 3.8, 1.1, 0.7, 16.0), Especie::Anima => f(20.0, 3.0, 2.4, 1.5, 1.2, 22.0), Especie::Piuchen => f(300.0, 10.0, 9.0, 3.4, 1.6, 110.0),
            _ => None,
        }
    }
    pub fn jefe(self) -> bool { matches!(self, Especie::Cherufe | Especie::CaiCai | Especie::Piuchen) }
    pub fn vuela(self) -> bool { matches!(self, Especie::TueTue | Especie::CaiCai | Especie::Piuchen) }
    /// Los que pegan y se alejan un paso antes de volver a entrar.
    fn agil(self) -> bool { matches!(self, Especie::Lanza | Especie::Chupacabras | Especie::Viuda | Especie::Colocolo | Especie::Basilisco | Especie::Soldado) }
    pub fn mato(self) -> &'static str {
        match self { Especie::Lanza => "Te asaltó un lanza", Especie::TueTue => "Oíste al Tue-tué demasiado cerca", Especie::Calchona => "Te encontró la Calchona", Especie::Chupacabras => "El Chupacabras no comía solo cabras", Especie::Culebron => "Despertaste al Culebrón", Especie::Trauco => "Te miró el Trauco", Especie::Imbunche => "El Imbunche cuidaba esa cueva", Especie::Anchimallen => "Te quemó un Anchimallén", Especie::Camahueto => "Te embistió un Camahueto", Especie::Soldado => "Un guardia de los Césares te cerró el paso", Especie::Cherufe => "El Cherufe te convirtió en ceniza", Especie::CaiCai => "Cai Cai Vilú subió las aguas", Especie::Viuda => "Te diste vuelta y ahí estaba la Viuda", Especie::Brujo => "Un brujo de la Recta Provincia te echó un mal", Especie::Basilisco => "Te miró el Basilisco", Especie::Minero => "El minero fantasma no quería visitas", Especie::Cuero => "El Cuero te arrastró al fondo", Especie::Colocolo => "Dejaste entrar un Colocolo", Especie::Anima => "Te fuiste con las ánimas", Especie::Piuchen => "El silbido del Piuchén fue lo último que oíste", _ => "Te derrotaron" }
    }
    /// Lo que deja al caer.
    pub fn botin(self, z: &mut Azar) -> Vec<(Bloque, u16)> {
        let n = |z: &mut Azar, a, b| z.entero(a, b) as u16;
        let v = match self {
            Especie::Gallina => vec![(POLLO_CRUDO, 1)], Especie::Oveja => vec![(CARNE_CRUDA, n(z, 1, 3)), (LANA, 1)], Especie::Vaca => vec![(CARNE_CRUDA, n(z, 1, 4)), (CUERO, n(z, 0, 3))], Especie::Chancho => vec![(CARNE_CRUDA, n(z, 1, 4)), (LONGANIZA, n(z, 0, 3))], Especie::Llama => vec![(CARNE_CRUDA, 2), (LANA, 1), (CUERO, 1)],
            Especie::Lanza => vec![(COMPLETO, n(z, 0, 2)), (LINGOTE_PLATA, z.suerte(0.2) as u16)], Especie::TueTue => vec![(LANA, n(z, 0, 2))], Especie::Calchona => vec![(LANA, n(z, 1, 4))], Especie::Chupacabras => vec![(CUERO, n(z, 1, 3))],
            Especie::Culebron => vec![(LINGOTE_ORO, n(z, 0, 3)), (CUERO, 1)], Especie::Trauco => vec![(PALO, n(z, 1, 4)), (HACHA_PIEDRA, if z.suerte(0.15) { 60 } else { 0 })], Especie::Imbunche => vec![(CUERO, 1), (LINGOTE_PLATA, z.suerte(0.35) as u16)],
            Especie::Anchimallen => vec![(CARBON, n(z, 1, 3))], Especie::Camahueto => vec![(CARNE_CRUDA, 3), (LINGOTE_PLATA, n(z, 1, 4))], Especie::Soldado => vec![(LINGOTE_HIERRO, n(z, 0, 3)), (LINGOTE_ORO, z.suerte(0.3) as u16)],
            Especie::Cherufe => vec![(CORAZON_FUEGO, 1), (LINGOTE_ORO, 6), (LITIO, 4)], Especie::CaiCai => vec![(ORO_PULIDO, 12), (LITIO, 12), (CORAZON_FUEGO, 1), (ESCAMA_MAR, 1)],
            Especie::Viuda => vec![(TELAR_GRIS, n(z, 1, 3)), (LINGOTE_PLATA, z.suerte(0.25) as u16)], Especie::Brujo => vec![(LAPIS, n(z, 1, 4)), (CUERO, 1), (LITIO, z.suerte(0.12) as u16)], Especie::Basilisco => vec![(CUERO, n(z, 0, 3)), (HUEVO, 1)],
            Especie::Minero => vec![(CARBON, n(z, 1, 4)), (LINGOTE_COBRE, n(z, 0, 3)), (PICOTA_HIERRO, if z.suerte(0.12) { 50 } else { 0 })], Especie::Cuero => vec![(CUERO, n(z, 2, 5))], Especie::Colocolo => vec![(CUERO, z.suerte(0.5) as u16)], Especie::Anima => vec![(CARBON, 1), (LINGOTE_PLATA, z.suerte(0.3) as u16)],
            Especie::Carbunclo => vec![(LITIO, n(z, 1, 3)), (LINGOTE_PLATA, n(z, 1, 3))], Especie::Alicanto => vec![(LINGOTE_ORO, n(z, 1, 4)), (LINGOTE_PLATA, n(z, 0, 3))],
            Especie::Piuchen => vec![(ESCAMA_PIUCHEN, 1), (HUEVO_PIUCHEN, 1), (ORO_PULIDO, 24), (LITIO, 24)], _ => vec![],
        };
        v.into_iter().filter(|q| q.1 > 0).collect()
    }
}
/// Quién puede salir de noche en cada lugar.
pub fn nocturnos(b: Bioma) -> &'static [Especie] {
    use Especie::*;
    match b {
        Bioma::Pradera | Bioma::ValleCentral => &[Calchona, Chupacabras, TueTue, Culebron, Colocolo, Viuda], Bioma::MatorralCentral | Bioma::PalmarOcoa => &[Culebron, Chupacabras, TueTue, Viuda, Colocolo], Bioma::Araucania | Bioma::BosqueDeLengas => &[TueTue, Calchona, Anchimallen, Anima],
        Bioma::Chiloe | Bioma::Arrayanes | Bioma::SelvaValdiviana | Bioma::Alerzal | Bioma::Turbera => &[Trauco, TueTue, Camahueto, Brujo, Basilisco], Bioma::Estepa | Bioma::PatagoniaNevada | Bioma::Torres => &[Anchimallen, Calchona, Anima], Bioma::DesiertoFlorido | Bioma::DesiertoAtacama | Bioma::Altiplano | Bioma::ValleLuna | Bioma::Geiseres => &[Chupacabras, Anchimallen, Viuda, Minero, Carbunclo, Alicanto],
        Bioma::Cordillera | Bioma::Volcan | Bioma::Andes => &[Anchimallen, Anima, Alicanto], _ => &[],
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
        Especie::Viuda => { let mut m = humano(0xd8cfc6, 0x17151a, 0x17151a, 1.0); m.extend([pz([0.0, 0.42, 0.0], [0.56, 0.80, 0.44], 0x141216), pz([0.0, 0.86, 0.0], [0.48, 0.16, 0.32], 0x1c1a20), cab([0.0, 1.49, 0.0], [0.27, 0.29, 0.27], 0xd8cfc6), cab([0.0, 1.50, 0.05], [0.36, 0.42, 0.32], 0x141216), cab([0.0, 1.70, 0.0], [0.38, 0.05, 0.38], 0x1f1c24), cab([0.0, 1.43, -0.145], [0.10, 0.02, 0.01], 0x5a1a22)]); for q in [-1.0, 1.0] { m.push(cab([q * 0.065, 1.53, -0.14], [0.06, 0.05, 0.01], 0x1a0d10)); m.push(cab([q * 0.065, 1.53, -0.148], [0.02, 0.02, 0.01], 0xffe9e0)); } (m, 1.75) }
        Especie::Brujo => { let mut m = humano(0xa07852, 0x3d2c4a, 0x2a2230, 1.0); m.extend([pz([0.0, 0.70, 0.0], [0.50, 0.40, 0.34], 0x33243f), pz([0.0, 1.08, -0.145], [0.20, 0.34, 0.03], 0xc9a26a), cab([0.0, 1.49, 0.0], [0.28, 0.30, 0.28], 0xa07852), cab([0.0, 1.34, -0.12], [0.22, 0.26, 0.10], 0xb8b2a8), cab([0.0, 1.66, 0.02], [0.50, 0.05, 0.50], 0x241a2e), cab([0.0, 1.77, 0.02], [0.30, 0.18, 0.30], 0x2e2138), cab([0.0, 1.70, 0.02], [0.315, 0.04, 0.315], 0xb45cff)]); for q in [-1.0, 1.0] { m.push(cab([q * 0.07, 1.53, -0.145], [0.05, 0.035, 0.01], 0x8affc0)); } m.push(an(pz([0.285, 0.85, -0.12], [0.04, 1.3, 0.04], 0x5a3d26), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); m.push(an(pz([0.285, 1.52, -0.12], [0.12, 0.12, 0.12], 0xff9a3a), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); (m, 1.8) }
        Especie::Basilisco => { let mut m = vec![]; for k in 0..5 { let z = 0.05 + k as f32 * 0.24; let g = 0.26 - k as f32 * 0.035; m.push(an(pz([0.0, g * 0.5, z], [g, g, 0.27], if k % 2 == 0 { 0x6f7a2c } else { 0x8a9438 }), [0.0, 0.15, z], Anim::Cola)); } let q = [0.0, 0.25, -0.1]; m.extend([pz([0.0, 0.30, -0.08], [0.26, 0.36, 0.24], 0x7d882f), an(pz([0.0, 0.58, -0.18], [0.24, 0.24, 0.28], 0x8a9438), q, Anim::Cabeza), an(pz([0.0, 0.54, -0.37], [0.10, 0.09, 0.14], 0xe0a83a), q, Anim::Cabeza), an(pz([0.0, 0.77, -0.16], [0.05, 0.16, 0.26], 0xc42a2a), q, Anim::Cabeza), an(pz([0.0, 0.40, -0.30], [0.07, 0.12, 0.05], 0xc42a2a), q, Anim::Cabeza)]); for w in [-1.0, 1.0] { m.push(an(pz([w * 0.122, 0.61, -0.24], [0.012, 0.07, 0.07], 0xffee50), q, Anim::Cabeza)); } (m, 0.85) }
        Especie::Carbunclo => { let mut m = vec![pz([0.0, 0.20, 0.0], [0.42, 0.20, 0.52], 0x4a5a6a), pz([0.0, 0.33, 0.0], [0.32, 0.10, 0.40], 0x5c7084), pz([0.0, 0.40, 0.0], [0.12, 0.10, 0.18], 0xffe27a), pz([0.0, 0.21, -0.265], [0.16, 0.10, 0.02], 0xfff4c0)]; for q in [-1.0f32, 1.0] { for (k, z) in [-0.18f32, 0.0, 0.18].into_iter().enumerate() { m.push(an(pz([q * 0.22, 0.07, z], [0.07, 0.14, 0.06], 0x33404c), [q * 0.2, 0.14, z], Anim::Pata(if (q > 0.0) == (k % 2 == 0) { 0.0 } else { std::f32::consts::PI }))); } m.push(pz([q * 0.10, 0.27, -0.27], [0.05, 0.05, 0.03], 0x9ffcff)); } (m, 0.5) }
        Especie::Alicanto => { let mut m = vec![pz([0.0, 0.62, 0.0], [0.30, 0.32, 0.52], 0xb98a1e), pz([0.0, 0.60, -0.24], [0.24, 0.26, 0.10], 0xf0c848), pz([0.0, 0.70, 0.44], [0.18, 0.08, 0.40], 0xffd95a)]; for q in [-1.0f32, 1.0] { let f = if q > 0.0 { std::f32::consts::PI } else { 0.0 }; m.push(an(pz([q * 0.08, 0.23, 0.0], [0.05, 0.46, 0.05], 0x8a6a3a), [q * 0.08, 0.46, 0.0], Anim::Pata(f))); m.push(an(pz([q * 0.08, 0.02, -0.05], [0.10, 0.04, 0.16], 0x8a6a3a), [q * 0.08, 0.46, 0.0], Anim::Pata(f))); m.push(an(pz([q * 0.18, 0.66, 0.05], [0.06, 0.24, 0.46], 0xffd040), [q * 0.15, 0.76, 0.0], Anim::Ala(q * 0.3))); m.push(an(pz([q * 0.075, 1.06, -0.28], [0.012, 0.05, 0.05], 0xffffff), [0.0, 0.76, -0.2], Anim::Cabeza)); } let q = [0.0, 0.76, -0.2]; m.extend([an(pz([0.0, 0.88, -0.24], [0.10, 0.28, 0.10], 0xd8a42a), q, Anim::Cabeza), an(pz([0.0, 1.05, -0.28], [0.14, 0.14, 0.18], 0xf0c848), q, Anim::Cabeza), an(pz([0.0, 1.03, -0.42], [0.05, 0.05, 0.14], 0x6a5a4a), q, Anim::Cabeza), an(pz([0.0, 1.16, -0.24], [0.03, 0.10, 0.14], 0xffe88a), q, Anim::Cabeza)]); (m, 1.15) }
        Especie::Minero => { let mut m = humano(0x9fb0a8, 0x4f5a5c, 0x3a4244, 1.0); m.extend([pz([0.0, 1.10, -0.135], [0.24, 0.30, 0.02], 0x6d7a7c), cab([0.0, 1.49, 0.0], [0.27, 0.29, 0.27], 0x9fb0a8), cab([0.0, 1.66, 0.0], [0.34, 0.12, 0.34], 0xb58a30), cab([0.0, 1.61, -0.04], [0.40, 0.03, 0.44], 0xa07826), cab([0.0, 1.68, -0.19], [0.10, 0.09, 0.05], 0xfff2b0), cab([0.0, 1.38, -0.10], [0.20, 0.12, 0.10], 0xd0d6d2)]); for q in [-1.0, 1.0] { m.push(cab([q * 0.068, 1.52, -0.14], [0.055, 0.05, 0.01], 0xb8fff0)); } m.push(an(pz([0.285, 0.75, -0.25], [0.04, 0.04, 0.60], 0x7a5230), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); m.push(an(pz([0.285, 0.75, -0.53], [0.05, 0.42, 0.07], 0x9aa2a8), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); (m, 1.75) }
        Especie::Cuero => { let mut m = vec![pz([0.0, 0.10, 0.0], [1.15, 0.10, 1.35], 0x6a4a34), pz([0.0, 0.16, 0.1], [0.70, 0.06, 0.80], 0x7d5a40)]; for (x, z) in [(-0.62f32, -0.55f32), (0.62, -0.55), (-0.62, 0.0), (0.62, 0.0), (-0.62, 0.55), (0.62, 0.55)] { m.push(an(pz([x, 0.10, z], [0.26, 0.07, 0.22], 0x553a28), [x * 0.8, 0.10, z], Anim::Ala(x.signum()))); m.push(an(pz([x * 1.25, 0.10, z], [0.10, 0.05, 0.05], 0xe8dcc0), [x * 0.8, 0.10, z], Anim::Ala(x.signum()))); } for q in [-1.0, 1.0] { m.push(pz([q * 0.18, 0.20, -0.56], [0.12, 0.10, 0.12], 0xf04030)); m.push(pz([q * 0.18, 0.21, -0.625], [0.04, 0.05, 0.01], 0x180808)); } (m, 0.5) }
        Especie::Colocolo => { let mut m = cuadrupedo(&Cuad { pata: 0.10, gp: 0.06, cuerpo: [0.20, 0.18, 0.40], cuello: [0.10, 0.04, 0.08], cab: [0.16, 0.14, 0.18], hocico: 0.10, oreja: [0.08, 0.10], cola: [0.04, 0.36], c: [0x6a5a52, 0x9a8a7c, 0x4a3e38, 0x74645a] }); for k in 0..4 { m.push(pz([0.0, 0.32, -0.14 + k as f32 * 0.10], [0.10, 0.08, 0.03], 0x3f6a5a)); } (m, 0.4) }
        Especie::Anima => { let mut m = vec![pz([0.0, 0.95, 0.0], [0.44, 0.70, 0.28], 0xc8dcec), pz([0.0, 0.46, 0.02], [0.52, 0.36, 0.34], 0xb0c8de), pz([0.0, 0.20, 0.05], [0.36, 0.22, 0.24], 0x9cb8d4), cab([0.0, 1.49, 0.0], [0.27, 0.29, 0.27], 0xe4eef8), cab([0.0, 1.52, 0.04], [0.35, 0.40, 0.31], 0xb8cfe4), cab([0.0, 1.41, -0.14], [0.08, 0.07, 0.01], 0x24303c)]; for q in [-1.0, 1.0] { m.push(cab([q * 0.068, 1.53, -0.14], [0.06, 0.07, 0.01], 0x24303c)); m.push(an(pz([q * 0.285, 1.04, 0.0], [0.13, 0.48, 0.15], 0xc8dcec), [q * 0.27, 1.24, 0.0], Anim::Brazo(q))); } m.push(an(pz([0.285, 0.76, -0.06], [0.07, 0.16, 0.07], 0xf4efe0), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); m.push(an(pz([0.285, 0.88, -0.06], [0.04, 0.08, 0.04], 0xffb040), [0.27, 1.24, 0.0], Anim::Brazo(0.0))); (m, 1.7) }
        Especie::Piuchen => { // culebra alada: escamas moradas, plumas de cóndor, cuernos y ojos que arden
            let mut m = vec![];
            for k in 0..14 { let z = 0.3 + k as f32 * 0.78; let g = 1.3 - k as f32 * 0.082; let p = [0.0, 1.0, z - 0.5]; m.push(an(pz([0.0, 1.0, z], [g, g * 0.92, 0.88], if k % 2 == 0 { 0x3a2458 } else { 0x4a2f6e }), p, Anim::Cola)); m.push(an(pz([0.0, 1.0 - g * 0.40, z], [g * 0.72, g * 0.24, 0.84], 0xc8a6d8), p, Anim::Cola)); m.push(an(pz([0.0, 1.0 + g * 0.58, z], [0.12, 0.42 - k as f32 * 0.02, 0.40], 0xe05a9a), p, Anim::Cola)); }
            for (x, k) in [(0.0f32, 0xff7ab8u32), (0.3, 0xe05a9a), (-0.3, 0xe05a9a)] { m.push(an(pz([x, 1.0, 11.3], [0.22, 0.10, 0.9], k), [0.0, 1.0, 10.5], Anim::Cola)); }
            for w in [-1.0f32, 1.0] { let p = [w * 0.5, 1.4, 1.2];
                m.push(an(pz([w * 1.9, 1.45, 0.75], [2.9, 0.22, 0.30], 0x2a1a40), p, Anim::Ala(w * 1.4))); m.push(an(pz([w * 4.3, 1.45, 0.95], [2.2, 0.16, 0.24], 0x2a1a40), p, Anim::Ala(w * 1.4)));
                for i in 0..9 { let x = 0.9 + i as f32 * 0.56; let l = 2.4 - (i as f32 - 3.0).abs() * 0.18; m.push(an(pz([w * x, 1.42 - i as f32 * 0.004, 0.9 + l * 0.5], [0.50, 0.07, l], [0x6a3f9a, 0x5a3488, 0x7d4fb0][i % 3]), p, Anim::Ala(w * 1.4))); m.push(an(pz([w * x, 1.43 - i as f32 * 0.004, 0.9 + l + 0.1], [0.36, 0.05, 0.3], 0xe8d8f4), p, Anim::Ala(w * 1.4))); } }
            let q = [0.0, 1.0, 0.0]; let c = |c: [f32; 3], t: [f32; 3], k: u32| an(pz(c, t, k), q, Anim::Cabeza);
            m.extend([c([0.0, 1.1, -0.4], [1.15, 1.05, 0.9], 0x3a2458), c([0.0, 1.2, -1.2], [1.3, 0.95, 1.2], 0x4a2f6e), c([0.0, 1.05, -2.1], [0.85, 0.5, 0.9], 0x5a3a84), c([0.0, 0.70, -1.95], [0.72, 0.16, 1.0], 0xc8a6d8), c([0.0, 0.82, -2.0], [0.62, 0.10, 0.9], 0x7a1030)]);
            for w in [-1.0f32, 1.0] { m.extend([c([w * 0.44, 1.42, -1.80], [0.26, 0.20, 0.10], 0xffd040), c([w * 0.44, 1.42, -1.86], [0.08, 0.18, 0.02], 0x180818), c([w * 0.42, 1.95, -0.95], [0.18, 0.70, 0.18], 0xe8dcc4), c([w * 0.42, 2.35, -0.70], [0.13, 0.20, 0.45], 0xf6eedc), c([w * 0.80, 1.35, -0.70], [0.10, 0.70, 0.60], 0xe05a9a), c([w * 0.22, 1.33, -2.53], [0.10, 0.08, 0.04], 0x180818)]); for k in 0..3 { m.push(c([w * 0.34, 0.80, -2.42 + k as f32 * 0.22], [0.07, 0.18, 0.07], 0xf6f2e4)); } }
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
        // llamado con un huevo fuera de su dimensión, ronda a quien tenga más cerca
        let aqui = ent.blancos.iter().map(|b| b.1).min_by(|a, b| lejos(a).total_cmp(&lejos(b))).unwrap_or(self.p) + v3(0.0, 11.0, 0.0);
        if self.e == Especie::CaiCai { // rodea la plaza y cada tanto se lanza
            let c = if m.gen.version == CESARES { v3(PLAZA.0 as f32 + 0.5, 78.0, PLAZA.1 as f32 + 0.5) } else { aqui };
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
        if self.e == Especie::Piuchen { // da vueltas entre los pilares, se tira en picada y, malherido, baja a descansar
            let k = self.fase % 27.0;
            let herido = self.vida < f.vida * 0.55; let g = self.fase * 0.42;
            let (c, piso) = if m.gen.version == CONFIN { (v3(0.0, 100.0, 0.0), v3(0.5, m.superficie(0, 0) as f32 + 0.2, 0.5)) } else { let (x, z) = (aqui.x.floor() as i32, aqui.z.floor() as i32); (aqui, v3(x as f32 + 0.5, if m.cargada(x, z) { m.superficie(x, z) as f32 + 0.2 } else { aqui.y }, z as f32 + 0.5)) };
            let q = match meta { Some(j) if (13.0..19.0).contains(&k) => j + v3(0.0, 0.4, 0.0), _ if herido && k >= 19.0 => piso, _ => c + v3(g.cos() * 30.0, 5.0 * (self.fase * 0.7).sin(), g.sin() * 30.0) };
            let d = q - self.p; let rapido = f.vel * if (13.0..19.0).contains(&k) { 1.5 } else { 1.25 };
            self.v += (d / d.largo().max(2.0) * rapido - self.v) * (1.0 - (-1.6 * dt).exp());
            self.p += self.v * dt;
            let piso = m.superficie(self.p.x.floor() as i32, self.p.z.floor() as i32) as f32; if self.p.y < piso - 0.3 && self.p.y > 50.0 { self.p.y = piso - 0.3; }
            let mira = if self.v.largo() > 1.2 { self.v } else { meta.map_or(self.v, |j| j - self.p) };
            self.meta = mira.x.atan2(-mira.z); let g = (self.meta - self.giro + std::f32::consts::PI).rem_euclid(TAU) - std::f32::consts::PI;
            self.giro += g * (1.0 - (-2.8 * dt).exp()); self.paso += dt * (1.6 + self.v.largo() * 0.22);
            return true;
        }
        if self.e == Especie::Cuero { // solo se mueve dentro del agua
            let q = match meta { Some(j) if self.ataque <= 0.4 => j + v3(0.0, 0.3, 0.0), _ => self.p + v3((self.fase * 0.5).sin(), 0.0, (self.fase * 0.4).cos()) * 3.0 };
            let d = q - self.p; self.v += (d / d.largo().max(1.0) * f.vel - self.v) * (1.0 - (-2.4 * dt).exp());
            let n = self.p + self.v * dt; let agua = |p: Vec3| crate::fluidos::es_agua(m.leer(p.x.floor() as i32, (p.y + 0.1).floor() as i32, p.z.floor() as i32));
            for (x, y, z) in [(n.x, self.p.y, self.p.z), (self.p.x, self.p.y, n.z), (self.p.x, n.y, self.p.z)] { let q = v3(x, y, z); if agua(q) { self.p = q; } }
            if !agua(self.p) { self.p.y -= 3.0 * dt; }
            if v2(self.v.x, self.v.z).largo() > 0.3 { self.giro = self.v.x.atan2(-self.v.z); } self.paso += dt * 4.0;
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
        self.mente.piensa -= dt; self.mente.alerta -= dt;
        if let Some(j) = meta { if self.reloj <= 0.15 {
            let (a, b) = (self.p + v3(0.0, (self.alto * 0.8).min(1.5), 0.0), j + v3(0.0, 1.2, 0.0));
            let l = (b - a).largo();
            if self.mente.piensa <= 0.0 { // mirar y pensar cuesta: cuatro veces por segundo, y no todos a la vez
                self.mente.piensa = z.entre(0.22, 0.34);
                self.mente.ve = l < 0.5 || rayo(a, (b - a) / l, l, |x, y, z| opaco(m.leer(x, y, z))).is_none();
                if self.mente.ve || l < 4.0 || self.e.jefe() { self.mente.alerta = 7.0; }
                self.mente.ruta.clear();
                if self.mente.alerta > 0.0 && (!self.mente.ve || (j.y - self.p.y).abs() > 1.3) && l < 26.0 && !self.e.jefe() {
                    let c = |p: Vec3| [p.x.floor() as i32, (p.y + 0.2).floor() as i32, p.z.floor() as i32];
                    let libre = |c: [i32; 3]| { let b = m.leer(c[0], c[1], c[2]); (!solido(b) || matches!(crate::muebles::familia(b), Some((crate::muebles::F::Alfombra, _)))) && !crate::fluidos::es_lava(b) };
                    self.mente.ruta = puelche::camino::buscar(c(self.p), c(j), 3, 220, |c| libre(c) && libre([c[0], c[1] + 1, c[2]]) && solido(m.leer(c[0], c[1] - 1, c[2])) && m.leer(c[0], c[1] - 1, c[2]) != PIRCA);
                    self.mente.piensa = z.entre(0.7, 1.0);
                }
            }
            if self.mente.alerta <= 0.0 { return false; } // todavía no te ha visto
            let d = j - self.p; let lejos = v2(d.x, d.z).largo(); let u = v3(d.x, 0.0, d.z).unitario(); let lado = v3(-u.z, 0.0, u.x) * [1.0, -1.0, 0.0][(self.id % 3) as usize];
            while let Some(c) = self.mente.ruta.first() { if v2(c[0] as f32 + 0.5 - self.p.x, c[2] as f32 + 0.5 - self.p.z).largo() < 0.6 { self.mente.ruta.remove(0); } else { break; } }
            let mut quieto = false;
            let va = if let Some(c) = self.mente.ruta.first() { v3(c[0] as f32 + 0.5 - self.p.x, 0.0, c[2] as f32 + 0.5 - self.p.z) }
                else if self.e == Especie::Brujo { if lejos < 6.0 { lado * 0.6 - u } else if lejos < 11.0 && self.mente.ve { lado * (self.fase * 0.6).sin() } else { u } } // de lejos se pelea mejor
                else if self.e.agil() && self.ataque > f.pausa * 0.3 && lejos < 3.2 { lado * 0.9 - u } // pega y se sale
                else if lejos > 5.0 && !self.e.jefe() { u + lado * 0.45 } // varios no llegan todos por el mismo lado
                else { quieto = lejos <= f.alcance * 0.7; u };
            // la Viuda no camina todo el trecho
            if self.e == Especie::Viuda && self.tiro <= 0.0 && (7.0..20.0).contains(&lejos) { self.tiro = 7.0; let g = z.entre(0.0, TAU); let q = j + v3(g.cos() * 3.0, 0.0, g.sin() * 3.0); let (x, zz) = (q.x.floor() as i32, q.z.floor() as i32); if let Some(y) = (j.y as i32 - 2..j.y as i32 + 3).find(|y| solido(m.leer(x, y - 1, zz)) && m.leer(x, *y, zz) == AIRE && m.leer(x, y + 1, zz) == AIRE) { self.p = v3(x as f32 + 0.5, y as f32, zz as f32 + 0.5); self.v = Vec3::CERO; self.ataque = 0.9; } }
            self.meta = if quieto { d.x.atan2(-d.z) } else { va.x.atan2(-va.z) }; self.anda = !quieto; self.reloj = 0.16;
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
        let v: Vec<Especie> = TODAS.iter().copied().filter(|e| (e.fuerza().is_some() && !e.jefe()) || matches!(e, Especie::Alicanto | Especie::Carbunclo)).collect();
        for (i, e) in v.iter().enumerate() { let (c, k) = ((i % 8) as f32 - 3.5, (i / 8) as f32); self.uno(*e, p + f * (5.0 + k * 3.0) + l * (c * (1.35 + k * 0.5)) + v3(0.0, k * 1.6 - 1.6, 0.0), &mut z); let s = self.seres.last_mut().unwrap(); s.giro = giro + std::f32::consts::PI + 0.45; s.meta = s.giro; s.reloj = 99.0; if std::env::var_os("FUEGO").is_some() { s.mente.fuego = 9.0; } }
        if std::env::var_os("FUEGO").is_some() { self.pelotas.v.clear(); self.pelotas.poner(p + f * 3.0, None); }
        if std::env::var_os("JEFE").is_some() { self.seres.clear(); self.uno(Especie::Piuchen, p + f * 13.0 + v3(0.0, 1.0, 0.0), &mut z); let s = self.seres.last_mut().unwrap(); s.giro = giro + std::f32::consts::PI + 0.6; s.paso = 1.2; }
    }
    /// Hace aparecer enemigos según la hora, el lugar y la dimensión.
    pub(crate) fn amenazas(&mut self, m: &Mundo, jug: Vec3, z: &mut Azar) {
        // en Pacífico los enemigos se van al tiro
        if !self.peligro { self.seres.retain(|s| s.propio || s.e.fuerza().is_none() || s.e.jefe()); return; }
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
            CONFIN => { let t = v3(0.5, 112.0, 0.5); if self.jefe_vivo && (t - jug).largo() < 90.0 && !self.seres.iter().any(|s| s.e == Especie::Piuchen) { self.uno(Especie::Piuchen, t, z); }
                if n < hasta(5) && z.suerte(0.06 * q) { if let Some(p) = Self::suelo(m, x, zz) { self.uno(if z.suerte(0.7) { Especie::Anima } else { Especie::Viuda }, p, z); } }
                return; }
            _ => {}
        }
        // en ríos, lagos y mar de noche: el Cuero
        if self.noche && z.suerte(0.05 * q) && !self.seres.iter().any(|s| s.e == Especie::Cuero) && crate::fluidos::es_agua(m.leer(jx, jug.y.floor() as i32, jz)) { let p = v3(x as f32 + 0.5, jug.y - 1.0, zz as f32 + 0.5); if (p - jug).largo() < 24.0 && crate::fluidos::es_agua(m.leer(x, p.y.floor() as i32, zz)) { self.uno(Especie::Cuero, p, z); } }
        // cuevas: siempre es de noche
        if jug.y < m.superficie(jx, jz) as f32 - 9.0 {
            if n < hasta(5) && z.suerte(0.07 * q) {
                let (x, zz, y0) = (jx + z.entero(-15, 16), jz + z.entero(-15, 16), jug.y as i32 + z.entero(-4, 5));
                let libre = |y: i32| !solido(m.leer(x, y, zz)) && !liquido(m.leer(x, y, zz));
                if (jx - x).abs() + (jz - zz).abs() > 9 { if let Some(y) = (y0 - 5..y0 + 5).find(|y| opaco(m.leer(x, y - 1, zz)) && libre(*y) && libre(y + 1)) { self.uno([Especie::Imbunche, Especie::Minero, Especie::Imbunche, Especie::Chupacabras, Especie::Minero][z.entero(0, 5) as usize], v3(x as f32 + 0.5, y as f32, zz as f32 + 0.5), z); } }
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
        if !self.noche && m.gen.version < MINCHE { let humo = &mut self.humos; self.seres.retain(|s| { if s.propio || s.e.jefe() { return true; } let arde = s.mente.fuego > 0.0 || !matches!(s.e, Especie::Anchimallen | Especie::Anima | Especie::Cuero) && !s.e.vuela() && !z.suerte(dt * 0.08); let fuera = s.e == Especie::Lanza || (matches!(s.e, Especie::Alicanto | Especie::Carbunclo) && !s.propio) || (s.e.fuerza().is_some() && s.p.y > m.superficie(s.p.x.floor() as i32, s.p.z.floor() as i32) as f32 - 8.0 && !arde); if fuera { humo.push(s.p); } !fuera }); }
        let vecinos: Vec<(usize, Vec3)> = self.seres.iter().enumerate().filter(|(_, s)| s.vecino.is_some() && !s.dentro).map(|(i, s)| (i, s.p)).collect();
        let mut heridos = vec![];
        for i in 0..self.seres.len() {
            let s = &mut self.seres[i];
            s.ataque -= dt; s.tiro -= dt;
            if let Some(f) = s.e.fuerza() {
                let pega = !(s.ataque > 0.0 || s.dolor > 0.1 || s.corre > 0.0);
                let cerca = |p: Vec3| { let d = p - s.p; v2(d.x, d.z).largo() < f.alcance + if s.e.jefe() { 0.8 } else { 0.0 } && d.y > -2.2 && d.y < s.alto + 0.6 && (s.e.jefe() || { let (a, b) = (s.p + v3(0.0, (s.alto * 0.7).min(1.4), 0.0), p + v3(0.0, 1.2, 0.0)); let l = (b - a).largo(); l < 0.6 || rayo(a, (b - a) / l, l, |x, y, z| opaco(m.leer(x, y, z))).is_none() }) };
                if !pega {} else if let Some((k, _)) = blancos.iter().find(|b| cerca(b.1)) {
                    s.ataque = f.pausa;
                    let roba = (s.e == Especie::Lanza && z.suerte(0.45)).then_some(s.id);
                    self.golpes.push((*k, Recibido { dano: f.dano * s.tam.sqrt(), de: s.p, causa: s.e.mato(), roba }));
                    if roba.is_some() { s.corre = 9.0; }
                } else if s.e == Especie::Lanza { if let Some((k, _)) = vecinos.iter().find(|b| cerca(b.1)) { s.ataque = f.pausa; heridos.push((*k, s.p)); } }
                // y algunos atacan de lejos: apuntan adonde vas a estar, no adonde estás
                if let Some((clase, dano, rapido, n, pausa, hasta)) = dispara(s.e, s.vida < f.vida * 0.4) { if s.tiro <= 0.0 && (s.e.jefe() || (s.mente.ve && s.mente.alerta > 0.0)) { if let Some(b) = self.antes.iter().filter(|b| (b.1 - s.p).largo() < hasta).min_by(|a, b| (a.1 - s.p).largo().total_cmp(&(b.1 - s.p).largo())) {
                    s.tiro = pausa; s.golpea = 0.0;
                    let o = s.p + v3(0.0, match s.e { Especie::Cherufe => 2.9, Especie::Brujo => 1.5, _ => 1.0 }, 0.0);
                    let t = (b.1 - s.p).largo() / rapido; let b = b.1 + v3(b.2.x, 0.0, b.2.z) * (t * 0.6);
                    for k in 0..n { let d = b + v3(0.0, 1.0, 0.0) - o; let l = d.largo().max(1.0); let g = (k as f32 - (n - 1) as f32 * 0.5) * 0.16; let d = v3(d.x * g.cos() - d.z * g.sin(), d.y + l * 0.12 * (15.0 / rapido).powi(2), d.x * g.sin() + d.z * g.cos()); self.tiros.push(Tiro { p: o, v: d / l * rapido, dano, clase, vida: 5.0, mio: false, de: 0, causa: s.e.mato() }); }
                } } }
                // mientras quede un cristal en los pilares, el Piuchén se recupera
                if s.e == Especie::Piuchen && s.vida < f.vida { let n = cristales().iter().filter(|c| tipo(m.leer(c[0], c[1], c[2])) == CRISTAL_LUNA).count(); s.vida = (s.vida + n as f32 * 1.2 * dt).min(f.vida); }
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
                if solido(m.leer(t.p.x.floor() as i32, t.p.y.floor() as i32, t.p.z.floor() as i32)) { if let Some(d) = crate::fauna::diana(m, t.p) { self.dianas.push(d); } self.humos.push(t.p); return false; }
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
#[cfg(test)]
mod seso {
    use super::*; use crate::genera::VERSION;
    fn cargar(m: &mut Mundo, p: Vec3) { for _ in 0..6000 { m.cargar_sin_dibujar(p); if (-3..=3).all(|i| (-3..=3).all(|j| m.cargada(p.x as i32 + i * 16, p.z as i32 + j * 16))) { return; } std::thread::sleep(std::time::Duration::from_millis(2)); } panic!("no carga"); }
    /// Un enemigo detrás de una muralla la rodea y llega; el Brujo guarda distancia y dispara; el que no te ve no te sigue.
    #[test]
    fn rodean_murallas_y_pelean_de_lejos() {
        let mut m = Mundo::nuevo(5, VERSION, None, 5); let c = v3(400.5, 150.0, 400.5); cargar(&mut m, c);
        let mut v = vec![]; for z in -16..=16 { for x in -16..=16 { v.push(([400 + x, 149, 400 + z], SILLAR)); for y in 150..156 { v.push(([400 + x, y, 400 + z], AIRE)); } } } for x in -7..=7 { for y in 150..153 { v.push(([400 + x, y, 400], SILLAR)); } } m.poner(&v);
        let mut z = Azar::nuevo(3); let yo = c + v3(0.0, 0.0, 6.0);
        let mut f = Fauna::nueva(1); f.peligro = true; f.noche = true; f.uno(Especie::Trauco, c - v3(0.0, 0.0, 5.0), &mut z); f.seres[0].mente.alerta = 9.0; let id = f.seres[0].id; let mut llega = 99.0f32;
        for _ in 0..20 * 25 { f.seres.retain(|s| s.id == id); if f.seres.is_empty() { break; } f.actualizar(&m, None, &[(0, yo)], 0.05, 0); if let Some(s) = f.seres.iter().find(|s| s.id == id) { llega = llega.min((s.p - yo).largo()); } }
        assert!(llega < 2.2, "el Trauco se quedó a {llega}");
        let mut f = Fauna::nueva(1); f.peligro = true; f.noche = true; f.uno(Especie::Brujo, yo + v3(9.0, 0.0, 4.0), &mut z); let id = f.seres[0].id; let (mut tiros, mut cerca) = (0, 99.0f32);
        for _ in 0..20 * 20 { f.seres.retain(|s| s.id == id); f.actualizar(&m, None, &[(0, yo)], 0.05, 0); tiros += f.golpes.drain(..).count(); if let Some(s) = f.seres.first() { cerca = cerca.min((s.p - yo).largo()); } }
        assert!(tiros >= 2 && cerca > 3.0, "{tiros} aciertos, llegó a {cerca}");
    }
    /// Con los cristales puestos el Piuchén se recupera; sin ellos no. Y llega a pegar.
    #[test]
    fn los_cristales_curan_al_piuchen() {
        let mut m = Mundo::nuevo(9, CONFIN, None, 6); let p = v3(0.5, 0.0, 20.5); cargar(&mut m, p); let y = m.superficie(0, 20) as f32; let p = v3(0.5, y, 20.5);
        for quita in [false, true] {
            if quita { let v: Vec<_> = cristales().iter().map(|c| (*c, AIRE)).collect(); m.poner(&v); }
            let mut z = Azar::nuevo(3); let mut f = Fauna::nueva(1); f.peligro = true; f.uno(Especie::Piuchen, v3(0.5, 105.0, 0.5), &mut z); f.seres[0].vida = 100.0; let mut golpes = 0;
            for _ in 0..20 * 40 { f.actualizar(&m, None, &[(0, p)], 0.05, 0); golpes += f.golpes.drain(..).count(); }
            let s = f.seres.iter().find(|s| s.e == Especie::Piuchen).unwrap(); println!("quita {quita}: vida {} golpes {golpes} en {:?}", s.vida, s.p);
            assert!(golpes > 3 && if quita { s.vida == 100.0 } else { s.vida > 200.0 });
        }
    }
    /// Un día y una noche en el pueblo: nadie queda metido en un bloque, ni caminando ni al entrar a su casa.
    #[test]
    fn nadie_queda_dentro_de_un_bloque() {
        let g = crate::genera::Generador::nuevo(2026); let mut peor = vec![];
        for a in (-6..7).flat_map(|z| (-6..7).map(move |x| (x, z))).filter_map(|(x, z)| g.aldea(x, z)).take(2) {
            let p = v3(a.x as f32, a.y as f32 + 1.0, a.z as f32); let mut m = Mundo::nuevo(2026, VERSION, None, 6); cargar(&mut m, p); let mut f = Fauna::nueva(2); let (mut mal, mut casa, mut total, mut cruza, mut camas) = (0, 0, 0, 0, 0);
            let mut quien: std::collections::HashMap<String, u32> = Default::default();
            for t in 0..20 * 150 {
                f.noche = (20 * 50..20 * 100).contains(&t); f.actualizar(&m, None, &[(0, p)], 0.05, 24); if t % 10 != 0 || t < 60 { continue; }
                for s in &f.seres { if s.e.vuela() || s.e == Especie::Condor { continue; } total += 1; if s.dormido { camas += 1; continue; }
                    let c = Caja { pies: s.p + v3(0.0, 0.02, 0.0), ancho: (s.alto * 0.4).clamp(0.25, 0.7) - 0.06, alto: s.alto.min(1.7) - 0.1 };
                    let mut v = vec![]; m.solidos(c.min(), c.max(), &mut v); let toca = v.iter().any(|q| q.toca(c.min(), c.max()));
                    if s.dentro { if s.v.largo() > 0.1 { cruza += 1; casa += toca as u32; } } else if toca { mal += 1; *quien.entry(format!("{:?} en {}", s.e, def(m.leer(s.p.x.floor() as i32, s.p.y.floor() as i32, s.p.z.floor() as i32)).nombre)).or_default() += 1; } }
            }
            println!("{:?}: {total} vistas, {mal} metidos {quien:?}; entrando {casa} de {cruza}; {camas} durmiendo", a.zona); peor.push(mal as f32 / total as f32); assert!(camas > 0);
        }
        assert!(peor.iter().all(|p| *p < 0.004), "{peor:?}");
    }
    /// La lava quema a los animales, el agua los apaga y el sol se lleva a los de la noche.
    #[test]
    fn se_queman_y_se_apagan() {
        let mut m = Mundo::nuevo(5, VERSION, None, 4); let c = v3(400.5, 150.0, 400.5); cargar(&mut m, c); let piso: Vec<_> = (-9..=9).flat_map(|z| (-9..=9).map(move |x| ([400 + x, 149, 400 + z], SILLAR))).collect(); m.poner(&piso);
        let lejos = [(0, c + v3(30.0, 0.0, 0.0))]; let pon = |f: &mut Fauna, e| { f.criar(e, c, crate::aldeas::Zona::Centro, false); };
        let mut f = Fauna::nueva(1); pon(&mut f, Especie::Vaca); m.poner(&[([400, 150, 400], LAVA)]); for _ in 0..4 { f.actualizar(&m, None, &lejos, 0.05, 0); } assert!(f.seres[0].mente.fuego > 10.0);
        m.poner(&[([400, 150, 400], AGUA)]); f.seres[0].p = c; f.actualizar(&m, None, &lejos, 0.05, 0); assert!(f.seres[0].mente.fuego == 0.0, "el agua apaga");
        m.poner(&[([400, 150, 400], LAVA)]); for _ in 0..20 * 6 { if let Some(s) = f.seres.first_mut() { s.p = c; } f.actualizar(&m, None, &lejos, 0.05, 0); }
        assert!(f.seres.is_empty()); let q = f.quemados.pop().unwrap(); assert!(q.2.iter().any(|b| b.0 == CARNE_ASADA) && !q.2.iter().any(|b| b.0 == CARNE_CRUDA));
        m.poner(&[([400, 150, 400], AIRE)]); let mut z = Azar::nuevo(3); f.noche = false; f.uno(Especie::Trauco, c, &mut z); f.actualizar(&m, None, &lejos, 0.05, 0); assert!(f.seres[0].mente.fuego > 0.0); for _ in 0..20 * 12 { f.actualizar(&m, None, &lejos, 0.05, 0); } assert!(f.seres.is_empty());
    }
    /// En la cancha los vecinos juegan, la pelota rueda y tarde o temprano entra un gol.
    #[test]
    fn hay_partido_en_la_cancha() {
        let g = crate::genera::Generador::nuevo(2026); let a = (-6..7).flat_map(|z| (-6..7).map(move |x| (x, z))).filter_map(|(x, z)| g.aldea(x, z)).find(|a| a.zona == crate::aldeas::Zona::Centro).unwrap(); let o = *a.obras.iter().find(|o| o.tipo == crate::aldeas::Tipo::Cancha).unwrap();
        let p = v3((a.x + o.x + 3) as f32, a.y as f32 + 1.0, (a.z + o.z - 4) as f32); let mut m = Mundo::nuevo(2026, VERSION, None, 6); cargar(&mut m, p);
        let mut f = Fauna::nueva(2); let (mut goles, mut anda) = (0, 0.0f32);
        for _ in 0..20 * 180 { f.actualizar(&m, None, &[(0, p)], 0.05, 0); goles += f.pelotas.goles.drain(..).count(); if let Some(b) = f.pelotas.v.first() { anda += b.b.v.largo() * 0.05; } }
        println!("{goles} goles, {anda:.0} m rodados"); assert!(anda > 60.0 && goles >= 1);
    }
}
