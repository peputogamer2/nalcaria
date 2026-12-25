//! Mundo infinito: carga y descarga columnas alrededor del jugador usando varios hilos.
use crate::{bloques::*, genera::*, guardado, inventario::{Pila, COFRE}, malla::*, muebles};
use puelche::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{mpsc::*, Arc};

pub type Col = (i32, i32);
pub const VERTICE: &[Atributo] = &[Atributo::U32(2)];
pub const VERTICE_M: &[Atributo] = &[Atributo::U32(3)];
pub struct MallaCol { pub mueble: Option<Malla>, pub tm: [Tramo; SECCIONES], pub to: [Tramo; SECCIONES], pub solido: Option<Malla>, pub agua: Option<Malla>, pub ts: [Tramo; SECCIONES], pub th: [Tramo; SECCIONES], pub tf: [Tramo; SECCIONES], pub ta: [Tramo; SECCIONES], pub oscura: [bool; SECCIONES] }
struct Columnas { b: Arc<Bloques>, tinte: Arc<[u16; 256]>, bioma: [Bioma; 256], modificada: bool, version: u32, pedida: u32, lista: u32, malla: Option<MallaCol>, nacio: f32 }
/// Suelta el aire de arriba: ahorra más de la mitad de la memoria.
fn recortar(b: &mut Bloques) { let n = b.iter().rposition(|q| *q != AIRE).map_or(1, |i| i / 256 + 1); b.truncate(n * 256); b.shrink_to_fit(); }

enum Listo { Columna(Col, Box<Columna>, bool), Malla(Col, u32, u32, Box<Triangulos>) }
struct Grupo { faltan: usize, partes: Vec<(Col, u32, Box<Triangulos>)> }

pub struct Mundo {
    pub gen: Arc<Generador>, pub dir: Option<PathBuf>, cols: HashMap<Col, Columnas>, en_camino: HashSet<Col>, tx: Sender<Listo>, rx: Receiver<Listo>, tareas: Tareas,
    pub radio: i32, espiral: Vec<Col>, grupos: HashMap<u32, Grupo>, sig_grupo: u32, mallas_en_camino: usize, flujo: VecDeque<([i32; 3], u8)>, lava: VecDeque<([i32; 3], u8)>, reloj_lava: f32,
    /// Siembras que todavía crecen.
    pub matas: HashSet<[i32; 3]>, reloj_matas: f32,
    /// Lo guardado en baúles, roperos y demás.
    pub cofres: HashMap<[i32; 3], [Pila; COFRE]>,
    /// Lugares donde la lava tocó agua: vapor y chirrido.
    pub vapor: Vec<[i32; 3]>, reloj_flujo: f32, pub tiempo: f32,
}
fn partir(x: i32, z: i32) -> (Col, usize, usize) { ((x >> 4, z >> 4), (x & 15) as usize, (z & 15) as usize) }

