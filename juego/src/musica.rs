//! Música del juego: partituras propias para los instrumentos del motor y grabaciones de dominio público, elegidas según el lugar.
use puelche::prelude::*;
use std::sync::{atomic::{AtomicBool, AtomicU8, Ordering::Relaxed}, Arc};

pub const DIA: u8 = 0; pub const NOCHE: u8 = 1; pub const CUEVA: u8 = 2; pub const MINCHE: u8 = 3; pub const CESARES: u8 = 4; pub const JEFE: u8 = 5; pub const MENU: u8 = 6;
use Timbre::*;

fn r(n: usize, s: &str) -> String { vec![s; n].join(" ") }
/// Las partituras: el ánimo de cada una y sus voces.
pub fn temas() -> Vec<(&'static [u8], Tema)> {
    vec![
        (&[MENU, DIA], {
            let mano = "D3+A3:4 G2+D3 B2+F#3 A2+E3 D3+A3 G2+D3 E3+B3 A2+E3";
            let canto = "-:1 F#4 A4 E5 | D5:3 -:1 | -:1 F#4 C#5 D5 | E4:4 | -:1 F#4 A4 F#5 | E5:2 D5 | B4:3 D5:1 | A4:4";
            let otro = "D5:2 F#5:1 E5 | B4:3 A4:1 | F#4:2 A4 | E4:4 | D5:2 A5:1 F#5 | E5:3 D5:1 | B4:2 C#5 | D5:4";
            Tema::nuevo("Cordillera al alba", 62.0)
                .voz(Piano, 0.42, -0.2, &r(3, mano)).voz_en(96.0, Piano, 0.36, -0.2, "D3+A3:4 G2+D3 D3+A3:8")
                .voz_en(8.0, Piano, 0.5, 0.15, canto).voz_en(40.0, Piano, 0.48, 0.15, otro).voz_en(72.0, Piano, 0.4, 0.15, "-:1 F#4 A4 E5 | D5:4 | -:1 F#4 A4 D5 | F#4:8")
                .voz_en(32.0, Colchon, 0.13, 0.0, "D4+F#4:8 D4+E4 D4+A4 C#4+E4 D4+F#4 B3+D4 D4+F#4:12").voz_en(56.0, Flauta, 0.15, 0.3, "A5:4, F#5, E5, D5,")
        }),
        (&[DIA], {
            let vaiven = "C3:1, G3, E4, G3, | A2 E3 C4 E3 | F2 C3 A3 C3 | G2 D3 B3 D3";
            Tema::nuevo("Neblina en el Biobío", 72.0)
                .voz(Piano, 0.4, -0.1, &r(6, vaiven)).voz_en(96.0, Piano, 0.4, -0.1, "C3+G3+E4:8,")
                .voz_en(16.0, Piano, 0.45, 0.2, "B4:3 G4:1 | C5:4 | A4:3 E5:1 | D5:4 | B4:3 G4:1 | E5:4 | C5:2 A4 | G4:4")
                .voz_en(48.0, Cajita, 0.2, 0.35, "E5:2 B5 | A5:4 | C6:2 A5 | G5:4 | E5:2 B5 | C6:4 | A5:2 E5 | D5:4")
                .voz_en(80.0, Piano, 0.38, 0.2, "-:2 B4 | C5:4 | -:2 A4 | G4:4").voz_en(32.0, Colchon, 0.12, 0.0, "E4+B4:8 C4+A4 E4+G4 C4+E4 E4+B4 C4+A4 E4+G4:12")
        }),
        (&[DIA], {
            let suelo = "F2+C3:3 A3 | D3+A3 F3 | Bb2+F3 D4 | C3+G3 E4";
            Tema::nuevo("Greda tibia", 80.0)
                .voz(Piano, 0.38, -0.25, &r(5, suelo)).voz_en(120.0, Piano, 0.4, -0.2, "F2+C3+A3:9,")
                .voz_en(12.0, Piano, 0.46, 0.15, "-:1 C5 A4 G4:3 | -:1 F4 A4 C5:3 | -:1 D5 C5 A4:3 | G4:6")
                .voz_en(48.0, Piano, 0.46, 0.15, "F5:3 E5:1 C5:2 | A4:3 C5 | D5:3 C5:1 A4:2 | G4:6 | F5:3 G5:1 E5:2 | D5:3 A4 | Bb4:2 A4 F4 | G4:6")
                .voz_en(96.0, Flauta, 0.17, 0.3, "C5:6 A4 F4 G4")
        }),
        (&[DIA], {
            let campo = "G2+D3:2 B3 | E3+B3 G3 | C3+G3 E4 | D3+A3 F#3";
            Tema::nuevo("Camino de álamos", 66.0)
                .voz(Piano, 0.4, -0.2, &r(5, campo)).voz_en(80.0, Piano, 0.4, -0.2, "G2+D3+B3:8,")
                .voz_en(8.0, Piano, 0.48, 0.1, "D5:1 B4 A4 G4 | A4:4 | -:4 | D5:1 B4 G4 D5 | E5:4 | D5:2 B4 | A4:4")
                .voz_en(40.0, Piano, 0.45, 0.1, "G5:1 F#5 D5 B4 | E5:4 | G5:1 E5 D5 B4 | A4:4 | B4:1 D5 G5:2 | F#5:2 E5 | D5:4 | A4:4")
                .voz_en(32.0, Colchon, 0.12, 0.0, "D4+G4:8 E4+G4 D4+B4 C4+E4 D4+A4 D4+G4:14")
        }),
        (&[NOCHE, MENU], {
            let cielo = "B2+F#3:6 G2+D3 D3+A3 A2+E3";
            Tema::nuevo("Estrellas del Elqui", 56.0)
                .voz(Piano, 0.34, -0.2, &r(4, cielo)).voz_en(96.0, Piano, 0.34, -0.2, "B2+F#3+D4:8,")
                .voz_en(6.0, Cajita, 0.27, 0.25, "D5:1 F#5 A5 C#6:3 | A5:2 F#5 D5 | E5:6 | -:6 | D5:1 F#5 B5 D6:3 | C#6:2 A5 F#5 | E5:6")
                .voz_en(48.0, Piano, 0.36, 0.1, "F#5:4 D5:2 | B4:6 | A4:4 D5:2 | C#5:6 | F#5:4 A5:2 | G5:6 | F#5:4 D5:2 | E5:6")
                .voz(Colchon, 0.1, 0.0, "B3+D4:12 A3+D4 B3+F#4 A3+E4 B3+D4 A3+D4 B3+F#4 A3+E4 B3+D4:8")
        }),
        (&[NOCHE], {
            Tema::nuevo("Fogón apagado", 58.0)
                .voz(Piano, 0.36, -0.2, &r(5, "A2+E3:4 F2+C3 C3+G3 E3+B3"))
                .voz_en(8.0, Piano, 0.42, 0.15, "-:1 C5 B4 E4 | G4:4 | -:4 | -:1 C5 B4 A4 | E5:4 | D5:2 C5 | B4:4")
                .voz_en(40.0, Piano, 0.4, 0.15, "A4:1 E5 C5:2 | A4:4 | G4:1 E5 D5:2 | B4:4 | A4:1 C5 E5:2 | F5:2 E5 | D5:2 C5 | B4:4").voz_en(72.0, Piano, 0.32, 0.1, "C5:4 A4 G4 E4")
                .voz_en(16.0, Colchon, 0.1, 0.0, "C4+E4:8 E4+G4 A3+C4 G3+B3 C4+E4 E4+G4 A3+E4:14")
        }),
        (&[CUEVA], {
            Tema::nuevo("Bajo la tierra", 48.0)
                .voz(Colchon, 0.2, 0.0, "D2+A2:12 Bb1+F2 D2+A2 C2+G2 D2+A2:16").voz_en(6.0, Colchon, 0.07, 0.4, "D4+E4:10 -:4 F4+A4:10 -:4 C4+E4:12 -:2 D4+A4:10")
                .voz_en(4.0, Cajita, 0.17, 0.5, "A5:7 E5 -:4 Bb5:5 F5:9 D6:6 C6:8 -:4 A5").voz_en(10.0, Piano, 0.26, -0.4, "D3:9 A2:11 F3:8 E3:12 D3")
        }),
        (&[CUEVA], {
            Tema::nuevo("El pirquén", 52.0)
                .voz(Piano, 0.3, -0.3, "E2+B2:8 C3+G3 E2+B2 F#2+C3 E2+B2 A2+E3 E2+B2:12").voz_en(4.0, Piano, 0.3, 0.3, "B4:1, G4, -:6 E5:1, D#5, -:6 B4:1, C5, G4:6 F#4:8 B4:1, E5, -:6 C5:2, B4:6,")
                .voz(Colchon, 0.13, 0.0, "E3+B3:16 E3+G3 F#3+A3 E3+B3")
        }),
        (&[MINCHE], {
            Tema::nuevo("Minche Mapu", 50.0)
                .voz(Colchon, 0.24, 0.0, "C2+G2:12 C2+Ab2 Db2+Ab2 C2+G2 Bb1+F2 C2+G2:16").voz_en(8.0, Flauta, 0.14, 0.3, "G4:5 Ab4:1 G4:6 -:6 Eb4:4 Db4:2 C4:8 -:4 G4:4 Bb4:2 Ab4:4 G4:8")
                .voz(Piano, 0.42, -0.2, &r(5, "C2:3 -:1 C2:2, -:6")).voz_en(20.0, Cajita, 0.12, 0.6, "Db6:9 C6:11 Ab5:8 G5")
        }),
        (&[CESARES], {
            let plaza = "Eb3+Bb3:3 G4 | C3+G3 Eb4 | Ab2+Eb3 C4 | Bb2+F3 D4";
            Tema::nuevo("La ciudad que no está", 60.0)
                .voz(Cajita, 0.24, -0.2, &r(4, plaza)).voz(Colchon, 0.16, 0.0, "Eb3+G3:12 Ab3+C4 Eb3+Bb3 F3+Ab3 G3+Bb3 Ab3+Eb4 Eb3+G3 F3+Bb3")
                .voz_en(12.0, Flauta, 0.17, 0.25, "Bb4:4 G4:2 | C5:6 | Eb5:4 C5:2 | Bb4:6 | G5:4 F5:2 | Eb5:6 | C5:3 D5 | Bb4:6").voz_en(60.0, Piano, 0.38, 0.1, "G5:2 F5 Eb5 | D5:3 Bb4 | C5:2 Eb5 G5 | F5:6 | Eb5:2 D5 C5 | Bb4:6")
        }),
        (&[JEFE], {
            let pulso = "D2:0.5' D2, D3, D2, A2, D2, Eb3, D2, | D2:0.5' D2, D3, D2, Bb2, D2, A2, D2,";
            Tema::nuevo("La tierra contra el mar", 126.0)
                .voz(Piano, 0.2, -0.1, &r(16, pulso)).voz(Colchon, 0.12, 0.0, &r(2, "D3+A3:16 Bb2+F3 Eb3+Bb3 D3+A3"))
                .voz_en(16.0, Piano, 0.27, 0.2, "D5:3 Eb5:1 D5:4 | Bb4:3 A4:1 F4:4 | G4:2 Bb4 Eb5 D5 | A4:8 | D5:3 F5:1 Eb5:4 | D5:2 Bb4 A4:4 | Bb4:2 A4 G4 Eb4 | D4:8").voz_en(80.0, Flauta, 0.13, 0.3, "D5:8 F5 Eb5 D5 Bb4 A4")
        }),
    ]
}
macro_rules! grabadas { ($($n:literal [$($a:expr),+]),+ $(,)?) => { &[$((&[$($a),+], include_bytes!(concat!("../sonidos/musica_", $n, ".ogg")))),+] } }
pub const GRABADAS: &[(&[u8], &[u8])] = grabadas! { "rocio" [DIA], "remanso" [DIA, NOCHE], "abrigo" [DIA], "esperanza" [NOCHE, DIA], "primavera" [DIA, NOCHE], "chacra" [DIA], "superficie" [DIA], "hondo" [CUEVA, MINCHE] };

