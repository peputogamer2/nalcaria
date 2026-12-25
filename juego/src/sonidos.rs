//! Efectos y música, sintetizados al iniciar. No hay archivos de audio.
use crate::{bloques::Material, genera::Bioma};
use puelche::prelude::*;
use std::collections::HashMap;
use std::sync::{atomic::{AtomicU8, Ordering::Relaxed}, Arc};

pub struct Sonidos { golpe: HashMap<u8, [Sonido; 3]>, pub chapuzon: Sonido, pub clic: Sonido, pub encima: Sonido, pub tomar: Sonido, pub puerta: Sonido, pub cajon: Sonido, pub perilla: Sonido, pub chorro: Sonido, pub listo: Sonido, pub freir: Sonido, pub cuerda: Sonido, pub bombo: Sonido, pub tecla: Sonido, pub campana: Sonido, pub cueca: Sonido, pub golpe_animal: Sonido, pub vapor: Sonido, pub dolor: Sonido, pub comer: Sonido, pub burbuja: Sonido, viento: Sonido, mar: Sonido, cueva: Sonido, grillos: Sonido, lluvia: Sonido, pub trueno: Sonido, aves: [Sonido; 3], gota: Sonido, bucles: Option<[Voces; 5]>, espera: f32, azar: Azar, animo: Arc<AtomicU8> }
type Voces = puelche::audio::Voces;

fn golpe(m: Material, i: u64) -> Sonido {
    let e = |c: f32| Envolvente { ataque: 0.002, caida: c, sosten: 0.0, soltar: 0.02 };
    let r = |hz: f32, f: f32, ruido: f32, corte: f32, fin: f32, res: f32, c: f32, v: f32| Receta { onda: Onda::Triangulo, hz: hz * (1.0 + i as f32 * 0.07), hz_final: f, ruido, corte, corte_final: fin, resonancia: res, largo: c * 1.6, env: e(c), volumen: v, semilla: i * 31 + m as u64, vibrato: 0.0 }.muestras();
    match m {
        Material::Tierra => capas(&[(0.0, r(95.0, 60.0, 0.75, 900.0, 260.0, 0.1, 0.13, 0.9)), (0.02, r(60.0, 50.0, 1.0, 1700.0, 500.0, 0.0, 0.07, 0.35))]),
        Material::Piedra => capas(&[(0.0, r(210.0, 120.0, 0.55, 3200.0, 700.0, 0.35, 0.09, 0.75)), (0.012, r(640.0, 500.0, 0.8, 5200.0, 1800.0, 0.3, 0.04, 0.3))]),
        Material::Madera => capas(&[(0.0, r(190.0, 150.0, 0.25, 1500.0, 500.0, 0.55, 0.12, 0.9)), (0.0, r(410.0, 380.0, 0.2, 2200.0, 900.0, 0.4, 0.06, 0.35))]),
        Material::Hojas => capas(&[(0.0, r(300.0, 300.0, 1.0, 5200.0, 2600.0, 0.1, 0.07, 0.4)), (0.035, r(300.0, 300.0, 1.0, 6800.0, 3000.0, 0.1, 0.06, 0.3)), (0.07, r(300.0, 300.0, 1.0, 4300.0, 2200.0, 0.1, 0.05, 0.2))]),
        Material::Arena => capas(&[(0.0, r(100.0, 80.0, 1.0, 2600.0, 1100.0, 0.05, 0.15, 0.5))]),
        Material::Nieve => capas(&[(0.0, r(100.0, 90.0, 1.0, 1500.0, 700.0, 0.4, 0.08, 0.6)), (0.05, r(100.0, 90.0, 1.0, 2100.0, 900.0, 0.4, 0.07, 0.45))]),
        Material::Vidrio => capas(&[(0.0, r(2100.0, 2080.0, 0.08, 9000.0, 7000.0, 0.0, 0.16, 0.3)), (0.015, r(3170.0, 3150.0, 0.05, 12000.0, 9000.0, 0.0, 0.12, 0.2)), (0.0, r(900.0, 500.0, 0.7, 5000.0, 2000.0, 0.2, 0.04, 0.35))]),
        Material::Metal => capas(&[(0.0, r(430.0, 428.0, 0.05, 6000.0, 1500.0, 0.2, 0.3, 0.35)), (0.0, r(1163.0, 1160.0, 0.03, 8000.0, 2500.0, 0.1, 0.2, 0.2)), (0.0, r(200.0, 120.0, 0.6, 2500.0, 700.0, 0.2, 0.05, 0.5))]),
    }
}
fn rumor(seg: f32, semilla: u64, f: impl Fn(f32, f32, &mut Azar, &mut [Filtro; 2]) -> f32) -> Sonido {
    let (mut a, mut q) = (Azar::nuevo(semilla), [Filtro::default(); 2]);
    en_bucle((0..(seg * HZ) as usize).map(|i| { let x = a.entre(-1.0, 1.0); f(i as f32 / HZ, x, &mut a, &mut q) }).collect(), 1.5)
}
fn onda(t: f32, p: f32) -> f32 { (t * std::f32::consts::TAU / p).sin() * 0.5 + 0.5 }

