//! Pelotas de fútbol: cosas que ruedan, no seres. No tienen vida ni reciben golpes; se empujan caminando, se patean y se recogen.
use crate::{bloques::*, fauna::{Pateador, VSer, pelo}, mundo::Mundo};
use puelche::{fisica::{Medio, Pelota, Solido}, grafico::cajas, prelude::*};

pub const RADIO: f32 = 0.22;
/// La cancha a la que pertenece: centro, arcos y edificio del pueblo.
#[derive(Clone, Copy)]
pub struct Cancha { pub centro: Vec3, pub arcos: [Vec3; 2], pub obra: (i32, i32, usize) }
pub struct Balon { pub id: u32, pub b: Pelota, va: Vec3, pub cancha: Option<Cancha>, marcador: [u8; 2], /// Tras un gol, cuánto falta para volver al centro.
    pub vuelve: f32, lejos: f32, espera: f32, fase: f32, foco: f32, /// Qué tan fuerte sonó el último bote; se borra al leerlo.
    pub suena: f32 }
#[derive(Default)]
pub struct Pelotas { pub v: Vec<Balon>, sig: u32, /// Goles recién hechos: dónde y cómo van.
    pub goles: Vec<(Vec3, [u8; 2])> }
impl Pelotas {
    /// Deja una pelota con los pies en `p`.
    pub fn poner(&mut self, p: Vec3, cancha: Option<Cancha>) { if self.v.len() >= 120 || !(p.x + p.y + p.z).is_finite() { return; } self.sig += 1; let c = p + v3(0.0, RADIO, 0.0); self.v.push(Balon { id: self.sig, b: Pelota::nueva(c, RADIO), va: c, cancha, marcador: [0; 2], vuelve: 0.0, lejos: 0.0, espera: 0.0, fase: 0.0, foco: 0.0, suena: 0.0 }); }
    pub(crate) fn actualizar(&mut self, m: &Mundo, pies: &[Pateador], dt: f32) {
        for q in &mut self.v {
            let c = q.b.centro; let (x, y, z) = (c.x.floor() as i32, c.y.floor() as i32, c.z.floor() as i32); if !m.cargada(x, z) { continue; }
            q.espera = (q.espera - dt).max(0.0); q.fase += dt;
            for k in pies {
                if (k.p - c).largo() > 2.2 || !q.b.empuja(k.p, k.v, 0.6, 1.8) { continue; }
                if let (true, Some(a)) = (k.gente && k.juega > 0 && q.espera <= 0.0, q.cancha) { let d = a.arcos[(k.juega - 1) as usize % 2] - q.b.centro; q.b.patear((d.unitario() + v3((q.fase * 3.1).sin(), 0.0, (q.fase * 2.3).cos()) * 0.35).unitario(), 7.5); q.espera = 0.7; }
            }
            let duro = q.b.paso(dt, if liquido(m.leer(x, y, z)) { Medio::Liquido } else { Medio::Aire }, Vec3::CERO, &mut vec![], |a, b, v| m.solidos(a, b, v));
            if duro > 2.5 { q.suena = (duro / 14.0).min(1.0); }
            let Some(a) = q.cancha else { continue };
            if q.vuelve > 0.0 { q.vuelve -= dt; if q.vuelve <= 0.0 { q.b = Pelota::nueva(a.centro + v3(0.0, 1.0, 0.0), RADIO); } continue; }
            let c = q.b.centro;
            for i in 0..2 { let (e, o) = (a.arcos[i], a.arcos[1 - i]); if (c.z - e.z) * (e.z - o.z).signum() > 0.1 && (c.z - e.z).abs() < 2.0 && (c.x - e.x).abs() < 2.1 && c.y < e.y + 2.2 { q.marcador[i] = q.marcador[i].wrapping_add(1); q.vuelve = 2.6; self.goles.push((c, q.marcador)); break; } }
            // si se fue lejos y nadie la busca, alguien la trae
            if (a.centro - c).largo() > 20.0 { q.lejos += dt; if q.lejos > 15.0 { q.lejos = 0.0; q.vuelve = 0.01; } } else { q.lejos = 0.0; }
        }
        self.v.retain(|q| q.b.centro.y > -20.0 && crate::fluidos::es_lava(m.leer(q.b.centro.x.floor() as i32, q.b.centro.y.floor() as i32, q.b.centro.z.floor() as i32)) as u8 == 0);
    }
    /// Dónde están las que se pueden jugar.
    pub fn en_juego(&self) -> Vec<Vec3> { self.v.iter().filter(|q| q.vuelve <= 0.0).map(|q| q.b.centro - v3(0.0, RADIO, 0.0)).collect() }
    pub fn en_mira(&self, ojo: Vec3, dir: Vec3, max: f32) -> Option<(usize, f32)> {
        let r = v3(1.0, 1.0, 1.0) * (RADIO + 0.08);
        self.v.iter().enumerate().filter_map(|(i, q)| Solido { min: q.b.centro - r, max: q.b.centro + r }.rayo(ojo, dir).filter(|h| h.0 < max).map(|h| (i, h.0))).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn patear(&mut self, i: usize, dir: Vec3, fuerza: f32) { let q = &mut self.v[i]; q.b.patear(dir, 8.5 * fuerza.clamp(0.6, 1.8)); q.espera = 0.5; }
    pub fn quitar(&mut self, i: usize) { self.v.swap_remove(i); }
    /// Las de la cancha vuelven solas; se guardan las que dejaron los jugadores.
    pub fn a_texto(&self) -> String { self.v.iter().filter(|q| q.cancha.is_none()).map(|q| { let c = q.b.centro; format!("{:.2},{:.2},{:.2}\n", c.x, c.y - RADIO, c.z) }).collect() }
    pub fn de_texto(&mut self, t: &str) { for l in t.lines().take(120) { let v: Vec<f32> = l.split(',').filter_map(|n| n.parse().ok()).collect(); if let [x, y, z] = v[..] { self.poner(v3(x, y, z), None); } } }
    /// Cliente: pone al día lo que dijo el servidor.
    pub fn de_red(&mut self, v: Vec<(u32, Vec3, Vec3)>) {
        self.v.retain(|q| v.iter().any(|d| d.0 == q.id));
        for (id, c, vel) in v { let i = match self.v.iter().position(|q| q.id == id) { Some(i) => i, None => { self.poner(c - v3(0.0, RADIO, 0.0), None); let Some(q) = self.v.last_mut() else { return }; q.id = id; self.v.len() - 1 } }; let q = &mut self.v[i]; if (vel - q.b.v).largo() > 4.0 { q.suena = ((vel - q.b.v).largo() / 16.0).min(0.8); } q.va = c; q.b.v = vel; }
    }
    pub fn a_red(&self, p: Vec3) -> Vec<(u32, Vec3, Vec3)> { self.v.iter().filter(|q| (q.b.centro - p).largo() < 70.0).map(|q| (q.id, q.b.centro, q.b.v)).collect() }
    pub fn suavizar(&mut self, dt: f32) { let k = 1.0 - (-13.0 * dt).exp(); for q in &mut self.v { q.va += q.b.v * dt * 0.8; let d = q.va - q.b.centro; let d = if d.largo() > 6.0 { d } else { d * k }; q.b.centro += d; q.b.rodar(d); } }
    pub fn dibujar(&mut self, m: &Mundo, ojo: Vec3, fr: &Frustum, turno: u32, s: &mut Vec<VSer>) {
        for (i, q) in self.v.iter_mut().enumerate() {
            let o = q.b.centro - ojo; if o.largo() > 60.0 || !fr.toca_caja(o - v3(0.3, 0.3, 0.3), o + v3(0.3, 0.3, 0.3)) { continue; }
            if (turno as usize + i) % 16 == 0 { q.foco = crate::fauna::foco_en(m, q.b.centro); }
            let g = q.b.gira; let mundo = |v: Vec3| g[0] * v.x + g[1] * v.y + g[2] * v.z;
            for (c, t, color, sep) in &*CUERPO { for (cara, (n, u, w)) in crate::fauna::CARAS3.into_iter().enumerate() {
                let corre = n * (sep[cara] as f32 * 0.0022); let nn = mundo(n);
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { s.push(VSer { p: o + mundo(*c + (n + u * a + w * b).por(*t * 0.5) + corre), n: nn, c: color.alfa(q.foco), t: [a, b, pelo::LISO] }); }
            } }
        }
    }
}
/// La misma pelota del suelo, a la medida de lo que se lleva en la mano.
pub fn miniatura() -> Vec<crate::objetos::CaraMini> {
    let k = 1.0 / (RADIO * 2.0);
    CUERPO.iter().flat_map(|(c, t, color, sep)| crate::fauna::CARAS3.into_iter().enumerate().map(move |(i, (n, u, w))| crate::objetos::CaraMini { p: [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (*c + (n + u * a + w * b).por(*t * 0.5) + n * (sep[i] as f32 * 0.0022)) * k), n, uv: [[0.0; 2]; 4], capa: pelo::LISO, tinte: color.vec3(), brilla: false })).collect()
}
type Parte = (Vec3, Vec3, Color, [u8; 6]);
/// Blanca con sus parches: cajas cruzadas para que se vea redonda desde todos lados.
static CUERPO: std::sync::LazyLock<Vec<Parte>> = std::sync::LazyLock::new(|| {
    let mut m: Vec<([f32; 3], [f32; 3], u32)> = vec![([0.0; 3], [0.42, 0.28, 0.28], 0xf4f4f0), ([0.0; 3], [0.28, 0.42, 0.28], 0xf4f4f0), ([0.0; 3], [0.28, 0.28, 0.42], 0xf4f4f0), ([0.0; 3], [0.36, 0.36, 0.36], 0xe6e6e2)];
    for k in 0..3 { for q in [-1.0f32, 1.0] { let (mut c, mut t) = ([0.0; 3], [0.13; 3]); c[k] += q * 0.208; t[k] = 0.014; m.push((c, t, 0x1c1e24)); } }
    for k in 0..8 { let s = |b: i32| if k >> b & 1 == 1 { 0.15 } else { -0.15 }; m.push(([s(0), s(1), s(2)], [0.07; 3], 0x2a2c34)); }
    let v = |a: [f32; 3]| v3(a[0], a[1], a[2]);
    let sep = cajas::separar(&m.iter().map(|q| (std::array::from_fn(|i| q.0[i] - q.1[i] * 0.5), std::array::from_fn(|i| q.0[i] + q.1[i] * 0.5))).collect::<Vec<_>>());
    m.iter().zip(sep).map(|(q, s)| (v(q.0), v(q.1), Color::hex(q.2), s)).collect()
});
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn se_patea_se_empuja_y_se_guarda() {
        let (mut m, c) = crate::mundo::pruebas::listo(); let c0 = c; let c = v3(c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5);
        m.poner(&(-9..=9).flat_map(|x| (-9..=9).flat_map(move |z| (0..5).map(move |y| ([c0[0] + x, c0[1] + y, c0[2] + z], AIRE)))).collect::<Vec<_>>());
        let mut f = Pelotas::default(); f.poner(c, None); let t = f.a_texto(); let mut g = Pelotas::default(); g.de_texto(&t); g.de_texto("mal\n1,2\n"); assert!(g.v.len() == 1 && g.a_texto() == t);
        for _ in 0..10 { f.actualizar(&m, &[], 0.05); } let x0 = f.v[0].b.centro.x;
        assert_eq!(f.en_mira(c + v3(2.0, 0.2, 0.0), v3(-1.0, 0.0, 0.0), 4.0).unwrap().0, 0);
        f.patear(0, v3(-1.0, 0.0, 0.0), 1.0); for _ in 0..12 { f.actualizar(&m, &[], 0.05); } assert!(f.v[0].b.centro.x < x0 - 3.0);
        for _ in 0..60 { f.actualizar(&m, &[], 0.05); }
        let x0 = f.v[0].b.centro.x; let mut yo = v3(x0 + 2.0, c.y, c.z); for _ in 0..16 { yo.x -= 4.3 * 0.05; f.actualizar(&m, &[Pateador { p: yo, v: v3(-4.3, 0.0, 0.0), juega: 0, gente: false }], 0.05); } assert!(f.v[0].b.centro.x < x0 - 0.8, "caminar contra ella no la mueve");
        f.quitar(0); assert!(f.v.is_empty());
    }
}
