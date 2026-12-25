//! Paquetes de texturas: una carpeta o un `.zip` con imágenes PNG que reemplazan las del juego. Lo que falte queda como siempre.
//!
//! `bloques/`, `objetos/` y `menu/` traen un dibujo por archivo; `seres/<especie>.png` es la lista de colores de su cuerpo,
//! un píxel por color, y `seres/piel_<tipo>.png` su pelaje (gris medio no cambia nada).
use crate::{fauna, guardado, texturas::{self, T}};
use puelche::{archivos::{Paquete, Imagen}, png, prelude::*};
use std::{collections::HashMap, path::PathBuf};

pub const PIELES: [&str; 7] = ["pelo", "plumas", "lana", "tela", "piel", "manchas", "escamas"];
/// Lo que un paquete cambia en animales y personas.
#[derive(Default)]
pub struct Pinta { pub colores: HashMap<(u8, u32), u32>, /// Capa que reemplaza cada pelaje.
    pub piel: [Option<u32>; 7] }
pub static PINTA: std::sync::RwLock<Option<Pinta>> = std::sync::RwLock::new(None);

/// Dónde se dejan los paquetes; en Android, además, la carpeta que se ve desde el computador.
pub fn carpetas() -> Vec<PathBuf> { let mut v = vec![guardado::raiz().join("texturas")]; if let Some(d) = puelche::plataforma::carpeta_compartida() { v.push(d.join("texturas")); } v }
pub fn listar() -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = carpetas().iter().filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|d| d.flatten()).map(|e| e.path())
        .filter(|p| p.is_dir() || p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip"))).map(|p| (p.file_name().unwrap_or_default().to_string_lossy().trim_end_matches(".zip").to_string(), p)).collect();
    v.sort_by_key(|q| q.0.to_lowercase()); v
}
pub fn abrir(nombre: &str) -> Option<Result<Paquete, String>> { if nombre.is_empty() { return None; } listar().into_iter().find(|p| p.0 == nombre).map(|p| Paquete::abrir(p.1)) }
/// Carpeta y nombre de archivo de cada textura.
pub fn archivo(t: T) -> String {
    let n = format!("{t:?}"); if let Some(m) = n.strip_prefix("Ui") { return format!("menu/{}.png", m.to_lowercase()); }
    format!("{}/{}.png", if texturas::es_icono(t) { "objetos" } else { "bloques" }, n.to_lowercase())
}
pub fn imagen(p: &Paquete, n: &str) -> Option<(usize, Vec<Color>)> { let i = Imagen::leer(p.buscar(n)?).ok()?; (i.ancho == i.alto && i.ancho.is_power_of_two() && (8..=128).contains(&i.ancho)).then_some((i.ancho, i.puntos)) }
/// Cambia de tamaño sin mezclar píxeles.
pub fn escalar(n: usize, v: &[Color], a: usize) -> Vec<Color> { if n == a { return v.to_vec(); } (0..a * a).map(|i| v[(i / a * n / a) * n + i % a * n / a]).collect() }
/// Muestra del pelaje `i`, alrededor del gris medio, para que haya de dónde partir.
fn muestra(i: usize) -> Vec<Color> {
    let mut z = Azar::nuevo(900 + i as u64); let col: Vec<f32> = (0..32).map(|_| z.entre(-1.0, 1.0)).collect();
    (0..1024).map(|k| { let (x, y) = (k % 32, k / 32); let a = z.entre(-1.0, 1.0);
        let e = match i { 0 => a * 0.05 + col[x] * 0.12, 1 => a * 0.05 - (y % 3 == 0) as i32 as f32 * 0.16, 2 => a * 0.04 - ((x + y / 3 % 2 * 2) % 4 == 0 || y % 3 == 0) as i32 as f32 * 0.14, 3 => a * 0.05 + ((x + y) % 2) as f32 * 0.05, 4 => a * 0.04, 5 => a * 0.06 + if ((x as f32 * 0.4).sin() + (y as f32 * 0.5).cos()) > 0.7 { -0.3 } else { 0.0 }, _ => a * 0.05 - ((x + y / 3 % 2) % 3 == 0) as i32 as f32 * 0.18 };
        let v = ((0.5 + e * 0.5) * 255.0) as u8; Color::rgba(v, v, v, 255) }).collect()
}
/// Todo lo que se puede cambiar, tal como viene en el juego.
pub fn de_fabrica() -> Paquete {
    let mut p = Paquete::default();
    for t in texturas::TODAS { p.archivos.insert(archivo(*t), png::codificar_rgba(texturas::LADO, texturas::LADO, &texturas::dibujo(*t))); }
    for (e, c) in fauna::paleta() { let mut v: Vec<Color> = c.iter().map(|k| Color::hex(*k)).collect(); let w = v.len().min(16); let h = v.len().div_ceil(w); v.resize(w * h, Color::rgba(0, 0, 0, 0)); p.archivos.insert(format!("seres/{}.png", fauna::clave(e)), png::codificar_rgba(w, h, &v)); }
    for (i, n) in PIELES.iter().enumerate() { p.archivos.insert(format!("seres/piel_{n}.png"), png::codificar_rgba(32, 32, &muestra(i))); }
    p.archivos.insert("leeme.txt".into(), LEEME.as_bytes().to_vec()); p
}
const LEEME: &str = "PAQUETE DE TEXTURAS DE NALCARIA\r\n\r\nPinta encima de los PNG que quieras y borra los que no vayas a cambiar: lo que falta queda como en el juego.\r\n\r\nletra.ttf (no viene): si pones una, la usa todo el juego.\r\n\r\nbloques, objetos, menu: un dibujo por archivo. Sirven de 16x16, 32x32, 64x64 o 128x128.\r\nseres/<animal o persona>.png: los colores de su cuerpo, un pixel por color. Cambia el color del pixel y cambia esa parte.\r\nseres/piel_*.png: pelo, plumas, lana, tela, piel, manchas y escamas. El gris medio (128) no cambia nada; mas claro aclara y mas oscuro oscurece.\r\n\r\nDeja la carpeta (o un .zip con ella) en la carpeta texturas y eligela en Opciones > Texturas.\r\n";
/// Escribe el paquete de fábrica en la primera carpeta visible. Devuelve dónde quedó.
pub fn exportar() -> Result<PathBuf, String> {
    let d = carpetas().pop().unwrap().join("Mi paquete"); let mut d2 = d.clone(); let mut n = 2; while d2.exists() { d2 = d.with_file_name(format!("Mi paquete {n}")); n += 1; }
    for (n, b) in de_fabrica().archivos { let q = d2.join(n); std::fs::create_dir_all(q.parent().unwrap()).map_err(|e| e.to_string())?; std::fs::write(q, b).map_err(|e| e.to_string())?; }
    Ok(d2)
}
/// Lee lo de animales y personas, y agrega a `capas` los pelajes que cambien.
pub fn pintar(p: Option<&Paquete>, capas: &mut Vec<(usize, Vec<Color>)>) {
    let mut q = Pinta::default(); let mut hay = false;
    if let Some(p) = p {
        for (e, c) in fauna::paleta() { let Some(i) = p.buscar(&format!("seres/{}.png", fauna::clave(e))).and_then(|d| Imagen::leer(d).ok()) else { continue }; for (k, n) in c.iter().zip(&i.puntos) { let [r, g, b, a] = n.canales(); let n = (r as u32) << 16 | (g as u32) << 8 | b as u32; if a > 60 && n != *k { q.colores.insert((e as u8, *k), n); hay = true; } } }
        for (i, n) in PIELES.iter().enumerate() { if let Some((l, v)) = imagen(p, &format!("seres/piel_{n}.png")) { if l == 32 && v == muestra(i) { continue; } q.piel[i] = Some(capas.len() as u32); hay = true; capas.push((l, v)); } }
    }
    *PINTA.write().unwrap() = hay.then_some(q);
}
/// Baja un paquete desde un enlace: la forma cómoda en el celular.
pub fn bajar(url: String) -> puelche::red::Espera<String> {
    puelche::red::Espera::nueva(move || {
        if !url.starts_with("https://") { return Err("El enlace tiene que empezar con https://".into()); }
        let n: String = url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("").trim_end_matches(".zip").chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(40).collect(); let n = if n.is_empty() { "paquete".to_string() } else { n };
        let d = carpetas()[0].clone(); std::fs::create_dir_all(&d).map_err(|e| e.to_string())?; let t = d.join("bajando.tmp");
        puelche::red::bajar(&url, &t)?; let r = Paquete::abrir(&t); if let Err(e) = r { let _ = std::fs::remove_file(&t); return Err(e); }
        std::fs::rename(&t, d.join(format!("{n}.zip"))).map_err(|e| e.to_string())?; Ok(n)
    })
}
#[cfg(test)]
mod pruebas {
    use super::*;
    /// Exportar y volver a cargar no cambia ni un píxel, y cambiar un archivo solo cambia eso.
    #[test]
    fn el_paquete_de_fabrica_deja_todo_igual() {
        let p = Paquete::de_zip(&de_fabrica().a_zip()).unwrap(); let _c = texturas::capas(None).0;
        let (a, _) = texturas::capas(Some(&p)); assert!(a.len() == _c.len() && a.iter().zip(&_c).all(|(a, b)| a == b));
        assert!(PINTA.read().unwrap().is_none());
        let n = texturas::TODAS.len(); assert_eq!(texturas::TODAS.iter().map(|t| archivo(*t)).collect::<std::collections::HashSet<_>>().len(), n);
        let mut q = Paquete::default(); q.archivos.insert("otra/bloques/roca.png".into(), png::codificar_rgba(64, 64, &vec![Color::hex(0xff00ff); 4096]));
        let k = fauna::paleta().into_iter().find(|p| p.0 == fauna::Especie::Vaca).unwrap().1; let v: Vec<Color> = k.iter().map(|_| Color::hex(0x00ff00)).collect(); q.archivos.insert("seres/vaca.png".into(), png::codificar_rgba(v.len(), 1, &v));
        let (b, l) = texturas::capas(Some(&q)); assert_eq!(l, 64); assert!(b[T::Roca as usize].iter().all(|c| *c == Color::hex(0xff00ff)) && b[T::Adobe as usize] == escalar(32, &a[T::Adobe as usize], 64));
        assert_eq!(PINTA.read().unwrap().as_ref().unwrap().colores.get(&(fauna::Especie::Vaca as u8, k[0])), Some(&0x00ff00)); *PINTA.write().unwrap() = None;
    }
}
