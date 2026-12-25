//! Partidas en disco: solo se guardan las columnas que el jugador modificó.
use crate::bloques::*;
use crate::genera::ALTO;
use std::path::{Path, PathBuf};

pub fn raiz() -> PathBuf { puelche::plataforma::carpeta_datos("Nalcaria") }
pub fn partidas() -> PathBuf { raiz().join("partidas") }

/// Archivo simple de `clave=valor`, legible y editable a mano.
#[derive(Default, Clone, Debug)]
pub struct Ficha(Vec<(String, String)>);
impl Ficha {
    pub fn leer(p: &Path) -> Ficha { Self::de_texto(&std::fs::read_to_string(p).unwrap_or_default()) }
    pub fn a_texto(&self) -> String { self.0.iter().map(|(a, b)| format!("{a}={b}\n")).collect() }
    pub fn de_texto(t: &str) -> Ficha { Ficha(t.lines().filter_map(|l| l.split_once('=')).map(|(a, b)| (a.trim().into(), b.trim().into())).collect()) }
    pub fn texto(&self, k: &str) -> Option<&str> { self.0.iter().find(|x| x.0 == k).map(|x| x.1.as_str()) }
    pub fn num<T: std::str::FromStr>(&self, k: &str, defecto: T) -> T { self.texto(k).and_then(|v| v.parse().ok()).unwrap_or(defecto) }
    pub fn poner(&mut self, k: &str, v: impl ToString) { let v = v.to_string().replace(['\n', '\r'], " "); if let Some(x) = self.0.iter_mut().find(|x| x.0 == k) { x.1 = v; } else { self.0.push((k.into(), v)); } }
    /// Escribe a un archivo temporal y lo renombra: un corte de luz no deja la partida a medias.
    pub fn guardar(&self, p: &Path) -> std::io::Result<()> { let s: String = self.0.iter().map(|(a, b)| format!("{a}={b}\n")).collect(); escribir_seguro(p, s.as_bytes()) }
}
pub fn escribir_seguro(p: &Path, d: &[u8]) -> std::io::Result<()> {
    if let Some(c) = p.parent() { std::fs::create_dir_all(c)?; }
    let t = p.with_extension("tmp");
    std::fs::write(&t, d)?;
    std::fs::rename(&t, p)
}
fn archivo(dir: &Path, c: (i32, i32)) -> PathBuf { dir.join("columnas").join(format!("{}_{}.col", c.0, c.1)) }
/// Comprime repeticiones: (cantidad u16, bloque u16). Lo que falta hacia arriba es aire.
pub fn guardar_columna(dir: &Path, c: (i32, i32), b: &[Bloque]) -> std::io::Result<()> {
    let mut s = b"NAL2".to_vec();
    for g in b.chunk_by(|a, b| a == b) { for t in g.chunks(65535) { s.extend((t.len() as u16).to_le_bytes()); s.extend(t[0].to_le_bytes()); } }
    escribir_seguro(&archivo(dir, c), &s)
}
pub fn leer_columna(dir: &Path, c: (i32, i32)) -> Option<Vec<Bloque>> {
    let d = std::fs::read(archivo(dir, c)).ok()?;
    let mut b: Vec<Bloque> = Vec::with_capacity(256 * ALTO);
    // NAL1 es el formato de las versiones 0.1 y 0.2, con bloques de 8 bits
    let (nuevo, d) = match d.strip_prefix(b"NAL2") { Some(d) => (true, d), None => (false, d.strip_prefix(b"NAL1")?) };
    for t in d.chunks_exact(if nuevo { 4 } else { 3 }) {
        let q = if nuevo { u16::from_le_bytes([t[2], t[3]]) } else { t[2] as u16 };
        if !crate::muebles::existe(q) { return None; }
        let q = if tipo(q) == FUEGO { AIRE } else { q }; // al volver a cargar, los incendios ya se apagaron
        b.resize((b.len() + u16::from_le_bytes([t[0], t[1]]) as usize).min(256 * ALTO + 1), q);
    }
    // en las cuevas de la 0.1 había roca ardiente donde ahora hay lava
    if !nuevo { for q in b.iter_mut().take(256 * 10) { if *q == ARDIENTE { *q = LAVA; } } }
    let bien = if nuevo { !b.is_empty() && b.len() % 256 == 0 && b.len() <= 256 * ALTO } else { b.len() == 256 * 192 };
    bien.then_some(b) // un archivo dañado se ignora y la columna se genera de nuevo
}
/// Partidas existentes, la más reciente primero.
pub fn listar() -> Vec<(PathBuf, Ficha)> {
    let mut v: Vec<_> = std::fs::read_dir(partidas()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("mundo.txt").is_file())
        .map(|p| { let t = p.join("mundo.txt").metadata().and_then(|m| m.modified()).ok(); (t, p) }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|(_, p)| { let f = Ficha::leer(&p.join("mundo.txt")); (p, f) }).collect()
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn ida_y_vuelta_y_archivo_roto() {
        let d = std::env::temp_dir().join(format!("nalcaria-{}", std::process::id()));
        let b: Vec<Bloque> = (0..256 * ALTO).map(|i| if i < 40000 { ROCA } else { (i % 5) as u16 | ((i % 3) as u16) << 11 }).collect();
        guardar_columna(&d, (-3, 7), &b).unwrap();
        assert!(leer_columna(&d, (-3, 7)).unwrap() == b);
        let mut viejo = b"NAL1".to_vec(); viejo.extend([0x00, 0x80, 3, 0x00, 0x40, 85]); // 32768 rocas y 16384 cercos
        std::fs::write(archivo(&d, (2, 2)), viejo).unwrap();
        let v = leer_columna(&d, (2, 2)).unwrap(); assert!(v[0] == ROCA && *v.last().unwrap() == CERCO && CERCO == 85);
        std::fs::write(archivo(&d, (1, 1)), b"NAL1\x05\x00\x01").unwrap();
        assert!(leer_columna(&d, (1, 1)).is_none() && leer_columna(&d, (9, 9)).is_none());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
