//! Explosivos del juego: mecha, onda y cráter. El resultado sale solo del lugar, la fuerza y el mundo,
//! así el servidor manda una línea y todos ven el mismo hoyo.
use crate::{bloques::*, enemigos::Recibido, fauna::Fauna, mundo::Mundo, muebles};
use puelche::prelude::*;

/// Fuerza de cada una; 4 es la de la dinamita de Minecraft.
pub fn fuerza(b: Bloque) -> f32 { match tipo(b) { TRONADURA => 4.0, TRONADURA_CHUQUI => 11.0, FURIA_CHERUFE => 44.0, _ => 0.0 } }
pub struct Onda { c: Vec3, fuerza: f32, r: f32, antes: f32 }
#[derive(Default)]
pub struct Mechas { pub v: Vec<([i32; 3], f32)>, pub ondas: Vec<Onda>, /// Recién reventadas: lugar y fuerza.
    pub estallidos: Vec<(Vec3, f32)> }
/// Cuánto aguanta un bloque la explosión.
fn resiste(b: Bloque) -> f32 {
    match tipo(b) { AIRE => 0.0, CIMIENTO | OBSIDIANA | UMBRAL_MINCHE | UMBRAL_CESARES => 9999.0, AGUA | LAVA => 100.0,
        _ => { let d = def(b); match d.mat { Material::Piedra => 6.0, Material::Metal => 6.0, Material::Madera => 2.5, Material::Vidrio => 0.3, Material::Hojas => 0.2, _ => 0.5 } } }
}
impl Mundo {
    /// Enciende la mecha de un explosivo puesto.
    pub fn encender(&mut self, c: [i32; 3], t: f32) { let b = self.leer(c[0], c[1], c[2]); if fuerza(b) == 0.0 || self.mechas.v.iter().any(|m| m.0 == c) { return; } self.mechas.v.push((c, t)); if estado(b) & muebles::ACTIVO == 0 { self.poner(&[(c, con_estado(tipo(b), muebles::ACTIVO))]); } }
    /// Quema las mechas y agranda las ondas.
    pub fn arder(&mut self, dt: f32) {
        for m in &mut self.mechas.v { m.1 -= dt; }
        let listas: Vec<[i32; 3]> = self.mechas.v.extract_if(.., |m| m.1 <= 0.0).map(|m| m.0).collect();
        for c in listas {
            let f = fuerza(self.leer(c[0], c[1], c[2]));
            if f == 0.0 || self.remoto { continue; } // conectado, revienta cuando lo dice el servidor
            let q = self.cambios.take(); self.poner(&[(c, AIRE)]); self.cambios = q;
            self.estallar(v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), f);
        }
        let mut o = std::mem::take(&mut self.mechas.ondas);
        o.retain_mut(|o| { o.antes = o.r; o.r = (o.r + 46.0 * dt).min(o.fuerza); self.arrasar(o); o.r < o.fuerza });
        o.append(&mut self.mechas.ondas); self.mechas.ondas = o;
    }
    pub fn estallar(&mut self, p: Vec3, f: f32) {
        if self.remoto { let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]; self.mechas.v.retain(|m| m.0 != c); self.poner_de_red(&[(c, AIRE)]); }
        self.mechas.estallidos.push((p, f));
        if f > 20.0 { self.mechas.ondas.push(Onda { c: p, fuerza: f, r: 0.0, antes: 0.0 }); return; }
        // rayos desde el centro que pierden fuerza con cada bloque que cruzan
        let n = 14 + (f * 1.6) as i32;
        let mut z = Azar::nuevo(hash2(p.x.to_bits() as u64 ^ (p.y.to_bits() as u64) << 32, p.z as i32, f as i32));
        let mut rotos = std::collections::BTreeSet::new();
        for i in 0..n { for j in 0..n { for k in 0..n {
            if ![i, j, k].iter().any(|q| *q == 0 || *q == n - 1) { continue; }
            let q = |v: i32| v as f32 / (n - 1) as f32 * 2.0 - 1.0;
            let d = v3(q(i), q(j), q(k)).unitario() * 0.3;
            let (mut u, mut queda) = (p, f * z.entre(0.7, 1.3));
            while queda > 0.0 {
                let c = [u.x.floor() as i32, u.y.floor() as i32, u.z.floor() as i32];
                let b = self.leer(c[0], c[1], c[2]);
                if b != AIRE { queda -= (resiste(b) + 0.3) * 0.3; if queda > 0.0 { rotos.insert(c); } }
                u += d; queda -= 0.225;
            }
        } } }
        self.romper_lote(rotos.into_iter().collect(), &mut z);
    }
    fn romper_lote(&mut self, v: Vec<[i32; 3]>, z: &mut Azar) {
        let mut w = Vec::with_capacity(v.len());
        for c in v {
            let b = self.leer(c[0], c[1], c[2]);
            // las otras cargas se prenden en cadena
            if fuerza(b) > 0.0 { let t = z.entre(0.4, 1.3); if !self.remoto && !self.mechas.v.iter().any(|m| m.0 == c) && self.mechas.v.len() < 400 { self.mechas.v.push((c, t)); w.push((c, con_estado(tipo(b), muebles::ACTIVO))); } else if self.remoto { if !self.mechas.v.iter().any(|m| m.0 == c) { self.mechas.v.push((c, t)); w.push((c, con_estado(tipo(b), muebles::ACTIVO))); } } else { for m in &mut self.mechas.v { if m.0 == c && m.1 > 0.0 && m.1 > t { m.1 = t; } if m.0 == c && m.1 <= 0.0 { w.push((c, AIRE)); } } if !self.mechas.v.iter().any(|m| m.0 == c) { w.push((c, AIRE)); } } continue; }
            self.cofres.remove(&c);
            w.push((c, AIRE));
        }
        let q = self.cambios.take(); // el hoyo no se cuenta bloque por bloque: basta con avisar la explosión
        self.poner(&w); self.cambios = q;
    }
    /// La grande avanza como una esfera: vacía todo, funde el borde y pela lo que queda alrededor.
    fn arrasar(&mut self, o: &Onda) {
        let (r1, c) = (o.r.ceil() as i32 + 1, [o.c.x.floor() as i32, o.c.y.floor() as i32, o.c.z.floor() as i32]);
        let mut w = vec![];
        for x in -r1..=r1 { for z in -r1..=r1 {
            let l2 = (x * x + z * z) as f32;
            if l2 > (o.r + 1.0) * (o.r + 1.0) || !self.cargada(c[0] + x, c[2] + z) { continue; }
            let ruido = (hash2(3, (c[0] + x) >> 1, (c[2] + z) >> 1) % 100) as f32 * 0.03;
            for y in -(r1 * 7 / 10)..=r1 {
                let yy = c[1] + y;
                if !(2..crate::genera::ALTO as i32 - 1).contains(&yy) { continue; }
                // más ancha que honda
                let h = if y < 0 { y as f32 * 1.45 } else { y as f32 };
                let d = (l2 + h * h).sqrt() + ruido;
                if d > o.r || (d <= o.antes && o.antes > 0.0) { continue; }
                let p = [c[0] + x, yy, c[2] + z];
                let b = self.leer(p[0], p[1], p[2]);
                if b == AIRE || matches!(b, CIMIENTO | UMBRAL_MINCHE | UMBRAL_CESARES) { continue; }
                let borde = o.fuerza - d;
                if borde < 1.6 { if solido(b) && def(b).forma == Figura::Cubo && y < 6 { let s = hash2(11, p[0] ^ yy << 7, p[2]) % 10; w.push((p, if s < 3 { ARDIENTE } else if s < 6 { CENIZA } else { BASALTO })); } else if !liquido(b) { w.push((p, AIRE)); } }
                else if borde > 1.6 || !solido(b) { w.push((p, AIRE)); }
            }
        } }
        if w.is_empty() { return; }
        for (p, _) in &w { self.cofres.remove(p); }
        let q = self.cambios.take(); self.poner(&w); self.cambios = q;
    }
}
/// Daño y empujón a la distancia `d` de una explosión.
fn impacto(m: &Mundo, p: Vec3, f: f32, q: Vec3) -> Option<(f32, Vec3)> {
    let d = q - p;
    let k = 1.0 - d.largo() / (f * 2.0);
    if k <= 0.0 { return None; }
    // detrás de una muralla llega mucho menos, salvo con la grande
    let n = (d.largo() / 0.5) as i32;
    let tapado = f < 20.0 && (2..n - 1).any(|i| { let u = p + d * (i as f32 / n as f32); opaco(m.leer(u.x.floor() as i32, u.y.floor() as i32, u.z.floor() as i32)) });
    let k = k * if tapado { 0.25 } else { 1.0 };
    Some(((k * k + k) * 0.5 * 7.0 * f + 1.0, d / d.largo().max(0.1) * k))
}
impl Fauna {
    /// Reparte el golpe entre seres y jugadores.
    pub fn sacudir(&mut self, m: &Mundo, p: Vec3, f: f32, blancos: &[(u32, Vec3)]) {
        let humos = &mut self.humos;
        self.seres.retain_mut(|s| {
            let Some((dano, v)) = impacto(m, p, f, s.p + v3(0.0, 0.6, 0.0)) else { return true };
            s.vida -= dano; s.dolor = 0.5; s.v += v * 18.0 + v3(0.0, 6.0, 0.0); s.corre = 4.0;
            // los vecinos no mueren: salen corriendo, o vuelven cuando se rearma el pueblo
            let fuera = if s.vecino.is_some() { dano > 30.0 } else { s.vida <= 0.0 && !s.e.jefe() };
            if s.e.jefe() { s.vida = s.vida.max(1.0); }
            if fuera { humos.push(s.p); }
            !fuera
        });
        for (id, q) in blancos { if let Some((dano, _)) = impacto(m, p, f, *q + v3(0.0, 0.9, 0.0)) { self.golpes.push((*id, Recibido { dano, de: p, causa: if f > 20.0 { "Desataste la furia del Cherufe" } else { "Te alcanzó la tronadura" }, roba: None })); } }
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::mundo::pruebas::listo;
    #[test]
    fn hoyos_segun_la_fuerza_y_cadena() {
        let hoyo = |b: Bloque| { let (mut m, c) = listo(); let q = [c[0], 40, c[2]]; let r = -16..=16i32; m.poner(&r.clone().flat_map(|x| { let r = r.clone(); r.clone().flat_map(move |y| r.clone().map(move |z| ([c[0] + x, 40 + y, c[2] + z], ROCA))) }).collect::<Vec<_>>()); let v = |m: &Mundo| (-60..=60).map(|x| (m.leer(q[0] + x, 40, q[2]) == AIRE) as i32).sum::<i32>(); let a = v(&m); m.poner(&[(q, b)]); m.encender(q, 1.0); for _ in 0..80 { m.arder(0.05); } assert!(m.mechas.v.is_empty() && m.mechas.ondas.is_empty()); (v(&m) - a, m.mechas.estallidos.len()) };
        let (a, b, n) = (hoyo(TRONADURA), hoyo(TRONADURA_CHUQUI), hoyo(FURIA_CHERUFE));
        println!("anchos: {} {} {}", a.0, b.0, n.0);
        assert!(a.0 >= 2 && b.0 > a.0 && n.0 > 40);
        // tres en fila revientan todas; la obsidiana aguanta
        let (mut m, c) = listo();
        m.poner(&[(c, TRONADURA), ([c[0] + 2, c[1], c[2]], TRONADURA), ([c[0] + 4, c[1], c[2]], TRONADURA), ([c[0], c[1], c[2] + 1], OBSIDIANA)]);
        m.encender(c, 0.5);
        for _ in 0..120 { m.arder(0.05); }
        assert_eq!((m.mechas.estallidos.len(), m.leer(c[0], c[1], c[2] + 1)), (3, OBSIDIANA));
    }
}
