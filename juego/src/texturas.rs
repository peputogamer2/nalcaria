//! Todas las texturas se pintan con código al iniciar: el juego no trae ninguna imagen.
use puelche::prelude::*;

macro_rules! lista { ($($n:ident)+) => { #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)] pub enum T { $($n),+ } const TODAS: &[T] = &[$(T::$n),+]; } }
lista! { PastoArriba PastoLado Tierra Roca Bolones Arena Ripio Nieve Hielo Agua Sal BasaltoArriba BasaltoLado Ceniza Greda GredaClara Ardiente Cimiento Musgo
    VetaCarbon VetaCobre VetaLapis Cristal CorteAraucaria TroncoAraucaria CorteLenga TroncoLenga CorteUlmo TroncoUlmo CorteAlerce TroncoAlerce
    HojasAraucaria HojasLenga HojasDoradas HojasUlmo HojasFlor HojasAlerce TablasAraucaria TablasLenga TablasUlmo TablasAlerce Tejuela TejuelaAzul Adobe Ladrillo Sillar Baldosa Vidrio
    Cobre CobreVerde Lapis Farol ZincRojo ZincAmarillo ZincCeleste ZincVerde ZincRosa ZincBlanco TelarRojo TelarGris Copao CopaoArriba
    Hierba Helecho Coiron Nalca Ananuca Suspiro Topa Hongo Huiro
    Lava Obsidiana HieloAzul Llareta CortePalma TroncoPalma HojasPalma TroncoQuillay HojasQuillay HojasEspino CorteArrayan TroncoArrayan HojasArrayan Encalado Pirca Paja Teja Calamina TejuelaRoja TejuelaAmarilla TejuelaVerde
    Ventana Cerco Asfalto Vereda Riel RielCruzado Parra Trigo Copihue Chilco Pan Sopaipilla Empanada
    TelaAzul TelaVerde TelaAmarilla TelaBlanca Loza Fierro Negro Cuero Espejo Libros Reloj PantallaApagada PantallaTele PantallaPc Fuego FuegoAzul Llama Ambar LataHoyos PanCorteza Fruta Aspas Teclas Pizarra
    CuadroVolcan CuadroCopihue CuadroMar CuadroAraucaria CuadroBallena CuadroNoche
    CarneCruda CarneAsada PolloCrudo PolloAsado Huevo HuevoFrito PanTostado Cazuela Mate Jugo Leche Lana Cuerito
    EstucoBlanco EstucoCrema EstucoAmarillo EstucoRosado EstucoCeleste EstucoVerde TingladoBlanco TingladoRojo TingladoAmarillo TingladoCeleste TingladoVerde TingladoNatural Laja Pilar
    Maiz Papa Tomate Zapallo Poroto Aji Frutilla Quinoa MataMaiz MataPapa MataTomate MataZapallo MataPoroto MataAji MataFrutilla MataQuinoa MataTrigo
    Humita PastelChoclo PapasFritas Milcao Curanto PorotosRiendas GuisoQuinoa Pebre Kuchen Completo Merken Rojo
    VetaHierro VetaPlata VetaOro Caliche UmbralMinche UmbralCesares OroPulido Telarana PicotaLenga HachaLenga PalaLenga EchonaLenga CorvoLenga PicotaPiedra HachaPiedra PalaPiedra EchonaPiedra CorvoPiedra PicotaCobreH HachaCobreH PalaCobreH EchonaCobreH CorvoCobreH PicotaHierro HachaHierro PalaHierro EchonaHierro CorvoHierro PicotaLitio HachaLitio PalaLitio EchonaLitio CorvoLitio Carbon Palo LingoteCobre LingoteHierro LingotePlata LingoteOro LitioItem Salitre Boleadoras MantaCuero CorazaCobre CorazaHierro CorazaLitio CorazonFuego Pinon Cochayuyo Rumpa Balde BaldeAgua BaldeLava Tronadura TronaduraChuqui FuriaCherufe Chispero }

pub const LADO: usize = 32;
const N: i32 = LADO as i32;

#[derive(Clone)]
struct Tela { p: Vec<Vec3>, a: Vec<f32>, s: u64 }
impl Tela {
    fn nueva(s: u64, f: impl Fn(&Tela, i32, i32) -> Vec3) -> Tela {
        let mut t = Tela { p: vec![Vec3::CERO; LADO * LADO], a: vec![1.0; LADO * LADO], s };
        t.pintar(|t, x, y, _| f(t, x, y));
        t
    }
    fn vacia(s: u64) -> Tela { let mut t = Tela::nueva(s, |_, _, _| Vec3::CERO); t.a.fill(0.0); t }
    fn pintar(&mut self, f: impl Fn(&Tela, i32, i32, Vec3) -> Vec3) {
        let c = self.clone();
        for y in 0..N { for x in 0..N { let i = (y * N + x) as usize; self.p[i] = f(&c, x, y, c.p[i]); } }
    }
    fn punto(&mut self, x: i32, y: i32, c: Vec3) { if (0..N).contains(&x) && (0..N).contains(&y) { let i = (y * N + x) as usize; self.p[i] = c; self.a[i] = 1.0; } }
    /// Ruido suave que calza en los bordes; `celda` debe dividir a 32.
    fn r(&self, x: i32, y: i32, celda: i32, s: u64) -> f32 {
        let n = N / celda;
        let v = |i: i32, j: i32| (hash2(self.s * 977 + s, i.rem_euclid(n), j.rem_euclid(n)) >> 48) as f32 / 65535.0;
        let (i, j) = (x.div_euclid(celda), y.div_euclid(celda));
        let f = |k: i32| { let t = k.rem_euclid(celda) as f32 / celda as f32; t * t * (3.0 - 2.0 * t) };
        let (u, w) = (f(x), f(y));
        mezcla(mezcla(v(i, j), v(i + 1, j), u), mezcla(v(i, j + 1), v(i + 1, j + 1), u), w)
    }
    fn nube(&self, x: i32, y: i32) -> f32 { self.r(x, y, 16, 1) * 0.42 + self.r(x, y, 8, 2) * 0.3 + self.r(x, y, 4, 3) * 0.18 + self.r(x, y, 1, 4) * 0.1 }
    /// Piedras irregulares: (distancia al borde, identidad) de la celda más cercana.
    fn celdas(&self, x: i32, y: i32, n: i32) -> (f32, f32) {
        let t = N as f32 / n as f32;
        let (px, py) = ((x as f32 + 0.5) / t, (y as f32 + 0.5) / t);
        let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
        for j in py as i32 - 2..=py as i32 + 2 { for i in px as i32 - 2..=px as i32 + 2 {
            let h = hash2(self.s * 131 + 7, i.rem_euclid(n), j.rem_euclid(n));
            let (dx, dy) = (i as f32 + 0.15 + 0.7 * ((h & 255) as f32 / 255.0) - px, j as f32 + 0.15 + 0.7 * ((h >> 8 & 255) as f32 / 255.0) - py);
            let d = (dx * dx + dy * dy).sqrt();
            if d < a { b = a; a = d; id = (h >> 16 & 1023) as f32 / 1023.0; } else if d < b { b = d; }
        } }
        (b - a, id)
    }
    fn salida(&self) -> Vec<Color> { self.p.iter().zip(&self.a).map(|(p, a)| Color::de_vec3(*p).alfa(*a)).collect() }
}
fn c(h: u32) -> Vec3 { Color::hex(h).vec3() }
fn manchas(s: u64, a: u32, b: u32) -> Tela { Tela::nueva(s, |t, x, y| c(a).mezcla(c(b), ((t.nube(x, y) - 0.5) * 1.9 + 0.5).clamp(0.0, 1.0))) }
fn piedras(s: u64, n: i32, junta: u32, a: u32, b: u32) -> Tela {
    Tela::nueva(s, |t, x, y| { let (d, id) = t.celdas(x, y, n); let k = suave(0.04, 0.22, d); c(junta).mezcla(c(a).mezcla(c(b), id) * (0.86 + 0.2 * t.nube(x, y) + 0.08 * (d * 2.0).min(1.0)), k) })
}
fn veta(s: u64, a: u32, b: u32) -> Tela {
    let mut t = roca();
    let mut z = Azar::nuevo(s);
    for _ in 0..7 {
        let (x, y, r) = (z.entero(4, 28), z.entero(4, 28), z.entre(1.6, 3.4));
        for j in -4i32..=4 { for i in -4i32..=4 {
            let d = (i.abs() + j.abs()) as f32 + z.f32() * 0.6; // facetas en rombo
            if d < r { t.punto(x + i, y + j, if i + j < 0 { c(b) } else { c(a) }); } else if d < r + 1.0 { let k = ((y + j).clamp(0, N - 1) * N + (x + i).clamp(0, N - 1)) as usize; t.p[k] *= 0.72; }
        } }
    }
    t
}
fn roca() -> Tela {
    Tela::nueva(4, |t, x, y| { // capas inclinadas, como la cordillera
        let o = t.r(x, y, 8, 9) * 5.0;
        let f = ((y as f32 + o + x as f32 * 0.25 * 4.0 / 1.0) * std::f32::consts::TAU / 16.0).sin() * 0.5 + 0.5;
        c(0x74787f).mezcla(c(0x969a9d), f * 0.45 + t.nube(x, y) * 0.55)
    })
}
fn corteza(s: u64, a: u32, b: u32, celda: i32, escamas: bool) -> Tela {
    if escamas { let mut t = piedras(s, 6, a, b, b); t.pintar(|t, x, y, p| p * (0.8 + 0.35 * t.r(x, y, 4, 5))); return t; }
    Tela::nueva(s, |t, x, y| { let n = t.r(x, y / 4, celda, 1) * 0.6 + t.r(x, y, 2, 2) * 0.15 + t.r(x, y / 2, 2, 3) * 0.25; c(a).mezcla(c(b), suave(0.25, 0.75, n)) })
}
fn corte(s: u64, borde: u32, a: u32, b: u32) -> Tela {
    Tela::nueva(s, |t, x, y| {
        let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5);
        let r = (dx * dx + dy * dy).sqrt() * 0.7 + dx.abs().max(dy.abs()) * 0.3 + t.r(x, y, 8, 1) * 1.6;
        if dx.abs().max(dy.abs()) > 13.6 { c(borde) * (0.85 + 0.3 * t.r(x, y, 2, 2)) } else { c(a).mezcla(c(b), (r * 1.5).sin() * 0.5 + 0.5) }
    })
}
fn tablas(s: u64, a: u32, b: u32) -> Tela {
    Tela::nueva(s, |t, x, y| { // tablas verticales con clavos
        let k = x / 8;
        let tono = (hash2(s, k, 3) & 255) as f32 / 255.0;
        let v = c(a).mezcla(c(b), tono * 0.4 + t.r(x, (y + k * 8) / 4, 1, 1) * 0.25 + t.r(x, y / 2, 4, 2) * 0.35);
        let clavo = x % 8 == 4 && (y == 3 || y == 28);
        if x % 8 == 0 { v * 0.62 } else if clavo { v * 0.5 } else { v }
    })
}
/// Tejuela de alerce con punta redondeada: cada hilera monta sobre la de abajo.
fn tejuela(s: u64, a: u32, b: u32) -> Tela {
    Tela::nueva(s, |t, x, y| {
        let pieza = |f: i32| { let xx = x + f.rem_euclid(2) * 4; (xx.div_euclid(8).rem_euclid(4), xx.rem_euclid(8), y - f * 8) };
        // la hilera de arriba asoma su punta sobre esta
        let f = y / 8;
        let (mut i, mut u, mut w) = pieza(f);
        let mut fila = f;
        if w < 3 { let (i2, u2, w2) = pieza(f - 1); let d = (u2 as f32 - 3.5).abs(); if (w2 - 8) as f32 <= 2.6 - d * d * 0.24 { (i, u, w, fila) = (i2, u2, w2, f - 1); } }
        let tono = (hash2(s, i, fila.rem_euclid(4)) & 255) as f32 / 255.0;
        let v = c(a).mezcla(c(b), tono * 0.55 + t.r(x, y / 3, 2, 1) * 0.35 + 0.1);
        let d = (u as f32 - 3.5).abs();
        let borde = 8.0 + 2.6 - d * d * 0.24 - w as f32;
        v * if u == 0 { 0.80 } else { 1.0 } * if borde < 1.0 { 1.10 } else if w < 4 && fila == f { 0.80 + w as f32 * 0.05 } else { 0.98 }
    })
}
/// Muro estucado y pintado: casi liso, con el paso de la llana y algo de sol.
fn estuco(s: u64, a: u32) -> Tela { Tela::nueva(s, |t, x, y| c(a) * (0.945 + 0.06 * t.r(x, y, 16, 1) + 0.035 * t.r(x, y / 2, 4, 2) + 0.02 * t.r(x, y, 1, 3))) }
/// Tablas horizontales traslapadas, como en las casas del sur.
fn tinglado(s: u64, a: u32) -> Tela {
    Tela::nueva(s, |t, x, y| { let w = y % 8; let k = (y / 8) as u64; let v = c(a) * (0.93 + 0.07 * t.r(x / 4, y, 1, 4 + k) + 0.05 * t.r(x, y, 8, 2)); let junta = x == [5, 21, 13, 29][k as usize % 4]; v * match w { 0 => 0.66, 1 => 0.86, 7 => 1.07, _ => 1.0 } * if junta { 0.84 } else { 1.0 } })
}
fn plato(borde: u32, a: u32, b: u32, motas: &[(u32, i32)]) -> Tela {
    let mut t = Tela::vacia(170 + a as u64 % 97);
    ovalo(&mut t, 16.0, 21.0, 13.5, 8.0, borde, borde); ovalo(&mut t, 16.0, 16.5, 13.5, 6.0, borde, borde); ovalo(&mut t, 16.0, 16.5, 11.5, 4.6, a, b);
    let mut z = Azar::nuevo(a as u64 + 5);
    for (q, n) in motas { for _ in 0..*n { let (an, r) = (z.entre(0.0, 6.28), z.f32().sqrt()); let (x, y) = (16.0 + an.cos() * r * 9.5, 16.0 + an.sin() * r * 3.4); for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { t.punto(x as i32 + i, y as i32 + j, c(*q) * (1.0 - 0.12 * j as f32)); } } }
    t
}
/// Mata con hojas y frutos colgando.
fn mata(s: u64, a: u32, b: u32, alto: f32, fruto: u32, n: i32, r: f32) -> Tela {
    let mut t = hierba(s, a, b, 15, alto * 0.7, alto, 1.7);
    let mut z = Azar::nuevo(s + 9);
    for _ in 0..22 { let (x, y) = (z.entre(3.0, 29.0), z.entre(31.0 - alto, 28.0)); ovalo(&mut t, x, y, 2.8, 1.9, b, a); }
    for _ in 0..n { let (x, y) = (z.entre(5.0, 27.0), z.entre(33.0 - alto, 27.0)); ovalo(&mut t, x, y, r, r, fruto, fruto); }
    t
}
fn zinc(a: u32) -> Tela {
    Tela::nueva(a as u64, |t, x, y| { let o = (x as f32 * std::f32::consts::TAU / 8.0).sin(); let oxido = suave(0.72, 0.95, t.r(x, y, 8, 5) * 0.7 + t.r(x, y, 2, 6) * 0.3); let v = c(a) * (0.86 + o * 0.16 + 0.06 * t.nube(x, y)); (if y % 16 == 0 { v * 0.75 } else { v }).mezcla(c(0x8a5a3c), oxido * 0.28) })
}
fn telar(f: u32, a: u32, b: u32) -> Tela {
    Tela::nueva(f as u64, |_, x, y| {
        let (u, w) = ((x % 16 - 8).abs(), (y % 16 - 8).abs());
        let r = u + w;
        let v = if r < 3 { c(b) } else if r == 5 || r == 6 { c(a) } else if y % 16 == 0 { c(b) } else { c(f) };
        v * if (x + y) % 2 == 0 { 1.0 } else { 0.9 }
    })
}
fn hojas(s: u64, a: u32, b: u32, hueco: f32, flor: Option<u32>) -> Tela {
    let mut t = Tela::nueva(s, |t, x, y| c(a) * (0.75 + 0.3 * t.nube(x, y)));
    let mut z = Azar::nuevo(s);
    for y in 0..N { for x in 0..N { if t.r(x, y, 4, 7) * 0.6 + t.r(x, y, 2, 8) * 0.4 < hueco { t.a[(y * N + x) as usize] = 0.0; } } }
    for _ in 0..70 { // hojitas ovaladas con luz arriba
        let (x, y, h) = (z.entero(0, N), z.entero(0, N), z.f32());
        let col = c(a).mezcla(c(b), h);
        for (i, j, k) in [(0, 0, 1.0), (1, 0, 1.0), (0, 1, 0.86), (1, 1, 0.8), (2, 1, 0.7), (-1, 0, 0.92)] { t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), col * k); }
    }
    if let Some(f) = flor { for _ in 0..13 { let (x, y) = (z.entero(1, N - 1), z.entero(1, N - 1)); for (i, j) in [(0, -1), (-1, 0), (1, 0), (0, 1)] { t.punto(x + i, y + j, c(f)); } t.punto(x, y, c(0xe8b64a)); } }
    t
}
/// Hojas largas que salen del suelo. (cantidad, alto mínimo, alto máximo, apertura)
fn hierba(s: u64, a: u32, b: u32, n: i32, h0: f32, h1: f32, ab: f32) -> Tela {
    let mut t = Tela::vacia(s);
    let mut z = Azar::nuevo(s);
    for i in 0..n {
        let x0 = 16.0 + (i as f32 / n as f32 - 0.5) * 20.0 + z.entre(-1.5, 1.5);
        let (h, d, k) = (z.entre(h0, h1), (x0 - 16.0) * 0.06 * ab + z.entre(-0.3, 0.3) * ab, z.f32());
        for j in 0..h as i32 { let f = j as f32 / h; let x = (x0 + d * f * f * 12.0) as i32; let col = c(a).mezcla(c(b), f * 0.7 + k * 0.3); t.punto(x, N - 1 - j, col); if f < 0.6 { t.punto(x + 1, N - 1 - j, col * 0.86); } }
    }
    t
}
fn flor(s: u64, petalo: u32, centro: u32, tipo: u32) -> Tela {
    let mut t = hierba(s, 0x3f6b35, 0x6f9a4b, 6, 5.0, 11.0, 1.4);
    let mut z = Azar::nuevo(s + 9);
    for (x, y) in [(10, 13), (21, 10), (16, 5)] {
        for j in y..N { t.punto(x + ((j - y) as f32 * 0.05 * (16 - x) as f32 * 0.2) as i32, j, c(0x55823f)); }
        for j in -4i32..=4 { for i in -4i32..=4 {
            let (r, g) = (((i * i + j * j) as f32).sqrt(), (j as f32).atan2(i as f32));
            let lim = match tipo { 0 => 2.6 + 1.7 * (g * 3.0 + 0.5).cos(), 1 => 3.4 + 0.5 * (g * 5.0).cos(), _ => if j > -1 { 3.3 } else { 1.8 } };
            if r < lim { t.punto(x + i, y + j, if r < 1.1 { c(centro) } else { c(petalo) * (0.78 + 0.07 * (4.0 - r) + z.f32() * 0.08) }); }
        } }
    }
    t
}

