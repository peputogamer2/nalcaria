//! La interfaz como pizarra de picada: marco de madera, tablero verde y el botón principal amarillo, como las micros antiguas.
//! Cada pieza es una textura de 32x32, así un paquete de texturas también puede cambiar los menús.
use puelche::prelude::*;

pub const L: i32 = 32;
pub const PIEZAS: usize = 12;
struct Lamina { p: Vec<Vec3>, a: Vec<f32> }
fn c(k: u32) -> Vec3 { Color::hex(k).vec3() }
impl Lamina {
    fn p(&mut self, x: i32, y: i32, k: Vec3) { if (0..L).contains(&x) && (0..L).contains(&y) { let i = (y * L + x) as usize; self.p[i] = k; self.a[i] = 1.0; } }
    fn caja(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, k: Vec3) { for y in y0..y1 { for x in x0..x1 { self.p(x, y, k); } } }
    /// Contorno de un píxel con las esquinas mordidas.
    fn aro(&mut self, m: i32, k: Vec3) { let (a, b) = (m, L - 1 - m); for i in a + 1..b { self.p(i, a, k); self.p(i, b, k); self.p(a, i, k); self.p(b, i, k); } }
}
/// Tablón pintado o de madera: canto oscuro, luz arriba y un labio abajo que le da grosor.
fn tablon(cara: u32, luz: u32, labio: u32, canto: u32, veta: f32) -> Lamina {
    let mut l = Lamina { p: vec![Vec3::CERO; 1024], a: vec![0.0; 1024] };
    for y in 1..31 { for x in 1..31 {
        // vetas largas: la misma en todo el ancho, para que el centro se pueda repetir
        let v = [0.0, 0.0, -1.0, 0.0, 0.6, 0.0, 0.0, -0.7, 0.0, 0.0, 0.5, 0.0, -1.0, 0.0, 0.0, 0.4][(y % 16) as usize];
        let nudo = (y % 16 == 7 && (18..22).contains(&x)) as i32 as f32;
        l.p(x, y, c(cara) * (1.0 + (v - nudo) * veta));
    } }
    l.caja(1, 1, 31, 3, c(luz)); l.caja(1, 28, 31, 31, c(labio)); l.aro(0, c(canto)); l
}
fn hundido(fondo: u32, sombra: u32, borde: u32, filo: u32) -> Lamina {
    let mut l = Lamina { p: vec![Vec3::CERO; 1024], a: vec![0.0; 1024] };
    l.caja(1, 1, 31, 31, c(fondo)); l.caja(2, 2, 30, 4, c(sombra)); l.caja(2, 2, 3, 30, c(sombra)); l.aro(1, c(borde)); l.aro(0, c(borde));
    for i in 2..30 { l.p(i, 30, c(filo)); l.p(30, i, c(filo)); } l
}
/// Pieza `i`, en el orden de [`pieles`].
pub fn dibujar(i: usize) -> Vec<Color> {
    let l = match i {
        0 => { // tablero con restos de tiza y marco
            let mut l = hundido(0x27433a, 0x1f362f, 0x16110d, 0x27433a);
            for (x0, y0, x1, y1) in [(9, 10, 16, 11), (12, 11, 21, 12), (17, 19, 24, 20), (8, 20, 13, 21)] { l.caja(x0, y0, x1, y1, c(0x2b493f)); }
            for m in 1..5 { l.aro(m, c([0xb07a48, 0x94623a, 0x85562f, 0x6a4224][m as usize - 1])); }
            for i in 1..31 { for m in 1..5 { if i > m && i < 31 - m { l.p(31 - m, i, c([0x6a4224, 0x7a4e2c, 0x85562f, 0x94623a][m as usize - 1])); l.p(i, 31 - m, c([0x6a4224, 0x7a4e2c, 0x85562f, 0x94623a][m as usize - 1])); } } }
            l.aro(5, c(0x17271f)); l.aro(0, c(0x24160d));
            for (x, y) in [(3, 3), (28, 3), (3, 28), (28, 28)] { l.p(x, y, c(0xd8c48a)); l.p(x, y + 1, c(0x4a2f1a)); } l
        }
        1 => tablon(0x6b4629, 0x8f6239, 0x432a17, 0x24160d, 0.07), 2 => tablon(0x7d5432, 0xa87545, 0x4e321c, 0x24160d, 0.07),
        3 => tablon(0xf0b42c, 0xffdc74, 0xb27a14, 0x3a2608, 0.0), 4 => tablon(0xffc545, 0xffe99a, 0xc48a1e, 0x3a2608, 0.0), 5 => tablon(0xb03a2c, 0xdc6a54, 0x701f18, 0x2a0d0a, 0.0),
        6 => hundido(0x182a24, 0x12201b, 0x0e1814, 0x34554a), 7 => hundido(0x1f362f, 0x182a24, 0x121e1a, 0x3b5f53),
        8 => { let mut l = hundido(0x35594c, 0x2b493f, 0xf0b42c, 0xf0b42c); l.aro(0, c(0xf0b42c)); l.aro(1, c(0xffd45e)); l.aro(2, c(0x1c1206)); l }
        9 => hundido(0x14231e, 0x0e1814, 0x0b1310, 0x34554a),
        10 => tablon(0xf0b42c, 0xffdc74, 0xb27a14, 0x3a2608, 0.0),
        _ => tablon(0xf0e6cc, 0xfffaea, 0xb5a582, 0x2c2417, 0.0),
    };
    l.p.iter().zip(&l.a).map(|(p, a)| Color::de_vec3(*p).alfa(*a)).collect()
}
pub const TIZA: Color = Color::hex(0xf5f1e4);
pub const AMARILLO: Color = Color::hex(0xf7c04a);
/// Tema completo, con las piezas a partir de la capa `n` del arreglo de texturas.
pub fn tema(n: u32) -> puelche::ui::Tema {
    let q = |i: u32, borde: i32| Pieza9 { capa: n + i, borde: borde as f32 / 32.0 };
    puelche::ui::Tema { panel: Color::hex(0x27433a), panel_borde: Color::hex(0x85562f), control: Color::hex(0x6b4629), encima: Color::hex(0x7d5432), acento: AMARILLO, sobre_acento: Color::hex(0x2a1c06), texto: TIZA, apagado: Color::hex(0xc4d2c6), peligro: Color::hex(0xb03a2c), radio: 4.0,
        pieles: Some(Pieles { lado: 64.0, panel: q(0, 8), boton: q(1, 6), boton_encima: q(2, 6), principal: q(3, 6), principal_encima: q(4, 6), peligro: q(5, 6), hundido: q(6, 6), casilla: q(7, 6), elegida: q(8, 6), barra: q(9, 6), lleno: q(10, 6), perilla: q(11, 6) }) }
}
/// Jersey 10, de The Soft Type Project (licencia SIL OFL 1.1, en `letra/OFL.txt`): letras de bloques que calzan con las texturas y se leen chicas.
pub const LETRA: &[u8] = include_bytes!("../letra/Jersey10.ttf");
