//! El fuego: prende lo que se quema a su alrededor, se come lo que toca y se apaga solo, con agua o con lluvia. Los números son los de Minecraft.
use crate::{bloques::*, fluidos::{es_agua, tronco}, mundo::Mundo, muebles::{self, F}};
use puelche::prelude::*;

pub fn es_fuego(b: Bloque) -> bool { tipo(b) == FUEGO }
/// Qué tan fácil se contagia un bloque y qué tan rápido se consume; (0, 0) es que no se quema.
pub fn inflama(b: Bloque) -> (i32, i32) {
    if matches!(tipo(b), AIRE | FUEGO | HUIRO) || es_agua(b) { return (0, 0); }
    if crate::tronadura::fuerza(b) > 0.0 { return (15, 100); } if tronco(tipo(b)) { return (5, 5); }
    let d = def(b);
    match (d.forma, d.mat) {
        // puertas, camas y baúles no: nadie quiere perder su casa ni sus cosas
        (Figura::Mueble, Material::Madera | Material::Hojas) => if matches!(muebles::familia(b), Some((F::Puerta | F::Porton | F::Trampilla | F::Cama | F::Baul, _)) | None) { (0, 0) } else { (5, 20) },
        (Figura::Hoja, _) => (30, 60), (Figura::Planta | Figura::Placa, Material::Hojas) => (60, 100),
        (Figura::Cubo, Material::Hojas) if !matches!(tipo(b), PASTO | MUSGO) => (30, 60), (Figura::Cubo, Material::Madera) => (5, 20), _ => (0, 0),
    }
}
const LADOS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]];
impl Mundo {
    fn junto(&self, p: [i32; 3], d: [i32; 3]) -> Bloque { self.leer(p[0] + d[0], p[1] + d[1], p[2] + d[2]) }
    /// Si ahí puede haber fuego: un hueco con piso firme o pegado a algo que se queme.
    pub fn puede_arder(&self, p: [i32; 3]) -> bool {
        let b = self.leer(p[0], p[1], p[2]); (b == AIRE || (reemplazable(b) && !liquido(b) && !es_fuego(b) && inflama(b).0 > 0)) && (muebles::sostiene(self.junto(p, [0, -1, 0])) || LADOS.iter().any(|d| inflama(self.junto(p, *d)).0 > 0))
    }
    /// Un turno de cada fuego de la lista. Todos los cambios salen en un solo lote.
    pub(crate) fn avivar(&mut self, v: &[[i32; 3]]) {
        let mut w: Vec<([i32; 3], Bloque)> = vec![]; let mut siguen = vec![]; let t = self.tiempo;
        let moja = |m: &Mundo, p: [i32; 3]| m.lluvia && m.superficie(p[0], p[2]) <= p[1] + 1;
        for p in v {
            let p = *p; let b = self.leer(p[0], p[1], p[2]); if !es_fuego(b) { continue; }
            let mut z = Azar::nuevo(hash2(t.to_bits() as u64 ^ (p[1] as u64) << 40, p[0], p[2]));
            let edad = (estado(b) & 15) as i32; let abajo = self.junto(p, [0, -1, 0]);
            let alimento = LADOS.iter().any(|d| inflama(self.junto(p, *d)).0 > 0);
            if LADOS.iter().any(|d| es_agua(self.junto(p, *d))) || (moja(self, p) && z.suerte(0.6)) || !(muebles::sostiene(abajo) || alimento) || (!alimento && edad > 3) || (edad >= 15 && inflama(abajo).0 == 0 && z.suerte(0.25)) { w.push((p, AIRE)); continue; }
            let edad = (edad + z.entero(0, 3) / 2).min(15); if edad != (estado(b) & 15) as i32 { w.push((p, con_estado(FUEGO, edad as u16))); } siguen.push((p, t + z.entre(1.5, 2.0)));
            let prende = |z: &mut Azar, w: &mut Vec<_>, q: [i32; 3], e: i32| w.push((q, con_estado(FUEGO, (e + z.entero(0, 5) / 4).min(15) as u16)));
            if !self.propaga { continue; }
            for (i, d) in LADOS.iter().enumerate() {
                let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]]; let o = self.junto(p, *d); let (_, k) = inflama(o); if k == 0 || z.entero(0, if i < 4 { 300 } else { 250 }) >= k || self.cofres.contains_key(&q) { continue; }
                if crate::tronadura::fuerza(o) > 0.0 { self.encender(q, 4.0); continue; }
                if let Some(s) = (def(o).forma == Figura::Mueble).then(|| muebles::pareja(o)).flatten() { w.push(([q[0] + s[0], q[1] + s[1], q[2] + s[2]], AIRE)); }
                if z.entero(0, edad + 10) < 5 && !moja(self, q) { prende(&mut z, &mut w, q, edad); } else { w.push((q, AIRE)); }
            }
            for dy in -1..=4 { for dz in -1..=1 { for dx in -1..=1 {
                let q = [p[0] + dx, p[1] + dy, p[2] + dz]; if (dx, dy, dz) == (0, 0, 0) || self.leer(q[0], q[1], q[2]) != AIRE { continue; }
                let e = LADOS.iter().map(|d| inflama(self.junto(q, *d)).0).max().unwrap_or(0); if e == 0 { continue; }
                let k = (e + 40 + 14) / (edad + 30); if k > 0 && z.entero(0, 100 + (dy - 1).max(0) * 100) <= k && !moja(self, q) { prende(&mut z, &mut w, q, edad); }
            } } }
        }
        if !w.is_empty() { self.poner(&w); }
        for (p, t) in siguen { self.citas.fijar(p, t); }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mundo::pruebas::listo;
    fn correr(m: &mut Mundo, seg: f32) { for _ in 0..(seg * 20.0) as i32 { m.tiempo += 0.05; m.fluir(0.06); } }
    fn cuenta(m: &Mundo, c: [i32; 3], f: impl Fn(Bloque) -> bool) -> usize { (0..6).flat_map(|y| (-9..=9).flat_map(move |z| (-9..=9).map(move |x| (x, y, z)))).filter(|(x, y, z)| f(m.leer(c[0] + x, c[1] + y, c[2] + z))).count() }
    #[test]
    fn se_apaga_solo_en_la_piedra_y_con_agua() {
        let (mut m, c) = listo(); assert!(m.puede_arder(c)); m.poner(&[(c, FUEGO)]); correr(&mut m, 3.0); assert!(cuenta(&m, c, es_fuego) == 1); correr(&mut m, 40.0); assert!(cuenta(&m, c, es_fuego) == 0);
        m.poner(&[(c, FUEGO), ([c[0] + 2, c[1], c[2]], AGUA)]); correr(&mut m, 4.0); assert!(cuenta(&m, c, es_fuego) == 0);
        m.lluvia = true; m.poner(&[([c[0] + 2, c[1], c[2]], AIRE)]); correr(&mut m, 12.0); m.poner(&[(c, FUEGO)]); correr(&mut m, 14.0); assert!(cuenta(&m, c, es_fuego) == 0);
    }
    #[test]
    fn se_come_la_madera_y_respeta_la_opcion() {
        for propaga in [false, true] {
            let (mut m, c) = listo(); m.propaga = propaga; let mut v: Vec<_> = (0..4).flat_map(|y| (0..5).flat_map(move |z| (0..5).map(move |x| ([c[0] + x, c[1] + y, c[2] + z], TABLAS_ULMO)))).collect(); v.push(([c[0] - 1, c[1], c[2] + 2], FUEGO)); m.poner(&v);
            correr(&mut m, 260.0); let n = cuenta(&m, c, |b| b == TABLAS_ULMO); println!("propaga {propaga}: quedan {n} de 100, {} fuegos", cuenta(&m, c, es_fuego)); assert!(if propaga { n < 70 } else { n == 100 });
        }
    }
}