impl Mundo {
    pub fn nuevo(semilla: u64, version: u32, dir: Option<PathBuf>, radio: i32) -> Mundo {
        let (tx, rx) = channel();
        let mut m = Mundo { gen: Arc::new(Generador::con_version(semilla, version)), dir, cols: HashMap::new(), en_camino: HashSet::new(), tx, rx, tareas: Tareas::nuevas(0), radio: 0, espiral: vec![], grupos: HashMap::new(), sig_grupo: 1, mallas_en_camino: 0, flujo: VecDeque::new(), lava: VecDeque::new(), reloj_lava: 0.0, vapor: vec![], reloj_flujo: 0.0, tiempo: 0.0, cofres: HashMap::new(), matas: HashSet::new(), reloj_matas: 0.0 };
        m.cambiar_radio(radio);
        m
    }
    pub fn cambiar_radio(&mut self, r: i32) {
        if r == self.radio { return; }
        self.radio = r;
        let n = r + 1;
        self.espiral = (-n..=n).flat_map(|z| (-n..=n).map(move |x| (x, z))).filter(|c| c.0 * c.0 + c.1 * c.1 <= n * n + 1).collect();
        self.espiral.sort_by_key(|c| c.0 * c.0 + c.1 * c.1);
    }
    /// Fuera de lo cargado se considera sólido bajo tierra, para no caer al vacío.
    pub fn leer(&self, x: i32, y: i32, z: i32) -> Bloque {
        if y < 0 { return CIMIENTO; }
        if y >= ALTO as i32 { return AIRE; }
        let (c, lx, lz) = partir(x, z);
        self.cols.get(&c).map_or(CIMIENTO, |q| q.b.get(indice(lx, y as usize, lz)).copied().unwrap_or(AIRE))
    }
    /// Cajas sólidas entre dos esquinas, con la forma real de cada bloque.
    pub fn solidos(&self, a: Vec3, b: Vec3, v: &mut Vec<Solido>) {
        let r = |a: f32, b: f32| (a - 1e-3).floor() as i32..=(b + 1e-3).floor() as i32;
        for y in (a.y - 0.6).floor() as i32..=b.y.floor() as i32 { for z in r(a.z, b.z) { for x in r(a.x, b.x) { let q = self.leer(x, y, z); if q != AIRE { muebles::solidos(q, [x, y, z], |dx, dz| self.leer(x + dx, y, z + dz), v); } } } }
    }
    pub fn toca(&self, c: &Caja) -> bool { let (a, b) = (c.min(), c.max()); let mut v = vec![]; self.solidos(a, b, &mut v); v.iter().any(|s| s.toca(a, b)) }
    pub fn cargada(&self, x: i32, z: i32) -> bool { self.cols.contains_key(&(x >> 4, z >> 4)) }
    pub fn bioma(&self, x: i32, z: i32) -> Bioma { let (c, lx, lz) = partir(x, z); self.cols.get(&c).map_or(Bioma::Pradera, |q| q.bioma[lz * 16 + lx]) }
    /// Primera altura libre mirando desde arriba.
    pub fn superficie(&self, x: i32, z: i32) -> i32 { { let (c, lx, lz) = partir(x, z); let Some(q) = self.cols.get(&c) else { return ALTO as i32 }; (0..(q.b.len() / 256) as i32).rev().find(|y| { let b = q.b[indice(lx, *y as usize, lz)]; b != AIRE && (solido(b) || liquido(b)) }) }.map_or(0, |y| y + 1) }

