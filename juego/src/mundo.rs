//! Mundo infinito: carga y descarga columnas alrededor del jugador usando varios hilos.
use crate::{bloques::*, genera::*, guardado, inventario::{Pila, COFRE}, malla::*, muebles};
use puelche::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{mpsc::*, Arc};

pub type Col = (i32, i32);
pub const VERTICE: &[Atributo] = &[Atributo::U32(2)];
pub const VERTICE_M: &[Atributo] = &[Atributo::U32(3)];
pub struct MallaCol { pub mueble: Option<Malla>, pub tm: [Tramo; SECCIONES], pub to: [Tramo; SECCIONES], pub solido: Option<Malla>, pub agua: Option<Malla>, pub ts: [Tramo; SECCIONES], pub th: [Tramo; SECCIONES], pub tf: [Tramo; SECCIONES], pub ta: [Tramo; SECCIONES], pub oscura: [bool; SECCIONES] }
struct Columnas { b: Arc<Bloques>, tinte: Arc<[u16; 256]>, bioma: [Bioma; 256], modificada: bool, sucia: bool, version: u32, pedida: u32, lista: u32, malla: Option<MallaCol>, nacio: f32 }
/// Suelta el aire de arriba: ahorra más de la mitad de la memoria.
fn recortar(b: &mut Bloques) { let n = b.iter().rposition(|q| *q != AIRE).map_or(1, |i| i / 256 + 1); b.truncate(n * 256); b.shrink_to_fit(); }

enum Listo { Columna(Col, Box<Columna>, bool), Malla(Col, u32, u32, Box<Triangulos>) }
struct Grupo { faltan: usize, partes: Vec<(Col, u32, Box<Triangulos>)> }

pub struct Mundo { /// Muebles del mundo que ya se abrieron: no se vuelven a llenar.
    pub saqueados: std::collections::HashSet<[i32; 3]>,
    pub gen: Arc<Generador>, pub dir: Option<PathBuf>, cols: HashMap<Col, Columnas>, en_camino: HashSet<Col>, tx: Sender<Listo>, rx: Receiver<Listo>, tareas: Tareas,
    pub radio: i32, espiral: Vec<Col>, grupos: HashMap<u32, Grupo>, sig_grupo: u32, mallas_en_camino: usize, pub citas: crate::fluidos::Citas, pub mechas: crate::tronadura::Mechas,
    /// Siembras que todavía crecen.
    pub matas: HashSet<[i32; 3]>, reloj_matas: f32,
    /// Lo guardado en baúles, roperos y demás.
    pub cofres: HashMap<[i32; 3], [Pila; COFRE]>,
    /// Lugares donde la lava tocó agua: vapor y chirrido.
    pub vapor: Vec<[i32; 3]>, pub tiempo: f32,
    /// El servidor no arma mallas; el cliente no genera ni guarda, y pide las columnas que le faltan.
    pub mudo: bool, pub remoto: bool, pub pedidos: Vec<Col>, /// Cambios hechos desde la última vez, para contarlos por la red.
    pub cambios: Option<Vec<([i32; 3], Bloque)>>, /// Mientras está puesto, nadie cambia nada.
    pub quieto: bool, /// Si el fuego se contagia, y si está lloviendo.
    pub propaga: bool, pub lluvia: bool, /// Circuitos, maquetas y sus ajustes.
    pub cobre: crate::cobre::Cobre, /// Maquetas que andan en bolsas y baúles, como texto.
    pub bodega: Arc<std::sync::Mutex<Vec<String>>>, /// Baúles que cambió una máquina.
    pub cofres_nuevos: HashSet<[i32; 3]>,
}
fn partir(x: i32, z: i32) -> (Col, usize, usize) { ((x >> 4, z >> 4), (x & 15) as usize, (z & 15) as usize) }

