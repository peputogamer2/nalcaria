//! Lo que está tirado en el suelo, y las miniaturas en 3D que comparten el suelo y la mano.
//! La física (caer, resbalar, flotar) y el grosor de las láminas son del motor.
use crate::{bloques::*, fauna::VSer, inventario::MAX, muebles, mundo::Mundo, texturas::LADO, utiles::se_gasta};
use puelche::prelude::*;
use std::{collections::HashMap, rc::Rc};

/// Segundos que dura algo en el suelo, igual que en Minecraft.
pub const DURA: f32 = 300.0;
pub struct Objeto { pub id: u32, pub b: Bloque, pub n: u16, pub s: Suelto, /// Segundos antes de que se pueda recoger.
    pub espera: f32, /// Luz del cielo y de faroles.
    pub luz: (f32, f32) }
pub fn techado(m: &Mundo, p: Vec3) -> bool { let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32); (y + 1..y + 14).any(|y| opaco(m.leer(x, y, z))) }
#[derive(Default)]
pub struct Objetos { pub v: Vec<Objeto>, sig: u32, aux: Vec<Solido>, turno: u32, /// Recién recogidos, que vuelan hacia el jugador: bloque, lugar y avance.
    pub vuelan: Vec<(Bloque, Vec3, f32)> }