/// Melodía propia en compás de 6/8, para la radio: guitarra rasgueada, bombo y una tonada sencilla.
fn radio() -> Sonido {
    let hz = |n: i32| 440.0 * 2f32.powf((n - 69) as f32 / 12.0);
    let pulso = 0.19;
    let acordes = [[55, 59, 62], [50, 57, 66], [50, 60, 66], [55, 59, 67], [48, 60, 64], [55, 62, 67], [50, 57, 66], [55, 59, 62]];
    let canto: [&[(i32, f32)]; 8] = [&[(74, 2.0), (71, 1.0), (72, 1.0), (74, 2.0)], &[(69, 3.0), (66, 3.0)], &[(72, 2.0), (69, 1.0), (71, 1.0), (72, 2.0)], &[(67, 3.0), (71, 3.0)], &[(76, 2.0), (74, 1.0), (72, 1.0), (76, 2.0)], &[(74, 3.0), (71, 3.0)], &[(72, 1.0), (71, 1.0), (69, 1.0), (66, 3.0)], &[(67, 6.0)]];
    let mut v = vec![];
    for c in 0..8 {
        let t0 = c as f32 * 6.0 * pulso;
        for (k, f) in [(0, 0.8), (2, 0.35), (3, 0.6), (4, 0.35), (5, 0.35)] { for (i, n) in acordes[c].iter().enumerate() { v.push((t0 + k as f32 * pulso + i as f32 * 0.012, Receta { onda: Onda::Sierra, hz: hz(*n), hz_final: hz(*n), largo: 0.3, corte: 2200.0, corte_final: 500.0, volumen: 0.13 * f, env: Envolvente { ataque: 0.003, caida: 0.25, sosten: 0.0, soltar: 0.04 }, ..Default::default() }.muestras())); } }
        for k in [0.0, 3.0] { v.push((t0 + k * pulso, Receta { hz: 90.0, hz_final: 55.0, largo: 0.2, volumen: 0.35, ..Default::default() }.muestras())); }
        let mut t = t0;
        for (n, l) in canto[c] { v.push((t, Receta { onda: Onda::Triangulo, hz: hz(*n), hz_final: hz(*n), largo: l * pulso * 0.95, vibrato: 0.012, corte: 3200.0, corte_final: 1800.0, volumen: 0.3, env: Envolvente { ataque: 0.02, caida: 0.1, sosten: 0.7, soltar: 0.05 }, ..Default::default() }.muestras())); t += l * pulso; }
    }
    capas(&v)
}
impl Sonidos {
    pub fn nuevos() -> Sonidos {
        use Material::*;
        let ave = |s: u64| { let mut z = Azar::nuevo(s); let mut c = vec![]; let mut t = 0.0; let base = z.entre(2100.0, 3400.0); for _ in 0..z.entero(3, 7) { let a = base * z.entre(0.85, 1.2); c.push((t, Receta { hz: a, hz_final: a * z.entre(0.7, 1.35), largo: z.entre(0.06, 0.16), env: Envolvente { ataque: 0.015, caida: 0.2, sosten: 0.5, soltar: 0.03 }, vibrato: 0.02, volumen: 0.28, ..Default::default() }.muestras())); t += z.entre(0.09, 0.24); } capas(&c) };
        Sonidos {
            golpe: [Tierra, Piedra, Madera, Hojas, Arena, Nieve, Vidrio, Metal].map(|m| (m as u8, [golpe(m, 0), golpe(m, 1), golpe(m, 2)])).into_iter().collect(),
            chapuzon: capas(&[(0.0, Receta { ruido: 1.0, corte: 3000.0, corte_final: 350.0, largo: 0.8, env: Envolvente { ataque: 0.01, caida: 0.6, sosten: 0.0, soltar: 0.1 }, volumen: 0.8, ..Default::default() }.muestras()), (0.12, Receta { hz: 260.0, hz_final: 720.0, largo: 0.13, volumen: 0.2, ..Default::default() }.muestras()), (0.24, Receta { hz: 330.0, hz_final: 900.0, largo: 0.1, volumen: 0.15, ..Default::default() }.muestras())]),
            clic: capas(&[(0.0, Receta { onda: Onda::Triangulo, hz: 620.0, hz_final: 420.0, largo: 0.07, corte: 2500.0, corte_final: 900.0, volumen: 0.5, ..Default::default() }.muestras())]),
            encima: Receta { hz: 880.0, hz_final: 940.0, largo: 0.035, volumen: 0.13, ..Default::default() }.sonido(),
            tomar: capas(&[(0.0, Receta { hz: 523.0, hz_final: 540.0, largo: 0.09, volumen: 0.3, ..Default::default() }.muestras()), (0.05, Receta { hz: 784.0, hz_final: 800.0, largo: 0.12, volumen: 0.25, ..Default::default() }.muestras())]),
            puerta: capas(&[(0.0, Receta { onda: Onda::Sierra, hz: 95.0, hz_final: 150.0, largo: 0.22, ruido: 0.35, corte: 900.0, corte_final: 1500.0, resonancia: 0.5, vibrato: 0.15, volumen: 0.22, ..Default::default() }.muestras()), (0.2, golpe(Madera, 1).to_vec())]),
            cajon: capas(&[(0.0, Receta { ruido: 1.0, corte: 1100.0, corte_final: 1900.0, largo: 0.16, volumen: 0.35, ..Default::default() }.muestras()), (0.13, golpe(Madera, 2).to_vec())]),
            perilla: Receta { onda: Onda::Triangulo, hz: 1500.0, hz_final: 900.0, largo: 0.035, ruido: 0.4, corte: 5000.0, corte_final: 2000.0, volumen: 0.4, ..Default::default() }.sonido(),
            chorro: Receta { ruido: 1.0, corte: 4200.0, corte_final: 3000.0, resonancia: 0.2, largo: 1.6, env: Envolvente { ataque: 0.08, caida: 1.2, sosten: 0.3, soltar: 0.3 }, volumen: 0.35, ..Default::default() }.sonido(),
            listo: capas(&[(0.0, Receta { hz: 1568.0, hz_final: 1568.0, largo: 0.5, volumen: 0.3, ..Default::default() }.muestras()), (0.0, Receta { hz: 3136.0, hz_final: 3136.0, largo: 0.3, volumen: 0.1, ..Default::default() }.muestras())]),
            freir: Receta { ruido: 1.0, corte: 9000.0, corte_final: 6500.0, resonancia: 0.1, largo: 1.5, env: Envolvente { ataque: 0.05, caida: 1.2, sosten: 0.2, soltar: 0.3 }, volumen: 0.3, ..Default::default() }.sonido(),
            cuerda: capas(&[(0.0, Receta { onda: Onda::Sierra, hz: 196.0, hz_final: 196.0, largo: 1.1, corte: 2800.0, corte_final: 300.0, volumen: 0.45, env: Envolvente { ataque: 0.003, caida: 0.9, sosten: 0.0, soltar: 0.1 }, ..Default::default() }.muestras()), (0.012, Receta { onda: Onda::Triangulo, hz: 392.5, hz_final: 392.0, largo: 0.7, volumen: 0.2, ..Default::default() }.muestras())]),
            bombo: capas(&[(0.0, Receta { hz: 95.0, hz_final: 52.0, largo: 0.5, volumen: 1.0, ..Default::default() }.muestras()), (0.0, Receta { ruido: 1.0, corte: 700.0, corte_final: 200.0, largo: 0.09, volumen: 0.6, ..Default::default() }.muestras())]),
            tecla: capas(&[(0.0, Receta { onda: Onda::Triangulo, hz: 261.6, hz_final: 261.6, largo: 1.3, corte: 3800.0, corte_final: 600.0, volumen: 0.45, env: Envolvente { ataque: 0.004, caida: 1.1, sosten: 0.0, soltar: 0.1 }, ..Default::default() }.muestras()), (0.0, Receta { hz: 523.8, hz_final: 523.3, largo: 0.8, volumen: 0.18, ..Default::default() }.muestras())]),
            campana: capas(&[(0.0, Receta { hz: 392.0, hz_final: 391.0, largo: 3.2, volumen: 0.5, env: Envolvente { ataque: 0.002, caida: 3.0, sosten: 0.0, soltar: 0.1 }, ..Default::default() }.muestras()), (0.0, Receta { hz: 938.0, hz_final: 936.0, largo: 2.2, volumen: 0.25, ..Default::default() }.muestras()), (0.0, Receta { hz: 1620.0, hz_final: 1615.0, largo: 1.2, volumen: 0.14, ..Default::default() }.muestras())]),
            cueca: radio(),
            golpe_animal: capas(&[(0.0, golpe(Tierra, 1).to_vec()), (0.0, Receta { hz: 170.0, hz_final: 80.0, largo: 0.12, ruido: 0.4, corte: 1400.0, corte_final: 400.0, volumen: 0.6, ..Default::default() }.muestras())]),
            dolor: Receta { onda: Onda::Triangulo, hz: 210.0, hz_final: 95.0, largo: 0.2, ruido: 0.35, corte: 1600.0, corte_final: 400.0, volumen: 0.8, ..Default::default() }.sonido(),
            comer: { let c = |t: f32, s: u64| (t, Receta { ruido: 0.9, hz: 160.0, hz_final: 120.0, corte: 2600.0, corte_final: 700.0, largo: 0.08, volumen: 0.7, semilla: s, ..Default::default() }.muestras()); capas(&[c(0.0, 1), c(0.14, 2), c(0.29, 3)]) },
            vapor: Receta { ruido: 1.0, corte: 7000.0, corte_final: 2200.0, largo: 0.9, env: Envolvente { ataque: 0.02, caida: 0.8, sosten: 0.0, soltar: 0.1 }, volumen: 0.6, ..Default::default() }.sonido(),
            burbuja: Receta { hz: 90.0, hz_final: 210.0, largo: 0.16, volumen: 0.6, ruido: 0.1, corte: 900.0, corte_final: 500.0, ..Default::default() }.sonido(),
            viento: rumor(16.0, 1, |t, x, _, q| { let k = onda(t, 7.25) * 0.6 + onda(t, 3.3) * 0.4; q[0].procesar(x, 260.0 + 420.0 * k, 0.35).0 * (0.25 + 0.5 * k) }),
            mar: rumor(18.0, 2, |t, x, _, q| { let k = onda(t, 8.25).powi(3); let g = onda(t + 3.0, 5.5).powi(4); q[0].procesar(x, 380.0 + 1500.0 * k, 0.0).0 * (0.12 + 0.7 * k) + q[1].procesar(x, 2600.0, 0.0).1 * g * 0.18 }),
            cueva: rumor(16.0, 3, |t, x, _, q| q[0].procesar(x, 110.0 + 50.0 * onda(t, 5.8), 0.6).0 * 1.1 + (t * 55.0 * 6.2832).sin() * 0.07 * onda(t, 7.25)),
            grillos: rumor(12.0, 4, |t, _, _, _| { let p = |f: f32, r: f32, d: f32| { let k = ((t + d) * r).fract(); if k < 0.35 { ((t * f * 6.2832).sin() * (t * 34.0 * 6.2832).sin().max(0.0)) * (k * 9.0).sin().max(0.0) } else { 0.0 } }; p(4150.0, 1.3, 0.0) * 0.12 + p(3720.0, 0.9, 0.4) * 0.09 }),
            aves: [ave(5), ave(12), ave(23)], gota: capas(&[(0.0, Receta { hz: 900.0, hz_final: 1500.0, largo: 0.07, volumen: 0.35, ..Default::default() }.muestras())]),
            lluvia: rumor(9.0, 8, |t, x, z, q| { let g = if z.f32() < 0.0011 { z.entre(0.3, 0.9) } else { 0.0 }; q[0].procesar(x, 5200.0 + 900.0 * onda(t, 4.5), 0.1).0 * 0.20 + q[1].procesar(x + g * 9.0, 1500.0, 0.25).0 * 0.30 }),
            trueno: capas(&[(0.0, Receta { ruido: 1.0, corte: 1900.0, corte_final: 120.0, largo: 0.9, env: Envolvente { ataque: 0.01, caida: 0.8, sosten: 0.2, soltar: 0.2 }, volumen: 0.9, semilla: 3, ..Default::default() }.muestras()), (0.35, Receta { ruido: 1.0, corte: 420.0, corte_final: 70.0, largo: 3.6, env: Envolvente { ataque: 0.2, caida: 3.2, sosten: 0.1, soltar: 0.4 }, volumen: 1.0, semilla: 9, ..Default::default() }.muestras())]),
            bucles: None, espera: 4.0, azar: Azar::nuevo(77), animo: Arc::new(AtomicU8::new(0)),
        }
    }
    pub fn musica(&self) -> Box<dyn Compositor> { Box::new(Musica::nueva(self.animo.clone())) }
    pub fn tocar(&mut self, a: &Audio, m: Material, p: Vec3, vol: f32) {
        let i = self.azar.entero(0, 3) as usize;
        let t = self.azar.entre(0.92, 1.08);
        a.tocar_en(&self.golpe[&(m as u8)][i], Bus::Efectos, vol, t, p, 26.0);
    }
    /// Ajusta el paisaje sonoro al lugar: viento en altura, mar cerca del agua, eco en cuevas.
    pub fn ambiente(&mut self, a: &Audio, p: Vec3, cielo: bool, bajo_agua: bool, cerca_mar: f32, dia: f32, b: Bioma, lluvia: f32, dt: f32) {
        let v = *self.bucles.get_or_insert_with(|| [&self.viento, &self.mar, &self.cueva, &self.grillos, &self.lluvia].map(|s| a.repetir(s, Bus::Ambiente, 0.0001)));
        let fuera = cielo as i32 as f32;
        a.volumen_de(v[0], fuera * (0.16 + 0.5 * suave(75.0, 150.0, p.y)) * if bajo_agua { 0.1 } else { 1.0 });
        a.volumen_de(v[1], fuera * cerca_mar * 0.75);
        a.volumen_de(v[4], lluvia * if bajo_agua { 0.05 } else if cielo { 0.8 } else { 0.28 });
        a.volumen_de(v[2], if !cielo && !bajo_agua { 0.55 } else if bajo_agua { 0.8 } else { 0.0 });
        let verde = matches!(b, Bioma::Chiloe | Bioma::ValleCentral | Bioma::MatorralCentral | Bioma::Arrayanes | Bioma::Pradera | Bioma::SelvaValdiviana | Bioma::BosqueDeLengas | Bioma::Araucania);
        a.volumen_de(v[3], if verde && !bajo_agua { fuera * (1.0 - dia) * (1.0 - lluvia) * 0.5 } else { 0.0 });
        a.espacio(if bajo_agua { 0.05 } else { 1.0 }, if !cielo && !bajo_agua { 0.38 } else { 0.0 });
        self.animo.store(if !cielo { 2 } else if dia < 0.4 { 1 } else { 0 }, Relaxed);
        self.espera -= dt;
        if self.espera < 0.0 {
            let mut z = self.azar.clone();
            let q = p + v3(z.entre(-18.0, 18.0), z.entre(2.0, 9.0), z.entre(-18.0, 18.0));
            if !cielo { a.tocar_en(&self.gota, Bus::Ambiente, 0.5, z.entre(0.8, 1.3), q, 40.0); self.espera = z.entre(2.0, 7.0); }
            else { if verde && dia > 0.5 && !bajo_agua { a.tocar_en(&self.aves[z.entero(0, 3) as usize], Bus::Ambiente, 0.5, z.entre(0.85, 1.15), q, 45.0); } self.espera = z.entre(3.0, 11.0); }
            self.azar = z;
        }
    }
    pub fn callar(&mut self, a: &Audio) { if let Some(v) = self.bucles.take() { for x in v { a.detener(x); } } a.espacio(1.0, 0.0); }
}

