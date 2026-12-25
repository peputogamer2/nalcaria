//! Achicar y agrandar: maquetas (bloques y circuitos en miniatura), el encogedor y el tamaño de los seres.
use crate::{bloques::*, cobre::{parte, Cobre, Dato, Entorno, Suceso}, mundo::Mundo, muebles::{self, cara_frente, familia, F, GIRO}, objetos::Modelos, fauna::VSer};
use puelche::{circuito::{hacia, Parte, Pos, CARAS}, prelude::*};
use std::collections::HashMap;

pub const TAMANOS: [f32; 5] = [0.25, 0.5, 1.0, 2.0, 4.0];
/// El tamaño que sigue hacia abajo o hacia arriba.
pub fn otro_tamano(t: f32, crece: bool) -> f32 { let i = TAMANOS.iter().position(|k| (k - t).abs() < 0.01).unwrap_or(2); TAMANOS[if crece { (i + 1).min(4) } else { i.saturating_sub(1) }] }
/// Un objeto encogido lleva su tamaño en el estado: 1 es la mitad y 2 un cuarto. De paso, ninguna receta lo confunde con uno entero.
pub fn mini(b: Bloque) -> Option<i32> { if tipo(b) >= HUEVOS || tipo(b) == mueble_maqueta() { return None; } match estado(b) { 1 => Some(2), 2 => Some(1), _ => None } }
pub fn mueble_maqueta() -> Bloque { muebles::mueble(F::Maqueta, 0) }
/// Lo que se puede encoger de a uno.
pub fn encogible(b: Bloque) -> bool { let d = def(b); b != AIRE && !matches!(tipo(b), FUEGO | CIMIENTO | UMBRAL_MINCHE | UMBRAL_CESARES | UMBRAL_CONFIN) && matches!(d.forma, Figura::Cubo | Figura::Hoja | Figura::Vidrio | Figura::Mueble) && muebles::pareja(b).is_none() && !crate::cobre::guarda(b) && !matches!(familia(b), Some((F::Maqueta | F::Brazo | F::Mata | F::Nevada, _))) }

/// Una celda con cosas chicas adentro: 4x4x4 para bloques sueltos, 8x8x8 o 16x16x16 para una construcción entera.
#[derive(Default)]
pub struct Maqueta { pub n: u8, pub v: Vec<Bloque>, /// Bloque que la tapa por fuera; AIRE la deja a la vista.
    pub forro: Bloque, pub dentro: Option<Box<Cobre>> }