impl Mundo {
    pub fn nuevo(semilla: u64, version: u32, dir: Option<PathBuf>, radio: i32) -> Mundo {
        let (tx, rx) = channel();
        let mut m = Mundo { saqueados: Default::default(), gen: Arc::new(Generador::con_version(semilla, version)), dir, cols: HashMap::new(), en_camino: HashSet::new(), tx, rx, tareas: Tareas::nuevas(0), radio: 0, espiral: vec![], grupos: HashMap::new(), sig_grupo: 1, mallas_en_camino: 0, citas: Default::default(), mechas: Default::default(), vapor: vec![], tiempo: 0.0, propaga: true, lluvia: false, cobre: Default::default(), bodega: Default::default(), cofres_nuevos: Default::default(), cofres: HashMap::new(), matas: HashSet::new(), reloj_matas: 0.0, mudo: false, remoto: false, pedidos: vec![], cambios: None, quieto: false };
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
    /// Bajo la última capa de cimiento no hay nada: es el vacío. Lo que aún no carga se considera sólido, para no caerse.
    pub fn leer(&self, x: i32, y: i32, z: i32) -> Bloque {
        if y < 0 { return AIRE; }
        if y >= ALTO as i32 { return AIRE; }
        let (c, lx, lz) = partir(x, z);
        self.cols.get(&c).map_or(CIMIENTO, |q| q.b.get(indice(lx, y as usize, lz)).copied().unwrap_or(AIRE))
    }
    /// Cajas sólidas entre dos esquinas, con la forma real de cada bloque.
    pub fn solidos(&self, a: Vec3, b: Vec3, v: &mut Vec<Solido>) {
        let r = |a: f32, b: f32| (a - 1e-3).floor() as i32..=(b + 1e-3).floor() as i32;
        for y in (a.y - 0.6).floor() as i32..=b.y.floor() as i32 { for z in r(a.z, b.z) { for x in r(a.x, b.x) { let q = self.leer(x, y, z); if muebles::es(q, muebles::F::Maqueta) { if let Some(m) = self.cobre.maquetas.get(&[x, y, z]) { let o = v3(x as f32, y as f32, z as f32); v.extend(m.cajas().into_iter().map(|c| Solido { min: o + c.0, max: o + c.1 })); } } else if q != AIRE { muebles::solidos(q, [x, y, z], |dx, dz| self.leer(x + dx, y, z + dz), v); } } } }
    }
    pub fn toca(&self, c: &Caja) -> bool { let (a, b) = (c.min(), c.max()); let mut v = vec![]; self.solidos(a, b, &mut v); v.iter().any(|s| s.toca(a, b)) }
    pub fn cargada(&self, x: i32, z: i32) -> bool { self.cols.contains_key(&(x >> 4, z >> 4)) }
    pub fn bioma(&self, x: i32, z: i32) -> Bioma { let (c, lx, lz) = partir(x, z); self.cols.get(&c).map_or(Bioma::Pradera, |q| q.bioma[lz * 16 + lx]) }
    /// Primera altura libre mirando desde arriba.
    pub fn superficie(&self, x: i32, z: i32) -> i32 { { let (c, lx, lz) = partir(x, z); let Some(q) = self.cols.get(&c) else { return ALTO as i32 }; (0..(q.b.len() / 256) as i32).rev().find(|y| { let b = q.b[indice(lx, *y as usize, lz)]; b != AIRE && (solido(b) || liquido(b)) }) }.map_or(0, |y| y + 1) }

    /// Cambia bloques y rehace solo lo afectado. Todo el lote aparece en el mismo cuadro.
    pub fn poner(&mut self, cambios: &[([i32; 3], Bloque)]) {
        if self.quieto { return; }
        let mut cables = vec![];
        if let Some(v) = &mut self.cambios { v.extend_from_slice(cambios); }
        let (mut juntas, mut cerca) = (HashSet::new(), HashSet::new());
        for &([x, y, z], b) in cambios {
            if !(0..ALTO as i32 - 1).contains(&y) { continue; }
            let (c, lx, lz) = partir(x, z);
            let Some(q) = self.cols.get_mut(&c) else { continue };
            let i = indice(lx, y as usize, lz);
            if q.b.get(i).copied().unwrap_or(AIRE) == b { continue; }
            let v = Arc::make_mut(&mut q.b);
            if v.len() < i + 512 { v.resize((i / 256 + 2) * 256, AIRE); }
            let talado = crate::fluidos::tronco(v[i]) && !crate::fluidos::tronco(b);
            v[i] = b;
            // una planta no queda flotando
            if !muebles::sostiene(b) && (def(v[i + 256]).forma == Figura::Planta || muebles::es(v[i + 256], muebles::F::Mata)) && v[i + 256] != HUIRO { v[i + 256] = AIRE; }
            q.modificada = true; q.sucia = true;
            for dz in -1..=1 { for dx in -1..=1 {
                let borde = |d: i32, l: usize| d == 0 || (d < 0 && l == 0) || (d > 0 && l == 15);
                if borde(dx, lx) && borde(dz, lz) { juntas.insert((c.0 + dx, c.1 + dz)); }
                cerca.insert((c.0 + dx, c.1 + dz)); // la luz llega hasta 15 bloques: siempre dentro de las vecinas
            } }
            cables.push(([x, y, z], b));
            if muebles::etapa(b).is_some_and(|e| e < 3) { self.matas.insert([x, y, z]); }
            if talado { self.citas.talados.push([x, y, z]); }
            self.citar([x, y, z]);
            // un explosivo prendido trae su mecha, venga de la mano o de la red
            if crate::tronadura::fuerza(b) > 0.0 && estado(b) & muebles::ACTIVO > 0 && !self.mechas.v.iter().any(|m| m.0 == [x, y, z]) { self.mechas.v.push(([x, y, z], 4.0)); }
        }
        for (p, b) in cables { self.cablear(p, b, false); }
        if self.mudo { return; }
        for c in &cerca { if let Some(q) = self.cols.get_mut(c) { q.version += 1; } }
        let v: Vec<Col> = juntas.iter().copied().filter(|c| self.completa(*c)).collect();
        let g = self.sig_grupo;
        self.sig_grupo += 1;
        if !v.is_empty() { self.grupos.insert(g, Grupo { faltan: v.len(), partes: vec![] }); }
        for c in v { self.pedir_malla(c, 1_000_000, g); }
        for c in cerca { if !juntas.contains(&c) && self.completa(c) { self.pedir_malla(c, 900_000, 0); } }
    }
    /// Los cultivos crecen solos; cerca del agua, el doble de rápido.
    pub fn crecer(&mut self, dt: f32, z: &mut Azar) {
        if self.remoto { return; }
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
            // la tierra arada rinde el doble, y con agua cerca otro tanto
            let arada = self.leer(p[0], p[1] - 1, p[2]) == SURCO;
            if z.suerte(if agua { 1.0 } else { 0.5 } * if arada { 1.0 } else { 0.6 }) { v.push((*p, muebles::en_etapa(b, e + 1))); }
        }
        for p in fuera { self.matas.remove(&p); }
        if !v.is_empty() { self.poner(&v); }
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
        if self.remoto { self.citas.olvidar(); } else { self.fluir(dt); }
        self.latir(dt);
        self.arder(dt);
        let centro = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32);
        // Recibir trabajo terminado, con tope de tiempo para no trabar la imagen.
        let t0 = std::time::Instant::now();
        while t0.elapsed().as_micros() < 3000 {
            let Ok(l) = self.rx.try_recv() else { break };
            match l {
                Listo::Columna(c, k, modificada) => {
                    self.en_camino.remove(&c);
                    let k = *k;
                    self.meter(c, k, modificada);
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
        let cupo = if self.remoto { 28 } else { self.tareas.hilos() * 4 };
        let r2 = self.radio * self.radio;
        for i in 0..self.espiral.len() {
            let d = self.espiral[i];
            let c = (centro.0 + d.0, centro.1 + d.1);
            let dist = d.0 * d.0 + d.1 * d.1;
            match self.cols.get(&c) {
                None => if self.en_camino.len() < cupo && self.en_camino.insert(c) {
                    if self.remoto { self.pedidos.push(c); } else {
                    let (g, tx, dir) = (self.gen.clone(), self.tx.clone(), self.dir.clone());
                    self.tareas.enviar(-dist, move || {
                        let mut k = g.columna(c.0, c.1);
                        let guardada = dir.and_then(|d| guardado::leer_columna(&d, c));
                        let m = guardada.is_some();
                        if let Some(b) = guardada { k.b = b; for q in k.b.iter_mut() { if *q == HUEVO { *q = AIRE; } } /* antes las gallinas los dejaban puestos como flores */ } crate::fluidos::afirmar(&mut k.b);
                        recortar(&mut k.b);
                        let _ = tx.send(Listo::Columna(c, Box::new(k), m));
                    }); }
                },
                Some(q) => if q.pedida < q.version && dist <= r2 && self.mallas_en_camino < cupo && self.completa(c) { self.pedir_malla(c, 10 - dist, 0); }
            }
            if self.en_camino.len() >= cupo && self.mallas_en_camino >= cupo { break; }
        }
        // Soltar lo lejano, guardando antes si fue modificado.
        let lim = (self.radio + 4) * (self.radio + 4);
        let lejos: Vec<Col> = self.cols.keys().copied().filter(|c| { let (x, z) = (c.0 - centro.0, c.1 - centro.1); x * x + z * z > lim }).collect();
        for c in lejos { let q = self.cols.remove(&c).unwrap(); if q.sucia { self.guardar_col(c, &q.b); } self.cobre.olvidar_columna(c); }
        if self.remoto { let l = self.radio + 5; self.en_camino.retain(|c| (c.0 - centro.0).abs() <= l && (c.1 - centro.1).abs() <= l); }
    }
    /// Servidor: carga alrededor de todos y suelta lo que quedó lejos de todos. No arma mallas.
    pub fn atender(&mut self, v: &[Vec3], dt: f32) {
        self.tiempo += dt;
        self.fluir(dt); self.latir(dt); self.arder(dt); self.vapor.clear();
        while let Ok(l) = self.rx.try_recv() { if let Listo::Columna(c, k, modificada) = l { self.en_camino.remove(&c); self.meter(c, *k, modificada); } }
        let centros: Vec<Col> = v.iter().map(|p| ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32)).collect();
        let cupo = self.tareas.hilos() * 6;
        'fuera: for d in &self.espiral { for o in &centros {
            if self.en_camino.len() >= cupo { break 'fuera; }
            let c = (o.0 + d.0, o.1 + d.1);
            if self.cols.contains_key(&c) || !self.en_camino.insert(c) { continue; }
            let (g, tx, dir) = (self.gen.clone(), self.tx.clone(), self.dir.clone());
            self.tareas.enviar(-(d.0 * d.0 + d.1 * d.1), move || { let mut k = g.columna(c.0, c.1); let guardada = dir.and_then(|d| guardado::leer_columna(&d, c)); let m = guardada.is_some(); if let Some(b) = guardada { k.b = b; for q in k.b.iter_mut() { if *q == HUEVO { *q = AIRE; } } /* antes las gallinas los dejaban puestos como flores */ } crate::fluidos::afirmar(&mut k.b); recortar(&mut k.b); let _ = tx.send(Listo::Columna(c, Box::new(k), m)); });
        } }
        let l = self.radio + 3;
        let lejos: Vec<Col> = self.cols.keys().copied().filter(|c| centros.iter().all(|o| (c.0 - o.0).abs() > l || (c.1 - o.1).abs() > l)).collect();
        for c in lejos { let q = self.cols.remove(&c).unwrap(); if q.sucia { self.guardar_col(c, &q.b); } self.cobre.olvidar_columna(c); }
    }
    fn meter(&mut self, c: Col, k: Columna, modificada: bool) {
        if modificada { for (i, q) in k.b.iter().enumerate() { if muebles::etapa(*q).is_some_and(|e| e < 3) { self.matas.insert([c.0 * 16 + (i % 16) as i32, (i / 256) as i32, c.1 * 16 + (i / 16 % 16) as i32]); } } }
        let b = Arc::new(k.b); let b2 = b.clone();
        self.cols.insert(c, Columnas { b, tinte: Arc::new(k.tinte), bioma: k.bioma, modificada, sucia: false, version: 1, pedida: 0, lista: 0, malla: None, nacio: 0.0 });
        self.cablear_columna(c, &b2);
    }
    pub fn empacada(&self, c: Col) -> Option<Vec<u8>> { let q = self.cols.get(&c)?; Some(crate::protocolo::empacar(&q.b, &q.tinte, &q.bioma.map(|b| b as u8))) }
    /// Cliente: entra una columna que mandó el servidor. Si ya estaba, se reemplaza y se rehace su malla.
    pub fn llega(&mut self, c: Col, d: &[u8]) {
        self.en_camino.remove(&c);
        let Some((b, tinte, bio)) = crate::protocolo::desempacar(d, ALTO) else { return };
        let k = Columna { b, tinte, bioma: bio.map(Bioma::de) };
        self.meter(c, k, false);
    }
    /// Cambios que vienen del servidor: se aplican sin volver a contarlos.
    pub fn poner_de_red(&mut self, v: &[([i32; 3], Bloque)]) { let c = self.cambios.take(); self.poner(v); self.cambios = c; }
    #[cfg(test)]
    pub fn cargar_sin_dibujar(&mut self, p: Vec3) {
        while let Ok(l) = self.rx.try_recv() { if let Listo::Columna(c, k, m) = l { self.en_camino.remove(&c); self.cols.insert(c, Columnas { b: Arc::new(k.b), tinte: Arc::new(k.tinte), bioma: k.bioma, modificada: m, sucia: false, version: 1, pedida: 1, lista: 0, malla: None, nacio: 0.0 }); } }
        for i in 0..self.espiral.len() { let d = self.espiral[i]; let c = ((p.x as i32 >> 4) + d.0, (p.z as i32 >> 4) + d.1); if !self.cols.contains_key(&c) && self.en_camino.insert(c) { let (g, tx) = (self.gen.clone(), self.tx.clone()); self.tareas.enviar(0, move || { let _ = tx.send(Listo::Columna(c, Box::new(g.columna(c.0, c.1)), false)); }); } }
    }
    fn guardar_col(&self, c: Col, b: &[Bloque]) { if let Some(d) = &self.dir { if let Err(e) = guardado::guardar_columna(d, c, b) { eprintln!("No se pudo guardar la columna {c:?}: {e}"); } } }
    pub fn guardar(&mut self) {
        // solo lo que cambió desde la última vez
        let v: Vec<Col> = self.cols.iter().filter(|q| q.1.sucia).map(|q| *q.0).collect();
        for c in v { self.guardar_col(c, &self.cols[&c].b); self.cols.get_mut(&c).unwrap().sucia = false; }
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
pub mod pruebas {
    use super::*;
    pub fn listo() -> (Mundo, [i32; 3]) {
        let mut m = Mundo::nuevo(777, VERSION, None, 3);
        let p = m.gen.inicio();
        for _ in 0..600 { m.cargar_sin_dibujar(p); std::thread::sleep(std::time::Duration::from_millis(2)); if m.estado().0 > 25 { break; } }
        let c = [p.x as i32, 120, p.z as i32];
        let v: Vec<_> = (-9..=9).flat_map(|z| (-9..=9).map(move |x| ([c[0] + x, 119, c[2] + z], ROCA))).collect();
        for q in v { let (co, lx, lz) = partir(q.0[0], q.0[2]); Arc::make_mut(&mut m.cols.get_mut(&co).unwrap().b)[indice(lx, 119, lz)] = ROCA; }
        (m, c)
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
}