    /// Cambia bloques y rehace solo lo afectado. Todo el lote aparece en el mismo cuadro.
    pub fn poner(&mut self, cambios: &[([i32; 3], Bloque)]) {
        let (mut juntas, mut cerca) = (HashSet::new(), HashSet::new());
        for &([x, y, z], b) in cambios {
            if !(1..ALTO as i32 - 1).contains(&y) { continue; }
            let (c, lx, lz) = partir(x, z);
            let Some(q) = self.cols.get_mut(&c) else { continue };
            let i = indice(lx, y as usize, lz);
            if q.b.get(i).copied().unwrap_or(AIRE) == b { continue; }
            let v = Arc::make_mut(&mut q.b);
            if v.len() < i + 512 { v.resize((i / 256 + 2) * 256, AIRE); }
            v[i] = b;
            // una planta no queda flotando
            if !muebles::sostiene(b) && (def(v[i + 256]).forma == Figura::Planta || muebles::es(v[i + 256], muebles::F::Mata)) && v[i + 256] != HUIRO { v[i + 256] = AIRE; }
            q.modificada = true;
            for dz in -1..=1 { for dx in -1..=1 {
                let borde = |d: i32, l: usize| d == 0 || (d < 0 && l == 0) || (d > 0 && l == 15);
                if borde(dx, lx) && borde(dz, lz) { juntas.insert((c.0 + dx, c.1 + dz)); }
                cerca.insert((c.0 + dx, c.1 + dz)); // la luz llega hasta 15 bloques: siempre dentro de las vecinas
            } }
            if muebles::etapa(b).is_some_and(|e| e < 3) { self.matas.insert([x, y, z]); }
            if b == LAVA { self.lava.push_back(([x, y, z], 4)); }
            for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0], [0, -1, 0]] { let p = [x + d[0], y + d[1], z + d[2]]; if b == AIRE || b == AGUA { if self.leer(p[0], p[1], p[2]) == LAVA { self.lava.push_back((p, 3)); } } }
            if y <= MAR { for d in [[0, 0, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]] { let p = [x + d[0], y + d[1], z + d[2]]; if self.leer(p[0], p[1], p[2]) == AGUA { self.flujo.push_back((p, 7)); } } }
        }
        for c in &cerca { if let Some(q) = self.cols.get_mut(c) { q.version += 1; } }
        let v: Vec<Col> = juntas.iter().copied().filter(|c| self.completa(*c)).collect();
        let g = self.sig_grupo;
        self.sig_grupo += 1;
        if !v.is_empty() { self.grupos.insert(g, Grupo { faltan: v.len(), partes: vec![] }); }
        for c in v { self.pedir_malla(c, 1_000_000, g); }
        for c in cerca { if !juntas.contains(&c) && self.completa(c) { self.pedir_malla(c, 900_000, 0); } }
    }
    /// El agua llena los hoyos junto al mar, de a poco.
    fn fluir(&mut self, dt: f32) {
        self.reloj_flujo += dt;
        if self.flujo.is_empty() || self.reloj_flujo < 0.12 { return; }
        self.reloj_flujo = 0.0;
        let mut nuevos: HashMap<[i32; 3], u8> = HashMap::new();
        for _ in 0..self.flujo.len().min(64) {
            let (p, n) = self.flujo.pop_front().unwrap();
            for d in [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                if q[1] <= MAR && (n > 0 || d[1] < 0) && self.cargada(q[0], q[2]) { let b = self.leer(q[0], q[1], q[2]); if b == AIRE || (def(b).forma == Figura::Planta && b != HUIRO) { let v = nuevos.entry(q).or_insert(0); *v = (*v).max(if d[1] < 0 { 7 } else { n - 1 }); } }
            }
        }
        if nuevos.is_empty() { return; }
        let previo = std::mem::take(&mut self.flujo);
        let v: Vec<_> = nuevos.keys().map(|p| (*p, AGUA)).collect();
        self.poner(&v);
        self.flujo = previo;
        if self.flujo.len() < 600 { self.flujo.extend(nuevos); }
    }
    /// Los cultivos crecen solos; cerca del agua, el doble de rápido.
    pub fn crecer(&mut self, dt: f32, z: &mut Azar) {
        self.reloj_matas += dt;
        if self.reloj_matas < 2.0 || self.matas.is_empty() { return; }
        self.reloj_matas = 0.0;
        let (mut v, mut fuera) = (vec![], vec![]);
        for p in &self.matas {
            if !self.cargada(p[0], p[2]) { fuera.push(*p); continue; }
            let b = self.leer(p[0], p[1], p[2]);
            let Some(e) = muebles::etapa(b).filter(|e| *e < 3) else { fuera.push(*p); continue };
            if v.len() >= 12 || !z.suerte(0.08) { continue; }
            let agua = (-4..=4).step_by(2).any(|x| (-4..=4).step_by(2).any(|k| self.leer(p[0] + x, p[1] - 1, p[2] + k) == AGUA));
            if agua || z.suerte(0.5) { v.push((*p, muebles::en_etapa(b, e + 1))); }
        }
        for p in fuera { self.matas.remove(&p); }
        if !v.is_empty() { self.poner(&v); }
    }
    /// La lava avanza lenta, se cansa a los pocos bloques y se vuelve piedra al tocar agua.
    fn fluir_lava(&mut self, dt: f32) {
        self.reloj_lava += dt;
        if self.lava.is_empty() || self.reloj_lava < 0.45 { return; }
        self.reloj_lava = 0.0;
        let (mut nuevos, mut duras): (HashMap<[i32; 3], u8>, HashMap<[i32; 3], Bloque>) = Default::default();
        for _ in 0..self.lava.len().min(48) {
            let (p, n) = self.lava.pop_front().unwrap();
            if self.leer(p[0], p[1], p[2]) != LAVA { continue; }
            let q = |d: [i32; 3]| [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            if [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]].iter().any(|d| { let q = q(*d); matches!(self.leer(q[0], q[1], q[2]), AGUA | HUIRO) }) { duras.insert(p, if n >= 4 { OBSIDIANA } else { BASALTO }); continue; }
            let abajo = q([0, -1, 0]);
            let b = self.leer(abajo[0], abajo[1], abajo[2]);
            if b == AGUA { duras.insert(abajo, BASALTO); continue; }
            // cae primero; solo se abre hacia los lados cuando encuentra piso
            if b != LAVA && reemplazable(b) && abajo[1] > 0 { nuevos.insert(abajo, 4); continue; }
            if n > 0 { for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] { let q = q(d); let b = self.leer(q[0], q[1], q[2]); if b != LAVA && reemplazable(b) && self.cargada(q[0], q[2]) { let v = nuevos.entry(q).or_insert(0); *v = (*v).max(n - 1); } } }
        }
        for (p, _) in &duras { nuevos.remove(p); if self.vapor.len() < 24 { self.vapor.push(*p); } }
        let v: Vec<_> = duras.into_iter().chain(nuevos.keys().map(|p| (*p, LAVA))).collect();
        if v.is_empty() { return; }
        // `poner` vuelve a encolar con su propio alcance: aquí manda el que se va gastando
        let previo = std::mem::take(&mut self.lava);
        self.poner(&v);
        self.lava.retain(|(p, _)| !nuevos.contains_key(p) && self.cols.contains_key(&(p[0] >> 4, p[2] >> 4)));
        self.lava.extend(previo); self.lava.extend(nuevos);
        self.lava.truncate(800);
    }
    fn completa(&self, c: Col) -> bool { (-1..=1).all(|z| (-1..=1).all(|x| self.cols.contains_key(&(c.0 + x, c.1 + z)))) }
    fn pedir_malla(&mut self, c: Col, prioridad: i32, grupo: u32) {
        let v = Vecindad { b: std::array::from_fn(|i| self.cols[&(c.0 + i as i32 % 3 - 1, c.1 + i as i32 / 3 - 1)].b.clone()), tinte: self.cols[&c].tinte.clone() };
        let q = self.cols.get_mut(&c).unwrap();
        q.pedida = q.version;
        let (ver, tx) = (q.version, self.tx.clone());
        self.mallas_en_camino += 1;
        self.tareas.enviar(prioridad, move || { let _ = tx.send(Listo::Malla(c, ver, grupo, Box::new(construir(&v)))); });
    }
    fn subir(&mut self, c: Col, ver: u32, t: &Triangulos, ind: &IndicesCuad) {
        let Some(q) = self.cols.get_mut(&c) else { return };
        if ver < q.lista { return; } // llegó tarde: ya hay una más nueva
        q.lista = ver;
        if q.malla.is_none() { q.nacio = self.tiempo; }
        let f = |v: &[Vertice]| (!v.is_empty()).then(|| Malla::de_cuads(v, VERTICE, ind));
        q.malla = Some(MallaCol { solido: f(&t.solido), agua: f(&t.agua), ts: t.t_solido, th: t.t_hoja, tf: t.t_flora, ta: t.t_agua, oscura: t.oscura, tm: t.t_mueble, to: t.t_obra, mueble: (!t.mueble.is_empty()).then(|| Malla::de_cuads(&t.mueble, VERTICE_M, ind)) });
    }
    pub fn actualizar(&mut self, p: Vec3, dt: f32, ind: &IndicesCuad) {
        self.tiempo += dt;
        self.fluir(dt); self.fluir_lava(dt);
        let centro = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32);
        // Recibir trabajo terminado, con tope de tiempo para no trabar la imagen.
        let t0 = std::time::Instant::now();
        while t0.elapsed().as_micros() < 3000 {
            let Ok(l) = self.rx.try_recv() else { break };
            match l {
                Listo::Columna(c, k, modificada) => {
                    self.en_camino.remove(&c);
                    let k = *k;
                    if modificada { for (i, q) in k.b.iter().enumerate() { if muebles::etapa(*q).is_some_and(|e| e < 3) { self.matas.insert([c.0 * 16 + (i % 16) as i32, (i / 256) as i32, c.1 * 16 + (i / 16 % 16) as i32]); } } }
                    self.cols.insert(c, Columnas { b: Arc::new(k.b), tinte: Arc::new(k.tinte), bioma: k.bioma, modificada, version: 1, pedida: 0, lista: 0, malla: None, nacio: 0.0 });
                }
                Listo::Malla(c, v, g, t) => {
                    self.mallas_en_camino -= 1;
                    if let Some(gr) = self.grupos.get_mut(&g) {
                        gr.partes.push((c, v, t)); gr.faltan -= 1;
                        if gr.faltan == 0 { for (c, v, t) in self.grupos.remove(&g).unwrap().partes { self.subir(c, v, &t, ind); } }
                    } else { self.subir(c, v, &t, ind); }
                }
            }
        }
        // Pedir lo que falta, de cerca a lejos y sin llenar la cola: si el jugador gira, se reacciona rápido.
        let cupo = self.tareas.hilos() * 4;
        let r2 = self.radio * self.radio;
        for i in 0..self.espiral.len() {
            let d = self.espiral[i];
            let c = (centro.0 + d.0, centro.1 + d.1);
            let dist = d.0 * d.0 + d.1 * d.1;
            match self.cols.get(&c) {
                None => if self.en_camino.len() < cupo && self.en_camino.insert(c) {
                    let (g, tx, dir) = (self.gen.clone(), self.tx.clone(), self.dir.clone());
                    self.tareas.enviar(-dist, move || {
                        let mut k = g.columna(c.0, c.1);
                        let guardada = dir.and_then(|d| guardado::leer_columna(&d, c));
                        let m = guardada.is_some();
                        if let Some(b) = guardada { k.b = b; }
                        recortar(&mut k.b);
                        let _ = tx.send(Listo::Columna(c, Box::new(k), m));
                    });
                },
                Some(q) => if q.pedida < q.version && dist <= r2 && self.mallas_en_camino < cupo && self.completa(c) { self.pedir_malla(c, 10 - dist, 0); }
            }
            if self.en_camino.len() >= cupo && self.mallas_en_camino >= cupo { break; }
        }
        // Soltar lo lejano, guardando antes si fue modificado.
        let lim = (self.radio + 4) * (self.radio + 4);
        let lejos: Vec<Col> = self.cols.keys().copied().filter(|c| { let (x, z) = (c.0 - centro.0, c.1 - centro.1); x * x + z * z > lim }).collect();
        for c in lejos { let q = self.cols.remove(&c).unwrap(); if q.modificada { self.guardar_col(c, &q.b); } }
    }
    #[cfg(test)]
    pub fn cargar_sin_dibujar(&mut self, p: Vec3) {
        while let Ok(l) = self.rx.try_recv() { if let Listo::Columna(c, k, m) = l { self.en_camino.remove(&c); self.cols.insert(c, Columnas { b: Arc::new(k.b), tinte: Arc::new(k.tinte), bioma: k.bioma, modificada: m, version: 1, pedida: 1, lista: 0, malla: None, nacio: 0.0 }); } }
        for i in 0..self.espiral.len() { let d = self.espiral[i]; let c = ((p.x as i32 >> 4) + d.0, (p.z as i32 >> 4) + d.1); if !self.cols.contains_key(&c) && self.en_camino.insert(c) { let (g, tx) = (self.gen.clone(), self.tx.clone()); self.tareas.enviar(0, move || { let _ = tx.send(Listo::Columna(c, Box::new(g.columna(c.0, c.1)), false)); }); } }
    }
    fn guardar_col(&self, c: Col, b: &[Bloque]) { if let Some(d) = &self.dir { if let Err(e) = guardado::guardar_columna(d, c, b) { eprintln!("No se pudo guardar la columna {c:?}: {e}"); } } }
    pub fn guardar(&mut self) {
        for (c, q) in &self.cols { if q.modificada { self.guardar_col(*c, &q.b); } }
    }
    /// Avance de la carga inicial, de 0 a 1, en un círculo de `r` columnas (`r` no mayor que `radio`).
    pub fn avance(&self, p: Vec3, r: i32) -> f32 {
        let c = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32);
        let (mut n, mut t) = (0, 0);
        for z in -r..=r { for x in -r..=r { if x * x + z * z > r * r { continue; } t += 1; // en círculo, igual que la carga
            n += self.cols.get(&(c.0 + x, c.1 + z)).is_some_and(|q| q.malla.is_some()) as i32; } }
        n as f32 / t as f32
    }
    pub fn mallas(&self) -> impl Iterator<Item = (Col, &MallaCol, f32)> { self.cols.iter().filter_map(|(c, q)| q.malla.as_ref().map(|m| (*c, m, self.tiempo - q.nacio))) }
    pub fn estado(&self) -> (usize, usize, usize) { (self.cols.len(), self.tareas.pendientes(), self.cols.values().filter_map(|q| q.malla.as_ref()).map(|m| m.solido.as_ref().map_or(0, |m| m.bytes) + m.agua.as_ref().map_or(0, |m| m.bytes) + m.mueble.as_ref().map_or(0, |m| m.bytes)).sum()) }
}
impl Drop for Mundo { fn drop(&mut self) { self.tareas.descartar(); } }