impl Clone for Maqueta { fn clone(&self) -> Self { Maqueta::leer(&self.texto()).unwrap_or_default() } }
impl Maqueta {
    pub fn nueva(n: u8, v: Vec<Bloque>, datos: HashMap<Pos, Dato>) -> Maqueta {
        let mut m = Maqueta { n, v, forro: AIRE, dentro: None };
        if n > 4 && m.v.iter().any(|b| parte(*b).is_some_and(|p| !matches!(p, Parte::Pieza { da: 0, .. }))) { let mut c = Cobre { datos, ..Default::default() }; for (i, b) in m.v.iter().enumerate() { if parte(*b).is_some() && !muebles::es(*b, F::Maqueta) { c.alta(m.donde(i), *b, false); } } m.dentro = Some(Box::new(c)); }
        m
    }
    pub fn donde(&self, i: usize) -> Pos { let n = self.n as usize; [(i % n) as i32, (i / n / n) as i32, (i / n % n) as i32] }
    pub fn indice(&self, p: Pos) -> Option<usize> { let n = self.n as i32; p.iter().all(|k| (0..n).contains(k)).then(|| (p[1] * n * n + p[2] * n + p[0]) as usize) }
    pub fn en(&self, p: Pos) -> Bloque { self.indice(p).map_or(AIRE, |i| self.v[i]) }
    /// Por qué caras lee y entrega: las de sus módulos de entrada y de salida.
    pub fn caras(&self) -> (u8, u8) { let mut r = (0, 0); if self.dentro.is_some() { for b in &self.v { match familia(*b) { Some((F::Modulo, 8)) => r.0 |= 1 << (cara_frente(*b) ^ 1), Some((F::Modulo, 9)) => r.1 |= 1 << cara_frente(*b), _ => {} } } } r }
    pub fn andar(&mut self, e: [i32; 6], ent: &Entorno) -> [i32; 6] {
        let (n, v) = (self.n as i32, &self.v); let leer = |p: Pos| if p.iter().all(|k| (0..n).contains(k)) { v[(p[1] * n * n + p[2] * n + p[0]) as usize] } else { AIRE };
        let Some(c) = &mut self.dentro else { return [0; 6] };
        if c.bornes != e { c.bornes = e; for (i, b) in v.iter().enumerate() { if matches!(familia(*b), Some((F::Modulo, 8))) { let n = n as usize; c.c.llamar([(i % n) as i32, (i / n / n) as i32, (i / n % n) as i32], 1); } } }
        c.ent = Entorno { hora: ent.hora, lluvia: ent.lluvia, ..Default::default() }; c.turno(&leer, &|_| 0); c.sucesos.clear(); c.salidas_nuevas.clear(); c.datos_nuevos.clear();
        c.afuera
    }
    pub fn pendiente(&self) -> bool { self.dentro.as_ref().is_some_and(|c| c.c.pendiente()) }
    pub fn vacia(&self) -> bool { self.v.iter().all(|b| *b == AIRE) }
    /// Una línea de texto: tamaño, forro, bloques con repeticiones y los ajustes de sus piezas.
    pub fn texto(&self) -> String {
        let b: Vec<String> = self.v.chunk_by(|a, b| a == b).map(|g| if g.len() > 1 { format!("{}*{}", g[0], g.len()) } else { g[0].to_string() }).collect();
        let d = self.dentro.as_ref().map_or(String::new(), |c| c.a_texto().lines().collect::<Vec<_>>().join("\u{1}")); format!("{};{};{};{}", self.n, self.forro, b.join(","), d)
    }
    pub fn leer(t: &str) -> Option<Maqueta> {
        let mut p = t.splitn(4, ';'); let n: u8 = p.next()?.parse().ok()?; if !matches!(n, 4 | 8 | 16) { return None; } let forro: Bloque = p.next()?.parse().ok()?; let total = (n as usize).pow(3); let mut v = Vec::with_capacity(total);
        for q in p.next()?.split(',') { let (b, k) = match q.split_once('*') { Some((b, k)) => (b.parse::<Bloque>().ok()?, k.parse::<usize>().ok()?), None => (q.parse().ok()?, 1) }; if !muebles::existe(b) || v.len() + k > total { return None; } v.resize(v.len() + k, b); }
        if v.len() != total || !muebles::existe(forro) { return None; }
        let mut datos = HashMap::new(); for l in p.next().unwrap_or("").split('\u{1}').take(4096) { if let Some((p, d)) = crate::cobre::dato_de(l) { datos.insert(p, d); } }
        let mut m = Maqueta::nueva(n, v, datos); m.forro = forro; Some(m)
    }
    /// Girada un cuarto de vuelta, `g` veces.
    pub fn girada(&self, g: u16) -> Maqueta { let mut q = self.clone(); for _ in 0..g & 3 { let n = q.n as i32; let mut v = vec![AIRE; q.v.len()]; let mut datos = HashMap::new(); for i in 0..q.v.len() { let p = q.donde(i); let r = [n - 1 - p[2], p[1], p[0]]; v[(r[1] * n * n + r[2] * n + r[0]) as usize] = girar_bloque(q.v[i], 1); if let Some(d) = q.dentro.as_ref().and_then(|c| c.datos.get(&p)) { datos.insert(r, d.clone()); } } let f = q.forro; q = Maqueta::nueva(q.n, v, datos); q.forro = f; } q }
    /// Cajas llenas, juntando las seguidas: para chocar con ella y para apuntarle.
    pub fn cajas(&self) -> Vec<(Vec3, Vec3, usize)> {
        if self.forro != AIRE { return vec![(Vec3::CERO, v3(1.0, 1.0, 1.0), usize::MAX)]; }
        let n = self.n as usize; let k = 1.0 / n as f32; let mut r = vec![];
        for y in 0..n { for z in 0..n { let mut x = 0; while x < n { let i = y * n * n + z * n + x; if self.v[i] == AIRE { x += 1; continue; } let a = x; while x < n && self.v[y * n * n + z * n + x] != AIRE && (n > 4 || x == a) { x += 1; } r.push((v3(a as f32, y as f32, z as f32) * k, v3(x as f32, y as f32 + 1.0, z as f32 + 1.0) * k, i)); } } }
        r
    }
    /// Dibuja lo de adentro con la esquina de la celda en `o`.
    pub fn dibujar(&self, mo: &mut Modelos, s: &mut Vec<VSer>, o: Vec3, luz: f32, foco: f32) {
        if self.forro != AIRE { let (m, _) = mo.de(self.forro); crate::objetos::poner(s, &m, &Mat4::trasladar(o + v3(0.5, 0.5, 0.5)), &Mat4::IDENTIDAD, luz, foco); return; }
        let n = self.n as i32; let k = 1.0 / n as f32; let opaca = |p: Pos| opaco(self.en(p));
        let mut hecho = vec![false; self.v.len()];
        for i in 0..self.v.len() {
            let b = self.v[i]; if b == AIRE || hecho[i] { continue; } let p = self.donde(i);
            // en las de bloques sueltos, dos por lado del mismo bloque son uno de medio tamaño
            let l = if n == 4 && p.iter().all(|k| k % 2 == 0) && (0..8).all(|q| self.en([p[0] + (q & 1), p[1] + (q >> 1 & 1), p[2] + (q >> 2)]) == b) { for q in 0..8 { hecho[self.indice([p[0] + (q & 1), p[1] + (q >> 1 & 1), p[2] + (q >> 2)]).unwrap()] = true; } 2 } else { 1 };
            if n > 4 && (0..6).all(|c| opaca(hacia(p, c))) { continue; }
            let e = k * l as f32; let base = o + v3(p[0] as f32, p[1] as f32, p[2] as f32) * k;
            if def(b).forma == Figura::Mueble { let ps: Vec<muebles::Pieza>; let (ps, g): (&[muebles::Pieza], u16) = if muebles::es(b, F::Cable) { let une = (0..6).filter(|c| muebles::cable_une(b, self.en(hacia(p, *c)), *c)).fold(0u8, |a, c| a | 1 << c); (muebles::cableado(b, une), 0) } else if muebles::es(b, F::Led) { let c = self.dentro.as_ref().map_or(0, |c| c.c.alrededor(p)); cubo(s, base, e, crate::cobre::color(c), c > 0); continue; } else { ps = muebles::piezas(muebles::visto(b, |dx, dz| self.en([p[0] + dx, p[1], p[2] + dz]))).0.to_vec(); (&ps, muebles::piezas(b).1) };
                piezas(s, ps, g, base, e, luz, foco, self.dentro.as_ref().and_then(|c| c.c.cable(p)).filter(|v| v.1 != 0).map(|v| brillo_cable(v.0)));
            } else { let (m, _) = mo.de(b); crate::objetos::poner(s, &m, &(Mat4::trasladar(base + v3(0.5, 0.5, 0.5) * e) * Mat4::escalar(v3(e, e, e))), &Mat4::IDENTIDAD, luz, foco); }
        }
    }
}
/// Color de un cable con corriente.
pub fn brillo_cable(c: u8) -> Color { Color::hex([0xffb060, 0xff5040, 0x50a0ff, 0xffe050, 0x60ff70, 0xffffff, 0xc080ff][c as usize % 7]) }
/// Cubo que alumbra por sí solo.
pub fn cubo(s: &mut Vec<VSer>, o: Vec3, e: f32, c: Color, brilla: bool) { for (n, u, w) in crate::fauna::CARAS3 { for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { s.push(VSer { p: o + v3(0.5, 0.5, 0.5) * e + (n + u * a + w * b) * (e * 0.5), n, c: c.alfa(if brilla { 1.0 } else { 0.0 }), t: [a, b, if brilla { crate::fauna::pelo::LUZ } else { crate::fauna::pelo::LISO }] }); } } }
/// Cajas de un mueble a cualquier escala. Con `tinte`, brilla entero de ese color.
#[allow(clippy::too_many_arguments)]
pub fn piezas(s: &mut Vec<VSer>, ps: &[muebles::Pieza], g: u16, o: Vec3, e: f32, luz: f32, foco: f32, tinte: Option<Color>) {
    for q in ps { for (cara, (n, vs, uv)) in muebles::caras(q).into_iter().enumerate() {
        let eje = (0..3).find(|i| n[*i] != 0).unwrap(); if (0..3).any(|k| k != eje && q.a[k] == q.b[k]) { continue; }
        let nn = muebles::girar_normal(n, g); let nv = v3(nn[0] as f32, nn[1] as f32, nn[2] as f32);
        for (v, t) in vs.iter().zip(uv) { let w = muebles::girar_punto(*v, g); let p = v3(w[0] as f32, w[1] as f32, w[2] as f32) / 16.0 + nv * (q.sep[cara] as f32 * muebles::SEPARA);
            s.push(match tinte { Some(c) => VSer { p: o + p * e, n: nv, c: c.alfa(1.0), t: [0.0, 0.0, crate::fauna::pelo::LUZ] }, None => VSer { p: o + p * e, n: nv, c: Color::de_vec3(v3(1.0, 1.0, 1.0) * luz).alfa(if q.brilla { 1.0 } else { foco }), t: [t[0] as f32 / 16.0, t[1] as f32 / 16.0, q.t as u32 as f32] } }); }
    } }
}
/// Un bloque girado `g` cuartos de vuelta, como cuando se gira una construcción.
pub fn girar_bloque(b: Bloque, g: u16) -> Bloque { if def(b).forma == Figura::Mueble && matches!(muebles::modo(b), muebles::Modo::Gira | muebles::Modo::Alto | muebles::Modo::Largo) { con_estado(b, estado(b) & !GIRO | (estado(b) + g) & GIRO) } else { b } }

