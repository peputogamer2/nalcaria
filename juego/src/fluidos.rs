//! Agua, lava, arena que cae y hojas que se pudren, con las reglas de Minecraft.
//! Un líquido guarda su nivel en el estado: 0 es fuente, 1 a 7 corriente cada vez más baja, 8 cayendo.
use crate::{bloques::*, mundo::Mundo};
use puelche::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};

pub fn es_agua(b: Bloque) -> bool { tipo(b) == AGUA }
pub fn es_lava(b: Bloque) -> bool { tipo(b) == LAVA }
pub fn nivel(b: Bloque) -> u16 { estado(b) & 15 }
/// Altura del líquido en su celda, de 0 a 1.
pub fn altura(b: Bloque) -> f32 { let n = nivel(b); if n == 0 || n >= 8 { 8.0 / 9.0 } else { (8 - n) as f32 / 9.0 } }
/// Le pone piso firme a la arena y el ripio que hayan quedado sobre un hueco: si no, el primer bloque puesto al lado bota la calle entera.
pub fn afirmar(b: &mut [Bloque]) { for i in 512..b.len() { if cae(b[i]) && reemplazable(b[i - 256]) { b[i - 256] = if b[i] == ARENA { GREDA_CLARA } else { TIERRA }; } } }
fn cae(b: Bloque) -> bool { matches!(b, ARENA | RIPIO) }
fn cede(b: Bloque) -> bool { reemplazable(b) && !liquido(b) && b != HUIRO }
pub fn tronco(b: Bloque) -> bool { matches!(b, TRONCO_ARAUCARIA | TRONCO_LENGA | TRONCO_ULMO | TRONCO_ALERCE | TRONCO_PALMA | TRONCO_QUILLAY | TRONCO_ARRAYAN) }
const LADOS: [[i32; 3]; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
fn mas(p: [i32; 3], d: [i32; 3]) -> [i32; 3] { [p[0] + d[0], p[1] + d[1], p[2] + d[2]] }
#[derive(Default)]
pub struct Citas { v: HashMap<[i32; 3], f32>, pudre: Vec<([i32; 3], f32)>, pub talados: Vec<[i32; 3]>, reloj: f32 }
impl Citas { pub fn fijar(&mut self, p: [i32; 3], t: f32) { if self.v.len() < 6000 { self.v.insert(p, t); } } pub fn vacias(&self) -> bool { self.v.is_empty() } pub fn olvidar(&mut self) { self.v.clear(); self.pudre.clear(); self.talados.clear(); } }

/// Lectura con los cambios de esta misma tanda encima.
struct Tanda<'a> { m: &'a Mundo, v: HashMap<[i32; 3], Bloque> }
impl Tanda<'_> {
    fn leer(&self, p: [i32; 3]) -> Bloque { self.v.get(&p).copied().unwrap_or_else(|| self.m.leer(p[0], p[1], p[2])) }
    /// Pasos hasta el desnivel más cercano saliendo por `d`; así la corriente busca por dónde bajar.
    fn bajada(&self, p: [i32; 3], d: [i32; 3], f: Bloque, max: i32) -> i32 {
        let pasa = |b: Bloque| cede(b) || (tipo(b) == f && nivel(b) != 0);
        let a = mas(p, d);
        if !pasa(self.leer(a)) { return 99; }
        let (mut visto, mut cola) = (HashSet::from([p, a]), VecDeque::from([(a, 0)]));
        while let Some((q, n)) = cola.pop_front() {
            let b = self.leer(mas(q, [0, -1, 0]));
            if cede(b) || tipo(b) == f { return n; }
            if n < max { for d in LADOS { let r = mas(q, d); if visto.insert(r) && pasa(self.leer(r)) { cola.push_back((r, n + 1)); } } }
        }
        50
    }
}
impl Mundo {
    /// Anota que `p` y sus vecinos tienen que revisarse: algo cambió ahí.
    pub fn citar(&mut self, p: [i32; 3]) {
        for d in [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]] {
            let q = mas(p, d);
            let b = self.leer(q[0], q[1], q[2]);
            let t = if es_agua(b) { 0.25 } else if es_lava(b) { if self.gen.version == crate::enemigos::MINCHE { 0.5 } else { 1.5 } } else if cae(b) { 0.1 } else if crate::fuego::es_fuego(b) { 0.9 + (hash2(self.tiempo.to_bits() as u64, q[0] ^ q[1] << 9, q[2]) % 100) as f32 * 0.01 } else { continue };
            if self.citas.v.len() < 6000 { let t = self.tiempo + t; self.citas.v.entry(q).or_insert(t); }
        }
    }
    pub fn fluir(&mut self, dt: f32) {
        self.citas.reloj += dt;
        if self.citas.reloj < 0.05 { return; }
        self.citas.reloj = 0.0;
        self.pudrir();
        if self.citas.v.is_empty() { return; }
        let t = self.tiempo;
        let mut listos: Vec<([i32; 3], f32)> = self.citas.v.iter().filter(|c| *c.1 <= t).map(|c| (*c.0, *c.1)).collect();
        if listos.is_empty() { return; }
        // las más antiguas primero, y en un orden que no depende del azar de la tabla
        listos.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0))); listos.truncate(400);
        for (p, _) in &listos { self.citas.v.remove(p); }
        let mut s = Tanda { m: self, v: HashMap::new() };
        let (mut vapor, mut luego, mut fuegos) = (vec![], vec![], vec![]);
        for (p, _) in listos {
            if ![[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].iter().all(|d| s.m.cargada(p[0] + d[0] * 5, p[2] + d[1] * 5)) { luego.push(p); continue; }
            let b = s.leer(p);
            let abajo = mas(p, [0, -1, 0]);
            if cae(b) { let q = s.leer(abajo); if p[1] > 1 && reemplazable(q) { s.v.insert(p, AIRE); s.v.insert(abajo, b); } continue; }
            if crate::fuego::es_fuego(b) { if fuegos.len() < 60 { fuegos.push(p); } else { luego.push(p); } continue; }
            if !liquido(b) { continue; }
            let f = tipo(b);
            let agua = f == AGUA;
            // lava tocada por agua: la fuente se hace obsidiana y la corriente, piedra
            if !agua && LADOS.iter().chain(&[[0, 1, 0]]).any(|d| { let q = s.leer(mas(p, *d)); es_agua(q) || q == HUIRO }) { s.v.insert(p, if nivel(b) == 0 { OBSIDIANA } else { ROCA }); vapor.push(p); continue; }
            let paso = if agua || s.m.gen.version == crate::enemigos::MINCHE { 1 } else { 2 };
            let mut n = nivel(b);
            if n != 0 { // las corrientes viven de lo que les llega
                let lados: Vec<Bloque> = LADOS.iter().map(|d| { let q = s.leer(mas(p, *d)); if q == HUIRO { AGUA } else { q } }).filter(|q| tipo(*q) == f).collect();
                let fuentes = lados.iter().filter(|q| nivel(**q) == 0).count();
                let base = s.leer(abajo);
                let nuevo = if agua && fuentes >= 2 && ((solido(base) && !cede(base)) || base == AGUA) { 0 }
                    else if tipo(s.leer(mas(p, [0, 1, 0]))) == f { 8 }
                    else { lados.iter().map(|q| if nivel(*q) == 8 { 0 } else { nivel(*q) } + paso).min().filter(|n| *n <= 7).unwrap_or(99) };
                if nuevo == 99 { s.v.insert(p, AIRE); continue; }
                if nuevo != n { n = nuevo; s.v.insert(p, con_estado(f, n)); }
            }
            let q = s.leer(abajo);
            if p[1] > 1 && !agua && (es_agua(q) || q == HUIRO) { s.v.insert(abajo, ROCA); vapor.push(abajo); continue; }
            if p[1] > 1 && cede(q) { s.v.insert(abajo, con_estado(f, 8)); continue; }
            if tipo(q) == f { if !matches!(nivel(q), 0 | 8) { s.v.insert(abajo, con_estado(f, 8)); } if n != 0 { continue; } }
            let sig = if n == 8 { 0 } else { n } + paso;
            if sig > 7 { continue; }
            let v = LADOS.map(|d| s.bajada(p, d, f, if paso == 1 { 4 } else { 2 }));
            let mejor = *v.iter().min().unwrap();
            for (d, k) in LADOS.iter().zip(v) {
                if k != mejor || k == 99 { continue; }
                let q = mas(p, *d);
                let o = s.leer(q);
                if cede(o) || (tipo(o) == f && nivel(o) != 0 && nivel(o) != 8 && nivel(o) > sig) { s.v.insert(q, con_estado(f, sig)); }
            }
        }
        let cambios = s.v;
        let v: Vec<_> = cambios.into_iter().filter(|(p, b)| self.leer(p[0], p[1], p[2]) != *b).collect();
        for p in vapor { if self.vapor.len() < 24 { self.vapor.push(p); } }
        for p in luego { self.citas.v.insert(p, t + 3.0); }
        if !v.is_empty() { self.poner(&v); }
        if !fuegos.is_empty() { self.avivar(&fuegos); }
    }
    /// Las hojas que quedan sin tronco cerca se van cayendo de a poco.
    fn pudrir(&mut self) {
        for p in std::mem::take(&mut self.citas.talados) {
            let hoja = |b: Bloque| def(b).forma == Figura::Hoja;
            let lee = |q: [i32; 3]| self.leer(q[0], q[1], q[2]);
            // hojas que colgaban de este tronco
            let mut mias = HashSet::new();
            let mut cola = VecDeque::from([(p, 0)]);
            let mut visto = HashSet::from([p]);
            let todos = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]];
            while let Some((q, n)) = cola.pop_front() { if n >= 6 { continue; } for d in todos { let r = mas(q, d); let b = lee(r); if hoja(b) && visto.insert(r) { mias.insert(r); cola.push_back((r, n + 1)); } } }
            if mias.is_empty() { continue; }
            // de esas, las que todavía alcanzan otro tronco se quedan
            let mut vivas = HashSet::new();
            let mut cola: VecDeque<([i32; 3], i32)> = mias.iter().filter(|q| todos.iter().any(|d| tronco(tipo(lee(mas(**q, *d)))))).map(|q| (*q, 1)).collect();
            vivas.extend(cola.iter().map(|q| q.0));
            while let Some((q, n)) = cola.pop_front() { if n >= 6 { continue; } for d in todos { let r = mas(q, d); if mias.contains(&r) && vivas.insert(r) { cola.push_back((r, n + 1)); } } }
            let t = self.tiempo;
            self.citas.pudre.extend(mias.into_iter().filter(|q| !vivas.contains(q)).map(|q| (q, t + 1.5 + (hash2(9, q[0] ^ q[1] << 9, q[2]) % 1000) as f32 * 0.014)));
        }
        if self.citas.pudre.is_empty() { return; }
        let t = self.tiempo;
        let v: Vec<_> = self.citas.pudre.extract_if(.., |q| q.1 <= t).map(|q| q.0).collect::<Vec<_>>().into_iter().filter(|q| def(self.leer(q[0], q[1], q[2])).forma == Figura::Hoja).map(|q| (q, AIRE)).collect();
        if !v.is_empty() { self.poner(&v); }
    }
    /// Hacia dónde empuja la corriente en una celda.
    pub fn corriente(&self, x: i32, y: i32, z: i32) -> Vec3 {
        let b = self.leer(x, y, z);
        if !liquido(b) { return Vec3::CERO; }
        let mut v = Vec3::CERO;
        for d in LADOS { let q = self.leer(x + d[0], y, z + d[2]);
            let k = if tipo(q) == tipo(b) { altura(b) - altura(q) } else if cede(q) { let a = self.leer(x + d[0], y - 1, z + d[2]); if tipo(a) == tipo(b) { altura(b) + 1.0 - altura(a) } else { 0.0 } } else { 0.0 };
            v += v3(d[0] as f32, 0.0, d[2] as f32) * k; }
        if v.largo() > 0.01 { v.unitario() } else { Vec3::CERO }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mundo::pruebas::listo;
    fn correr(m: &mut Mundo, seg: f32) { for _ in 0..(seg * 20.0) as i32 { m.tiempo += 0.05; m.fluir(0.06); } }
    fn cuenta(m: &Mundo, c: [i32; 3], f: Bloque) -> usize { (-9..=9).flat_map(|z| (-9..=9).map(move |x| (x, z))).filter(|(x, z)| tipo(m.leer(c[0] + x, c[1], c[2] + z)) == f).count() }
    #[test]
    fn se_esparce_y_se_seca_al_cortar_la_fuente() {
        for (f, n, t) in [(AGUA, 113, 12.0), (LAVA, 25, 30.0)] { // rombos de alcance 7 y 3, como en Minecraft
            let (mut m, c) = listo();
            m.poner(&[(c, f)]);
            correr(&mut m, t);
            assert_eq!(cuenta(&m, c, f), n);
            assert_eq!(nivel(m.leer(c[0] + 1, c[1], c[2])), if f == AGUA { 1 } else { 2 });
            m.poner(&[(c, AIRE)]);
            correr(&mut m, t * 3.0);
            assert_eq!(cuenta(&m, c, f), 0, "sin fuente se seca");
            assert!(m.citas.vacias());
        }
    }
    #[test]
    fn dos_fuentes_hacen_agua_infinita_y_la_corriente_busca_el_hoyo() {
        let (mut m, c) = listo();
        m.poner(&[([c[0] - 1, c[1], c[2]], AGUA), ([c[0] + 1, c[1], c[2]], AGUA)]);
        correr(&mut m, 3.0);
        assert_eq!(m.leer(c[0], c[1], c[2]), AGUA);
        let (mut m, c) = listo();
        m.poner(&[([c[0] + 3, c[1] - 1, c[2]], AIRE)]);
        m.poner(&[(c, AGUA)]);
        correr(&mut m, 4.0);
        assert!(es_agua(m.leer(c[0] + 3, c[1] - 1, c[2])) && m.leer(c[0] - 1, c[1], c[2]) == AIRE, "va directo al hoyo");
    }
    #[test]
    fn lava_con_agua() {
        let (mut m, c) = listo();
        m.poner(&[(c, LAVA)]); correr(&mut m, 10.0);
        m.poner(&[([c[0] + 4, c[1], c[2]], AGUA)]); correr(&mut m, 12.0);
        assert!(cuenta(&m, c, ROCA) >= 1 && !m.vapor.is_empty() && m.leer(c[0], c[1], c[2]) == LAVA, "la corriente se hace piedra y protege la fuente");
        m.poner(&[([c[0], c[1] + 1, c[2]], AGUA)]); correr(&mut m, 4.0);
        assert_eq!(m.leer(c[0], c[1], c[2]), OBSIDIANA);
    }
    #[test]
    fn romper_bajo_la_lava_no_la_borra() {
        let (mut m, c) = listo();
        m.poner(&[(c, LAVA)]); correr(&mut m, 8.0);
        m.poner(&[([c[0], c[1] - 1, c[2]], AIRE)]);
        assert_eq!(m.leer(c[0], c[1], c[2]), LAVA);
        correr(&mut m, 4.0);
        assert!(m.leer(c[0], c[1], c[2]) == LAVA && es_lava(m.leer(c[0], c[1] - 1, c[2])), "la fuente sigue y cae un chorro");
    }
    #[test]
    fn la_arena_cae_y_las_hojas_se_pudren() {
        let (mut m, c) = listo();
        m.poner(&[([c[0], c[1] + 6, c[2]], ARENA)]); correr(&mut m, 2.0);
        assert!(m.leer(c[0], c[1], c[2]) == ARENA && m.leer(c[0], c[1] + 6, c[2]) == AIRE);
        let (mut m, c) = listo();
        let mut v: Vec<_> = (-2..=2).flat_map(|z| (-2..=2).map(move |x| ([c[0] + x, c[1] + 3, c[2] + z], HOJAS_ULMO))).collect();
        v.extend((0..4).map(|y| ([c[0], c[1] + y, c[2]], TRONCO_ULMO)));
        m.poner(&v); correr(&mut m, 18.0); assert_eq!(cuenta(&m, [c[0], c[1] + 3, c[2]], HOJAS_ULMO), 24);
        m.poner(&(0..4).map(|y| ([c[0], c[1] + y, c[2]], AIRE)).collect::<Vec<_>>()); correr(&mut m, 18.0);
        assert_eq!(cuenta(&m, [c[0], c[1] + 3, c[2]], HOJAS_ULMO), 0);
    }
}
