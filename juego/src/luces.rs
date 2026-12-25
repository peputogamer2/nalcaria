//! Lo que cambia seguido en los circuitos se dibuja aparte, sin rehacer el terreno: cables con corriente, luces, maquetas y pantallas.
use crate::{bloques::*, cobre::{self, Dibujo, Grupo}, escala::{brillo_cable, cubo, piezas}, fauna::{foco_en, VSer, VSER}, mundo::Mundo, muebles::{self, cara_frente, familia, F}, objetos::Modelos};
use puelche::{circuito::{hacia, Pos}, grafico::led::{Cuadro, Leds}, prelude::*};
use std::collections::HashMap;

const LEJOS: f32 = 56.0;
struct Vista { g: Grupo, clave: (i32, String, i32, i32), imagen: Textura }
pub struct PintaCobre { malla: Malla, n: usize, ancla: Vec3, version: u64, luz: i32, reloj: f32, leds: Leds, vistas: HashMap<Pos, Vista>, grande: LetraPixel, chica: LetraPixel }
/// Lo que muestra una pantalla de `w` por `h` bloques. `t` son segundos, para lo que se mueve.
pub fn mural(g: (i32, i32), d: &crate::cobre::Dato, v: i32, hora: f32, t: f32, conectada: bool, grande: &LetraPixel, chica: &LetraPixel) -> (Mural, i32) {
    let (w, h) = (g.0 * 16, g.1 * 16); let mut m = Mural::nuevo(w, h); let c = cobre::color(if d.n <= 0 { 12 } else { d.n }); let (modo, resto) = d.t.split_once(':').unwrap_or((&d.t, ""));
    let mut cuadro = 0;
    let centrado = |m: &mut Mural, s: &str, de_mas: i32| { // la letra más grande que quepa, en varias líneas si hace falta
        let l: Vec<&str> = s.split("\\n").flat_map(|l| l.split('\n')).take(16).collect(); let n = l.len() as i32;
        let op = (1..=8).rev().flat_map(|k| [(grande, k, 15), (chica, k, 8)]).find(|(q, k, alto)| alto * k * n - 2 * k <= h && l.iter().all(|l| q.ancho(l) * k <= w + k + de_mas)).unwrap_or((chica, 1, 7));
        let (q, k, alto) = op; let total = alto * k * n - (alto - q.alto) * k; let mut y = (h - total) / 2; for l in l { let x = (w - q.ancho(l) * k + k) / 2; m.texto(q, l, x.max(-2), y, k, c); y += alto * k; } };
    match modo {
        "texto" => centrado(&mut m, &resto.replace("{}", &v.to_string()), 0),
        "letrero" => { let s = resto.replace("{}", &v.to_string()); let k = ((h - 2) / 14).clamp(1, 6); let (q, k) = if h < 16 { (chica, 1) } else { (grande, k) }; let largo = q.ancho(&s) * k + w; cuadro = (t * 18.0) as i32 % largo.max(1); m.texto(q, &s, w - cuadro, (h - q.alto * k) / 2, k, c); }
        "barra" => { let k = (v as f32 / 15.0).clamp(0.0, 1.0); let n = (h as f32 * k).round() as i32; for y in 0..n { let q = y as f32 / h as f32; let c = Color::hex(if q < 0.6 { 0x2ecc52 } else if q < 0.85 { 0xffd23a } else { 0xff3b30 }); if y % 4 != 3 { m.caja(2, h - 1 - y, w - 4, 1, c); } } }
        "reloj" => { cuadro = (hora * 1440.0) as i32; let s = format!("{:02}:{:02}", cuadro / 60 % 24, cuadro % 60); centrado(&mut m, &s, 4); }
        "color" => m.llenar(cobre::color(v)),
        "dibujo" => { let q = Dibujo::leer(&d.t, w.min(128), h.min(128)); let n = q.cuadros.len() as i32; cuadro = if n < 2 { 0 } else if conectada { (v - 1).rem_euclid(n) } else { (t * 4.0) as i32 % n }; let o = Mural { ancho: q.w, alto: q.h, p: q.cuadros[cuadro as usize].iter().map(|c| cobre::color(*c as i32)).collect() }; m.pegar(&o, 0, 0, w, h); }
        _ => centrado(&mut m, &v.to_string(), 0),
    }
    (m, cuadro)
}
impl PintaCobre {
    pub fn nuevo(ind: &IndicesCuad) -> Result<PintaCobre, String> { Ok(PintaCobre { malla: Malla::de_cuads::<VSer>(&[], VSER, ind), n: 0, ancla: Vec3::CERO, version: u64::MAX, luz: 0, reloj: 0.0, leds: Leds::nuevo(ind)?, vistas: HashMap::new(), grande: LetraPixel::de_ttf(crate::piel::LETRA, 10)?, chica: LetraPixel::de_ttf(include_bytes!("../letra/Silkscreen.ttf"), 5)? }) }
    pub fn olvidar(&mut self) { self.version = u64::MAX; self.vistas.clear(); }
    /// Rehace lo que haya cambiado desde el cuadro anterior.
    pub fn actualizar(&mut self, m: &Mundo, ojo: Vec3, dia: f32, hora: f32, t: f32, mo: &mut Modelos, ind: &IndicesCuad) {
        let luz = (dia * 6.0) as i32; let lejos = (ojo - self.ancla).largo() > 14.0;
        if m.cobre.version != self.version || lejos || luz != self.luz || t - self.reloj > 3.0 {
            self.version = m.cobre.version; self.luz = luz; self.reloj = t; self.ancla = v3(ojo.x.floor(), ojo.y.floor(), ojo.z.floor());
            let mut s = vec![]; let a = self.ancla; let cerca = |p: Pos, d: f32| (v3(p[0] as f32, p[1] as f32, p[2] as f32) - ojo).largo() < d; let o = |p: Pos| v3(p[0] as f32, p[1] as f32, p[2] as f32) - a;
            for (p, c, v) in m.cobre.c.posiciones_cables() { if v == 0 || !cerca(p, LEJOS) || s.len() > 300_000 { continue; } let b = m.leer(p[0], p[1], p[2]); let une = (0..6).filter(|k| { let q = hacia(p, *k); muebles::cable_une(b, m.leer(q[0], q[1], q[2]), *k) }).fold(0u8, |a, k| a | 1 << k);
                // un pelo más gordo que el cable apagado, para taparlo entero
                let ps: Vec<muebles::Pieza> = muebles::cableado(b, une).to_vec(); piezas(&mut s, &ps, 0, o(p) + v3(0.5, 0.1, 0.5) * -0.03, 1.03, 1.0, 1.0, Some(brillo_cable(c))); }
            for p in m.cobre.c.posiciones() {
                if !cerca(p, LEJOS) || s.len() > 300_000 { continue; } let b = m.leer(p[0], p[1], p[2]);
                match familia(b) {
                    Some((F::Led, _)) => { let v = m.cobre.c.alrededor(p); if v > 0 { cubo(&mut s, o(p) - v3(0.002, 0.002, 0.002), 1.004, cobre::color(v), true); } }
                    Some((F::Compuerta | F::Modulo, _)) => { let v = m.cobre.c.salidas(p).map_or(0, |s| s[cara_frente(b)]); if v != 0 { let ps = [muebles::Pieza { a: [6, 2, 0], b: [10, 6, 4], t: crate::texturas::T::Ambar, brilla: true, choca: false, sep: [0; 6] }]; piezas(&mut s, &ps, estado(b) & 3, o(p), 1.0, 1.0, 1.0, Some(Color::hex(0xffa020))); } }
                    Some((F::Sensor, 5)) => { let k = cara_frente(b); let mut q = p; let n = m.cobre.datos.get(&p).map_or(16, |d| d.n).clamp(1, 32); let v = m.cobre.c.salidas(p).map_or(0, |s| s.iter().copied().max().unwrap_or(0)); let mut l = 0; for i in 1..=n { q = hacia(q, k); if solido(m.leer(q[0], q[1], q[2])) { break; } l = i; if i == v { break; } }
                        let (z0, z1) = (-(l.min(120) as f32), 0.0); let c = Color::hex(if v > 0 { 0xff9040 } else { 0xff2018 }); let g = estado(b) & 3; let d = muebles::frente(g); let d = v3(d[0] as f32, 0.0, d[2] as f32); let base = o(p) + v3(0.5, 0.5, 0.5) + d * 0.5; let _ = (z0, z1); let fin = d * l as f32; let r = 0.02; let (lo, hi) = (v3(fin.x.min(0.0) - r, -r, fin.z.min(0.0) - r), v3(fin.x.max(0.0) + r, r, fin.z.max(0.0) + r)); let t = hi - lo; let c0 = base + (lo + hi) * 0.5;
                        for (n, u, w) in crate::fauna::CARAS3 { for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { s.push(VSer { p: c0 + (n + u * a + w * b).por(t * 0.5), n, c: Color::de_vec3(c.vec3() * 1.3).alfa(1.0), t: [0.0, 0.0, crate::fauna::pelo::LISO] }); } } }
                    _ => {}
                }
            }
            for (p, q) in &m.cobre.maquetas { if !cerca(*p, 40.0) { continue; } let c = v3(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5); let techo = (1..14).any(|y| opaco(m.leer(p[0], p[1] + y, p[2]))); let f = foco_en(m, c); q.dibujar(mo, &mut s, o(*p), if techo && f < 0.1 { 0.6 } else { 1.0 }, f); }
            s.truncate(ind_max(ind) * 4); self.n = s.len(); self.malla.actualizar_cuads(&s, ind);
        }
        // pantallas: cada grupo tiene su imagen y se cambia solo si cambió lo que muestra
        let mut vivas: Vec<Pos> = vec![];
        for p in m.cobre.c.posiciones() {
            if (v3(p[0] as f32, p[1] as f32, p[2] as f32) - ojo).largo() > LEJOS { continue; } let b = m.leer(p[0], p[1], p[2]); if !muebles::es(b, F::Pantalla) { continue; }
            if vivas.iter().any(|v| self.vistas.get(v).is_some_and(|q| q.g.celdas().any(|c| c == p))) { continue; } if vivas.len() > 40 { break; }
            let Some(g) = m.grupo_de(p) else { continue }; if vivas.contains(&g.jefe) { continue; } let d = m.cobre.dato(g.jefe, b); let v = m.valor_de(&g); let con = d.t.starts_with("dibujo") && g.celdas().any(|c| m.cobre.c.conectada(c));
            let mueve = d.t.starts_with("letrero") || (d.t.starts_with("dibujo") && d.t.contains('|')) || d.t.starts_with("reloj"); let paso = if mueve { (t * 18.0) as i32 } else { 0 };
            let igual = self.vistas.get(&g.jefe).is_some_and(|q| q.g == g && q.clave.0 == v && q.clave.2 == d.n && q.clave.3 == paso && q.clave.1 == d.t);
            if !igual { let (mu, _) = mural((g.w, g.h), &d, v, hora, t, con, &self.grande, &self.chica); self.vistas.insert(g.jefe, Vista { clave: (v, d.t.clone(), d.n, paso), imagen: Leds::imagen(&mu), g: g.clone() }); }
            vivas.push(g.jefe);
        }
        self.vistas.retain(|p, _| vivas.contains(p));
    }
    /// Con el sombreador de los seres ya puesto: cables, luces y maquetas.
    pub fn dibujar(&self, s: &Sombreador, ojo: Vec3) { if self.n == 0 { return; } s.vec3("origen", self.ancla - ojo); self.malla.dibujar(); s.vec3("origen", Vec3::CERO); }
    pub fn pantallas(&mut self, vp: &Mat4, ojo: Vec3, niebla: Vec3, borra: (f32, f32), ind: &IndicesCuad) {
        let v: Vec<Cuadro> = self.vistas.values().filter_map(|q| {
            let g = &q.g; let f = muebles::frente(g.g); let f = v3(f[0] as f32, 0.0, f[2] as f32); let d = g.derecha(); let d = v3(d[0] as f32, 0.0, d[2] as f32);
            // la cara queda a un dieciseisavo hacia adentro del frente de la celda
            let c = v3(g.jefe[0] as f32 + 0.5, g.jefe[1] as f32 + 1.0, g.jefe[2] as f32 + 0.5) + f * (0.5 - 1.0 / 16.0 + 0.004) - d * 0.5 - ojo; if f.punto(c) > 0.0 { return None; }
            let (w, h) = (d * g.w as f32, v3(0.0, g.h as f32, 0.0)); Some(Cuadro { esquinas: [c - h, c - h + w, c + w, c], imagen: &q.imagen }) }).collect();
        self.leds.dibujar(&v, vp, niebla, borra, 1.0, ind);
    }
    pub fn letras(&self) -> (&LetraPixel, &LetraPixel) { (&self.grande, &self.chica) }
}
fn ind_max(_: &IndicesCuad) -> usize { 100_000 }
