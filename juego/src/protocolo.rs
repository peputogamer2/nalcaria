//! Lo que se dicen el servidor y los jugadores. Cada mensaje viaja con su largo adelante.
//! Todo lo que llega de afuera se lee con límites: un mensaje mal hecho devuelve `None`, nunca un error fatal.
//! La maquinaria (bytes, hilos, límites) es del motor: aquí solo se declara qué se dicen.
use puelche::{ficha, mensajes, prelude::*};
pub use puelche::red::juego::*;

/// Sube cuando cambia algo de este archivo o los bloques: las versiones distintas no se mezclan.
pub const PROTOCOLO: u32 = 5;
pub const PUERTO: u16 = 25700;
/// Cómo se reconocen entre sí los juegos y servidores en la red de la casa.
pub const SELLO: &str = "NALCARIA";

ficha!(/// Un animal, vecino o enemigo. `vecino` es pueblo, mujer, oficio y sorteo.
    DSer { id: u32, e: u8, s: u64, vecino: Option<(u8, (bool, (u8, u64)))>, p: Vec3, v: Vec3, giro: f32, marcas: u8, vida: f32, tam: f32 });
ficha!(/// Un jugador visto por los demás.
    DOtro { id: u32, p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32, ropa: u16, tam: f32 });
ficha!(/// Un objeto tirado en el suelo.
    DObjeto { id: u32, b: u16, n: u16, p: Vec3, v: Vec3 });