impl Objetos {
    pub fn soltar(&mut self, b: Bloque, n: u16, p: Vec3, v: Vec3, espera: f32) {
        if n == 0 || !muebles::existe(b) || !(p.x + p.y + p.z + v.x + v.y + v.z).is_finite() { return; }
        if self.v.len() > 1200 { self.v.remove(0); }
        self.sig += 1;
        self.v.push(Objeto { id: self.sig, b, n, s: Suelto::nuevo(p, v), espera, luz: (1.0, 0.0) });
    }
    /// Un saltito al azar, como lo que cae de un bloque roto o de un animal.
    pub fn esparcir(&mut self, b: Bloque, n: u16, p: Vec3, z: &mut Azar) { let v = v3(z.entre(-2.0, 2.0), z.entre(3.0, 4.6), z.entre(-2.0, 2.0)); self.soltar(b, n, p + v3(z.entre(-0.2, 0.2), 0.0, z.entre(-0.2, 0.2)), v, 0.5); }
    /// Física, lava, y juntar pilas iguales que quedaron cerca. En el lado del jugador (`manda` falso) solo se mueven.
    pub fn actualizar(&mut self, m: &Mundo, dt: f32, manda: bool) {
        for f in &mut self.vuelan { f.2 += dt / 0.16; }
        self.vuelan.retain(|f| f.2 < 1.0);
        let mut aux = std::mem::take(&mut self.aux);
        for o in &mut self.v {
            let p = o.s.caja.pies; let (x, y, z) = (p.x.floor() as i32, (p.y + 0.12).floor() as i32, p.z.floor() as i32);
            if !m.cargada(x, z) { continue; }
            o.espera -= dt;
            let b = m.leer(x, y, z);
            if matches!(tipo(b), LAVA | FUEGO) && manda { o.n = 0; continue; }
            let agua = (tipo(b) == AGUA && p.y + 0.12 - (y as f32) < crate::fluidos::altura(b)) || b == HUIRO;
            let c = if agua { m.corriente(x, y, z) * 5.0 } else { Vec3::CERO };
            if solido(b) && opaco(b) { o.s.atascado(|q| !solido(m.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32))); }
            o.s.paso(dt, if agua { Medio::Liquido } else { Medio::Aire }, c, &mut aux, |a, b, v| m.solidos(a, b, v));
        }
        self.aux = aux;
        if !manda { return; }
        self.v.retain(|o| o.n > 0 && o.s.edad < DURA && o.s.caja.pies.y > -8.0);
        self.turno += 1;
        if self.turno % 20 != 0 { return; }
        for i in 0..self.v.len() { for j in i + 1..self.v.len() {
            let (a, b) = (&self.v[i], &self.v[j]);
            if a.b != b.b || a.n == 0 || b.n == 0 || se_gasta(a.b) || a.n + b.n > MAX || (a.s.caja.pies - b.s.caja.pies).largo() > 0.75 { continue; }
            let (n, edad) = (b.n, b.s.edad); self.v[j].n = 0; let a = &mut self.v[i]; a.n += n; a.s.edad = a.s.edad.min(edad);
        } }
        self.v.retain(|o| o.n > 0);
    }
    /// Los que alcanza un jugador: su cuerpo más un bloque hacia los lados y medio hacia arriba y abajo.
    pub fn al_alcance(&self, pies: Vec3) -> impl Iterator<Item = usize> + '_ { self.v.iter().enumerate().filter(move |(_, o)| { let d = o.s.caja.pies - pies; o.espera <= 0.0 && o.n > 0 && d.x.abs() < 1.42 && d.z.abs() < 1.42 && d.y > -0.75 && d.y < 2.3 }).map(|o| o.0) }
    pub fn a_texto(&self) -> String { self.v.iter().map(|o| { let p = o.s.caja.pies; format!("{} {} {:.2} {:.2} {:.2} {:.0}\n", o.b, o.n, p.x, p.y, p.z, o.s.edad) }).collect() }
    pub fn de_texto(&mut self, t: &str) { for l in t.lines() { let v: Vec<f32> = l.split(' ').filter_map(|n| n.parse().ok()).collect(); if let [b, n, x, y, z, edad] = v[..] { self.soltar(b as Bloque, (n as u16).min(MAX), v3(x, y, z), Vec3::CERO, 0.0); if let Some(o) = self.v.last_mut() { o.s.edad = edad.max(0.0); } } } }
    /// Agrega lo que se ve a la lista de caras: gira y sube y baja, y las pilas grandes se ven como varias juntas.
    pub fn dibujar(&self, mo: &mut Modelos, s: &mut Vec<VSer>, cam: &Camara, hacia: Vec3) {
        for o in &self.v {
            let p = o.s.caja.pies - cam.ojo;
            if p.largo() > 40.0 || p.punto(cam.dir()) < -1.0 { continue; }
            let t = o.s.edad + (o.id % 97) as f32;
            let (a, l) = (t, o.luz);
            let (m, e) = mo.de(o.b);
            let k = if e { 0.5 } else { 0.26 };
            for c in 0..match o.n { _ if se_gasta(o.b) => 1, 0..=1 => 1, 2..=16 => 2, 17..=48 => 3, _ => 4 } {
                let d = v3([0.0, 0.10, -0.09, 0.04][c], [0.0, 0.07, 0.03, 0.12][c], [0.0, 0.05, 0.08, -0.09][c]);
                let q = Mat4::trasladar(p + v3(0.0, k * 0.5 + 0.10 + (t * 2.0).sin() * 0.05, 0.0)) * Mat4::rotar_y(a) * Mat4::trasladar(d) * Mat4::escalar(v3(k, k, k));
                poner(s, &m, &q, &Mat4::rotar_y(a), l.0, l.1);
            }
        }
        for (b, p, f) in &self.vuelan { let (m, e) = mo.de(*b); let k = if e { 0.5 } else { 0.26 } * (1.0 - f * 0.5); let q = Mat4::trasladar(p.mezcla(hacia, *f) - cam.ojo) * Mat4::rotar_y(f * 3.0) * Mat4::escalar(v3(k, k, k)); poner(s, &m, &q, &Mat4::rotar_y(f * 3.0), 1.0, 0.0); }
    }
}
/// Cara de una miniatura de 1 por 1 por 1, centrada en el origen.
pub struct CaraMini { pub p: [Vec3; 4], pub n: Vec3, pub uv: [[f32; 2]; 4], pub capa: f32, pub tinte: Vec3, pub brilla: bool }
/// Miniaturas ya armadas. El segundo dato dice si es una lámina (herramientas, comida, plantas).
pub struct Modelos { hechos: HashMap<Bloque, (Rc<Vec<CaraMini>>, bool)>, llenos: Vec<[u32; LADO]> }
impl Modelos {
    pub fn nuevos(llenos: Vec<[u32; LADO]>) -> Modelos { Modelos { hechos: HashMap::new(), llenos } }
    pub fn de(&mut self, b: Bloque) -> (Rc<Vec<CaraMini>>, bool) {
        let b = if def(b).forma == Figura::Mueble { muebles::nuevo(b, 0) } else { tipo(b) };
        if let Some(m) = self.hechos.get(&b) { return m.clone(); }
        let d = def(b);
        let tinte = if d.tinte { v3(0.525, 0.659, 0.361) } else { v3(1.0, 1.0, 1.0) };
        let mut v = vec![]; let lamina = matches!(d.forma, Figura::Planta | Figura::Placa) && b != PELOTA; let plana = crate::laminas::capa(b); let lamina = lamina || plana.is_some();
        if b == PELOTA { v = crate::pelotas::miniatura(); }
        else if lamina {
            let capa = if let Some(c) = plana { c as usize } else if d.forma == Figura::Placa { d.arriba as usize } else { d.lado as usize };
            let l = &self.llenos[capa];
            for c in extruir(LADO, 1.0 / 16.0, |x, y| l[y] >> x & 1 > 0) { v.push(CaraMini { p: c.p, n: c.n, uv: c.uv, capa: capa as f32, tinte, brilla: d.luz > 0 }); }
        } else if d.forma == Figura::Mueble {
            let otra = con_estado(b, estado(b) | muebles::OTRA);
            let mitades: Vec<(Bloque, Vec3)> = match muebles::modo(b) { muebles::Modo::Alto => vec![(b, Vec3::CERO), (otra, v3(0.0, 1.0, 0.0))], muebles::Modo::Largo => vec![(b, Vec3::CERO), (otra, v3(0.0, 0.0, 1.0))], muebles::Modo::Conecta if !muebles::es(b, muebles::F::Mesa) => vec![(con_estado(b, 0b1010), Vec3::CERO)], _ => vec![(b, Vec3::CERO)] };
            for (b, o) in mitades { for q in muebles::piezas(b).0 { for (cara, (n, p, uv)) in muebles::caras(q).into_iter().enumerate() {
                let e = (0..3).find(|e| n[*e] != 0).unwrap();
                if (0..3).any(|k| k != e && q.a[k] == q.b[k]) { continue; }
                v.push(CaraMini { p: p.map(|p| v3(p[0] as f32, p[1] as f32, p[2] as f32) / 16.0 + o + v3(n[0] as f32, n[1] as f32, n[2] as f32) * (q.sep[cara] as f32 * muebles::SEPARA)), n: v3(n[0] as f32, n[1] as f32, n[2] as f32), uv: uv.map(|u| [u[0] as f32 / 16.0, u[1] as f32 / 16.0]), capa: q.t as u32 as f32, tinte, brilla: q.brilla });
            } } }
            // al centro, y achicado si sobresale
            let (mut lo, mut hi) = (v3(9.0, 9.0, 9.0), v3(-9.0, -9.0, -9.0));
            for p in v.iter().flat_map(|c| c.p) { lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)); hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)); }
            let t = hi - lo; let k = 1.0 / t.x.max(t.y).max(t.z).max(0.6); let c = (lo + hi) * 0.5;
            for q in &mut v { q.p = q.p.map(|p| (p - c) * k); }
        } else {
            for (n, u, w) in EJES { let t = if n.y > 0.5 { d.arriba } else if n.y < -0.5 { d.abajo } else { d.lado }; v.push(CaraMini { p: [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| (n + u * a + w * b) * 0.5), n, uv: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]], capa: t as u32 as f32, tinte, brilla: d.luz > 0 }); }
        }
        let r = (Rc::new(v), lamina);
        self.hechos.insert(b, r.clone()); r
    }
}
/// Las seis caras de una caja: hacia dónde mira, su derecha y su arriba.
pub const EJES: [(Vec3, Vec3, Vec3); 6] = [(v3(1., 0., 0.), v3(0., 0., -1.), Vec3::ARRIBA), (v3(-1., 0., 0.), v3(0., 0., 1.), Vec3::ARRIBA), (Vec3::ARRIBA, v3(1., 0., 0.), v3(0., 0., -1.)), (v3(0., -1., 0.), v3(1., 0., 0.), v3(0., 0., 1.)), (v3(0., 0., 1.), v3(1., 0., 0.), Vec3::ARRIBA), (v3(0., 0., -1.), v3(-1., 0., 0.), Vec3::ARRIBA)];
/// Agrega una miniatura puesta con `m`; `giro` es solo la parte que rota, para las normales.
pub fn poner(s: &mut Vec<VSer>, v: &[CaraMini], m: &Mat4, giro: &Mat4, luz: f32, foco: f32) {
    for c in v { let n = giro.punto(c.n).unitario(); for i in 0..4 { s.push(VSer { p: m.punto(c.p[i]), n, c: Color::de_vec3(c.tinte * luz).alfa(if c.brilla { 1.0 } else { foco }), t: [c.uv[i][0], c.uv[i][1], c.capa] }); } }
}
/// Caja con dibujo de piel o tela, en metros. `patron` es de los de `fauna::Pelo`.
pub fn caja(s: &mut Vec<VSer>, c: Vec3, t: Vec3, color: u32, patron: f32, m: &Mat4, giro: &Mat4, luz: f32, foco: f32) {
    let h = t * 0.5; let col = Color::de_vec3(Color::hex(color).vec3() * luz).alfa(foco);
    for (n, u, w) in EJES { let nn = giro.punto(n).unitario(); let (du, dw) = (u.por(t).largo() * 20.0, w.por(t).largo() * 20.0); for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { s.push(VSer { p: m.punto(c + (n + u * a + w * b).por(h)), n: nn, c: col, t: [(a * 0.5 + 0.5) * du, (b * 0.5 + 0.5) * dw, patron] }); } }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn caen_se_juntan_flotan_y_se_guardan() {
        let (m, p) = crate::mundo::pruebas::listo();
        let c = v3(p[0] as f32 + 0.5, m.superficie(p[0], p[2]) as f32 + 1.5, p[2] as f32 + 0.5);
        let mut o = Objetos::default();
        o.soltar(CARNE_CRUDA, 2, c, Vec3::CERO, 0.5); o.soltar(CARNE_CRUDA, 3, c + v3(0.2, 0.0, 0.0), Vec3::CERO, 0.5); o.soltar(PICOTA_LENGA, 50, c, Vec3::CERO, 0.5); o.soltar(PICOTA_LENGA, 50, c, Vec3::CERO, 0.5);
        assert_eq!(o.al_alcance(c).count(), 0);
        for _ in 0..180 { o.actualizar(&m, 1.0 / 60.0, true); }
        assert_eq!(o.v.len(), 3); assert_eq!(o.v.iter().find(|q| q.b == CARNE_CRUDA).unwrap().n, 5);
        let y = m.superficie(p[0], p[2]) as f32; assert!(o.v.iter().all(|q| q.s.caja.pies.y >= y - 0.51 && q.s.caja.pies.y < y + 0.6), "{y}");
        assert_eq!(o.al_alcance(c - v3(0.0, 1.5, 0.0)).count(), 3);
        let mut q = Objetos::default(); q.de_texto(&o.a_texto()); q.de_texto("basura\n1 2 x\n9999 5 1 1 1 1\n"); assert_eq!(q.v.len(), 3);
        for _ in 0..70 { o.actualizar(&m, 5.0, true); } assert!(o.v.is_empty());
    }
}
