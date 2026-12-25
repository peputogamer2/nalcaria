//! Lo que se dicen el servidor y los jugadores. Cada mensaje viaja con su largo adelante.
//! Todo lo que llega de afuera se lee con límites: un mensaje mal hecho devuelve `None`, nunca un error fatal.
use puelche::prelude::*;
use std::io::{Read, Write};

/// Sube cuando cambia algo de este archivo o los bloques: las versiones distintas no se mezclan.
pub const PROTOCOLO: u32 = 1;
pub const PUERTO: u16 = 25700;
const TOPE: usize = 1 << 20;

pub struct Lee<'a>(&'a [u8]);
impl<'a> Lee<'a> { fn n(&mut self, n: usize) -> Option<&'a [u8]> { if n > self.0.len() { return None; } let (a, b) = self.0.split_at(n); self.0 = b; Some(a) } }
pub trait Dato: Sized { fn pon(&self, v: &mut Vec<u8>); fn saca(l: &mut Lee) -> Option<Self>; }
macro_rules! nums { ($($t:ty)+) => { $(impl Dato for $t { fn pon(&self, v: &mut Vec<u8>) { v.extend(self.to_le_bytes()); } fn saca(l: &mut Lee) -> Option<$t> { Some(<$t>::from_le_bytes(l.n(std::mem::size_of::<$t>())?.try_into().ok()?)) } })+ } }
nums!(u8 u16 u32 u64 i32);
// un NaN o un infinito que venga de afuera rompería la física: se rechaza el mensaje entero
impl Dato for f32 { fn pon(&self, v: &mut Vec<u8>) { v.extend(self.to_le_bytes()); } fn saca(l: &mut Lee) -> Option<f32> { Some(f32::from_le_bytes(l.n(4)?.try_into().ok()?)).filter(|f| f.is_finite()) } }
impl Dato for bool { fn pon(&self, v: &mut Vec<u8>) { v.push(*self as u8); } fn saca(l: &mut Lee) -> Option<bool> { Some(l.n(1)?[0] != 0) } }
impl Dato for String { fn pon(&self, v: &mut Vec<u8>) { (self.len() as u32).pon(v); v.extend(self.as_bytes()); } fn saca(l: &mut Lee) -> Option<String> { let n = u32::saca(l)? as usize; Some(std::str::from_utf8(l.n(n)?).ok()?.to_string()) } }
impl Dato for Vec3 { fn pon(&self, v: &mut Vec<u8>) { self.x.pon(v); self.y.pon(v); self.z.pon(v); } fn saca(l: &mut Lee) -> Option<Vec3> { Some(v3(f32::saca(l)?, f32::saca(l)?, f32::saca(l)?)) } }
impl Dato for [i32; 3] { fn pon(&self, v: &mut Vec<u8>) { for k in self { k.pon(v); } } fn saca(l: &mut Lee) -> Option<[i32; 3]> { Some([i32::saca(l)?, i32::saca(l)?, i32::saca(l)?]) } }
impl<T: Dato> Dato for Option<T> { fn pon(&self, v: &mut Vec<u8>) { self.is_some().pon(v); if let Some(t) = self { t.pon(v); } } fn saca(l: &mut Lee) -> Option<Option<T>> { Some(if bool::saca(l)? { Some(T::saca(l)?) } else { None }) } }
// ningún elemento ocupa menos de un byte, así que el largo no puede pasar de lo que queda por leer
impl<T: Dato> Dato for Vec<T> { fn pon(&self, v: &mut Vec<u8>) { (self.len() as u32).pon(v); for t in self { t.pon(v); } } fn saca(l: &mut Lee) -> Option<Vec<T>> { let n = u32::saca(l)? as usize; if n > l.0.len() { return None; } let mut v = Vec::with_capacity(n.min(4096)); for _ in 0..n { v.push(T::saca(l)?); } Some(v) } }
impl<A: Dato, B: Dato> Dato for (A, B) { fn pon(&self, v: &mut Vec<u8>) { self.0.pon(v); self.1.pon(v); } fn saca(l: &mut Lee) -> Option<(A, B)> { Some((A::saca(l)?, B::saca(l)?)) } }
macro_rules! ficha { ($(#[$d:meta])* $n:ident { $($c:ident: $t:ty),* }) => { $(#[$d])* #[derive(Clone, Debug, Default)] pub struct $n { $(pub $c: $t),* } impl Dato for $n { fn pon(&self, v: &mut Vec<u8>) { $(self.$c.pon(v);)* } fn saca(l: &mut Lee) -> Option<$n> { Some($n { $($c: <$t>::saca(l)?),* }) } } } }
ficha!(/// Un animal, vecino o enemigo. `vecino` es pueblo, mujer, oficio y sorteo.
    DSer { id: u32, e: u8, s: u64, vecino: Option<(u8, (bool, (u8, u64)))>, p: Vec3, v: Vec3, giro: f32, marcas: u8, vida: f32 });
ficha!(/// Un jugador visto por los demás.
    DOtro { id: u32, p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32 });
macro_rules! mensajes { ($n:ident { $($m:ident { $($c:ident: $t:ty),* })+ }) => {
    #[derive(Clone, Debug)] pub enum $n { $($m { $($c: $t),* }),+ }
    impl $n {
        /// Bytes listos para mandar, con el largo adelante.
        pub fn bytes(&self) -> Vec<u8> { let mut v = vec![0; 4]; let mut _k = 0u8; $(if let $n::$m { $($c),* } = self { v.push(_k); $($c.pon(&mut v);)* } _k += 1;)+ let n = (v.len() - 4) as u32; v[..4].copy_from_slice(&n.to_le_bytes()); v }
        pub fn leer(b: &[u8]) -> Option<$n> { let mut l = Lee(b); let t = u8::saca(&mut l)?; let mut _k = 0u8; $(if t == _k { return Some($n::$m { $($c: <$t>::saca(&mut l)?),* }); } _k += 1;)+ None }
    }
} }
mensajes!(Pide {
    Hola { protocolo: u32, nombre: String, llave: u64, clave: String }
    Columnas { v: Vec<(i32, i32)> }
    Yo { p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32 }
    Pon { v: Vec<([i32; 3], u16)> }
    Pega { id: u32, dir: Vec3, dano: f32, empuje: f32 }
    PegaA { id: u32, dir: Vec3, dano: f32, empuje: f32 }
    Trata { id: u32, mano: u16 }
    Lanza { p: Vec3, v: Vec3 }
    Roba { id: u32, b: u16, n: u16 }
    Chat { t: String }
    Ficha { t: String }
    Cofre { c: [i32; 3], t: String }
    Viaja { dim: u32 }
    Chao { }
});
mensajes!(Dice {
    Bienvenido { id: u32, semilla: u64, version: u32, modo: String, radio: u8, nombre: String, ficha: String, hora: f32, reloj: f32, pvp: bool }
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
});
/// Lee un mensaje completo. Corta la conexión si el largo no tiene sentido.
pub fn recibir(r: &mut impl Read, tope: usize) -> std::io::Result<Vec<u8>> {
    let mut n = [0; 4];
    r.read_exact(&mut n)?;
    let n = u32::from_le_bytes(n) as usize;
    if n == 0 || n > tope.min(TOPE) { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "mensaje de largo inválido")); }
    let mut v = vec![0; n];
    r.read_exact(&mut v)?;
    Ok(v)
}
pub fn mandar(w: &mut impl Write, b: &[u8]) -> std::io::Result<()> { w.write_all(b) }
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
    let mut l = Lee(d);
    while !l.0.is_empty() { let k = l.n(1)?[0]; let q = if k & 128 > 0 { u16::saca(&mut l)? } else { l.n(1)?[0] as u16 }; let n = (k & 127) as usize; if n == 0 || v.len() + n > 512 + 256 * alto { return None; } v.resize(v.len() + n, q); }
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
        for _ in 0..60000 { let v: Vec<u8> = (0..z.entero(0, 60)).map(|k| if k == 0 { z.entero(0, 18) as u8 } else if z.suerte(0.5) { z.entero(0, 4) as u8 } else { z.u64() as u8 }).collect(); let _ = Pide::leer(&v); let _ = Dice::leer(&v); let _ = desempacar(&v, 192); }
        assert!(Pide::leer(&{ let mut b = Pide::Lanza { p: Vec3::CERO, v: Vec3::CERO }.bytes()[4..].to_vec(); b[1..5].copy_from_slice(&f32::NAN.to_le_bytes()); b }).is_none());
        assert!(recibir(&mut &[255u8, 255, 255, 255, 1][..], 99).is_err());
        assert!(nombre_valido("Mateo_12") && nombre_valido("Ñandú") && !nombre_valido("a") && !nombre_valido("../x") && !nombre_valido("con espacio"));
    }
}