mensajes!(Pide {
    Hola { protocolo: u32, nombre: String, llave: u64, clave: String }
    Columnas { v: Vec<(i32, i32)> }
    Yo { p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32, ropa: u16, tam: f32 }
    Pon { v: Vec<([i32; 3], u16)> }
    Pega { id: u32, dir: Vec3, dano: f32, empuje: f32 }
    PegaA { id: u32, dir: Vec3, dano: f32, empuje: f32 }
    Trata { id: u32, mano: u16 }
    Cria { e: u8, p: Vec3 }
    Junta { id: u32 }
    Lanza { p: Vec3, v: Vec3 }
    Roba { id: u32, b: u16, n: u16 }
    Chat { t: String }
    Ficha { t: String }
    Cofre { c: [i32; 3], t: String }
    Viaja { dim: u32 }
    Suelta { b: u16, n: u16, p: Vec3, v: Vec3 }
    Recoge { id: u32 }
    Abre { c: [i32; 3] }
    Chao { }
    Patea { id: u32, dir: Vec3, fuerza: f32 }
    Pelota { p: Vec3 }
    Tamano { id: u32, crece: bool }
    Dato { p: [i32; 3], n: i32, m: i32, t: String }
    Maqueta { p: [i32; 3], t: String }
    Levanta { p: [i32; 3] }
    Baja { p: [i32; 3], b: u16, n: u16, g: u16 }
});
mensajes!(Dice {
    Bienvenido { id: u32, semilla: u64, version: u32, modo: String, radio: u8, nombre: String, ficha: String, hora: f32, reloj: f32, pvp: bool, dif: u8 }
    Adios { t: String }
    Columna { x: i32, z: i32, datos: Vec<u8> }
    Seres { v: Vec<DSer>, tiros: Vec<(Vec3, u8)> }
    Otros { v: Vec<DOtro> }
    Gente { v: Vec<(u32, String)> }
    Puso { v: Vec<([i32; 3], u16)> }
    Hora { hora: f32, reloj: f32 }
    Botin { e: u8, p: Vec3, v: Vec<(u16, u16)>, muere: bool }
    Trato { gasta: bool, da: Option<(u16, u16)>, t: String }
    Recibe { dano: f32, de: Vec3, causa: String, roba: Option<u32> }
    Chat { t: String }
    Aviso { t: String }
    Cofre { c: [i32; 3], t: String }
    Entra { dim: u32, version: u32 }
    Jefe { e: u8 }
    Amanece { }
    Explota { p: Vec3, fuerza: f32 }
    Objetos { v: Vec<DObjeto> }
    Toma { id: u32, b: u16, n: u16 }
    Dificultad { n: u8 }
    Pelotas { v: Vec<(u32, Vec3, Vec3)> }
    Dato { p: [i32; 3], n: i32, m: i32, t: String, e: String }
    Maqueta { p: [i32; 3], t: String }
    Corriente { v: Vec<([i32; 3], Vec<i32>)> }
    Suceso { k: u8, p: [i32; 3], a: i32, b: i32, t: String }
    Orden { t: String }
});
/// Columna comprimida: bloques, tinte y bioma, cada uno por repeticiones.
pub fn empacar(b: &[u16], tinte: &[u16; 256], bioma: &[u8; 256]) -> Vec<u8> {
    let mut v = vec![];
    let mut tira = |s: &[u16]| { for g in s.chunk_by(|a, b| a == b) { for t in g.chunks(127) { // un byte para la cantidad; si es un bloque simple, un byte más, si no dos
        if t[0] < 256 { v.push(t.len() as u8); v.push(t[0] as u8); } else { v.push(t.len() as u8 | 128); v.extend(t[0].to_le_bytes()); } } } };
    tira(tinte); tira(&bioma.map(|b| b as u16)); tira(b);
    v
}
pub fn desempacar(d: &[u8], alto: usize) -> Option<(Vec<u16>, [u16; 256], [u8; 256])> {
    let mut v: Vec<u16> = Vec::with_capacity(512 + 256 * 96);
    let mut l = Lee::de(d);
    while !l.vacio() { let k = l.n(1)?[0]; let q = if k & 128 > 0 { u16::saca(&mut l)? } else { l.n(1)?[0] as u16 }; let n = (k & 127) as usize; if n == 0 || v.len() + n > 512 + 256 * alto { return None; } v.resize(v.len() + n, q); }
    if v.len() < 768 || v.len() % 256 != 0 { return None; }
    let tinte = v[..256].try_into().ok()?;
    let mut bio = [0u8; 256];
    for (a, b) in bio.iter_mut().zip(&v[256..512]) { *a = u8::try_from(*b).ok()?; }
    v.drain(..512);
    v.iter().all(|b| crate::muebles::existe(*b)).then_some((v, tinte, bio))
}
/// Nombre de jugador válido: de 2 a 16 letras, números, guiones o guion bajo.
pub fn nombre_valido(s: &str) -> bool { (2..=16).contains(&s.chars().count()) && s.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') }
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn ida_y_vuelta() {
        let m = Pide::Pon { v: vec![([1, -2, 3], 77), ([9, 8, 7], 2049)] };
        let b = m.bytes();
        assert_eq!(u32::from_le_bytes(b[..4].try_into().unwrap()) as usize, b.len() - 4);
        assert_eq!(format!("{:?}", Pide::leer(&b[4..]).unwrap()), format!("{m:?}"));
        let m = Dice::Seres { v: vec![DSer { id: 4, vecino: Some((2, (true, (9, 88)))), ..Default::default() }], tiros: vec![(v3(1.0, 2.0, 3.0), 1)] };
        assert_eq!(format!("{:?}", Dice::leer(&m.bytes()[4..]).unwrap()), format!("{m:?}"));
        let c: Vec<u16> = (0..256 * 40).map(|i| if i < 5000 { 3 } else { (i as u16 % 7) | 2048 }).collect();
        let (t, b) = ([700u16; 256], [5u8; 256]);
        assert!(desempacar(&empacar(&c, &t, &b), 192).unwrap() == (c, t, b));
    }
    #[test]
    fn la_basura_no_bota_nada() {
        let mut z = Azar::nuevo(9);
        for _ in 0..60000 { let v: Vec<u8> = (0..z.entero(0, 60)).map(|k| if k == 0 { z.entero(0, 21) as u8 } else if z.suerte(0.5) { z.entero(0, 4) as u8 } else { z.u64() as u8 }).collect(); let _ = Pide::leer(&v); let _ = Dice::leer(&v); let _ = desempacar(&v, 192); }
        assert!(Pide::leer(&{ let mut b = Pide::Lanza { p: Vec3::CERO, v: Vec3::CERO }.bytes()[4..].to_vec(); b[1..5].copy_from_slice(&f32::NAN.to_le_bytes()); b }).is_none());
        assert!(recibir(&mut &[255u8, 255, 255, 255, 1][..], 99).is_err());
        assert!(nombre_valido("Mateo_12") && nombre_valido("Ñandú") && !nombre_valido("a") && !nombre_valido("../x") && !nombre_valido("con espacio"));
    }
}
