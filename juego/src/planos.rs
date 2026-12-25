//! Planos: construcciones guardadas para volver a hacerlas donde sea, en este mundo o en otro.
use crate::{bloques::*, cobre::{dato_de, es_circuito, Cobre, Dato}, escala::{girar_bloque, Maqueta}, guardado, inventario::Bolsa, mundo::Mundo, muebles::{self, F}, utiles::vale};
use puelche::circuito::Pos;
use std::collections::{BTreeMap, HashMap};

pub const MAXIMO: i32 = 32;
#[derive(Clone, Default)]
pub struct Plano { pub nombre: String, pub t: [i32; 3], pub v: Vec<Bloque>, pub datos: HashMap<Pos, Dato>, pub maquetas: HashMap<Pos, Maqueta> }
pub fn carpeta() -> std::path::PathBuf { guardado::raiz().join("planos") }
pub fn listar() -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(carpeta()).into_iter().flatten().flatten().filter_map(|e| { let p = e.path(); (p.extension()? == "txt").then(|| p.file_stem().map(|s| s.to_string_lossy().to_string()))? }).collect(); v.sort_by_key(|n| n.to_lowercase()); v }
pub fn borrar(n: &str) { let _ = std::fs::remove_file(carpeta().join(format!("{n}.txt"))); }
fn limpio(n: &str) -> String { n.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).take(32).collect::<String>().trim().to_string() }
impl Plano {
    /// Copia lo que hay entre dos esquinas. El aire, el agua y la lava no se guardan.
    pub fn tomar(m: &Mundo, a: Pos, b: Pos) -> Result<Plano, String> {
        let (lo, hi): (Pos, Pos) = (std::array::from_fn(|i| a[i].min(b[i])), std::array::from_fn(|i| a[i].max(b[i]))); let t: [i32; 3] = std::array::from_fn(|i| hi[i] - lo[i] + 1);
        if t.iter().any(|k| *k > MAXIMO) { return Err(format!("Es muy grande: el máximo es {MAXIMO} por lado y marcaste {}×{}×{}", t[0], t[1], t[2])); }
        let mut p = Plano { t, ..Default::default() };
        for y in 0..t[1] { for z in 0..t[2] { for x in 0..t[0] { let q = [lo[0] + x, lo[1] + y, lo[2] + z]; let b = m.leer(q[0], q[1], q[2]); p.v.push(if liquido(b) || matches!(tipo(b), FUEGO | CIMIENTO) || def(b).dureza < 0.0 { AIRE } else { b }); if let Some(d) = m.cobre.datos.get(&q) { p.datos.insert([x, y, z], d.clone()); } if let Some(k) = m.cobre.maquetas.get(&q) { p.maquetas.insert([x, y, z], k.clone()); } } } }
        if p.v.iter().all(|b| *b == AIRE) { return Err("Ahí no hay nada que copiar".into()); } Ok(p)
    }
    pub fn donde(&self, i: usize) -> Pos { let (w, d) = (self.t[0] as usize, self.t[2] as usize); [(i % w) as i32, (i / w / d) as i32, (i / w % d) as i32] }
    pub fn en(&self, p: Pos) -> Bloque { if (0..3).all(|i| (0..self.t[i]).contains(&p[i])) { self.v[((p[1] * self.t[2] + p[2]) * self.t[0] + p[0]) as usize] } else { AIRE } }
    pub fn texto(&self) -> String {
        let b: Vec<String> = self.v.chunk_by(|a, b| a == b).map(|g| if g.len() > 1 { format!("{}*{}", g[0], g.len()) } else { g[0].to_string() }).collect(); let c = Cobre { datos: self.datos.clone(), ..Default::default() };
        let mut m: Vec<_> = self.maquetas.iter().collect(); m.sort_by_key(|q| *q.0); format!("PLANO1\n{} {} {}\n{}\n{}", self.t[0], self.t[1], self.t[2], b.join(","), c.a_texto()) + &m.into_iter().map(|(p, m)| format!("m {} {} {} {}\n", p[0], p[1], p[2], m.texto())).collect::<String>()
    }
    pub fn leer(nombre: &str, t: &str) -> Option<Plano> {
        let mut l = t.lines(); if l.next()? != "PLANO1" { return None; } let t: Vec<i32> = l.next()?.split(' ').filter_map(|n| n.parse().ok()).collect(); let t: [i32; 3] = t.try_into().ok()?; if t.iter().any(|k| !(1..=MAXIMO).contains(k)) { return None; }
        let total = (t[0] * t[1] * t[2]) as usize; let mut v = Vec::with_capacity(total); for q in l.next()?.split(',') { let (b, k) = match q.split_once('*') { Some((b, k)) => (b.parse::<Bloque>().ok()?, k.parse::<usize>().ok()?), None => (q.parse().ok()?, 1) }; if !muebles::existe(b) || v.len() + k > total { return None; } v.resize(v.len() + k, b); } if v.len() != total { return None; }
        let mut p = Plano { nombre: nombre.into(), t, v, ..Default::default() };
        for l in l { if let Some(r) = l.strip_prefix("m ") { let q: Vec<&str> = r.splitn(4, ' ').collect(); let n = |i: usize| q.get(i).and_then(|n| n.parse::<i32>().ok()); if let (Some(x), Some(y), Some(z), Some(m)) = (n(0), n(1), n(2), q.get(3).and_then(|t| Maqueta::leer(t))) { p.maquetas.insert([x, y, z], m); } } else if let Some((q, d)) = dato_de(l) { p.datos.insert(q, d); } } Some(p)
    }
    pub fn guardar(&self, nombre: &str) -> Result<String, String> { let n = limpio(nombre); if n.is_empty() { return Err("Ponle un nombre".into()); } std::fs::create_dir_all(carpeta()).map_err(|e| e.to_string())?; guardado::escribir_seguro(&carpeta().join(format!("{n}.txt")), self.texto().as_bytes()).map_err(|e| e.to_string())?; Ok(n) }
    pub fn abrir(nombre: &str) -> Result<Plano, String> { let t = std::fs::read_to_string(carpeta().join(format!("{nombre}.txt"))).map_err(|e| e.to_string())?; Plano::leer(nombre, &t).ok_or_else(|| "Ese plano está dañado".into()) }
    /// Un cuarto de vuelta.
    pub fn girar(&mut self) {
        let (w, h, d) = (self.t[0], self.t[1], self.t[2]); let g = |p: Pos| [d - 1 - p[2], p[1], p[0]]; let mut v = vec![AIRE; self.v.len()];
        for i in 0..self.v.len() { let p = g(self.donde(i)); v[((p[1] * w + p[2]) * d + p[0]) as usize] = girar_bloque(self.v[i], 1); }
        self.datos = std::mem::take(&mut self.datos).into_iter().map(|(p, q)| (g(p), q)).collect(); self.maquetas = std::mem::take(&mut self.maquetas).into_iter().map(|(p, m)| (g(p), m.girada(1))).collect(); self.v = v; self.t = [d, h, w];
    }
    /// Qué objeto cuesta un bloque; la segunda mitad de una puerta o cama no se cobra.
    fn cuesta(b: Bloque) -> Option<Bloque> { if b == AIRE || (muebles::pareja(b).is_some() && estado(b) & muebles::OTRA > 0) || muebles::es(b, F::Brazo) { None } else { Some(match tipo(b) { PASTO | SURCO => TIERRA, q if muebles::etapa(b).is_some() => muebles::cosecha(q).unwrap_or(q), q => q }) } }
    /// Lista de materiales, contando también lo que llevan adentro las maquetas.
    pub fn materiales(&self) -> BTreeMap<Bloque, u32> { let mut r = BTreeMap::new(); for (i, b) in self.v.iter().enumerate() { if muebles::es(*b, F::Maqueta) { if let Some(m) = self.maquetas.get(&self.donde(i)) { let (e, k) = if m.n == 4 { (1, 1) } else { (1, 1) }; for q in &m.v { if let Some(q) = Self::cuesta(*q) { *r.entry(q).or_insert(0) += e * k; } } } } else if let Some(q) = Self::cuesta(*b) { *r.entry(q).or_insert(0) += 1; } } r }
    /// Lo que falta en la bolsa para hacerlo.
    pub fn falta(&self, b: &Bolsa) -> Vec<(Bloque, u32)> { self.materiales().into_iter().filter_map(|(q, n)| { let hay: u32 = b.p.iter().flatten().filter(|p| vale(q, p.0)).map(|p| p.1 as u32).sum(); (hay < n).then_some((q, n - hay)) }).collect() }
    /// Lo construye con la esquina en `o`, solo donde hay espacio. Devuelve (puestos, que no cupieron).
    pub fn poner(&self, m: &mut Mundo, o: Pos, mut pagar: impl FnMut(Bloque) -> bool) -> (usize, usize) {
        let (mut v, mut mal) = (vec![], 0); let en = |p: Pos| [o[0] + p[0], o[1] + p[1], o[2] + p[2]];
        for (i, b) in self.v.iter().enumerate() { if *b == AIRE { continue; } let p = self.donde(i); let q = en(p); let ahi = m.leer(q[0], q[1], q[2]);
            if !(1..crate::genera::ALTO as i32 - 1).contains(&q[1]) || !m.cargada(q[0], q[2]) || !(reemplazable(ahi)) { mal += 1; continue; }
            if muebles::es(*b, F::Maqueta) { let Some(k) = self.maquetas.get(&p) else { continue }; if !k.v.iter().filter_map(|b| Self::cuesta(*b)).all(&mut pagar) { mal += 1; continue; } m.cobre.maquetas.insert(q, k.clone()); m.cobre.maquetas_nuevas.insert(q); }
            else if let Some(c) = Self::cuesta(*b) { if !pagar(c) { mal += 1; continue; } }
            if let Some(d) = self.datos.get(&p) { m.cobre.datos.insert(q, Dato { e: String::new(), ..d.clone() }); m.cobre.datos_nuevos.insert(q); }
            v.push((q, if muebles::es(*b, F::Piston) || es_circuito(*b) && !muebles::es(*b, F::Mando) { con_estado(*b, estado(*b) & !muebles::ACTIVO) } else { *b })); }
        // los brazos de pistón no se copian: el pistón los saca solo si le llega corriente
        v.retain(|q| !muebles::es(q.1, F::Brazo)); let n = v.len(); m.poner(&v); (n, mal)
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn se_guarda_gira_cobra_y_se_construye() {
        let (mut m, c) = crate::mundo::pruebas::listo(); let q = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z];
        let comp = muebles::nuevo(muebles::mueble(F::Modulo, 0), 1); m.poner(&[(q(0, 0, 0), ROCA), (q(1, 0, 0), comp), (q(2, 1, 1), TABLAS_ULMO)]); m.cobre.ajustar(q(1, 0, 0), Dato { n: 77, ..Default::default() });
        let p = Plano::tomar(&m, q(0, 0, 0), q(2, 1, 1)).unwrap(); let p2 = Plano::leer("x", &p.texto()).unwrap(); assert!(p2.v == p.v && p2.datos == p.datos && p2.materiales().values().sum::<u32>() == 3);
        let mut g = p2.clone(); for _ in 0..4 { g.girar(); } assert!(g.v == p.v && g.datos == p.datos); g.girar(); assert!(g.t == [2, 2, 3] && estado(g.en([1, 0, 1])) & 3 == 2 && g.datos[&[1, 0, 1]].n == 77);
        let mut plata = 2; let (bien, mal) = p.poner(&mut m, q(0, 0, 4), |_| { plata -= 1; plata >= 0 }); assert!(bien == 2 && mal == 1 && m.leer(c[0], c[1], c[2] + 4) == ROCA && m.cobre.datos[&q(1, 0, 4)].n == 77);
        let mut b = Bolsa::vacia(); b.agregar(ROCA, 5); assert_eq!(p.falta(&b).len(), 2); assert!(Plano::tomar(&m, q(0, 0, 0), q(40, 0, 0)).is_err() && Plano::leer("x", "PLANO1\n9999 1 1\n0\n").is_none());
    }
}