/// Elige sin repetir hasta haber pasado por todas las del momento. Entre una y otra hay harto silencio, para que no canse.
pub fn compositor(animo: Arc<AtomicU8>, cortar: Arc<AtomicBool>) -> Box<dyn Compositor> {
    let temas: Vec<_> = temas().into_iter().map(|(a, t)| (a, Arc::new(t))).collect();
    let mut z = Azar::nuevo(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64));
    let mut veces = vec![0u32; temas.len() + GRABADAS.len()]; let mut primera = true;
    Box::new(Orquesta::nueva(cortar, move || {
        let a = animo.load(Relaxed);
        let de = |i: usize| if i < temas.len() { temas[i].0 } else { GRABADAS[i - temas.len()].0 };
        let menos = (0..veces.len()).filter(|i| de(*i).contains(&a)).map(|i| veces[i]).min().unwrap_or(0);
        let v: Vec<usize> = (0..veces.len()).filter(|i| de(*i).contains(&a) && veces[*i] == menos).collect();
        let i = v[z.entero(0, v.len() as i32) as usize]; veces[i] += 1;
        let calla = match a { JEFE => 0.5, MENU => if primera { 1.0 } else { 6.0 }, MINCHE | CESARES => z.entre(8.0, 40.0), _ => z.entre(35.0, 150.0) } * if primera && a != MENU { 0.2 } else { 1.0 };
        primera = a == MENU;
        let p = if i < temas.len() { Pista::Tema(temas[i].1.clone()) } else { match Cancion::abrir(GRABADAS[i - temas.len()].1) { Ok(c) => Pista::Grabada(Box::new(c), 1.25), Err(_) => Pista::Tema(temas[0].1.clone()) } };
        (p, calla)
    }))
}
#[cfg(test)]
mod pruebas {
    use super::*;
    /// Todas parten, terminan y suenan parecido de fuerte.
    #[test]
    fn todas_suenan_parejas() {
        for a in DIA..=MENU { assert!(temas().iter().any(|t| t.0.contains(&a)), "sin música para {a}"); }
        let n = temas().len();
        for i in 0..n + GRABADAS.len() {
            let (nombre, largo, mut c): (String, f32, Box<dyn Compositor>) = if i < n {
                let t = Arc::new(temas().remove(i).1); let l = t.largo; let q = t.clone();
                let mut o = Orquesta::nueva(Default::default(), move || (q.clone(), 0.0)); while o.muestra() == (0.0, 0.0) { std::thread::sleep(std::time::Duration::from_micros(50)); }
                (t.nombre.clone(), l, Box::new(o))
            } else { (format!("grabada {}", i - n), 40.0, Box::new(Cancion::abrir(GRABADAS[i - n].1).unwrap())) };
            let v: Vec<f32> = (0..(largo.min(60.0) * HZ) as usize).flat_map(|_| { let q = c.muestra(); [q.0, q.1] }).collect();
            let rms = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt(); let pico = v.iter().fold(0f32, |a, x| a.max(x.abs()));
            println!("{nombre:24} {largo:5.0} s  rms {rms:.3}  pico {pico:.2}");
            assert!(largo > 30.0 && rms > 0.015 && rms < 0.25 && pico < 1.3, "{nombre}: {rms} {pico}");
            if let Some(d) = std::env::var_os("MUSICA_DIR") { puelche::audio::guardar_wav(std::path::Path::new(&d).join(format!("{i:02}.wav")), &v).unwrap(); }
        }
    }
}