/// Música que se compone sola: acordes lentos y una melodía pentatónica que nunca se repite igual.
struct Nota { hz: f32, t: f32, largo: f32, vol: f32, pan: f32, tipo: u8, fase: [f32; 3] }
struct Musica { z: Azar, notas: Vec<Nota>, reloj: f32, compas: usize, animo: Arc<AtomicU8>, grado: i32, eco: Vec<(f32, f32)>, i: usize, silencio: i32 }
impl Musica {
    fn nueva(animo: Arc<AtomicU8>) -> Musica { Musica { z: Azar::nuevo(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)), notas: vec![], reloj: 0.0, compas: 0, animo, grado: 7, eco: vec![(0.0, 0.0); (HZ * 0.62) as usize], i: 0, silencio: 0 } }
    fn agregar(&mut self, n: f32, largo: f32, vol: f32, tipo: u8) { let pan = self.z.entre(0.25, 0.75); let f = std::array::from_fn(|_| self.z.f32()); self.notas.push(Nota { hz: nota(n), t: 0.0, largo, vol, pan, tipo, fase: f }); }
    fn componer(&mut self) {
        let animo = self.animo.load(Relaxed);
        // día en Re mayor; noche y cuevas en Si menor, más abajo
        let (raiz, escala, acordes): (f32, [f32; 5], [[f32; 4]; 4]) = match animo { 0 => (62.0, [0., 2., 4., 7., 9.], [[-12., 4., 7., 14.], [-5., 2., 7., 11.], [-3., 0., 4., 12.], [-7., 0., 5., 9.]]), 1 => (59.0, [0., 3., 5., 7., 10.], [[-12., 3., 7., 12.], [-4., 3., 8., 12.], [-9., 3., 7., 10.], [-2., 2., 5., 10.]]), _ => (54.0, [0., 2., 3., 7., 8.], [[-12., 0., 7., 15.], [-12., 0., 8., 12.], [-7., 0., 5., 8.], [-12., 0., 7., 14.]]) };
        let b = self.compas % 8;
        if b == 0 { if self.silencio > 0 { self.silencio -= 1; } else if self.compas > 0 && self.compas % 128 == 0 { self.silencio = 5; } } // pausas largas para que no canse
        if self.silencio == 0 {
            if b == 0 { let a = acordes[self.compas / 8 % 4]; for (i, n) in a.iter().enumerate() { self.agregar(raiz + n, 7.5, if i == 0 { 0.085 } else { 0.05 }, 0); } }
            let p = match animo { 0 => [0.7, 0.12, 0.45, 0.3, 0.55, 0.12, 0.4, 0.25][b], 1 => [0.5, 0.05, 0.3, 0.12, 0.4, 0.05, 0.25, 0.1][b], _ => [0.3, 0.0, 0.1, 0.05, 0.2, 0.0, 0.1, 0.05][b] };
            if self.z.suerte(p) {
                let s = self.z.entero(-2, 3); self.grado = (self.grado + s).clamp(3, 13);
                let n = raiz + escala[self.grado as usize % 5] + 12.0 * (self.grado / 5) as f32 - 12.0;
                let v = self.z.entre(0.07, 0.12); self.agregar(n, 3.2, v, 1);
                if self.z.suerte(0.18) { self.agregar(n + 12.0, 2.6, v * 0.45, 1); }
            }
        }
        self.compas += 1;
    }
}
impl Compositor for Musica {
    fn muestra(&mut self) -> (f32, f32) {
        self.reloj -= 1.0 / HZ;
        if self.reloj <= 0.0 { self.reloj += 0.92; self.componer(); }
        let (mut a, mut b) = (0.0, 0.0);
        for n in &mut self.notas {
            let mut x = 0.0;
            // colchón suave (tres senos apenas desafinados) o cuerda pulsada (armónicos que se apagan rápido)
            let m: [f32; 3] = if n.tipo == 0 { [1.0, 1.004, 0.5] } else { [1.0, 2.001, 3.004] };
            for k in 0..3 {
                n.fase[k] = (n.fase[k] + n.hz * m[k] / HZ).fract();
                let f = n.fase[k]; let s = { let u = f * 2.0 - 1.0; -4.0 * u * (1.0 - u.abs()) }; // seno aproximado, barato
                x += s * if n.tipo == 0 { 0.34 } else { [0.6, 0.25, 0.12][k] * (1.0 - n.t / n.largo).powi(2 + k as i32 * 5) };
            }
            let e = if n.tipo == 0 { (n.t / 2.4).min(1.0) * ((n.largo - n.t) / 2.6).clamp(0.0, 1.0) } else { (n.t / 0.006).min(1.0) };
            let x = x * e * n.vol;
            a += x * (1.0 - n.pan); b += x * n.pan;
            n.t += 1.0 / HZ;
        }
        self.notas.retain(|n| n.t < n.largo);
        let e = self.eco[self.i];
        self.eco[self.i] = (b + e.1 * 0.42, a + e.0 * 0.42); // eco que rebota de un lado al otro
        self.i = (self.i + 1) % self.eco.len();
        ((a + e.0 * 0.4) * 1.9, (b + e.1 * 0.4) * 1.9)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn sonidos_y_musica_sanos() {
        let s = Sonidos::nuevos();
        let pico = |v: &[f32]| v.iter().fold(0f32, |a, x| a.max(x.abs()));
        for (m, g) in &s.golpe { for x in g { let p = pico(x); assert!(p > 0.05 && p < 1.6 && x.iter().all(|v| v.is_finite()), "golpe {m}: {p}"); } }
        for x in [&s.viento, &s.mar, &s.cueva, &s.grillos, &s.lluvia] { let p = pico(x); assert!(p > 0.02 && p < 1.5, "bucle {p}"); assert!((x[0] - x[x.len() - 1]).abs() < 1e-6); }
        let a = Audio::sin_salida();
        a.musica(Some(s.musica()));
        let mut b = vec![0.0; 88200 * 40];
        let t = std::time::Instant::now();
        for q in b.chunks_mut(1024) { a.mezclar(q); }
        println!("mezclar 40 s de música: {:.0} ms", t.elapsed().as_secs_f32() * 1000.0);
        let fin = &b[88200 * 20..];
        let rms = (fin.iter().map(|x| x * x).sum::<f32>() / fin.len() as f32).sqrt();
        println!("rms {rms:.3} pico {:.3}", pico(&b));
        assert!(rms > 0.01 && pico(&b) < 0.95);
        if let Some(p) = std::env::var_os("MUSICA_WAV") { puelche::audio::guardar_wav(p, &b).unwrap(); }
    }
}