impl Mundo {
    /// Pone o cambia una maqueta, y avisa.
    pub fn poner_maqueta(&mut self, p: Pos, m: Maqueta) {
        if m.vacia() { self.cobre.maquetas.remove(&p); self.poner(&[(p, AIRE)]); self.cobre.maquetas_nuevas.insert(p); self.cobre.version += 1; return; }
        self.cobre.maquetas.insert(p, m); self.cobre.maquetas_nuevas.insert(p); self.cobre.version += 1; let b = mueble_maqueta();
        if self.leer(p[0], p[1], p[2]) != b { self.poner(&[(p, b)]); } else { self.cablear(p, b, false); }
    }
    /// Pone un bloque encogido en el punto `q` del mundo. Devuelve si cupo.
    pub fn poner_mini(&mut self, q: Vec3, b: Bloque) -> bool {
        let Some(l) = mini(b) else { return false }; let p = [q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32]; let ahi = self.leer(p[0], p[1], p[2]);
        let mut m = if muebles::es(ahi, F::Maqueta) { match self.cobre.maquetas.get(&p) { Some(m) if m.n == 4 && m.forro == AIRE => m.clone(), _ => return false } } else if reemplazable(ahi) && !liquido(ahi) { Maqueta { n: 4, v: vec![AIRE; 64], forro: AIRE, dentro: None } } else { return false };
        let s = |v: f32| (((v - v.floor()) * 4.0) as i32).clamp(0, 3) / l * l; let e = [s(q.x), s(q.y), s(q.z)]; let celdas: Vec<usize> = (0..l * l * l).filter_map(|i| m.indice([e[0] + i % l, e[1] + i / l % l, e[2] + i / l / l])).collect();
        if celdas.iter().any(|i| m.v[*i] != AIRE) { return false; } for i in celdas { m.v[i] = tipo(b); } self.poner_maqueta(p, m); true
    }
    /// El bloquecito de una maqueta que está en la celda chica `i`: qué es, y las celdas que ocupa.
    pub fn mini_en(&self, p: Pos, i: usize) -> Option<(Bloque, Vec<usize>)> {
        let m = self.cobre.maquetas.get(&p)?; if m.n != 4 { return None; } let b = *m.v.get(i)?; if b == AIRE { return None; } let q = m.donde(i); let e = [q[0] / 2 * 2, q[1] / 2 * 2, q[2] / 2 * 2];
        let l: Vec<usize> = (0..8).filter_map(|k| m.indice([e[0] + (k & 1), e[1] + (k >> 1 & 1), e[2] + (k >> 2)])).collect(); if l.iter().all(|k| m.v[*k] == b) { Some((con_estado(b, 1), l)) } else { Some((con_estado(b, 2), vec![i])) }
    }
    pub fn quitar_mini(&mut self, p: Pos, i: usize) -> Option<Bloque> { let (b, l) = self.mini_en(p, i)?; let mut m = self.cobre.maquetas.get(&p)?.clone(); for k in l { m.v[k] = AIRE; } self.poner_maqueta(p, m); Some(b) }
    /// Dispara el encogedor a un bloque. `sub` es la celda chica a la que se apuntó, si era una maqueta. Devuelve si pasó algo.
    pub fn cambiar_tamano(&mut self, p: Pos, sub: usize, punto: Vec3, crece: bool) -> Result<(), &'static str> {
        let b = self.leer(p[0], p[1], p[2]);
        if muebles::es(b, F::Maqueta) {
            let Some(m) = self.cobre.maquetas.get(&p) else { return Err("Está vacía") }; if m.n != 4 { return if crece { self.agrandar_zona(p) } else { Err("Esta maqueta ya está encogida al máximo") }; }
            let Some((q, l)) = self.mini_en(p, sub) else { return Err("Apunta a uno de los bloques chicos") }; let mut m = m.clone(); let e = m.donde(l[0]);
            match (mini(q), crece) {
                (Some(2), false) => { for k in &l[1..] { m.v[*k] = AIRE; } self.poner_maqueta(p, m); }
                (Some(1), true) => { let e = [e[0] / 2 * 2, e[1] / 2 * 2, e[2] / 2 * 2]; let l: Vec<usize> = (0..8).filter_map(|k| m.indice([e[0] + (k & 1), e[1] + (k >> 1 & 1), e[2] + (k >> 2)])).collect(); if l.iter().any(|k| m.v[*k] != AIRE && m.v[*k] != tipo(q)) || l.iter().filter(|k| m.v[**k] != AIRE).count() > 1 { return Err("No tiene espacio para crecer"); } for k in l { m.v[k] = tipo(q); } self.poner_maqueta(p, m); }
                (Some(2), true) => { if m.v.iter().enumerate().any(|(i, b)| *b != AIRE && !l.contains(&i)) { return Err("No tiene espacio para crecer"); } self.cobre.maquetas.remove(&p); self.cobre.maquetas_nuevas.insert(p); self.poner(&[(p, muebles::nuevo(tipo(q), 0))]); }
                _ => return Err("Más chico no se puede"),
            } return Ok(());
        }
        if crece { return Err("Los bloques enteros no crecen más"); } if !encogible(b) { return Err("Eso no se puede encoger de a uno: usa la máquina encogedora"); }
        self.cobre.datos.remove(&p); self.poner(&[(p, AIRE)]); let dentro = v3(p[0] as f32, p[1] as f32, p[2] as f32); let k = punto - dentro; let k = v3(k.x.clamp(0.01, 0.99), 0.01, k.z.clamp(0.01, 0.99)); if self.poner_mini(dentro + k, con_estado(tipo(b), 1)) { Ok(()) } else { Err("No se pudo encoger") }
    }
    /// Esquina de la zona que toma la máquina encogedora: un cubo de `n` por lado, delante de su boca y apoyado a su misma altura.
    pub fn zona_de(&self, p: Pos, n: i32) -> Pos { let b = self.leer(p[0], p[1], p[2]); let k = cara_frente(b); let d = CARAS[k]; let m = |i: usize| match d[i] { 1 => p[i] + 1, -1 => p[i] - n, _ => if i == 1 { p[i] } else { p[i] - n / 2 } }; [m(0), m(1), m(2)] }
    /// La máquina encogedora: junta toda la zona en una maqueta frente a su boca, o la devuelve a su tamaño si ya hay una.
    pub fn encoger_zona(&mut self, p: Pos) {
        let k = cara_frente(self.leer(p[0], p[1], p[2])); let f = hacia(p, k); let d = self.cobre.dato(p, self.leer(p[0], p[1], p[2])); let n = if d.n >= 16 { 16 } else { 8 };
        let r = if self.cobre.maquetas.get(&f).is_some_and(|m| m.n > 4) { self.agrandar(f, self.zona_de(p, self.cobre.maquetas[&f].n as i32)) } else { self.juntar(self.zona_de(p, n), n, f) };
        match r { Ok(()) => { self.cobre.sucesos.push(Suceso::Polvo(f)); self.cobre.sucesos.push(Suceso::Dice(p, String::new())); } Err(t) => self.cobre.sucesos.push(Suceso::Dice(p, t.into())) }
    }
    /// Lo que hay en una zona cúbica, con los ajustes de sus piezas.
    pub fn copiar_zona(&self, o: Pos, n: i32) -> (Vec<Bloque>, HashMap<Pos, Dato>) { let mut v = Vec::with_capacity((n * n * n) as usize); let mut datos = HashMap::new(); for y in 0..n { for z in 0..n { for x in 0..n { let q = [o[0] + x, o[1] + y, o[2] + z]; v.push(self.leer(q[0], q[1], q[2])); if let Some(d) = self.cobre.datos.get(&q) { datos.insert([x, y, z], d.clone()); } } } } (v, datos) }
    fn juntar(&mut self, o: Pos, n: i32, f: Pos) -> Result<(), &'static str> {
        let (mut v, datos) = self.copiar_zona(o, n); let mut borra = vec![];
        for (i, b) in v.iter_mut().enumerate() { let q = [o[0] + i as i32 % n, o[1] + i as i32 / n / n, o[2] + i as i32 / n % n]; if *b == AIRE { continue; } if !self.cargada(q[0], q[2]) || def(*b).dureza < 0.0 || tipo(*b) == CIMIENTO || crate::cobre::guarda(*b) || muebles::es(*b, F::Maqueta) || crate::tronadura::fuerza(*b) > 0.0 || matches!(tipo(*b), UMBRAL_MINCHE | UMBRAL_CESARES | UMBRAL_CONFIN) { return Err("Adentro hay algo que no se puede encoger: baúles, explosivos u otra maqueta"); } if liquido(*b) || tipo(*b) == FUEGO { return Err("Saca primero el agua, la lava o el fuego"); } borra.push((q, AIRE)); }
        if borra.is_empty() { return Err("No hay nada que encoger delante de la máquina"); }
        for (q, _) in &borra { self.cobre.datos.remove(q); } self.poner(&borra); let m = Maqueta::nueva(n as u8, v, datos); self.poner_maqueta(f, m); Ok(())
    }
    fn agrandar(&mut self, f: Pos, o: Pos) -> Result<(), &'static str> {
        let Some(m) = self.cobre.maquetas.get(&f) else { return Err("No hay maqueta") }; let n = m.n as i32; let mut w = vec![];
        for (i, b) in m.v.iter().enumerate() { if *b == AIRE { continue; } let q = m.donde(i); let q = [o[0] + q[0], o[1] + q[1], o[2] + q[2]]; let ahi = self.leer(q[0], q[1], q[2]); if !(1..crate::genera::ALTO as i32 - 1).contains(&q[1]) || !self.cargada(q[0], q[2]) || (q != f && !reemplazable(ahi)) { return Err("No hay espacio para devolverla a su tamaño"); } w.push((q, *b)); }
        let datos: Vec<(Pos, Dato)> = m.dentro.as_ref().map_or(vec![], |c| c.datos.iter().map(|(p, d)| ([o[0] + p[0], o[1] + p[1], o[2] + p[2]], d.clone())).collect()); let _ = n;
        self.cobre.maquetas.remove(&f); self.cobre.maquetas_nuevas.insert(f); self.poner(&[(f, AIRE)]); for (p, d) in datos { self.cobre.datos.insert(p, d); self.cobre.datos_nuevos.insert(p); } self.poner(&w); Ok(())
    }
    /// Con el encogedor de mano, la maqueta crece alrededor de donde está.
    fn agrandar_zona(&mut self, p: Pos) -> Result<(), &'static str> { let n = self.cobre.maquetas.get(&p).map_or(8, |m| m.n as i32); self.agrandar(p, [p[0] - n / 2, p[1], p[2] - n / 2]) }
    /// Guarda una maqueta en la bodega del mundo y devuelve el objeto que la representa. La misma maqueta siempre es el mismo objeto.
    pub fn a_objeto(&mut self, m: &Maqueta) -> (Bloque, u16) { let t = m.texto(); let mut l = self.bodega.lock().unwrap(); let i = match l.iter().position(|q| *q == t) { Some(i) => i, None if l.len() < 3100 => { l.push(t); l.len() - 1 } None => 0 }; (con_estado(mueble_maqueta(), (i / 99) as u16), (i % 99) as u16 + 1) }
    pub fn bodega_llena(&self) -> bool { self.bodega.lock().unwrap().len() >= 3100 }
    pub fn de_objeto(&self, b: Bloque, n: u16) -> Option<Maqueta> { self.bodega.lock().unwrap().get(estado(b) as usize * 99 + n.max(1) as usize - 1).and_then(|t| Maqueta::leer(t)) }
    pub fn maquetas_a_texto(&self) -> String { let mut v: Vec<_> = self.cobre.maquetas.iter().collect(); v.sort_by_key(|q| *q.0); v.into_iter().map(|(p, m)| format!("{} {} {} {}\n", p[0], p[1], p[2], m.texto())).collect() }
    pub fn bodega_a_texto(&self) -> String { self.bodega.lock().unwrap().iter().map(|t| format!("{t}\n")).collect() }
    pub fn maquetas_de_texto(&mut self, t: &str) { for l in t.lines() { let v: Vec<&str> = l.splitn(4, ' ').collect(); let n = |i: usize| v.get(i).and_then(|t| t.parse::<i32>().ok()); if let (Some(x), Some(y), Some(z), Some(m)) = (n(0), n(1), n(2), v.get(3).and_then(|t| Maqueta::leer(t))) { self.cobre.maquetas.insert([x, y, z], m); } } }
}