#[cfg(test)]
mod pruebas {
    use super::*;
    fn listo() -> (Mundo, [i32; 3]) {
        let mut m = Mundo::nuevo(777, VERSION, None, 3);
        let p = m.gen.inicio();
        for _ in 0..600 { m.cargar_sin_dibujar(p); std::thread::sleep(std::time::Duration::from_millis(2)); if m.estado().0 > 25 { break; } }
        let c = [p.x as i32, 120, p.z as i32];
        let v: Vec<_> = (-9..=9).flat_map(|z| (-9..=9).map(move |x| ([c[0] + x, 119, c[2] + z], ROCA))).collect();
        for q in v { let (co, lx, lz) = partir(q.0[0], q.0[2]); Arc::make_mut(&mut m.cols.get_mut(&co).unwrap().b)[indice(lx, 119, lz)] = ROCA; }
        (m, c)
    }
    #[test]
    fn la_lava_se_esparce_y_se_detiene() {
        let (mut m, c) = listo();
        m.poner(&[(c, LAVA)]);
        for _ in 0..60 { m.fluir_lava(0.5); }
        let n = (-9..=9).flat_map(|z| (-9..=9).map(move |x| (x, z))).filter(|(x, z)| m.leer(c[0] + x, 120, c[2] + z) == LAVA).count();
        assert_eq!(n, 41, "rombo de alcance 4"); // 1+4+8+12+16
        assert!(m.lava.is_empty());
    }
    #[test]
    fn los_cultivos_crecen_y_se_caen_sin_suelo() {
        use crate::muebles::*;
        let (mut m, c) = listo();
        let mut z = Azar::nuevo(5);
        m.poner(&[(c, semilla(PAPA).unwrap())]);
        assert_eq!((etapa(m.leer(c[0], c[1], c[2])), m.matas.len()), (Some(0), 1));
        for _ in 0..3000 { m.crecer(2.0, &mut z); }
        assert_eq!((etapa(m.leer(c[0], c[1], c[2])), cosecha(m.leer(c[0], c[1], c[2]))), (Some(3), Some(PAPA)));
        m.crecer(2.0, &mut z); assert!(m.matas.is_empty());
        m.poner(&[([c[0], c[1] - 1, c[2]], AIRE)]);
        assert_eq!(m.leer(c[0], c[1], c[2]), AIRE);
    }
    #[test]
    fn lava_con_agua_hace_piedra() {
        let (mut m, c) = listo();
        m.poner(&[([c[0] + 3, c[1], c[2]], AGUA), (c, LAVA)]);
        for _ in 0..60 { m.fluir_lava(0.5); }
        assert_eq!(m.leer(c[0] + 2, c[1], c[2]), BASALTO);
        assert!(!m.vapor.is_empty() && m.leer(c[0], c[1], c[2]) == LAVA);
        m.poner(&[([c[0] + 1, c[1] + 1, c[2]], AIRE), ([c[0], c[1] + 1, c[2]], AGUA)]); m.lava.push_back((c, 4));
        for _ in 0..10 { m.fluir_lava(0.5); }
        assert_eq!(m.leer(c[0], c[1], c[2]), OBSIDIANA);
    }
}