fn tela(s: u64, a: u32) -> Tela { Tela::nueva(s, |t, x, y| c(a) * (0.9 + 0.1 * t.nube(x, y) - if (x + y) % 2 == 0 { 0.05 } else { 0.0 } - if x % 4 == 0 || y % 4 == 0 { 0.03 } else { 0.0 })) }
fn liso(s: u64, a: u32, v: f32) -> Tela { Tela::nueva(s, |t, x, y| c(a) * (1.0 - v * 0.5 + v * t.nube(x, y))) }
fn ovalo(t: &mut Tela, cx: f32, cy: f32, rx: f32, ry: f32, a: u32, b: u32) {
    for y in 0..N { for x in 0..N { let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry); let r = dx * dx + dy * dy; if r < 1.0 { let k = (r * 0.7 + (dx + dy) * 0.18 + t.r(x, y, 4, 2) * 0.35 - 0.1).clamp(0.0, 1.0); t.punto(x, y, c(a).mezcla(c(b), k) * if r > 0.82 { 0.82 } else { 1.0 }); } } }
}
/// Mango en diagonal y cabeza según la herramienta.
fn util(k: u8, a: u32, b: u32) -> Tela {
    let mut t = Tela::vacia(182 + k as u64);
    let mango = |t: &mut Tela, de: i32, a: i32| for i in de..a { for w in 0..3 { t.punto(4 + i + w, 27 - i, c([0xa8764a, 0x8a5c36, 0x6a4426][w as usize])); } };
    let filo = |i: f32| c(a).mezcla(c(b), i.clamp(0.0, 1.0));
    match k {
        0 => { mango(&mut t, 0, 20); for i in 0..60 { let g = -0.35 + i as f32 / 59.0 * 2.27; let (x, y) = (12.0 + g.sin() * 15.0, 20.0 - g.cos() * 15.0); for w in 0..4 { t.punto((x - w as f32 * g.sin()) as i32, (y + w as f32 * g.cos()) as i32, filo(w as f32 / 3.5)); } } }
        1 => { mango(&mut t, 0, 21); for y in 0..13 { let w = 13 - (y - 5i32).abs() / 2; for x in 0..w { if x + y > 2 { t.punto(12 + x - y / 3, 3 + y, filo(1.0 - x as f32 / 13.0 * 0.4 - y as f32 / 26.0)); } } } for y in 0..13 { t.punto(12 - y / 3, 3 + y, c(a)); } }
        2 => { mango(&mut t, 0, 15); for y in 0..14 { for x in 0..14 { let (p, q): (i32, i32) = (x - 6, y - 7); if (p + q).abs() < 9 && (p - q).abs() < 7 + (q < 0) as i32 { t.punto(17 + x - 1, 3 + y - 1, filo((x + y) as f32 / 26.0)); } } } }
        3 => { mango(&mut t, 0, 9); for i in 0..80 { let g = -2.6 + i as f32 / 79.0 * 3.9; let g2 = i as f32 / 79.0; let (x, y) = (17.0 + g.cos() * 10.0, 13.0 + g.sin() * 10.0); for w in 0..((4.0 * (1.0 - g2 * 0.6)) as i32).max(1) { t.punto((x - w as f32 * g.cos()) as i32, (y - w as f32 * g.sin()) as i32, filo(w as f32 / 4.0)); } } }
        // corvo: hoja recta que termina en garra
        _ => { mango(&mut t, 0, 8); for w in -3..4 { t.punto(12 + w, 20 + w, c(0xc9a24a)); t.punto(13 + w, 20 + w, c(0x8a6a24)); } for i in 0..14 { for w in 0..4 { t.punto(12 + i + w / 2, 18 - i - (w + 1) / 2, filo(w as f32 / 3.5)); } } for i in 0..26 { let g = -0.8 + i as f32 * 0.11; for w in 0..3 { t.punto((23.0 + g.cos() * (5.0 - w as f32)) as i32, (6.0 + g.sin() * (5.0 - w as f32)) as i32, filo(w as f32 / 3.0)); } } }
    }
    t
}
fn caja_t(t: &mut Tela, x0: i32, y0: i32, x1: i32, y1: i32, a: u32) { for y in y0..y1 { for x in x0..x1 { t.punto(x, y, c(a)); } } }
/// Paisaje para los cuadros: cielo, suelo y un motivo encima.
fn cuadro(s: u64, alto: u32, bajo: u32, suelo: u32, linea: i32, motivo: impl Fn(&mut Tela)) -> Tela {
    let mut t = Tela::nueva(s, |t, x, y| if y < linea { c(alto).mezcla(c(bajo), y as f32 / linea as f32) * (0.95 + 0.1 * t.r(x, y, 4, 1)) } else { c(suelo) * (0.8 + 0.35 * t.r(x, y, 2, 2)) });
    motivo(&mut t); t
}
fn pintar(q: T) -> Tela {
    let t = q;
    match q {
        T::PastoArriba => { let mut t = manchas(1, 0xa9ad9c, 0xdfe2cd); let mut z = Azar::nuevo(5); for _ in 0..90 { let (x, y) = (z.entero(0, N), z.entero(0, N)); let k = z.entre(0.8, 1.18); for j in 0..2 { let i = ((y + j) % N * N + x) as usize; t.p[i] *= k; } } t }
        T::PastoLado => { // el pasto baja en pendiente suave; el alfa marca qué parte lleva el color del bioma
            let mut t = manchas(2, 0x6e503c, 0x8f6b4e);
            let g = pintar(T::PastoArriba);
            for x in 0..N { let h = 7.0 + 3.0 * (x as f32 * std::f32::consts::TAU / 32.0).sin() + 1.6 * (x as f32 * std::f32::consts::TAU / 10.6667).sin(); for y in 0..N { let i = (y * N + x) as usize; if (y as f32) < h { t.p[i] = g.p[i] * (1.0 - 0.02 * y as f32); } else { t.a[i] = 0.5; if (y as f32) < h + 1.6 { t.p[i] *= 0.7; } } } }
            t
        }
        T::Tierra => { let mut t = manchas(2, 0x6e503c, 0x8f6b4e); let mut z = Azar::nuevo(8); for _ in 0..9 { let (x, y) = (z.entero(1, 30), z.entero(1, 30)); t.punto(x, y, c(0xa98a6b)); t.punto(x + 1, y, c(0x9b7c5e)); } t }
        T::Roca => roca(),
        T::Bolones => piedras(6, 4, 0x4d5052, 0x85898a, 0xaba79c),
        T::Arena => Tela::nueva(7, |t, x, y| c(0xd9c08d).mezcla(c(0xeed9a8), t.nube(x, y) * 0.6 + 0.4 * (0.5 + 0.5 * ((y as f32 + t.r(x, y, 16, 3) * 6.0) * std::f32::consts::TAU / 8.0).sin()))),
        T::Ripio => piedras(8, 7, 0x5b5853, 0x827d76, 0xa8a198),
        T::Nieve => manchas(9, 0xdfe9f2, 0xfbfdff),
        T::Hielo => Tela::nueva(10, |t, x, y| { let (d, _) = t.celdas(x, y, 2); c(0xe6f7fd).mezcla(c(0x8cc6de), suave(0.0, 0.12, d) * (0.65 + 0.35 * t.nube(x, y))) }),
        T::Agua => Tela::nueva(11, |t, x, y| c(0x9cc7cf).mezcla(c(0xc3e2e2), t.nube(x, y))),
        T::Sal => Tela::nueva(12, |t, x, y| { let (d, _) = t.celdas(x, y, 2); c(0xffffff).mezcla(c(0xe6e2da) * (0.94 + 0.08 * t.nube(x, y)), suave(0.02, 0.14, d)) }),
        T::BasaltoArriba => piedras(13, 3, 0x26272c, 0x43454c, 0x54565c),
        T::BasaltoLado => Tela::nueva(14, |t, x, y| { let k = x % 11; let v = c(0x3c3e45).mezcla(c(0x585a61), t.r(x, y / 4, 4, 1) * 0.5 + if k < 5 { 0.4 } else { 0.1 }); if k == 0 || (y + x / 11 * 13) % 27 == 0 { v * 0.55 } else { v } }),
        T::Ceniza => manchas(15, 0x4b4846, 0x6d6966),
        T::Greda => Tela::nueva(16, |t, x, y| { let b = ((y as f32 + t.r(x, y, 16, 2) * 4.0) * std::f32::consts::TAU / 16.0).sin() * 0.5 + 0.5; c(0xa5563a).mezcla(c(0xc9774e), b * 0.7 + t.nube(x, y) * 0.3) }),
        T::GredaClara => Tela::nueva(17, |t, x, y| { let b = ((y as f32 + t.r(x, y, 16, 2) * 4.0) * std::f32::consts::TAU / 16.0).sin() * 0.5 + 0.5; c(0xcf9f70).mezcla(c(0xe6c99c), b * 0.7 + t.nube(x, y) * 0.3) }),
        T::Ardiente => Tela::nueva(18, |t, x, y| { let (d, id) = t.celdas(x, y, 4); c(0xffd566).mezcla(c(0xf0641e), suave(0.0, 0.14, d)).mezcla(c(0x3a2422) * (0.8 + id * 0.6), suave(0.12, 0.3, d)) }),
        T::Cimiento => piedras(19, 3, 0x0f1016, 0x23242e, 0x383a48),
        T::Musgo => hojas(20, 0x55702f, 0x8fa64a, -1.0, None),
        T::VetaHierro => veta(24, 0xb08a72, 0xe6cdb8), T::VetaPlata => veta(25, 0xb8c4cc, 0xf4fafc), T::VetaOro => veta(26, 0xd9a62a, 0xffe27a), T::Caliche => manchas(27, 0xd9c7a6, 0xf6efe0),
        T::OroPulido => { let mut t = manchas(28, 0xd8a02c, 0xffd866); for i in 0..N { for (x, y) in [(i, 0), (i, N - 1), (0, i), (N - 1, i)] { t.punto(x, y, c(0xa8741a)); } } for i in 6..26 { t.punto(i, 6, c(0xfff0b0)); t.punto(6, i, c(0xfff0b0)); } t }
        T::UmbralMinche | T::UmbralCesares => {
            // piedra labrada con un remolino al medio
            let oro = t == T::UmbralCesares;
            let mut q = manchas(29, if oro { 0x9a7a34 } else { 0x1b1722 }, if oro { 0xe8c65a } else { 0x3a3046 });
            for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); if r < 12.0 { let g = dy.atan2(dx) + r * 0.45; let k = (g * 3.0).sin() * 0.5 + 0.5; q.punto(x, y, if oro { c(0x2f6fd0).mezcla(c(0xc8f0ff), k * (1.0 - r / 14.0)) } else { c(0x7a1408).mezcla(c(0xffb040), k * (1.0 - r / 14.0)) }); } else if r < 13.6 { q.punto(x, y, c(if oro { 0xfff0b0 } else { 0x0c0a10 })); } } }
            q
        }
        T::Telarana => { let mut t = Tela::vacia(170); for k in 0..8 { let a = k as f32 * std::f32::consts::FRAC_PI_4; for r in 0..22 { t.punto((16.0 + a.cos() * r as f32) as i32, (16.0 + a.sin() * r as f32) as i32, c(0xe8ecef)); } } for r in [5.0f32, 9.0, 13.0] { for k in 0..90 { let a = k as f32 * 0.0698; let w = r * (0.86 + 0.14 * (a * 8.0).cos().abs()); t.punto((16.0 + a.cos() * w) as i32, (16.0 + a.sin() * w) as i32, c(0xd2d8dc)); } } t }
        T::Carbon => { let mut t = Tela::vacia(171); ovalo(&mut t, 16.0, 17.0, 11.0, 9.5, 0x3a3c44, 0x131418); ovalo(&mut t, 12.0, 13.0, 4.0, 3.0, 0x5a5e68, 0x2a2c32); t }
        T::Palo => { let mut t = Tela::vacia(172); for k in 0..22 { for w in 0..3 { t.punto(5 + k + w, 26 - k, c([0xb98252, 0x9a6a40, 0x7a5030][w as usize])); } } t }
        T::LingoteCobre | T::LingoteHierro | T::LingotePlata | T::LingoteOro => { let (a, b) = match t { T::LingoteCobre => (0xf0a068, 0xa8552a), T::LingoteHierro => (0xeceff2, 0x8f979f), T::LingotePlata => (0xffffff, 0xa9b8c4), _ => (0xffe27a, 0xc08a1c) }; let mut t = Tela::vacia(173); for y in 0..10 { for x in 0..20 - y / 2 { t.punto(5 + x + y / 3, 13 + y, c(a).mezcla(c(b), y as f32 / 10.0)); } } for x in 0..17 { for y in 0..3 { t.punto(8 + x, 10 + y, c(a)); } } t }
        T::LitioItem => { let mut t = Tela::vacia(174); for (x, y, h) in [(10, 25, 16), (16, 27, 22), (22, 25, 14)] { for k in 0..h { let w = if k > h - 5 { (h - k) / 2 } else { 3 }; for d in -w..=w { t.punto(x + d, y - k, c(0xb8fffa).mezcla(c(0x2c9aa4), (d + w) as f32 / (2 * w + 1) as f32)); } } } t }
        T::Salitre => { let mut t = Tela::vacia(175); ovalo(&mut t, 16.0, 21.0, 12.0, 6.5, 0xffffff, 0xcfc8b8); ovalo(&mut t, 15.0, 16.0, 7.0, 5.0, 0xffffff, 0xdcd6c8); t }
        T::Boleadoras => { let mut t = Tela::vacia(176); for (x, y) in [(6.0f32, 8.0f32), (25.0, 9.0), (15.0, 26.0)] { for k in 0..40 { let f = k as f32 / 39.0; t.punto(mezcla(16.0, x, f) as i32, mezcla(14.0, y, f) as i32, c(0x9a6a40)); } ovalo(&mut t, x, y, 5.0, 5.0, 0xa8adb4, 0x5c6068); } t }
        T::MantaCuero | T::CorazaCobre | T::CorazaHierro | T::CorazaLitio => { let (a, b) = match t { T::MantaCuero => (0xb8794a, 0x7a4a28), T::CorazaCobre => (0xe8955a, 0x9a4f28), T::CorazaHierro => (0xe6eaee, 0x8f979f), _ => (0x8ff0ec, 0x3aa8b0) }; let mut t = Tela::vacia(177); for y in 4..28 { let w = if y < 8 { 11 } else if y < 14 { 13 } else { 9 }; for x in 16 - w..16 + w { if y < 9 && (13..19).contains(&x) { continue; } t.punto(x, y, c(a).mezcla(c(b), ((x - 16 + w) as f32 / (2 * w) as f32) * 0.8 + (y % 6 == 0) as i32 as f32 * 0.3)); } } t }
        T::CorazonFuego => { let mut t = Tela::vacia(178); ovalo(&mut t, 11.0, 12.0, 7.0, 7.0, 0xffb040, 0xb02010); ovalo(&mut t, 21.0, 12.0, 7.0, 7.0, 0xff9030, 0xa01808); for y in 14..29 { let w = (29 - y) * 11 / 15; for x in 16 - w..16 + w { t.punto(x, y, c(0xff8020).mezcla(c(0x901008), (y - 14) as f32 / 15.0)); } } for k in 0..9 { t.punto(12 + k, 9 + (k * 7 % 5), c(0xfff0a0)); } t }
        T::Pinon => { let mut t = Tela::vacia(179); for (x, y) in [(10.0, 12.0), (20.0, 14.0), (13.0, 22.0), (23.0, 23.0)] { ovalo(&mut t, x, y, 3.6, 6.2, 0xc8743a, 0x6e3416); } t }
        T::Cochayuyo => { let mut t = Tela::vacia(180); for k in 0..4 { for y in 4..28 { let x = 7 + k * 6 + (((y + k * 3) as f32 * 0.5).sin() * 1.6) as i32; for d in 0..4 { t.punto(x + d, y, c([0x6a4a22, 0x553818, 0x432a10, 0x33200c][d as usize])); } } } t }
        T::Tronadura | T::TronaduraChuqui => { // cartuchos amarrados con una huincha
            let (a, b, f) = if t == T::Tronadura { (0xd8483a, 0x8e241e, 0xf2e8d2) } else { (0xe0902c, 0x8f5418, 0x23262c) };
            let mut u = manchas(200, a, b);
            for x in 0..N { let k = (x % 8 - 4).abs() as f32 / 4.0; for y in 0..N { u.punto(x, y, c(a).mezcla(c(b), k * k)); } if x % 8 == 0 { for y in 0..N { u.punto(x, y, c(0x3a1210)); } } }
            for y in 11..21 { for x in 0..N { u.punto(x, y, c(f)); } } for x in 0..N { u.punto(x, 11, c(0x5a4a3a)); u.punto(x, 20, c(0x5a4a3a)); }
            let d = c(if t == T::Tronadura { 0xb02a20 } else { 0xf0b030 }); for (x, y) in [(16, 13), (15, 14), (17, 14), (14, 15), (18, 15), (13, 16), (19, 16), (12, 17), (20, 17), (12, 18), (13, 18), (14, 18), (15, 18), (16, 18), (17, 18), (18, 18), (19, 18), (20, 18), (16, 15), (16, 16)] { u.punto(x, y, d); }
            u
        }
        T::FuriaCherufe => { let mut u = manchas(201, 0x1c181a, 0x36292a); for i in 0..N { for (x, y) in [(i, 0), (i, 31), (0, i), (31, i)] { u.punto(x, y, c(0xd8a02c)); } } for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); let g = dy.atan2(dx); if r < 4.0 { u.punto(x, y, c(0xfff0a0)); } else if (5.5..11.5).contains(&r) && ((g / std::f32::consts::TAU * 3.0 + 3.25).fract() < 0.5) { u.punto(x, y, c(0xff7a1a)); } } } u }
        T::Chispero => { let mut u = Tela::vacia(202); for i in 0..16 { for w in 0..3 { u.punto(6 + i, 20 + w - i / 4, c([0xd8dde2, 0xa8b0b8, 0x7c848c][w as usize])); } } for i in 0..9 { for w in 0..4 { u.punto(5 + w + i / 5, 21 + i, c(if w < 2 { 0xd8483a } else { 0x9c2a22 })); } } for (x, y) in [(24, 14), (26, 11), (27, 16), (23, 10), (29, 13), (25, 18)] { u.punto(x, y, c(0xffc040)); u.punto(x + 1, y, c(0xff8a20)); } u }
        T::Balde | T::BaldeAgua | T::BaldeLava => { let mut u = Tela::vacia(190); for y in 0..18 { let w = 10 - y * 3 / 18; for x in -w..=w { u.punto(16 + x, 10 + y, c(0xe6eaee).mezcla(c(0x8f979f), (x + w) as f32 / (2 * w + 1) as f32)); } } let (a, b) = match t { T::BaldeAgua => (0x5fb4e8, 0x2f6fc0), T::BaldeLava => (0xffc040, 0xe0480c), _ => (0x6a7078, 0x4a5058) }; ovalo(&mut u, 16.0, 10.5, 9.0, 3.0, a, b); for k in 0..60 { let g = 3.3 + k as f32 / 59.0 * 2.8; u.punto((16.0 + g.cos() * 10.0) as i32, (10.0 + g.sin() * 8.0) as i32, c(0x5c6068)); } u }
        T::Rumpa => { let mut t = Tela::vacia(181); ovalo(&mut t, 16.0, 17.0, 10.0, 11.0, 0x9ccc5a, 0x4f7f2a); for k in 0..14 { t.punto(8 + k * 5 % 17, 8 + k * 7 % 19, c(0xeef4d0)); } t }
        T::VetaCarbon => veta(21, 0x1f2024, 0x3a3c44), T::VetaCobre => veta(22, 0xc06a36, 0xf0a868), T::VetaLapis => veta(23, 0x1f3f9e, 0x4f7fe0),
        T::Cristal => Tela::nueva(24, |t, x, y| { let (d, id) = t.celdas(x, y, 3); c(0xffffff).mezcla(c(0x7fe0d6).mezcla(c(0xb8a5f2), id), suave(0.0, 0.16, d)) * (0.85 + 0.15 * t.nube(x, y)) }),
        T::CorteAraucaria => corte(25, 0x5d5249, 0xb98f63, 0xd2ab7c), T::TroncoAraucaria => corteza(26, 0x453b34, 0x7d7064, 4, true),
        T::CorteLenga => corte(27, 0x8f8b83, 0xc99a76, 0xe0b795), T::TroncoLenga => { let mut t = corteza(28, 0x8b877f, 0xc4bfb4, 4, false); let mut z = Azar::nuevo(4); for _ in 0..9 { let (x, y, l) = (z.entero(0, 28), z.entero(0, N), z.entero(3, 8)); for i in 0..l { t.punto(x + i, y, c(0x55504a)); } } t }
        T::CorteUlmo => corte(29, 0x5c4a3b, 0xa06f4b, 0xbb8a62), T::TroncoUlmo => corteza(30, 0x4c3c30, 0x83694f, 4, false),
        T::CorteAlerce => corte(31, 0x6b3c2a, 0xa9583a, 0xc97652), T::TroncoAlerce => corteza(32, 0x5e3425, 0xa0603f, 2, false),
        T::HojasAraucaria => { // ramas cubiertas de escamas puntiagudas, cruzadas al azar
            let mut t = hojas(33, 0x1f4030, 0x2f5a3f, 0.2, None);
            let mut z = Azar::nuevo(33);
            for _ in 0..13 { let (x, y, g) = (z.entre(0.0, 32.0), z.entre(0.0, 32.0), z.entre(-0.7, 0.7)); let col = c(0x376646).mezcla(c(0x6b9460), z.f32()); for i in 0..z.entero(9, 17) { let (u, w) = ((x + i as f32 * g.cos()) as i32, (y + i as f32 * g.sin()) as i32); for (k, b) in [(0, 1.0), (-1, 0.82), (1, 0.7)] { if k == 0 || i % 2 == 0 { t.punto(u.rem_euclid(N), (w + k).rem_euclid(N), col * b); } } } }
            t
        }
        T::HojasLenga => hojas(34, 0x9e2f25, 0xe0673a, 0.3, None), T::HojasDoradas => hojas(35, 0xb8761f, 0xf0bf45, 0.3, None),
        T::HojasUlmo => hojas(36, 0x2c5a33, 0x5f9447, 0.28, None), T::HojasFlor => hojas(37, 0x2f5e36, 0x659a4c, 0.28, Some(0xfaf6ea)), T::HojasAlerce => hojas(38, 0x2a5347, 0x558571, 0.34, None),
        T::TablasAraucaria => tablas(39, 0xb68a5c, 0xd9b483), T::TablasLenga => tablas(40, 0xc08d6c, 0xe6c0a0), T::TablasUlmo => tablas(41, 0x7d5539, 0xa67a55), T::TablasAlerce => tablas(42, 0x9c4d32, 0xc4704b),
        T::Tejuela => tejuela(43, 0x8f8478, 0xb9ab98), T::TejuelaAzul => tejuela(44, 0x35607c, 0x5d8ca6),
        T::Adobe => Tela::nueva(45, |t, x, y| { let f = y / 16; let xx = x + f * 16; if y % 16 == 0 || xx % 32 == 0 { c(0x8a6846) } else { c(0xb48d62).mezcla(c(0xcfa97c), t.nube(x, y)) * if t.r(x, y / 2, 1, 6) > 0.93 { 1.15 } else { 1.0 } } }),
        T::Ladrillo => Tela::nueva(46, |t, x, y| { let f = y / 8; let xx = x + (f % 2) * 8; if y % 8 == 7 || xx % 16 == 15 { c(0xd3c4ae) * 0.92 } else { let k = (hash2(46, xx / 16 % 2, f) & 255) as f32 / 255.0; c(0x96432f).mezcla(c(0xbd6345), k * 0.7 + t.nube(x, y) * 0.3) } }),
        T::Sillar => Tela::nueva(47, |t, x, y| { let m = x.min(y).min(31 - x).min(31 - y); let v = c(0x9a9da0).mezcla(c(0xb8b9b6), t.nube(x, y)); if m == 0 { v * 0.66 } else if m == 1 && x + y < 32 { v * 1.12 } else if m == 1 { v * 0.84 } else { v } }),
        T::Baldosa => Tela::nueva(48, |t, x, y| { let (u, w) = (x % 16 - 8, y % 16 - 8); let v = if u * u + w * w < 22 { c(0x2f6f73) } else if u.abs() + w.abs() > 11 { c(0xd98b4e) } else { c(0xf0e6d2) }; if x % 16 == 0 || y % 16 == 0 { c(0xb9ae9b) } else { v * (0.94 + 0.08 * t.nube(x, y)) } }),
        T::Vidrio => { let mut t = Tela::vacia(49); for y in 0..N { for x in 0..N { let m = x.min(y).min(31 - x).min(31 - y); if m < 2 { t.punto(x, y, c(if m == 0 { 0x9cc3c9 } else { 0xd8eef0 })); } else if (x + y == 20 || x + y == 21 || x + y == 25) && x > 5 && y > 5 { t.punto(x, y, c(0xf4feff)); } } } t }
        T::Cobre => Tela::nueva(50, |t, x, y| { let v = c(0xb9673c).mezcla(c(0xe39a66), t.r(x / 8, y, 2, 1) * 0.3 + t.nube(x, y) * 0.7); if x % 16 == 0 || y % 32 == 0 { v * 0.68 } else if (x % 16 == 3 || x % 16 == 13) && y % 8 == 4 { v * 1.25 } else { v } }),
        T::CobreVerde => Tela::nueva(51, |t, x, y| { let v = c(0x4f9384).mezcla(c(0x8cc7b2), t.nube(x, y)).mezcla(c(0xa8683f), suave(0.6, 0.8, t.r(x, y, 8, 7)) * 0.6); if x % 16 == 0 || y % 32 == 0 { v * 0.7 } else { v } }),
        T::Lapis => Tela::nueva(52, |t, x, y| { let v = c(0x1d3d94).mezcla(c(0x3f68c9), t.nube(x, y)); if t.r(x, y, 1, 8) > 0.965 { c(0xe5c66a) } else if x.min(y).min(31 - x).min(31 - y) == 0 { v * 0.7 } else { v } }),
        T::Farol => Tela::nueva(53, |_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let m = dx.abs().max(dy.abs()); let r = (dx * dx + dy * dy).sqrt(); if m > 13.0 || (m > 11.0 && (dx.abs() - dy.abs()).abs() < 3.0) { c(0x2e4a50) } else if dx.abs() < 1.0 || dy.abs() < 1.0 { c(0xb5803f) } else { c(0xfff6d0).mezcla(c(0xffb64f), r / 16.0) } }),
        T::ZincRojo => zinc(0xc24a3c), T::ZincAmarillo => zinc(0xe6b23e), T::ZincCeleste => zinc(0x6db4cf), T::ZincVerde => zinc(0x5f9c6a), T::ZincRosa => zinc(0xe08fa4), T::ZincBlanco => zinc(0xe9e5dc),
        T::TelarRojo => telar(0xa32e2c, 0xf0e3cb, 0x1d1a1d), T::TelarGris => telar(0x8b8580, 0xf2ece0, 0x3b3735),
        T::Copao => Tela::nueva(56, |t, x, y| { let k = x % 8; if k == 0 && y % 6 == 2 { c(0xf4ecd0) } else { c(0x3e6a41).mezcla(c(0x7da05c), if k < 4 { k as f32 / 4.0 } else { (8 - k) as f32 / 4.0 } * 0.8 + 0.2 * t.nube(x, y)) } }),
        T::CopaoArriba => Tela::nueva(57, |t, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let g = dy.atan2(dx); let r = (dx * dx + dy * dy).sqrt(); if r < 3.0 { c(0xe8a9b4) } else { c(0x4a7848).mezcla(c(0x86a962), (g * 8.0).sin() * 0.35 + 0.4 + 0.2 * t.nube(x, y)) } }),
        T::Hierba => hierba(58, 0x8f9684, 0xe4ead0, 15, 9.0, 23.0, 1.0),
        T::Coiron => hierba(59, 0xa08a4a, 0xecd68a, 24, 12.0, 24.0, 1.5),
        T::Helecho => { let mut t = Tela::vacia(60); for (g, l) in [(-1.15f32, 17.0f32), (-0.6, 22.0), (0.0, 25.0), (0.6, 22.0), (1.15, 17.0)] { for i in 0..(l * 2.0) as i32 { let f = i as f32 / (l * 2.0); let (x, y) = (16.0 + g.sin() * l * f * (0.7 + 0.5 * f), 31.0 - g.cos() * l * f + g.abs() * 6.0 * f * f); let a = ((1.0 - f) * 4.5) as i32; for k in -a..=a { if i % 3 != 0 || k == 0 { t.punto(x as i32 + k, y as i32 + k.abs() / 2, c(0x8a9a78).mezcla(c(0xd6e2b4), 1.0 - k.abs() as f32 / 6.0)); } } } } t }
        T::Nalca => { let mut t = Tela::vacia(61); for (x, y, r) in [(9, 14, 8.5f32), (23, 11, 8.0), (16, 21, 7.0)] { for j in y..N { let k = x + (16 - x) * (j - y) / (N - y); t.punto(k, j, c(0xa84a44)); t.punto(k + 1, j, c(0x7f3535)); } for j in -9i32..=9 { for i in -9i32..=9 { let (d, g) = (((i * i) as f32 + (j * j) as f32 * 2.2).sqrt(), (j as f32 * 1.5).atan2(i as f32)); if d < r * (0.88 + 0.13 * (g * 9.0).cos()) { t.punto(x + i, y + j, if (g * 4.5).cos().abs() < 0.16 { c(0xa6bf6a) } else { c(0x33622f).mezcla(c(0x6a9a45), 0.5 - j as f32 / 12.0) }); } } } } t }
        T::Ananuca => flor(62, 0xd8362f, 0xf5d36a, 0), T::Suspiro => flor(63, 0x9a6fd0, 0xfdf6e0, 1), T::Topa => flor(64, 0xf2b83a, 0xb5522c, 2),
        T::Hongo => { let mut t = Tela::vacia(65); for (x, y, r) in [(10, 17, 5), (21, 20, 4), (16, 10, 6)] { for j in y..N { t.punto(x, j, c(0xd8e8e0)); t.punto(x + 1, j, c(0xa9c0ba)); } for j in -r..=0 { for i in -r..=r { if i * i + j * j * 2 <= r * r { t.punto(x + i, y + j, if (i * 3 + j * 5) % 7 == 0 { c(0xf2fff6) } else { c(0x3fc3b0).mezcla(c(0x9af5dc), -j as f32 / r as f32) }); } } } } t }
        T::Lava => Tela::nueva(70, |t, x, y| { let (d, _) = t.celdas(x, y, 2); let n = t.nube(x, y); c(0xfff0a0).mezcla(c(0xff8a24), suave(0.0, 0.3, d)).mezcla(c(0xc22f0c), suave(0.25, 0.8, d * 0.8 + n * 0.5)) }),
        T::Obsidiana => Tela::nueva(71, |t, x, y| { let (d, id) = t.celdas(x, y, 3); c(0x6a5f86).mezcla(c(0x17131f).mezcla(c(0x2d2540), id), suave(0.0, 0.1, d)) }),
        T::HieloAzul => Tela::nueva(72, |t, x, y| { let b = ((y as f32 + t.r(x, y, 16, 2) * 9.0) * std::f32::consts::TAU / 16.0).sin() * 0.5 + 0.5; c(0x5fb2dc).mezcla(c(0xc4ebf7), b * 0.6 + t.nube(x, y) * 0.4) }),
        T::Llareta => piedras(73, 5, 0x5f7d2c, 0x86ab3c, 0xa8c955),
        T::CortePalma => corte(74, 0x8a8378, 0xb79f7c, 0xc9b490), T::TroncoPalma => Tela::nueva(75, |t, x, y| { let v = c(0x857d72).mezcla(c(0xaaa294), t.nube(x, y)); if (y + (t.r(x, y, 8, 3) * 2.0) as i32) % 5 == 0 { v * 0.72 } else { v } }),
        T::HojasPalma => { let mut t = Tela::vacia(76); for k in 0..11 { let g = k as f32 * 3.0 - 1.0; for i in 0..N { let y = (g + (i as f32 * 0.2).sin() * 2.0) as i32; let col = c(0x2f6a3a).mezcla(c(0x77a657), (i % 9) as f32 / 9.0); t.punto(i, y.rem_euclid(N), col); if (i + k) % 3 != 0 { t.punto(i, (y + 1).rem_euclid(N), col * 0.8); } } } t }
        T::TroncoQuillay => corteza(77, 0x6a5e52, 0xa0937f, 4, false), T::HojasQuillay => hojas(78, 0x4c6a3a, 0x8ba463, 0.28, None), T::HojasEspino => hojas(79, 0x5c6a34, 0x8d9348, 0.42, Some(0xf3bf2e)),
        T::CorteArrayan => corte(80, 0xb4622f, 0xd99a68, 0xe8b383), T::TroncoArrayan => { let mut t = manchas(81, 0xb95f2c, 0xdb8344); let mut z = Azar::nuevo(81); for _ in 0..12 { let (x, y) = (z.entero(0, N), z.entero(0, N)); for j in 0..5 { for i in 0..3 { t.punto((x + i) % N, (y + j) % N, c(0xefd5ae)); } } } t } T::HojasArrayan => hojas(82, 0x2a5a34, 0x5c9150, 0.26, Some(0xfbf7ee)),
        T::Encalado => Tela::nueva(83, |t, x, y| c(0xe4dccd).mezcla(c(0xfbf7ee), t.nube(x, y) * 0.8 + 0.2).mezcla(c(0xbd9468), suave(0.8, 0.95, t.r(x, y, 8, 5)) * 0.6)),
        T::Pirca => piedras(84, 5, 0x6d5c4a, 0x9a7f63, 0xc0a486),
        T::Paja => Tela::nueva(85, |t, x, y| { let k = t.r(x, y / 6, 1, 2) * 0.6 + t.r(x, y, 4, 3) * 0.4; let v = c(0x9a7b3e).mezcla(c(0xdcc27a), k); if y % 16 > 13 { v * 0.7 } else { v } }),
        // teja muslera: canales curvos que montan hilera sobre hilera
        T::Teja => Tela::nueva(86, |t, x, y| { let (u, w, f) = (x % 8, y % 16, y / 16); let lomo = ((u as f32 + 0.5) * std::f32::consts::PI / 8.0).sin(); let tono = (hash2(86, x / 8, f) & 255) as f32 / 255.0; let v = c(0xa9512f).mezcla(c(0xd07a4c), tono * 0.6 + t.nube(x, y) * 0.4); v * (0.58 + 0.5 * lomo) * if w < 2 { 0.72 } else if w == 15 { 1.12 } else { 1.0 } }),
        T::Calamina => zinc(0xb9c2c5), T::TejuelaRoja => tejuela(88, 0x9c3d30, 0xc25c48), T::TejuelaAmarilla => tejuela(89, 0xd09a34, 0xeec25c), T::TejuelaVerde => tejuela(90, 0x3f7a5a, 0x68a37c),
        T::Ventana => { let mut t = Tela::vacia(91); for y in 0..N { for x in 0..N { let m = x.min(y).min(31 - x).min(31 - y); if m < 4 || (15..17).contains(&x) || (14..16).contains(&y) { t.punto(x, y, c(if m == 0 { 0x6e4a30 } else { 0xf0e8d8 })); } } } t }
        T::Cerco => { let mut t = Tela::vacia(92); for y in 4..N { for x in 0..N { let k = x % 8; if (1..6).contains(&k) && (y > 5 || k == 3) || (10..13).contains(&y) || (23..26).contains(&y) { t.punto(x, y, c(if k == 1 || y == 12 || y == 25 { 0x8a6a4a } else { 0xb8926a })); } } } t }
        T::Asfalto => manchas(93, 0x3b3d42, 0x54565b), T::Vereda => Tela::nueva(94, |t, x, y| { let v = c(0xa9a59b).mezcla(c(0xc4c0b5), t.nube(x, y)); if x % 16 == 0 || y % 16 == 0 { v * 0.72 } else { v } }),
        T::Riel | T::RielCruzado => { let mut t = Tela::vacia(95); let mut p = |x: i32, y: i32, k: Vec3| if q == T::Riel { t.punto(x, y, k) } else { t.punto(y, x, k) }; for y in 0..N { for x in 1..31 { if y % 11 < 5 { p(x, y, c(if y % 11 == 0 { 0x7d5d42 } else { 0x5d4431 })); } } for x in [6, 7, 24, 25] { p(x, y, c(if x % 2 == 0 { 0xd3d8da } else { 0x8a9094 })); } } t }
        T::Parra => { let mut t = Tela::vacia(96); for y in 6..N { t.punto(15, y, c(0x6a4a34)); t.punto(16, y, c(0x7d5a40)); } let mut z = Azar::nuevo(96); for _ in 0..46 { let (x, y) = (z.entero(1, 29), z.entero(2, 18)); let k = c(0x3f7034).mezcla(c(0x86ab4c), z.f32()); for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 1)] { t.punto(x + i, y + j, k); } } for (x, y) in [(7, 14), (21, 15), (14, 19)] { for j in 0..6i32 { for i in -2..=2i32 { if i.abs() * 2 + j < 7 { t.punto(x + i, y + j, c(if (i + j) % 2 == 0 { 0x5b2a5e } else { 0x7d4186 })); } } } } t }
        T::Trigo => { let mut t = hierba(97, 0xa8883a, 0xe9c960, 17, 17.0, 26.0, 0.5); let mut z = Azar::nuevo(97); for _ in 0..11 { let (x, y) = (z.entero(3, 29), z.entero(3, 11)); for j in 0..6 { t.punto(x + j % 2, y + j, c(0xf3da84)); } } t }
        T::Copihue => { let mut t = Tela::vacia(98); for y in 0..N { let x = 16 + ((y as f32 * 0.45).sin() * 5.0) as i32; t.punto(x, y, c(0x3b6a38)); if y % 5 == 0 { for j in 0..4 { for i in 0..5 - j { t.punto(x + 1 + i, y + j, c(0x4d8a48)); t.punto(x - 1 - i, y + j + 1, c(0x3f7540)); } } } } for (x, y) in [(8, 9), (22, 14), (11, 20)] { for j in 0..9i32 { let w = 1 + j / 3; for i in -w..=w { t.punto(x + i, y + j, c(if i == -w { 0xa81f3c } else { 0xe0405e })); } } t.punto(x, y + 9, c(0xfbe9c8)); } t }
        T::Chilco => { let mut t = hierba(99, 0x3a6a35, 0x72a050, 10, 14.0, 26.0, 1.6); for (x, y) in [(6, 8), (13, 4), (20, 7), (26, 12), (10, 15)] { for j in 0..4 { t.punto(x, y + j, c(0xd8304a)); t.punto(x + 1, y + j, c(0xb82340)); } t.punto(x - 1, y + 3, c(0xd8304a)); t.punto(x + 2, y + 3, c(0xd8304a)); for j in 4..6 { t.punto(x, y + j, c(0x6a3fb0)); t.punto(x + 1, y + j, c(0x57309a)); } } t }
        T::Pan | T::Sopaipilla => { let mut t = Tela::vacia(103); let (rx, ry) = if q == T::Pan { (12.0, 8.0) } else { (12.0, 11.0) }; let (a, b) = if q == T::Pan { (0xc98a44, 0xf0c886) } else { (0xd9802a, 0xf6b552) }; for y in 0..N { for x in 0..N { let (dx, dy) = ((x as f32 - 15.5) / rx, (y as f32 - 18.0) / ry); let r = dx * dx + dy * dy; if r < 1.0 { let n = t.r(x, y, 4, 2); t.punto(x, y, c(b).mezcla(c(a), (r * r * 0.9 + n * 0.25 + dy * 0.2).clamp(0.0, 1.0))); } } } for (x, y) in [(10, 16), (16, 13), (21, 17), (15, 21)] { for i in 0..3 { t.punto(x + i, y, c(0x9a5f28)); } } t }
        T::Empanada => { let mut t = Tela::vacia(105); for y in 0..N { for x in 0..N { let (dx, dy) = ((x as f32 - 15.5) / 14.0, (24.0 - y as f32) / 14.0); let r = (dx * dx + dy * dy).sqrt(); if dy > -0.06 && r < 1.0 { let g = dy.atan2(dx); let rep = r > 0.8 && (g * 13.0).sin() > 0.0; t.punto(x, y, c(0xf0c278).mezcla(c(0xc07a34), (r * 0.5 + t.r(x, y, 4, 2) * 0.35).min(1.0)) * if rep { 0.78 } else { 1.0 }); } } } for (x, y) in [(12, 17), (19, 16)] { t.punto(x, y, c(0x7d4a20)); t.punto(x + 1, y, c(0x7d4a20)); } t }
        T::EstucoBlanco => estuco(200, 0xf6f2e8), T::EstucoCrema => estuco(201, 0xf0dfb8), T::EstucoAmarillo => estuco(202, 0xe9b65c), T::EstucoRosado => estuco(203, 0xdf9a86), T::EstucoCeleste => estuco(204, 0x9cc3cf), T::EstucoVerde => estuco(205, 0xa8c4a0),
        T::TingladoBlanco => tinglado(206, 0xf2efe6), T::TingladoRojo => tinglado(207, 0xb2463a), T::TingladoAmarillo => tinglado(208, 0xe6b550), T::TingladoCeleste => tinglado(209, 0x6fa3b8), T::TingladoVerde => tinglado(210, 0x6c9470), T::TingladoNatural => tinglado(211, 0xb07a50),
        T::Laja => Tela::nueva(212, |t, x, y| { let f = y / 8; let xx = x + [0, 6, 2, 9][f as usize % 4]; let l = if f % 2 == 0 { 16 } else { 11 }; let (i, u) = (xx.rem_euclid(32) / l, xx.rem_euclid(32) % l); let k = (hash2(212, i, f) & 255) as f32 / 255.0; if y % 8 == 0 || u == 0 { c(0x5d5a56) } else { c(0x7f7c78).mezcla(c(0xa8a49c), k * 0.7 + 0.3 * t.nube(x, y)) * if y % 8 == 1 { 1.08 } else { 1.0 } } }),
        T::Pilar => Tela::nueva(213, |t, x, y| { let m = x.min(31 - x); let v = c(0x8a5a3a).mezcla(c(0xad7a50), t.r(x, y / 6, 1, 1) * 0.5 + t.r(x, y / 2, 4, 2) * 0.4); v * if m == 0 { 0.62 } else if m == 1 { 1.12 } else if m == 5 { 0.84 } else { 1.0 } }),
        T::Maiz => { let mut t = Tela::vacia(220); ovalo(&mut t, 16.0, 14.0, 5.5, 12.0, 0xffd95a, 0xe0a62c); for y in (4..26).step_by(3) { for x in (11..22).step_by(3) { t.punto(x, y, c(0xc98a1c)); } } for k in 0..16 { let w = 2 + k / 3; for x in 0..w { t.punto(10 - 2 + x, 30 - k, c(0x5f9a45)); t.punto(24 - x, 30 - k, c(0x4c8238)); } } t }
        T::Papa => { let mut t = Tela::vacia(221); ovalo(&mut t, 13.0, 18.0, 9.0, 7.0, 0xd9b27a, 0xa87c48); ovalo(&mut t, 22.0, 20.0, 6.5, 5.5, 0x9a6a9a, 0x5a3a62); for (x, y) in [(9, 16), (14, 20), (16, 15), (22, 19)] { t.punto(x, y, c(0x6a4a2a)); } t }
        T::Tomate => { let mut t = Tela::vacia(222); ovalo(&mut t, 16.0, 18.0, 10.0, 9.0, 0xf0503a, 0xb8241e); for (x, y) in [(16, 8), (15, 9), (16, 9), (17, 9), (12, 10), (13, 10), (19, 10), (20, 10), (16, 7), (16, 6)] { t.punto(x, y, c(0x4c8a3c)); } t }
        T::Zapallo => { let mut t = Tela::vacia(223); for (x, a) in [(8.0, 0xd9822c), (24.0, 0xd9822c), (12.0, 0xe8963a), (20.0, 0xe8963a), (16.0, 0xf2a848)] { ovalo(&mut t, x, 19.0, 5.6, 9.0, a, 0xb8601c); } caja_t(&mut t, 15, 6, 18, 11, 0x5f7a3a); t }
        T::Poroto => { let mut t = Tela::vacia(224); for (x, y, a) in [(10.0, 12.0, 0xe9d8c0), (20.0, 11.0, 0x8a3a34), (14.0, 20.0, 0x8a3a34), (23.0, 20.0, 0xe9d8c0), (8.0, 22.0, 0x4a3028)] { ovalo(&mut t, x, y, 4.6, 3.2, a, a); t.punto(x as i32, y as i32 + 2, c(0xfff6e6)); } t }
        T::Aji => { let mut t = Tela::vacia(225); for k in 0..20 { let x = 10 + k * 10 / 20 + (k * k) / 50; let w = 3 - k / 7; for i in -w..=w { t.punto(x + i, 8 + k, c(if i < 0 { 0xe8402c } else { 0xb8241c })); } } caja_t(&mut t, 9, 4, 11, 9, 0x4c8a3c); t }
        T::Frutilla => { let mut t = Tela::vacia(226); for y in 9..28 { let w = ((28 - y) as f32 * 0.52).min(8.0) as i32; for x in 16 - w..16 + w { t.punto(x, y, c(0xe03a3e).mezcla(c(0xb01c2c), (x - 8) as f32 / 18.0)); if (x + y * 2) % 7 == 0 { t.punto(x, y, c(0xffd98a)); } } } for x in 9..23 { t.punto(x, 8 + (x % 3), c(0x4c9a3c)); t.punto(x, 9, c(0x3f8234)); } t }
        T::Quinoa => { let mut t = Tela::vacia(227); ovalo(&mut t, 16.0, 21.0, 11.0, 6.0, 0xe9d6a8, 0xc0985a); let mut z = Azar::nuevo(227); for _ in 0..60 { t.punto(z.entero(7, 25), z.entero(16, 26), c(if z.suerte(0.3) { 0xb8504a } else { 0xfff0cc })); } t }
        T::MataMaiz => { let mut t = hierba(230, 0x3f7a34, 0x8dbb52, 9, 26.0, 31.0, 2.4); for x in [9, 22] { for y in 12..22 { for k in 0..3 { t.punto(x + k, y, c(if (y + k) % 2 == 0 { 0xf6cf52 } else { 0xe0a62c })); } } } for x in [8, 16, 23] { for y in 0..5 { t.punto(x + y % 2, y, c(0xe0c07a)); } } t }
        T::MataPapa => mata(231, 0x35662f, 0x6fa04c, 17.0, 0xe6dcf2, 7, 1.7), T::MataTomate => mata(232, 0x35662f, 0x5f9a45, 25.0, 0xe2402e, 8, 2.5), T::MataZapallo => mata(233, 0x3b6b30, 0x74a34e, 13.0, 0xe8963a, 3, 4.4), T::MataPoroto => mata(234, 0x3b7034, 0x7fb552, 28.0, 0xd8e6a0, 9, 1.7),
        T::MataAji => mata(235, 0x2f6330, 0x5a9444, 20.0, 0xe03426, 9, 1.8), T::MataFrutilla => mata(236, 0x3a7a36, 0x6fae50, 12.0, 0xe03a3e, 6, 2.2),
        T::MataQuinoa => { let mut t = hierba(237, 0x5a7a3a, 0x9aae52, 8, 22.0, 28.0, 1.2); let mut z = Azar::nuevo(237); for x in [6, 12, 19, 25] { for _ in 0..40 { let y = z.entero(1, 15); let w = 1 + (y / 5); t.punto(x + z.entero(-w, w + 1), y, c([0xc8404a, 0xe08a3a, 0xe9c050][z.entero(0, 3) as usize])); } } t }
        T::MataTrigo => { let mut t = hierba(238, 0xa8883a, 0xe9c960, 17, 17.0, 26.0, 0.5); let mut z = Azar::nuevo(97); for _ in 0..11 { let (x, y) = (z.entero(3, 29), z.entero(3, 11)); for j in 0..6 { t.punto(x + j % 2, y + j, c(0xf3da84)); } } t }
        T::Humita => { let mut t = Tela::vacia(240); for (x, y) in [(11, 9), (17, 15)] { caja_t(&mut t, x - 6, y, x + 9, y + 11, 0xb9c878); for k in (0..15).step_by(3) { for j in 0..11 { t.punto(x - 6 + k, y + j, c(0x8fa352)); } } caja_t(&mut t, x - 6, y + 5, x + 9, y + 7, 0xe9dcb0); caja_t(&mut t, x, y + 3, x + 3, y + 9, 0xe9dcb0); } t }
        T::PastelChoclo => plato(0x7a4028, 0xf0c050, 0xc98428, &[(0x8a5520, 9), (0xffe08a, 12)]), T::PapasFritas => { let mut t = plato(0xeae6dc, 0xf0c04a, 0xd99a2c, &[]); let mut z = Azar::nuevo(241); for _ in 0..15 { let (x, y) = (z.entero(6, 22), z.entero(6, 16)); for k in 0..7 { t.punto(x + k * 2 / 3, y + k, c(0xf8d062)); t.punto(x + 1 + k * 2 / 3, y + k, c(0xdca036)); } } t }
        T::Milcao => { let mut t = Tela::vacia(242); ovalo(&mut t, 16.0, 18.0, 12.0, 8.0, 0xd9b06a, 0x9a6a30); ovalo(&mut t, 13.0, 16.0, 3.0, 2.0, 0x8a4a34, 0x6a3424); ovalo(&mut t, 20.0, 19.0, 2.6, 1.8, 0x8a4a34, 0x6a3424); t }
        T::Curanto => plato(0x4a4038, 0x6a8a4a, 0x3f5a30, &[(0x2c3440, 9), (0xf0a060, 7), (0xe6d0a0, 7), (0xb8504a, 6)]), T::PorotosRiendas => plato(0x8a4a2c, 0xb8603a, 0x8a3e24, &[(0xe9d8c0, 12), (0xf6dc8a, 12), (0xe8803a, 5)]), T::GuisoQuinoa => plato(0x8a4a2c, 0xe6cf96, 0xc8a050, &[(0xfff0cc, 16), (0xe06a34, 6), (0x5f9a45, 6)]), T::Pebre => plato(0x5a5048, 0xd84a34, 0xa83022, &[(0x5fa04a, 14), (0xf6f0e6, 9), (0xf08050, 8)]),
        T::Kuchen => { let mut t = Tela::vacia(243); for y in 12..25 { for x in 4..28 { if x - 4 >= (y - 12) / 3 && 27 - x >= (y - 12) / 3 { t.punto(x, y, c(if y < 17 { 0xf6ecd8 } else { 0xd09a54 })); } } } for x in [7, 12, 17, 22] { ovalo(&mut t, x as f32 + 1.5, 11.0, 2.8, 2.6, 0xe03a3e, 0xb01c2c); } t }
        T::Completo => { let mut t = Tela::vacia(244); ovalo(&mut t, 16.0, 19.0, 14.0, 6.5, 0xe0a052, 0xb87430); ovalo(&mut t, 16.0, 15.5, 14.5, 3.0, 0xc85a40, 0xa03c2a); for x in 4..28 { let y = 13 + ((x as f32 * 0.9).sin() * 1.5) as i32; t.punto(x, y, c(0xfff8e0)); t.punto(x, y + 1, c(0xfff8e0)); if x % 3 == 0 { t.punto(x, 16, c(0x8fb552)); t.punto(x + 1, 16, c(0xe8402c)); } } t }
        T::Merken => plato(0x9a6a44, 0xb83a24, 0x7a2418, &[(0xd8603a, 14), (0x5a2014, 10)]),
        T::Rojo => liso(214, 0xb8302c, 0.08),
        T::TelaAzul => tela(110, 0x2f5d93), T::TelaVerde => tela(111, 0x4c7f4b), T::TelaAmarilla => tela(112, 0xe0ad3c), T::TelaBlanca => tela(113, 0xf1ece2),
        T::Loza => liso(114, 0xf4f5f3, 0.06), T::Fierro => liso(115, 0x9aa1a6, 0.22), T::Negro => liso(116, 0x2b2d31, 0.3),
        T::Cuero => Tela::nueva(117, |t, x, y| { let (d, _) = t.celdas(x, y, 8); c(0x7a4a2c) * (0.82 + 0.2 * suave(0.0, 0.15, d) + 0.1 * t.nube(x, y)) }),
        T::Espejo => Tela::nueva(118, |t, x, y| c(0xa9c9d3).mezcla(c(0xe8f4f6), suave(0.3, 0.7, (((x + y) as f32) / 13.0).sin() * 0.5 + 0.5) * 0.8 + 0.1 * t.nube(x, y))),
        T::Libros => Tela::nueva(119, |t, x, y| { let k = x / 3; let h = hash2(119 + (y / 16) as u64, k, 1); let col = [0xa13a30u32, 0x2f5d84, 0x3f7045, 0xc79a3a, 0x6a4a78, 0xe5dcc8, 0x3a3b40][(h % 7) as usize]; let v = c(col) * (0.9 + 0.2 * t.r(x, y, 2, 1)); if x % 3 == 0 { v * 0.55 } else if (h >> 8) % 3 == 0 && matches!(y % 16, 4 | 5 | 11) { c(0xe9cf8a) } else { v } }),
        T::Reloj => Tela::nueva(120, |_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); if r > 9.5 { return c(0xc9a25a); } if r > 8.5 { return c(0x3a2c20); } let a = dy.atan2(dx); let marca = r > 6.6 && ((a * 12.0 / std::f32::consts::TAU).rem_euclid(1.0) - 0.5).abs() > 0.38; let hora = (dx.abs() < 1.0 && dy < 0.5 && r < 6.0) || (dy.abs() < 1.0 && dx > -0.5 && r < 4.6); if marca || hora { c(0x22201e) } else { c(0xf6f0e0) } }),
        T::PantallaApagada => Tela::nueva(121, |_, x, y| c(0x15191d).mezcla(c(0x3a444b), if (x - y + 40) % 32 < 5 { 0.6 } else { 0.0 })),
        T::PantallaTele => { let mut t = cuadro(122, 0x4fa3df, 0xbfe3f5, 0x4d9a45, 20, |_| {}); for y in 20..N { for x in 0..N { if (x / 6) % 2 == 0 { let i = (y * N + x) as usize; t.p[i] *= 1.15; } } } caja_t(&mut t, 7, 12, 11, 23, 0xd8322c); caja_t(&mut t, 7, 23, 11, 28, 0x2f4fa0); ovalo(&mut t, 9.0, 9.5, 2.4, 2.6, 0xd9a27a, 0xb87f5a); ovalo(&mut t, 20.0, 25.0, 3.0, 3.0, 0xffffff, 0xd8d8d8); caja_t(&mut t, 2, 2, 12, 6, 0x20252a); caja_t(&mut t, 3, 3, 6, 5, 0xffffff); caja_t(&mut t, 8, 3, 11, 5, 0xffd24a); t }
        T::PantallaPc => { let mut t = liso(123, 0x173040, 0.1); for (i, w) in [12, 20, 9, 16, 22, 7, 14].into_iter().enumerate() { let y = 4 + i as i32 * 4; caja_t(&mut t, 3 + (i as i32 % 3) * 2, y, 3 + w, y + 2, [0x7fd6a0, 0xe08a4c, 0x8fc7ee][i % 3]); } t }
        T::Fuego | T::FuegoAzul => { let (a, b, d) = if q == T::Fuego { (0x7a1c08, 0xff7a1e, 0xffe38a) } else { (0x12285a, 0x3a8cf0, 0xd6f0ff) }; Tela::nueva(124, |t, x, y| { let k = (t.r(x, y, 8, 1) * 0.6 + t.r(x, y / 2, 4, 2) * 0.4 + y as f32 / 60.0 - 0.1).clamp(0.0, 1.0); if k < 0.5 { c(a).mezcla(c(b), k * 2.0) } else { c(b).mezcla(c(d), k * 2.0 - 1.0) } }) }
        T::Llama => { let mut t = Tela::vacia(125); for y in 0..N { for x in 0..N { let h = 1.0 - y as f32 / 31.0; let ancho = 13.0 * (1.0 - h).powf(0.7) * (0.75 + 0.5 * t.r(x, y, 8, 1)); let dx = (x as f32 - 15.5 + (h * 7.0).sin() * 2.0 * h).abs(); if dx < ancho { let k = 1.0 - dx / ancho.max(0.1); t.punto(x, y, c(0xf0521a).mezcla(c(0xffe27a), (k * 1.2 * (1.0 - h * 0.5)).clamp(0.0, 1.0))); } } } t }
        T::Ambar => liso(126, 0xffc45e, 0.12),
        T::LataHoyos => { let mut t = liso(127, 0xb9bfc2, 0.18); for y in (3..N).step_by(5) { for x in (3..N).step_by(5) { caja_t(&mut t, x, y, x + 2, y + 2, 0x4a4f53); } } t }
        T::PanCorteza => Tela::nueva(128, |t, x, y| c(0xc98a3e).mezcla(c(0xf0cd8c), t.nube(x, y)) * if (x + y) % 9 < 2 { 0.62 } else { 1.0 }),
        T::Fruta => Tela::nueva(129, |t, x, y| c(0xb5202a).mezcla(c(0xe8622f), t.nube(x, y))),
        T::Aspas => { let mut t = Tela::vacia(130); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); let a = dy.atan2(dx) + r * 0.09; if r < 3.0 || (r < 15.0 && (a * 3.0).sin() > 0.35) { t.punto(x, y, c(0xc6d3d9) * (0.75 + 0.25 * (a * 3.0).sin())); } } } t }
        T::Teclas => Tela::nueva(131, |_, x, y| if x % 4 == 0 || y == 31 { c(0x8f8c86) } else if y < 18 && matches!(x % 28 / 4, 0 | 1 | 3 | 4 | 5) && x % 4 == 3 { c(0x1c1c1e) } else { c(0xf5f2ea) }),
        T::Pizarra => { let mut t = liso(132, 0x2c4a3c, 0.25); for (y, a, b) in [(7, 4, 25), (13, 4, 18), (19, 4, 27), (25, 4, 13)] { for x in a..b { if (x * 7 + y) % 5 != 0 { t.punto(x, y + ((x * 3) % 4 == 0) as i32, c(0xdfe6dc)); } } } t }
        T::CuadroVolcan => cuadro(140, 0x35618f, 0xf2b98a, 0x35553f, 25, |t| for y in 7..25 { let w = (y - 6) * 3 / 4 + 1; for x in 16 - w..16 + w { t.punto(x, y, c(if y < 13 + (x % 3) { 0xf6f4ef } else { 0x4a5a72 })); } }),
        T::CuadroCopihue => cuadro(141, 0xe9e2cc, 0xf6f1e0, 0xe9e2cc, 32, |t| { for y in 3..14 { t.punto(16, y, c(0x3d6b3a)); t.punto(15, y, c(0x4d8a48)); } ovalo(t, 10.0, 9.0, 5.0, 2.6, 0x5b9a50, 0x2f6034); ovalo(t, 22.0, 7.0, 5.0, 2.6, 0x5b9a50, 0x2f6034); for y in 13..28 { let w = 2 + (y - 13) / 3; for x in 16 - w..15 + w { t.punto(x, y, c(if (x + y) % 5 == 0 { 0xef6a78 } else { 0xc81f3c })); } } }),
        T::CuadroMar => cuadro(142, 0x7fb6d6, 0xf6dfb8, 0x2b6a86, 17, |t| { caja_t(t, 7, 19, 24, 22, 0xe5b53a); caja_t(t, 9, 22, 22, 24, 0xb8322c); caja_t(t, 12, 14, 17, 19, 0xf1ece2); caja_t(t, 19, 8, 20, 19, 0x3a2c20); ovalo(t, 25.0, 7.0, 3.0, 3.0, 0xfff0b0, 0xf6c860); }),
        T::CuadroAraucaria => cuadro(143, 0x8fc0d8, 0xe9f0e6, 0x5c7a45, 26, |t| { caja_t(t, 15, 8, 17, 28, 0x5a4636); for (y, w) in [(5, 12), (8, 10), (11, 7), (14, 4)] { for x in 16 - w..16 + w { for k in 0..2 { t.punto(x, y + k + (x - 16).abs() / 6 * -1, c(if (x + y) % 3 == 0 { 0x2f5a3a } else { 0x3f7549 })); } } } }),
        T::CuadroBallena => cuadro(144, 0xa9d3e6, 0xe8f3f5, 0x1f5a78, 14, |t| { ovalo(t, 13.0, 18.0, 11.0, 5.0, 0x3b5468, 0x24384a); for k in 0..5 { t.punto(24 + k, 16 - k, c(0x3b5468)); t.punto(24 + k, 17 - k, c(0x3b5468)); t.punto(24 + k, 15 + k / 2, c(0x2d4456)); } for x in 4..14 { t.punto(x, 21, c(0xdfe8ea)); } for y in 6..12 { t.punto(8 + (y % 2), y, c(0xffffff)); } t.punto(6, 17, c(0xffffff)); }),
        T::CuadroNoche => cuadro(145, 0x0f1836, 0x35406e, 0x1a2230, 26, |t| { let mut z = Azar::nuevo(145); for _ in 0..46 { let (x, y) = (z.entero(0, 32), z.entero(0, 24)); t.punto(x, y, c(0xf4f1dc)); } for k in 0..30 { let y = 20 - k * 2 / 3; for j in 0..3 { if (k + j) % 3 != 0 { t.punto(k, y + j, c(0x8f8fc0)); } } } ovalo(t, 24.0, 7.0, 3.6, 3.6, 0xfffbe6, 0xe0d9b8); }),
        T::CarneCruda => { let mut t = Tela::vacia(150); ovalo(&mut t, 16.0, 17.0, 12.0, 9.0, 0xe26a62, 0xa82c30); ovalo(&mut t, 11.0, 14.0, 4.0, 2.4, 0xf6d9cf, 0xf0b8ac); ovalo(&mut t, 21.0, 20.0, 3.6, 2.0, 0xf6d9cf, 0xf0b8ac); t }
        T::CarneAsada => { let mut t = Tela::vacia(151); ovalo(&mut t, 16.0, 17.0, 12.0, 9.0, 0xa8623a, 0x5c2f1c); for k in 0..4 { for j in 0..9 { t.punto(7 + k * 5 + j / 2, 12 + j, c(0x3a1c12)); } } t }
        T::PolloCrudo | T::PolloAsado => { let (a, b) = if q == T::PolloCrudo { (0xf8d9c4, 0xe0a48c) } else { (0xe0913c, 0x8f4a1c) }; let mut t = Tela::vacia(152); caja_t(&mut t, 21, 21, 27, 24, 0xf3ecdc); caja_t(&mut t, 25, 24, 28, 27, 0xf3ecdc); ovalo(&mut t, 13.0, 14.0, 10.0, 8.5, a, b); ovalo(&mut t, 20.0, 19.5, 5.0, 4.0, a, b); t }
        T::Huevo => { let mut t = Tela::vacia(153); ovalo(&mut t, 16.0, 17.0, 8.0, 10.5, 0xfaf0e0, 0xdcb98f); t }
        T::HuevoFrito => { let mut t = Tela::vacia(154); ovalo(&mut t, 15.0, 17.0, 12.0, 9.0, 0xffffff, 0xeae4d4); ovalo(&mut t, 21.0, 13.0, 7.0, 6.0, 0xffffff, 0xeae4d4); ovalo(&mut t, 16.0, 16.0, 5.0, 4.6, 0xffc53a, 0xe8921c); t }
        T::PanTostado => { let mut t = Tela::vacia(155); ovalo(&mut t, 16.0, 17.0, 12.5, 8.5, 0xd99a4a, 0x8f5522); for k in 0..4 { for j in 0..10 { t.punto(6 + k * 5 + j / 2, 12 + j, c(0x5a3014)); } } t }
        T::Cazuela => { let mut t = Tela::vacia(156); ovalo(&mut t, 16.0, 21.0, 13.0, 8.0, 0x8a4a2c, 0x54281a); ovalo(&mut t, 16.0, 16.0, 13.0, 5.0, 0xe8a83e, 0xc9822a); ovalo(&mut t, 11.0, 15.0, 3.6, 2.4, 0xf6e08a, 0xe8c050); ovalo(&mut t, 19.0, 17.0, 3.0, 2.0, 0xef7a2c, 0xd85a1c); ovalo(&mut t, 21.0, 14.0, 2.6, 1.6, 0x6aa04c, 0x3f7034); t }
        T::Mate => { let mut t = Tela::vacia(157); ovalo(&mut t, 14.0, 20.0, 8.5, 9.0, 0x8a5a34, 0x4a2c1a); ovalo(&mut t, 14.0, 13.0, 6.0, 2.6, 0x7fa04c, 0x4f7034); for k in 0..13 { t.punto(16 + k / 2, 13 - k, c(0xd5dadd)); t.punto(17 + k / 2, 13 - k, c(0x9aa1a6)); } t }
        T::Jugo | T::Leche => { let (a, b) = if q == T::Jugo { (0xe8492f, 0xb5202a) } else { (0xffffff, 0xe6ebec) }; let mut t = Tela::vacia(158); caja_t(&mut t, 9, 6, 23, 28, 0xcfe4e8); for y in 11..27 { for x in 10..22 { let k = t.r(x, y, 4, 1); t.punto(x, y, c(a).mezcla(c(b), k)); } } if q == T::Jugo { for k in 0..12 { t.punto(17 + k / 3, 12 - k, c(0xffd24a)); t.punto(18 + k / 3, 12 - k, c(0xffd24a)); } } t }
        T::Lana => { let mut t = Tela::vacia(159); for (x, y) in [(11.0, 18.0), (20.0, 19.0), (15.0, 12.0), (22.0, 13.0), (9.0, 12.0)] { ovalo(&mut t, x, y, 7.0, 6.0, 0xfbf6ea, 0xd2c8b4); } t }
        T::Cuerito => { let mut t = Tela::vacia(160); ovalo(&mut t, 16.0, 16.0, 10.0, 11.0, 0xa9693c, 0x6a3c20); for (x, y) in [(6.0, 6.0), (26.0, 6.0), (6.0, 26.0), (26.0, 26.0)] { ovalo(&mut t, x, y, 4.0, 4.0, 0x9a5c34, 0x6a3c20); } t }
        T::Huiro => { let mut t = Tela::vacia(66); for x0 in [8, 16, 24] { for y in 0..N { let x = x0 + ((y as f32 * 0.4 + x0 as f32).sin() * 2.4) as i32; for i in -1..=1 { t.punto(x + i, y, c(0x6d6a2a).mezcla(c(0xa39a45), 0.5 + 0.4 * i as f32)); } if y % 7 < 3 { t.punto(x + 3, y, c(0x8b8a3a)); t.punto(x - 3, y, c(0x7a7a30)); } } } t }
        _ => {
            let i = t as u8 - T::PicotaLenga as u8;
            let (a, b) = [(0xb98252, 0x7d5230), (0x9aa0a8, 0x62666e), (0xe08a4c, 0x9a4f28), (0xe6eaee, 0x9aa2aa), (0x8ff0ec, 0x3aa8b0)][(i / 5) as usize];
            util(i % 5, a, b)
        }
    }
}
/// Color promedio de cada textura, para las partículas.
pub fn crear() -> (Textura, Vec<Color>) {
    let capas: Vec<Vec<Color>> = TODAS.iter().map(|t| pintar(*t).salida()).collect();
    let medios = capas.iter().map(|c| {
        let v: Vec<_> = c.iter().filter(|p| p.canales()[3] > 60).collect();
        Color::de_vec3(v.iter().fold(Vec3::CERO, |a, p| a + p.vec3()) / v.len().max(1) as f32)
    }).collect();
    // los píxeles huecos toman el color medio para que los bordes no se vean negros de lejos
    let capas: Vec<Vec<Color>> = capas.into_iter().zip(&medios).map(|(c, m): (Vec<Color>, &Color)| c.into_iter().map(|p| if p.canales()[3] < 60 { m.alfa(0.0) } else { p }).collect()).collect();
    (Textura::arreglo(LADO as i32, &capas), medios)
}
