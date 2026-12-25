//! Todas las texturas se pintan con código al iniciar: el juego no trae ninguna imagen.
use puelche::prelude::*;

macro_rules! lista { ($($n:ident)+) => { #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u16)] pub enum T { $($n),+ } pub const TODAS: &[T] = &[$(T::$n),+]; } }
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
    VetaHierro VetaPlata VetaOro Caliche UmbralMinche UmbralCesares OroPulido Telarana Surco Tronadura TronaduraChuqui FuriaCherufe Granito GredaRoja Turba Fumarola PiedraConfin CristalLuna UmbralConfin Oxido Hueso PiedraMusgosa MaderaVieja HuevoPiuchen
    PicotaLenga HachaLenga PalaLenga EchonaLenga CorvoLenga PicotaPiedra HachaPiedra PalaPiedra EchonaPiedra CorvoPiedra PicotaCobreH HachaCobreH PalaCobreH EchonaCobreH CorvoCobreH PicotaHierro HachaHierro PalaHierro EchonaHierro CorvoHierro PicotaLitio HachaLitio PalaLitio EchonaLitio CorvoLitio Carbon Palo LingoteCobre LingoteHierro LingotePlata LingoteOro LitioItem Salitre Boleadoras MantaCuero CorazaCobre CorazaHierro CorazaLitio CorazonFuego Pinon Cochayuyo Rumpa Balde BaldeAgua BaldeLava Chispero Choripan Longaniza LonganizaAsada Semillas 
    SombreroCuero PantalonCuero ZapatillasCuero SombreroCobre PantalonCobre ZapatillasCobre SombreroHierro PantalonHierro ZapatillasHierro SombreroLitio PantalonLitio ZapatillasLitio EscamaMar EscamaPiuchen HuevoSer HuevoSerManchas
    UiPanel UiBoton UiBotonEncima UiPrincipal UiPrincipalEncima UiPeligro UiHundido UiCasilla UiElegida UiBarra UiLleno UiPerilla PelotaFut
    Franjas Chapa Celda Lente PlacaVerde Chip Broca BocaColoca BocaTira BocaDes BocaEncoge BocaFabrica Diana LedApagado Rejilla Cinta Encogedor Agrandador Plano Silicio CircuitoItem MaquetaItem }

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
/// Piedras encajadas: cada una con su tono, cara clara arriba a la izquierda y canto en sombra.
fn piedras(s: u64, n: i32, junta: u32, a: u32, b: u32) -> Tela {
    Tela::nueva(s, |t, x, y| { let (d, id) = t.celdas(x, y, n); if d < 0.11 { return c(junta); }
        let (ar, ab) = (t.celdas(x - 1, y - 1, n), t.celdas(x + 1, y + 1, n)); let base = c(a).mezcla(c(b), (id * 3.0).round() / 3.0);
        let k = if ar.0 < 0.11 { 1.16 } else if ab.0 < 0.11 { 0.82 } else if t.r(x, y, 4, 6) > 0.66 { 1.05 } else if t.r(x, y, 4, 8) > 0.72 { 0.93 } else { 1.0 };
        let v = base * k; if k > 1.1 { v.mezcla(v3(1.0, 0.95, 0.8), 0.06) } else { v } })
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
/// Cinco tonos de un color: la sombra tira a frío y la luz a cálido, como en el dibujo a mano.
fn rampa(b: u32) -> [Vec3; 5] {
    let k = c(b);
    let (fr, ca) = (v3(0.16, 0.14, 0.30), v3(1.0, 0.93, 0.70));
    [(k * 0.52).mezcla(fr, 0.16), (k * 0.74).mezcla(fr, 0.07), k, (k * 1.13).mezcla(ca, 0.09), (k * 1.24).mezcla(ca, 0.24)].map(|v| v3(v.x.min(1.0), v.y.min(1.0), v.z.min(1.0)))
}
/// Elige tono de la rampa con un valor de 0 a 1. Sin tramado: los tonos quedan en manchas con forma, no en puntitos.
fn tono(r: &[Vec3; 5], k: f32, _x: i32, _y: i32) -> Vec3 { r[((k * 4.0).round() as i32).clamp(0, 4) as usize] }
/// Quita la suciedad: un píxel distinto a sus cuatro vecinos toma el color del vecino que más se repite.
fn limpiar(t: &mut Tela) {
    for _ in 0..2 { let o = t.clone(); for y in 0..N { for x in 0..N { let i = (y * N + x) as usize; if o.a[i] < 0.42 { continue; }
        let v: Vec<Vec3> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|d| ((y + d.1).rem_euclid(N) * N + (x + d.0).rem_euclid(N)) as usize).filter(|k| o.a[*k] > 0.42).map(|k| o.p[k]).collect();
        if v.is_empty() || v.iter().any(|q| (*q - o.p[i]).largo() < 0.05) { continue; }
        t.p[i] = *v.iter().max_by_key(|q| v.iter().filter(|w| (**w - **q).largo() < 0.05).count()).unwrap();
    } } }
}
fn roca() -> Tela {
    let r = rampa(0x85888d);
    // planchones con luz arriba a la izquierda y grietas cortas
    let mut t = Tela::nueva(4, |t, x, y| { let (d, id) = t.celdas(x, y * 3 / 2, 4); let (d2, _) = t.celdas(x + 1, (y + 1) * 3 / 2, 4); tono(&r, 0.46 + (id - 0.5) * 0.24 + (t.r(x, y, 8, 3) - 0.5) * 0.34 + (d - d2).clamp(-0.1, 0.1) * 1.6, x, y) });
    let mut z = Azar::nuevo(44);
    for _ in 0..5 { let (mut x, mut y) = (z.entero(0, N), z.entero(0, N)); for _ in 0..z.entero(4, 9) { t.punto(x.rem_euclid(N), y.rem_euclid(N), r[1]); t.punto(x.rem_euclid(N), (y + 1).rem_euclid(N), r[3]); x += z.entero(0, 2); y += z.entero(-1, 2); } }
    t
}
/// Corteza con surcos hondos que suben torcidos, crestas con luz y algún nudo.
fn corteza(s: u64, a: u32, b: u32, celda: i32, escamas: bool) -> Tela {
    let m = c(a).mezcla(c(b), 0.55); let m = ((m.x * 255.0) as u32) << 16 | ((m.y * 255.0) as u32) << 8 | (m.z * 255.0) as u32;
    let r = rampa(m);
    if escamas { // placas de araucaria: hexágonos desparejos
        return Tela::nueva(s, |t, x, y| { let f = y.div_euclid(6); let (u, w) = ((x + (f & 1) * 4).rem_euclid(8), y.rem_euclid(6)); let id = (hash2(s, (x + (f & 1) * 4).div_euclid(8) & 3, f) & 255) as f32 / 255.0; if u == 0 || w == 0 || (w == 1 && (u == 1 || u == 7)) { r[0] } else { tono(&r, 0.40 + id * 0.26 + if w == 1 || u == 1 { 0.24 } else if w == 5 || u == 7 { -0.18 } else { 0.0 } + (t.r(x, y, 2, 3) - 0.5) * 0.3, x, y) } });
    }
    let ancho = if celda < 4 { 4 } else { 5 };
    let mut t = Tela::nueva(s, |t, x, y| {
        let xx = x as f32 + t.r(0, y, 8, 11) * 1.6 + t.r(x, y, 16, 12) * 5.0 + t.r(x, y, 8, 13) * 1.8;
        let k = (xx * ancho as f32 * std::f32::consts::TAU / 32.0).sin() * 0.5 + 0.5;
        let corta = t.r(x, y / 2, 4, 6);
        tono(&r, 0.10 + k * 0.62 + (corta - 0.5) * 0.45 + (t.r(x, y, 2, 2) - 0.5) * 0.3, x, y)
    });
    let mut z = Azar::nuevo(s + 3); let (nx, ny) = (z.entero(8, 24), z.entero(8, 24));
    for j in -4i32..=4 { for i in -3i32..=3 { let d = ((i * i) as f32 / 7.0 + (j * j) as f32 / 14.0).sqrt(); if d < 1.05 { t.punto(nx + i, ny + j, if d > 0.75 { r[3] } else if d > 0.45 { r[1] } else { r[0] }); } } }
    t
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
        let f = t.r(x, (y + k * 8) / 5, 1, 1); let v = c(a).mezcla(c(b), (tono * 0.45 + if f > 0.72 { 0.5 } else if f < 0.26 { 0.05 } else { 0.28 }).min(1.0)) * if x % 8 == 1 { 1.07 } else if x % 8 == 7 { 0.92 } else { 1.0 };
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
    let r = rampa(a);
    // planchas onduladas: cada onda con su filo de luz, traslape cada 16 píxeles, clavos y algo de óxido donde se junta el agua
    let mut t = Tela::nueva(a as u64, |t, x, y| { let k = [2usize, 3, 4, 3, 2, 1, 0, 1][(x % 8) as usize]; let v = r[2].mezcla(r[k], 0.72); let f = y % 16; let v = if f == 0 { v.mezcla(r[0], 0.7) } else if f == 1 { v.mezcla(r[4], 0.35) } else { v }; let ox = t.r(x, y, 8, 5) + if f < 6 && f > 0 { 0.12 } else { 0.0 }; if ox > 0.98 { v.mezcla(c(0x9a5a34), 0.62) } else if ox > 0.92 { v.mezcla(c(0xa87048), 0.32) } else { v } });
    for y in [3, 19] { for x in [2, 18] { t.punto(x, y, r[0]); t.punto(x + 1, y, r[1]); t.punto(x, y - 1, r[4]); } } t
}
fn telar(f: u32, a: u32, b: u32) -> Tela {
    Tela::nueva(f as u64, |_, x, y| {
        let (u, w) = ((x % 16 - 8).abs(), (y % 16 - 8).abs());
        let r = u + w;
        let v = if r < 3 { c(b) } else if r == 5 || r == 6 { c(a) } else if y % 16 == 0 { c(b) } else { c(f) };
        v * if (x + y) % 2 == 0 { 1.0 } else { 0.9 }
    })
}
/// Follaje: hojitas dibujadas una por una, de atrás hacia adelante, con su nervio y su sombra. `hueco` abre claros.
fn hojas(s: u64, a: u32, b: u32, hueco: f32, flor: Option<u32>) -> Tela {
    let m = c(a).mezcla(c(b), 0.55); let m = ((m.x * 255.0) as u32) << 16 | ((m.y * 255.0) as u32) << 8 | (m.z * 255.0) as u32;
    let r = rampa(m);
    let fondo = c(a) * 0.60;
    let mut t = Tela::nueva(s, |t, x, y| fondo * (0.85 + 0.3 * t.nube(x, y)));
    if hueco > 0.0 { for y in 0..N { for x in 0..N { if t.r(x, y, 4, 7) * 0.65 + t.r(x, y, 2, 8) * 0.35 < hueco { t.a[(y * N + x) as usize] = 0.0; } } } }
    let mut z = Azar::nuevo(s);
    let n = 104;
    for k in 0..n {
        let (x, y, g) = (z.entero(0, N), z.entero(0, N), z.entero(0, 4));
        let capa = k as f32 / n as f32; // las últimas quedan encima y reciben más luz
        let base = 1 + (capa * 2.3) as usize;
        // hoja de 5 por 3 en cuatro direcciones; el borde de abajo va en sombra
        for (i, j, q) in [(0, 0, 0i32), (1, 0, 1), (2, 0, 1), (3, 0, 0), (1, -1, 1), (2, -1, 1), (1, 1, -1), (2, 1, -1), (4, 0, 0), (0, 1, -2), (3, 1, -2)] {
            let (i, j) = match g { 0 => (i, j), 1 => (-i, j), 2 => (j, i), _ => (j, -i) };
            let q = if q == -2 { 0 } else { (base as i32 + q).clamp(0, 4) as usize };
            t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), if q == 0 { fondo } else { r[q] });
        }
    }
    if let Some(f) = flor { let q = rampa(f); for _ in 0..11 { let (x, y) = (z.entero(0, N), z.entero(0, N)); for (i, j, k) in [(0, -1, 4), (-1, 0, 4), (1, 0, 3), (0, 1, 2), (1, 1, 0)] { t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), if k == 0 { fondo } else { q[k] }); } t.punto(x, y, c(0xe8b64a)); } }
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
/// Bultos redondos iluminados desde arriba a la izquierda, con los tonos de una rampa. Donde se juntan queda una hendidura.
fn bulto(t: &mut Tela, b: &[(f32, f32, f32, f32)], r: &[Vec3; 5]) {
    let alto = |x: f32, y: f32| b.iter().map(|q| { let d = ((x - q.0) / q.2).powi(2) + ((y - q.1) / q.3).powi(2); if d < 1.0 { (1.0 - d).sqrt() * q.2.min(q.3) } else { -1.0 } }).fold(-1.0f32, f32::max);
    for y in 0..N { for x in 0..N { let (fx, fy) = (x as f32, y as f32); let h = alto(fx, fy); if h <= 0.0 { continue; }
        let e = |a: f32| a.max(0.0); let n = v3(e(alto(fx - 1.0, fy)) - e(alto(fx + 1.0, fy)), e(alto(fx, fy - 1.0)) - e(alto(fx, fy + 1.0)), 1.7).unitario();
        let l = n.punto(v3(-0.45, -0.68, 0.58)); t.punto(x, y, r[(l * 3.1 + 1.35).round().clamp(0.0, 4.0) as usize]); } }
}
fn ovalo(t: &mut Tela, cx: f32, cy: f32, rx: f32, ry: f32, a: u32, b: u32) {
    for y in 0..N { for x in 0..N { let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry); let r = dx * dx + dy * dy; if r < 1.0 { let k = (r * 0.7 + (dx + dy) * 0.18 + t.r(x, y, 4, 2) * 0.35 - 0.1).clamp(0.0, 1.0); t.punto(x, y, c(a).mezcla(c(b), k) * if r > 0.82 { 0.82 } else { 1.0 }); } } }
}
/// Herramienta en diagonal: `u` corre por el mango y `v` lo cruza (negativo es hacia la luz).
fn util(k: u8, a: u32, b: u32) -> Tela {
    let mut t = Tela::vacia(182 + k as u64);
    let m = c(a).mezcla(c(b), 0.45); let (r, w) = (rampa(((m.x * 255.0) as u32) << 16 | ((m.y * 255.0) as u32) << 8 | (m.z * 255.0) as u32), rampa(0x8f6238));
    let raiz = std::f32::consts::FRAC_1_SQRT_2;
    let largo = [31.0, 31.0, 21.0, 11.0, 9.0][k as usize % 5];
    for y in 0..N { for x in 0..N {
        let (p, q) = (x as f32 - 4.0, 27.0 - y as f32);
        let (u, v) = ((p + q) * raiz, (p - q) * raiz);
        if (0.0..largo).contains(&u) && v.abs() < 1.75 { let anillo = u as i32 % 6 == 4 && k < 3; t.punto(x, y, w[if v < -0.7 { 4 } else if v < 0.6 { if anillo { 1 } else { 2 } } else { 1 }]); }
        // (distancia al filo de afuera, distancia al de adentro): positivo = dentro de la hoja
        let hoja: Option<f32> = match k {
            0 => { let e = 28.5 - v * v / 15.0; let g = 3.1 * (1.0 - (v.abs() / 15.5).powi(2)); (v.abs() < 14.6 && (u - e).abs() < g).then(|| ((e - u) / g.max(0.5) + 1.0) * 0.5) }
            1 => { let ab = 4.0 + (-v).max(0.0) * 0.52; let filo = -11.5 + (u - 24.0).powi(2) * 0.055; ((u - 24.0).abs() < ab && v < 2.6 && v > filo).then(|| if v - filo < 1.5 { 0.0 } else { 0.35 + (u - 24.0 + ab) / (2.0 * ab) * -0.3 + (v + 11.0) * 0.045 }) }
            2 => { let ab = if u < 21.0 { (u - 18.0) * 1.8 } else { (5.4f32).min((33.5 - u) * 1.35) }; (u > 18.0 && u < 33.0 && v.abs() < ab).then(|| (v + ab) / (2.0 * ab.max(0.6))) }
            3 => { let (du, dv) = (u - 21.0, v - 0.5); let d = (du * du + dv * dv).sqrt(); let mut g = dv.atan2(-du); if g < -0.25 { g += std::f32::consts::TAU; } let f = g / 4.7; let an = 4.4 * (1.0 - f * f * 0.82); (f < 1.0 && d < 10.8 && d > 10.8 - an).then(|| (10.8 - d) / an) }
            // corvo: hoja recta que al final se dobla en garra
            _ => { let eje = if u < 20.0 { 0.0 } else { (u - 20.0).powi(2) * 0.085 }; let an = if u < 20.0 { 2.7 } else { 2.7 * (1.0 - (u - 20.0) / 12.5) }; if (9.0..11.0).contains(&u) && v.abs() < 5.0 { t.punto(x, y, c(if v < 0.0 { 0xe8c05a } else { 0xa87c2c })); } (u >= 11.0 && u < 32.0 && (v - eje).abs() < an).then(|| (v - eje + an) / (2.0 * an.max(0.5))) }
        };
        if let Some(h) = hoja { t.punto(x, y, r[((1.0 - h.clamp(0.0, 1.0)) * 4.0).round() as usize]); }
    } }
    t
}
/// Remate de los íconos: contorno oscuro del mismo color, para que se lean sobre cualquier fondo.
fn contorno(t: &mut Tela) {
    let o = t.clone();
    for y in 0..N { for x in 0..N { let i = (y * N + x) as usize; if o.a[i] > 0.5 { continue; } let mut v = None; for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] { let (a, b) = (x + dx, y + dy); if (0..N).contains(&a) && (0..N).contains(&b) && o.a[(b * N + a) as usize] > 0.5 { v = Some(o.p[(b * N + a) as usize]); } } if let Some(p) = v { t.p[i] = (p * 0.36).mezcla(v3(0.10, 0.07, 0.14), 0.3); t.a[i] = 1.0; } } }
}
/// Los que se llevan en la mano como lámina, no como bloque.
pub fn es_icono(t: T) -> bool { let i = t as u16; let en = |a: T, b: T| i >= a as u16 && i <= b as u16; en(T::Pan, T::Empanada) || en(T::CarneCruda, T::Cuerito) || en(T::Maiz, T::Quinoa) || en(T::Humita, T::Merken) || en(T::PicotaLenga, T::BaldeLava) || en(T::Chispero, T::HuevoSerManchas) || t == T::PelotaFut || en(T::Encogedor, T::MaquetaItem) }
/// Rampa de cada prenda según de qué está hecha.
fn metal(q: T) -> [Vec3; 5] { rampa([0x9a5f38, 0xcf7a48, 0xb4bbc1, 0x5fd0cf][((q as u16 - T::SombreroCuero as u16) / 3) as usize]) }
fn caja_t(t: &mut Tela, x0: i32, y0: i32, x1: i32, y1: i32, a: u32) { for y in y0..y1 { for x in x0..x1 { t.punto(x, y, c(a)); } } }
/// Plancha de fierro con remaches, para el cuerpo de las máquinas.
fn chapa(s: u64) -> Tela {
    let r = rampa(0x8b9399); let mut t = Tela::nueva(s, |_, x, y| { let b = x.min(y).min(31 - x).min(31 - y); if x == 0 || y == 0 { r[4] } else if x == 31 || y == 31 { r[0] } else if b == 1 { r[2] } else { r[2].mezcla(r[3], if matches!(x + y, 14..=20 | 23..=25) { 0.55 } else { 0.0 }) } });
    for (x, y) in [(3, 3), (27, 3), (3, 27), (27, 27)] { t.punto(x, y, r[4]); t.punto(x + 1, y, r[3]); t.punto(x, y + 1, r[3]); t.punto(x + 1, y + 1, r[0]); } t
}
/// Placa de circuito: barniz verde, pistas de cobre y sus soldaduras.
fn placa_verde(s: u64) -> Tela {
    let r = rampa(0x2f8a4e); let mut t = Tela::nueva(s, |_, x, y| r[if (x / 8 + y / 8) % 2 == 0 { 2 } else { 1 }].mezcla(r[2], 0.55)); let (p, l) = (r[3], c(0xe8c066));
    for (x0, y0, x1, y1, d) in [(2, 5, 13, 5, 0), (13, 5, 19, 11, 1), (19, 11, 30, 11, 0), (5, 14, 5, 29, 0), (12, 18, 24, 18, 0), (24, 18, 29, 23, 1), (11, 25, 20, 25, 0), (25, 2, 25, 7, 0)] { let n = (x1 - x0 as i32).max(y1 - y0 as i32); let _ = d; for k in 0..=n { let (x, y) = (x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n); t.punto(x, y, p); } for (x, y) in [(x0, y0), (x1, y1)] { t.punto(x, y, l); t.punto(x + 1, y, l * 0.8); t.punto(x, y + 1, l * 0.8); t.punto(x + 1, y + 1, l * 0.62); } } t
}
/// Paisaje para los cuadros: cielo, suelo y un motivo encima.
fn cuadro(s: u64, alto: u32, bajo: u32, suelo: u32, linea: i32, motivo: impl Fn(&mut Tela)) -> Tela {
    let mut t = Tela::nueva(s, |t, x, y| if y < linea { c(alto).mezcla(c(bajo), y as f32 / linea as f32) * (0.95 + 0.1 * t.r(x, y, 4, 1)) } else { c(suelo) * (0.8 + 0.35 * t.r(x, y, 2, 2)) });
    motivo(&mut t); t
}
fn pintar(q: T) -> Tela {
    let t = q;
    match q {
        T::PastoArriba => { // gris claro: el color lo pone cada bioma. Briznas cortas en todas direcciones
            let r = rampa(0xb9bcaa); let mut t = Tela::nueva(1, |t, x, y| tono(&r, 0.50 + (t.r(x, y, 8, 2) - 0.5) * 0.34, x, y)); let mut z = Azar::nuevo(5);
            for _ in 0..46 { let (x, y, k) = (z.entero(0, N), z.entero(0, N), z.entero(0, 5)); let f = if k < 1 { [1, 2, 1] } else if k < 4 { [3, 3, 2] } else { [4, 3, 3] }; // mata chica: tres hojitas que se abren
                for (i, j, q) in [(0, 0, 0), (0, 1, 0), (0, 2, 1), (-1, 1, 1), (-1, 0, 1), (1, 2, 1), (1, 1, 0), (0, 3, 2), (1, 3, 2)] { t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), r[f[q]]); } } t }
        T::PastoLado => { // el pasto baja en pendiente suave; el alfa marca qué parte lleva el color del bioma
            let mut t = pintar(T::Tierra);
            let g = pintar(T::PastoArriba);
            for x in 0..N { let h = 7.0 + 3.0 * (x as f32 * std::f32::consts::TAU / 32.0).sin() + 1.6 * (x as f32 * std::f32::consts::TAU / 10.6667).sin() + [0.0, 1.6, -0.8, 0.8][(x * 7 / 3) as usize % 4]; for y in 0..N { let i = (y * N + x) as usize; if (y as f32) < h { t.p[i] = g.p[i] * (1.0 - 0.02 * y as f32); } else { t.a[i] = 0.5; if (y as f32) < h + 1.6 { t.p[i] *= 0.7; } } } }
            t
        }
        T::Tierra => { let r = rampa(0x86613f); let mut t = Tela::nueva(2, |t, x, y| tono(&r, 0.46 + (t.r(x, y, 4, 3) - 0.5) * 0.42 + (t.r(x, y, 4, 9) - t.r(x, y - 1, 4, 9)) * 0.7 + (t.r(x, y, 2, 2) - 0.5) * 0.24, x, y)); let mut z = Azar::nuevo(8); for k in 0..11 { let (x, y) = (z.entero(0, N), z.entero(0, N)); let q = if k % 3 == 0 { rampa(0x9a9186) } else { r }; for (i, j, w) in [(0, 0, 4), (1, 0, 3), (2, 0, 3), (0, 1, 3), (1, 1, 2), (2, 1, 1), (1, 2, 0), (2, 2, 0)] { t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), q[w]); } } t }
        T::Roca => roca(),
        T::Bolones => piedras(6, 4, 0x4d5052, 0x85898a, 0xaba79c),
        T::Arena => { let r = [0xd8bf8b, 0xe0c996, 0xe7d2a0, 0xeedcae].map(c); let mut t = Tela::nueva(7, |t, x, y| { let k = 0.5 + 0.5 * ((y as f32 + t.r(x, y, 16, 3) * 7.0) * std::f32::consts::TAU / 16.0).sin(); r[((k * 0.7 + t.r(x, y, 4, 2) * 0.5) * 3.0) as usize % 4] }); limpiar(&mut t); t }
        T::Ripio => piedras(8, 7, 0x5b5853, 0x827d76, 0xa8a198),
        T::Nieve => { let r = [0xd3dfee, 0xe4ecf6, 0xf1f5fb, 0xffffff].map(c); let mut t = Tela::nueva(9, |t, x, y| { let f = |x: i32, y: i32| t.r(x, y, 16, 2) * 0.65 + t.r(x, y, 8, 5) * 0.35; let h = f(x, y); let l = h - f(x - 1, y - 1); r[if l > 0.045 { 3 } else if l < -0.05 { 1 } else if h > 0.55 { 3 } else { 2 }] }); limpiar(&mut t); let mut z = Azar::nuevo(9); for _ in 0..7 { let (x, y) = (z.entero(0, N), z.entero(0, N)); t.punto(x, y, r[3]); t.punto((x + 1) % N, (y + 1) % N, r[0]); } t },
        T::Hielo => { let r = [0x86c3e0, 0x9dd3ea, 0xb4e1f2, 0xd6f1fa, 0xf6fdff].map(c); let mut t = Tela::nueva(10, |t, x, y| { let q = (x + y + (t.r(x, y, 16, 3) * 9.0) as i32).rem_euclid(32); r[if q < 7 { 2 } else if q < 9 { 3 } else if q < 20 { 1 } else if q < 25 { 0 } else { 1 }] });
            for l in [[(3, 0), (6, 5), (5, 10), (11, 15), (10, 21), (14, 27), (13, 32)], [(11, 15), (17, 13), (21, 16), (26, 14), (32, 17), (32, 17), (32, 17)], [(0, 17), (3, 19), (10, 21), (10, 21), (10, 21), (10, 21), (10, 21)]] { for w in l.windows(2) { let ((x0, y0), (x1, y1)) = (w[0], w[1]); let n = (x1 - x0 as i32).abs().max((y1 - y0 as i32).abs()); for k in 0..n { let (x, y) = (x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n); t.punto(x % N, y % N, r[4]); t.punto((x + 1) % N, (y + 1) % N, r[0]); } } } t },
        T::Agua => Tela::nueva(11, |t, x, y| c(0x9cc7cf).mezcla(c(0xc3e2e2), t.nube(x, y))),
        T::Sal => Tela::nueva(12, |t, x, y| { let (d, _) = t.celdas(x, y, 2); let ar = t.celdas(x - 1, y - 1, 2).0; let r = [0xc9c4c0, 0xdedad5, 0xebe7e1, 0xf6f3ee, 0xffffff].map(c); if d < 0.075 { r[4] } else if ar < 0.075 { r[0] } else if d < 0.13 { r[3] } else if t.r(x, y, 4, 5) > 0.70 { r[3] } else if t.r(x, y, 8, 2) > 0.52 { r[2] } else { r[1].mezcla(r[2], 0.45) } }),
        T::BasaltoArriba => piedras(13, 3, 0x26272c, 0x43454c, 0x54565c),
        T::BasaltoLado => { let r = rampa(0x4d5058); Tela::nueva(14, |_, x, y| { let cortes = [0, 6, 13, 19, 27, 32]; let k = cortes.iter().rposition(|q| *q <= x).unwrap(); let (u, w) = (x - cortes[k], cortes[k + 1] - cortes[k]); let j = (y + [5, 21, 12, 28, 0][k]) % 32; let m = [2, 1, 2, 3, 1][k]; if u == w - 1 { r[0] * 0.8 } else if j == 0 { r[0] } else if j == 1 { r[(m + 1).min(4)] } else if u == 0 { r[(m + 1).min(4)] } else if u == w - 2 { r[m - 1] } else if u == w / 2 && (j / 5) % 3 == 0 { r[m - 1] } else { r[m] } }) },
        T::Ceniza => { let r = rampa(0x625e5b); let mut t = Tela::nueva(15, |t, x, y| tono(&r, 0.47 + (t.r(x, y, 4, 3) - 0.5) * 0.3 + (t.r(x, y, 2, 2) - 0.5) * 0.22, x, y)); let mut z = Azar::nuevo(15); for _ in 0..34 { let (x, y) = (z.entero(0, N), z.entero(0, N)); t.punto(x, y, r[3]); t.punto((x + 1) % N, (y + 1) % N, r[1]); } t },
        T::Greda | T::GredaClara => { // estratos de distinto grosor, cada uno con su filo de luz y su sombra
            let (r, w) = if q == T::Greda { (rampa(0xb7623f), rampa(0xd08a5c)) } else { (rampa(0xdcb585), rampa(0xeed9b0)) };
            Tela::nueva(16, |t, x, y| { let yy = (y as f32 + t.r(x, y, 16, 2) * 2.6 + t.r(x, y, 4, 4) * 0.9) as i32 % N; let cortes = [0, 5, 8, 14, 17, 24, 28, 32]; let k = cortes.iter().rposition(|c| *c <= yy).unwrap_or(0); let u = yy - cortes[k]; let m = if k % 3 == 1 { &w } else { &r }; let b = [0.42, 0.55, 0.36, 0.60, 0.46, 0.5, 0.38][k.min(6)]; tono(m, b + if u == 0 { 0.2 } else if yy + 1 == cortes[k + 1] { -0.22 } else { 0.0 } + (t.r(x, y / 2, 4, 6) - 0.5) * 0.22, x, y) })
        }
        T::Ardiente => Tela::nueva(18, |t, x, y| { let (d, id) = t.celdas(x, y, 4); c(0xffd566).mezcla(c(0xf0641e), suave(0.0, 0.14, d)).mezcla(c(0x3a2422) * (0.8 + id * 0.6), suave(0.12, 0.3, d)) }),
        T::Cimiento => piedras(19, 3, 0x0f1016, 0x23242e, 0x383a48),
        T::Musgo => { let r = rampa(0x6f8a38); let mut t = Tela::nueva(20, |t, x, y| tono(&r, 0.46 + (t.r(x, y, 4, 3) - 0.5) * 0.36, x, y)); let mut z = Azar::nuevo(20); for _ in 0..40 { let (x, y) = (z.entero(0, N), z.entero(0, N)); for (i, j, k) in [(0, 0, 4), (1, 0, 4), (2, 0, 3), (0, 1, 3), (1, 1, 3), (2, 1, 2), (0, 2, 1), (1, 2, 1), (2, 2, 0), (3, 1, 0)] { t.punto((x + i) % N, (y + j) % N, r[k]); } } t }
        T::VetaHierro => veta(24, 0xb08a72, 0xe6cdb8), T::VetaPlata => veta(25, 0xb8c4cc, 0xf4fafc), T::VetaOro => veta(26, 0xd9a62a, 0xffe27a), T::Caliche => { let r = rampa(0xe4d6b8); Tela::nueva(27, |t, x, y| { let (d, _) = t.celdas(x, y, 4); if d < 0.05 { r[1] } else { tono(&r, 0.5 + (t.r(x, y, 8, 2) - 0.5) * 0.4, x, y) } }) },
        T::OroPulido => { let r = rampa(0xe0a92e); Tela::nueva(28, |t, x, y| { let m = x.min(y).min(31 - x).min(31 - y); let sol = x < 31 - y; if m == 0 { r[0] } else if m < 3 { if sol { r[4] } else { r[1] } } else if m == 5 { if sol { r[1] } else { r[4] } } else { tono(&r, 0.5 + ((x + y) as f32 * 0.2).sin() * 0.14 + (t.r(x, y, 4, 1) - 0.5) * 0.1, x, y) } }) }
        T::UmbralMinche | T::UmbralCesares => {
            // piedra labrada con un remolino al medio
            let oro = t == T::UmbralCesares;
            let mut q = manchas(29, if oro { 0x9a7a34 } else { 0x1b1722 }, if oro { 0xe8c65a } else { 0x3a3046 });
            for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); if r < 12.0 { let g = dy.atan2(dx) + r * 0.45; let k = (g * 3.0).sin() * 0.5 + 0.5; q.punto(x, y, if oro { c(0x2f6fd0).mezcla(c(0xc8f0ff), k * (1.0 - r / 14.0)) } else { c(0x7a1408).mezcla(c(0xffb040), k * (1.0 - r / 14.0)) }); } else if r < 13.6 { q.punto(x, y, c(if oro { 0xfff0b0 } else { 0x0c0a10 })); } } }
            q
        }
        T::Telarana => { let mut t = Tela::vacia(170); for k in 0..8 { let a = k as f32 * std::f32::consts::FRAC_PI_4; for r in 0..22 { t.punto((16.0 + a.cos() * r as f32) as i32, (16.0 + a.sin() * r as f32) as i32, c(0xe8ecef)); } } for r in [5.0f32, 9.0, 13.0] { for k in 0..90 { let a = k as f32 * 0.0698; let w = r * (0.86 + 0.14 * (a * 8.0).cos().abs()); t.punto((16.0 + a.cos() * w) as i32, (16.0 + a.sin() * w) as i32, c(0xd2d8dc)); } } t }
        T::Carbon => { let r = rampa(0x3a3c46); let mut t = Tela::vacia(171); let g = Tela::vacia(33); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 17.0); let l = (dx * dx * 0.8 + dy * dy * 1.15).sqrt(); let (d, id) = g.celdas(x, y, 4); if l < 10.4 + id * 2.2 { t.punto(x, y, if d < 0.07 { r[0] } else { r[(((1.0 - id) * 1.8 + 1.3 - (dx + dy) * 0.055).round() as i32).clamp(0, 4) as usize] }); } } } t }
        T::Palo => { let r = rampa(0x9a6a40); let mut t = Tela::vacia(172); for k in 0..22 { for w in 0..4 { t.punto(4 + k + w, 26 - k + (w > 2) as i32, r[if k % 7 == 5 { 1 } else { [4, 3, 2, 1][w as usize] }]); } } t }
        T::LingoteCobre | T::LingoteHierro | T::LingotePlata | T::LingoteOro => { // barra en perspectiva: tapa clara, frente medio, costado oscuro
            let r = rampa(match q { T::LingoteCobre => 0xd9834e, T::LingoteHierro => 0xb9bfc4, T::LingotePlata => 0xdfe8ee, _ => 0xf0bd3c }); let mut t = Tela::vacia(173);
            for y in 0..N { for x in 0..N { let (a, b) = (x as f32 - 4.0, y as f32 - 8.0); let tapa = b >= 0.0 && b < 8.0 && a >= 7.0 - b * 0.7 && a < 21.0 - b * 0.35; let frente = b >= 8.0 && b < 16.0 && a >= 1.4 - (b - 8.0) * 0.25 && a < 18.2 + (b - 8.0) * 0.1; let lado = !tapa && !frente && b >= 0.0 && b < 16.0 && a >= 18.0 - (b.min(8.0)) * 0.35 && a < 21.0 + b * 0.18 && b - 8.0 < (24.5 - a) * 1.4 - 1.0;
                if tapa { t.punto(x, y, r[if b < 1.0 || a < 8.0 - b * 0.7 { 4 } else { 3 }]); } else if frente { t.punto(x, y, r[if b < 9.0 { 4 } else if b > 14.0 { 1 } else { 2 }]); } else if lado { t.punto(x, y, r[1]); } } } t }
        T::LitioItem => { let mut t = Tela::vacia(174); for (x, y, h) in [(10, 25, 16), (16, 27, 22), (22, 25, 14)] { for k in 0..h { let w = if k > h - 5 { (h - k) / 2 } else { 3 }; for d in -w..=w { t.punto(x + d, y - k, c(0xb8fffa).mezcla(c(0x2c9aa4), (d + w) as f32 / (2 * w + 1) as f32)); } } } t }
        T::Salitre => { let mut t = Tela::vacia(175); ovalo(&mut t, 16.0, 21.0, 12.0, 6.5, 0xffffff, 0xcfc8b8); ovalo(&mut t, 15.0, 16.0, 7.0, 5.0, 0xffffff, 0xdcd6c8); t }
        T::Boleadoras => { let mut t = Tela::vacia(176); for (x, y) in [(6.0f32, 8.0f32), (25.0, 9.0), (15.0, 26.0)] { for k in 0..40 { let f = k as f32 / 39.0; t.punto(mezcla(16.0, x, f) as i32, mezcla(14.0, y, f) as i32, c(0x9a6a40)); } ovalo(&mut t, x, y, 5.0, 5.0, 0xa8adb4, 0x5c6068); } t }
        T::MantaCuero | T::CorazaCobre | T::CorazaHierro | T::CorazaLitio => { let manta = q == T::MantaCuero; let r = rampa(match q { T::MantaCuero => 0x9a5f38, T::CorazaCobre => 0xcf7a48, T::CorazaHierro => 0xb4bbc1, _ => 0x5fd0cf }); let mut t = Tela::vacia(177);
            for y in 3..29 { for x in 0..N { let d = x as f32 - 15.5; let a = d.abs(); let yy = y as f32;
                let dentro = if manta { a < 7.0 + (yy - 3.0) * 0.42 && yy < 28.5 - a * 0.25 } else { (yy < 12.0 && a < 13.0 && !(yy < 5.0 && a > 11.0)) || (yy >= 12.0 && a < 9.0 - (yy - 12.0) * 0.06) };
                if !dentro || (a < 4.5 && yy < 6.5 - a * 0.4) { continue; }
                let k = if manta { let f = y % 9; if f == 6 { c(0xe2c48a) } else if f == 7 && x % 4 < 2 { c(0xb8402f) } else if y > 25 && x % 2 == 0 { r[1] } else { r[if d < -5.0 { 3 } else if d < 5.0 { 2 } else { 1 }] } }
                    else if (yy - 12.0).abs() < 0.6 && a < 9.0 { r[1] } else if a < 0.6 && yy > 7.0 { r[1] } else if a > 9.0 && yy > 10.0 { r[1] } else { r[(2.4 - d * 0.16 + if yy < 11.0 && a < 8.0 { 0.7 } else { 0.0 } - if yy > 24.0 { 1.0 } else { 0.0 }).round().clamp(0.0, 4.0) as usize] };
                t.punto(x, y, k); } } t }
        T::CorazonFuego => { let mut t = Tela::vacia(178); ovalo(&mut t, 11.0, 12.0, 7.0, 7.0, 0xffb040, 0xb02010); ovalo(&mut t, 21.0, 12.0, 7.0, 7.0, 0xff9030, 0xa01808); for y in 14..29 { let w = (29 - y) * 11 / 15; for x in 16 - w..16 + w { t.punto(x, y, c(0xff8020).mezcla(c(0x901008), (y - 14) as f32 / 15.0)); } } for k in 0..9 { t.punto(12 + k, 9 + (k * 7 % 5), c(0xfff0a0)); } t }
        T::Pinon => { let mut t = Tela::vacia(179); for (x, y) in [(10.0, 12.0), (20.0, 14.0), (13.0, 22.0), (23.0, 23.0)] { ovalo(&mut t, x, y, 3.6, 6.2, 0xc8743a, 0x6e3416); } t }
        T::Cochayuyo => { let r = rampa(0x6b4a24); let mut t = Tela::vacia(180); for y in 7..26 { for x in 4..28 { let f = (y - 7) % 4; let o = ((x as f32 * 0.35 + (y / 4) as f32).sin() * 1.2) as i32; if x < 5 + (y / 4) % 2 || x > 26 - (y / 4) % 2 { continue; } t.punto(x, y + o, r[[4, 3, 2, 0][f as usize]]); } } for y in 5..28 { for w in 0..3 { t.punto(14 + w, y, c([0xf2e6c0, 0xe0cd98, 0xb89c62][w as usize])); } } t }
        T::Tronadura | T::TronaduraChuqui => { // cartuchos amarrados con una huincha
            let (a, b, f) = if t == T::Tronadura { (0xd8483a, 0x8e241e, 0xf2e8d2) } else { (0xe0902c, 0x8f5418, 0x23262c) };
            let mut u = manchas(200, a, b);
            for x in 0..N { let k = (x % 8 - 4).abs() as f32 / 4.0; for y in 0..N { u.punto(x, y, c(a).mezcla(c(b), k * k)); } if x % 8 == 0 { for y in 0..N { u.punto(x, y, c(0x3a1210)); } } }
            for y in 11..21 { for x in 0..N { u.punto(x, y, c(f)); } } for x in 0..N { u.punto(x, 11, c(0x5a4a3a)); u.punto(x, 20, c(0x5a4a3a)); }
            let d = c(if t == T::Tronadura { 0xb02a20 } else { 0xf0b030 }); for (x, y) in [(16, 13), (15, 14), (17, 14), (14, 15), (18, 15), (13, 16), (19, 16), (12, 17), (20, 17), (12, 18), (13, 18), (14, 18), (15, 18), (16, 18), (17, 18), (18, 18), (19, 18), (20, 18), (16, 15), (16, 16)] { u.punto(x, y, d); }
            u
        }
        T::FuriaCherufe => { let mut u = manchas(201, 0x1c181a, 0x36292a); for i in 0..N { for (x, y) in [(i, 0), (i, 31), (0, i), (31, i)] { u.punto(x, y, c(0xd8a02c)); } } for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); let g = dy.atan2(dx); if r < 4.0 { u.punto(x, y, c(0xfff0a0)); } else if (5.5..11.5).contains(&r) && ((g / std::f32::consts::TAU * 3.0 + 3.25).fract() < 0.5) { u.punto(x, y, c(0xff7a1a)); } } } u }
        T::Longaniza | T::LonganizaAsada => { let r = rampa(if q == T::Longaniza { 0xc4574a } else { 0x9a3a20 }); let mut t = Tela::vacia(250);
            for k in 0..60 { let f = k as f32 / 59.0; let (x, y) = (4.5 + f * 23.0, 20.0 - (f * std::f32::consts::PI).sin() * 9.0); for j in -4i32..=4 { for i in -3i32..=3 { if (i * i + j * j) as f32 <= if f < 0.06 || f > 0.94 { 7.0 } else { 14.5 } { t.punto(x as i32 + i, y as i32 + j, r[(2.2 - j as f32 * 0.55).round().clamp(0.0, 4.0) as usize]); } } } }
            for (x, y) in [(3, 21), (2, 22), (29, 21), (30, 22)] { t.punto(x, y, c(0xe8d2a8)); }
            if q == T::LonganizaAsada { for k in 0..5 { for w in 0..4 { t.punto(8 + k * 4 + w / 2, 14 - [0, 2, 2, 2, 0][k as usize] + w, r[0]); } } } t }
        T::Choripan => { // marraqueta abierta, longaniza asada que asoma por los dos lados y pebre encima
            let (p, l) = (rampa(0xd9964a), rampa(0xa03a22)); let mut t = Tela::vacia(251);
            let raiz = std::f32::consts::FRAC_1_SQRT_2;
            for y in 0..N { for x in 0..N {
                let (a, b) = (x as f32 - 15.5, y as f32 - 15.5); let (u, v) = ((a - b) * raiz, (a + b) * raiz); // u va de abajo a la izquierda hacia arriba a la derecha
                let pan = |c: f32, ru: f32, rv: f32| (u.abs() / ru).powi(4) + ((v - c) / rv).powi(2) < 1.0;
                if pan(4.0, 14.5, 4.6) { t.punto(x, y, p[(2.9 - (v - 2.0) * 0.5).round().clamp(0.0, 3.0) as usize]); }
                if pan(0.0, 18.6, 3.5) { t.punto(x, y, l[(2.5 - v * 0.65).round().clamp(0.0, 4.0) as usize]); }
                if pan(-4.6, 14.0, 3.6) { t.punto(x, y, if (u + 40.0) % 7.0 < 1.4 && v < -4.5 && u.abs() < 11.0 { p[1] } else { p[(2.6 - (v + 4.6) * 0.55).round().clamp(1.0, 4.0) as usize] }); }
                // pebre: tomate, cilantro y cebolla en la juntura
                if (v + 1.4).abs() < 1.1 && u.abs() < 12.5 { t.punto(x, y, c([0xe8402f, 0x5fa83c, 0xf4eedc, 0xe8402f, 0x79c04c][((u + 13.0) / 1.9) as usize % 5]) * if v > -1.2 { 0.86 } else { 1.0 }); }
            } } t }
        T::Semillas => { let r = rampa(0xc9a04c); let mut t = Tela::vacia(252); for (x, y) in [(8, 10), (16, 7), (23, 12), (12, 16), (20, 18), (7, 21), (15, 24), (24, 24)] { for (i, j, k) in [(1, 0, 4), (2, 0, 3), (0, 1, 4), (1, 1, 3), (2, 1, 2), (0, 2, 3), (1, 2, 2), (2, 2, 1), (0, 3, 2), (1, 3, 1)] { t.punto(x + i, y + j, r[k]); } } t }
        T::Surco => { let r = rampa(0x6b4a30); Tela::nueva(253, |t, x, y| { let k = y % 8; let s = [0.75, 0.62, 0.55, 0.42, 0.25, 0.06, 0.12, 0.5][k as usize]; tono(&r, s + (t.r(x, y, 2, 3) - 0.5) * 0.4, x, y) }) }
        T::Chispero => { // encendedor de quiosco: cuerpo rojo, tapa de lata, ruedita y su llama
            let mut u = Tela::vacia(202); let r = rampa(0xd8382c); let m = rampa(0xa9b2ba);
            for y in 14..30 { for x in 10..21 { if (y == 29 && (x == 10 || x == 20)) || (y == 14 && x == 20) { continue; } u.punto(x, y, if x < 12 { r[3] } else if x > 18 || y > 27 { r[1] } else if x == 13 && y < 22 { r[4] } else { r[2] }); } }
            for y in 9..14 { for x in 10..18 { u.punto(x, y, if y == 9 || x == 10 { m[4] } else if x > 15 || y == 13 { m[1] } else { m[2] }); } }
            for (x, y) in [(12, 11), (14, 11), (12, 12), (14, 12)] { u.punto(x, y, c(0x3a3f46)); }
            for y in 8..14 { for x in 18..23 { let (dx, dy) = (x as f32 - 20.0, y as f32 - 10.5); if dx * dx + dy * dy < 6.8 { u.punto(x, y, if (x + y) % 2 == 0 { m[1] } else { m[0] }); } } }
            for (y, x0, x1) in [(2, 14, 15), (3, 13, 16), (4, 12, 16), (5, 12, 17), (6, 12, 17), (7, 12, 17), (8, 13, 16)] { for x in x0..x1 { u.punto(x, y, if y > 4 && x > x0 && x < x1 - 1 { c(0xffe9a0) } else if y > 2 && x > x0 { c(0xffb030) } else { c(0xf0681c) }); } }
            contorno(&mut u); u }
        T::Balde | T::BaldeAgua | T::BaldeLava => { let mut u = Tela::vacia(190); for y in 0..18 { let w = 10 - y * 3 / 18; for x in -w..=w { u.punto(16 + x, 10 + y, c(0xe6eaee).mezcla(c(0x8f979f), (x + w) as f32 / (2 * w + 1) as f32)); } } let (a, b) = match t { T::BaldeAgua => (0x5fb4e8, 0x2f6fc0), T::BaldeLava => (0xffc040, 0xe0480c), _ => (0x6a7078, 0x4a5058) }; ovalo(&mut u, 16.0, 10.5, 9.0, 3.0, a, b); for k in 0..60 { let g = 3.3 + k as f32 / 59.0 * 2.8; u.punto((16.0 + g.cos() * 10.0) as i32, (10.0 + g.sin() * 8.0) as i32, c(0x5c6068)); } u }
        T::Rumpa => { let mut t = Tela::vacia(181); ovalo(&mut t, 16.0, 17.0, 10.0, 11.0, 0x9ccc5a, 0x4f7f2a); for k in 0..14 { t.punto(8 + k * 5 % 17, 8 + k * 7 % 19, c(0xeef4d0)); } t }
        T::VetaCarbon => veta(21, 0x1f2024, 0x3a3c44), T::VetaCobre => veta(22, 0xc06a36, 0xf0a868), T::VetaLapis => veta(23, 0x1f3f9e, 0x4f7fe0),
        T::Cristal => Tela::nueva(24, |t, x, y| { let (d, id) = t.celdas(x, y, 3); if d < 0.07 { return c(0x3f6f86); } let g = |a: i32, b: i32| t.celdas(x + a, y + b, 3).0; let (nx, ny) = (g(1, 0) - g(-1, 0), g(0, 1) - g(0, -1)); let r = rampa(if id < 0.36 { 0x5fcfd0 } else if id < 0.7 { 0x86b4ea } else { 0xa993ea });
            // tallado como gema: cada cara toma la luz según hacia dónde mira
            let l = nx * 0.6 + ny * 0.8; if d > 0.46 { r[3] } else if l > 0.05 { r[4] } else if l < -0.05 { r[1] } else { r[2] } }),
        T::CorteAraucaria => corte(25, 0x5d5249, 0xb98f63, 0xd2ab7c), T::TroncoAraucaria => corteza(26, 0x453b34, 0x7d7064, 4, true),
        T::CorteLenga => corte(27, 0x8f8b83, 0xc99a76, 0xe0b795), T::TroncoLenga => { let mut t = corteza(28, 0x8b877f, 0xc4bfb4, 4, false); let mut z = Azar::nuevo(4); for _ in 0..9 { let (x, y, l) = (z.entero(0, 28), z.entero(0, N), z.entero(3, 8)); for i in 0..l { t.punto(x + i, y, c(0x55504a)); } } t }
        T::CorteUlmo => corte(29, 0x5c4a3b, 0xa06f4b, 0xbb8a62), T::TroncoUlmo => corteza(30, 0x4c3c30, 0x83694f, 4, false),
        T::CorteAlerce => corte(31, 0x6b3c2a, 0xa9583a, 0xc97652), T::TroncoAlerce => corteza(32, 0x5e3425, 0xa0603f, 2, false),
        T::HojasAraucaria => { // ramas gruesas cubiertas de escamas en punta
            let r = rampa(0x3f7a48); let mut t = Tela::nueva(33, |t, x, y| c(0x24482c) * (0.8 + 0.4 * t.nube(x, y)));
            for y in 0..N { for x in 0..N { if t.r(x, y, 4, 7) * 0.65 + t.r(x, y, 2, 8) * 0.35 < 0.27 { t.a[(y * N + x) as usize] = 0.0; } } }
            let mut z = Azar::nuevo(33);
            for k in 0..15 { let (mut x, mut y) = (z.entre(0.0, 32.0), z.entre(0.0, 32.0)); let g = z.entre(0.0, 6.28); let l = z.entero(9, 17); for i in 0..l { x += g.cos(); y += g.sin(); let (u, w) = (x as i32, y as i32); for (d, q) in [(-2i32, 1usize), (-1, 3), (0, if i % 3 == 0 { 4 } else { 2 }), (1, 2), (2, 0)] { let e = if d.abs() == 2 && i % 2 == 0 { continue } else { q + (k > 9 && q > 1 && q < 4) as usize }; t.punto((u - (g.sin() * d as f32).round() as i32).rem_euclid(N), (w + (g.cos() * d as f32).round() as i32).rem_euclid(N), if q == 0 { c(0x24482c) } else { r[e] }); } } }
            t }
        T::HojasLenga => hojas(34, 0xa8362a, 0xe8743c, 0.24, None), T::HojasDoradas => hojas(35, 0xc08022, 0xf4c84a, 0.24, None),
        T::HojasUlmo => hojas(36, 0x3f7a34, 0x74ab4a, 0.24, None), T::HojasFlor => hojas(37, 0x3f7a3c, 0x72ab55, 0.24, Some(0xfaf6ea)), T::HojasAlerce => hojas(38, 0x33685a, 0x64a088, 0.25, None),
        T::TablasAraucaria => tablas(39, 0xb68a5c, 0xd9b483), T::TablasLenga => tablas(40, 0xc08d6c, 0xe6c0a0), T::TablasUlmo => tablas(41, 0x7d5539, 0xa67a55), T::TablasAlerce => tablas(42, 0x9c4d32, 0xc4704b),
        T::Tejuela => tejuela(43, 0x8f8478, 0xb9ab98), T::TejuelaAzul => tejuela(44, 0x35607c, 0x5d8ca6),
        T::Adobe => { let r = rampa(0xbd966a); let mut t = Tela::nueva(45, |t, x, y| { let f = y / 16; let xx = (x + f * 16) % 32; let v = y % 16; if v == 15 || xx == 31 { c(0x86643f) } else if v == 0 || xx == 0 { r[3] } else if v == 14 || xx == 30 { r[1] } else { r[2].mezcla(r[3], if t.r(x, y, 8, 3) > 0.56 { 0.55 } else { 0.0 }) } });
            // briznas de paja y hoyitos, como en los de verdad
            let mut z = Azar::nuevo(45); for k in 0..15 { let (x, y) = (z.entero(0, N), z.entero(0, N)); if matches!(y % 16, 0 | 12..=15) { continue; } if k % 4 == 3 { t.punto(x, y, r[0]); t.punto((x + 1) % N, y, r[1]); } else { let q = z.suerte(0.5) as i32; for i in 0..4 { t.punto((x + i) % N, y + if i > 1 { q } else { 0 }, if i == 0 { c(0xf0d596) } else { c(0xdcbc7c) }); } } } t },
        T::Ladrillo => Tela::nueva(46, |_, x, y| { let f = y / 8; let xx = (x + (f % 2) * 8) % 32; let (u, v) = (xx % 16, y % 8); if v == 7 { return c(0xc9bba6); } if u == 15 { return c(0xbfb09b); } if v == 0 && u == 0 { return c(0xb09a86); }
            // cada ladrillo con su cocción: uno más tostado, otro más claro, y su canto iluminado
            let h = hash2(46, xx / 16, f); let r = rampa([0xa84a34, 0xb5573d, 0x98412f, 0xb04f38][(h % 4) as usize]); let (a, b) = ((h >> 8 & 7) as i32 + 2, (h >> 12 & 3) as i32 + 2); if v == 0 || u == 0 { r[3] } else if v == 6 || u == 14 { r[1] } else if (u - a).abs() < 2 && v == b { r[1] } else if u == a + 5 && (v - b).abs() < 2 { r[3] } else { r[2] } }),
        T::Sillar => { let r = rampa(0xa9aaa8); let mut t = Tela::nueva(47, |t, x, y| { let m = x.min(y).min(31 - x).min(31 - y); if m == 0 { r[0] } else if m == 1 { if x == 1 || y == 1 { r[4] } else { r[1] } } else { tono(&r, 0.5 + (t.r(x, y, 4, 2) - 0.5) * 0.22, x, y) } }); let mut z = Azar::nuevo(47); for _ in 0..16 { let (x, y) = (z.entero(4, 27), z.entero(4, 27)); t.punto(x, y, r[1]); t.punto(x + 1, y + 1, r[3]); } t }
        T::Baldosa => { // baldosa hidráulica: una pieza por bloque, y las esquinas forman medallones con las vecinas
            let (crema, verde, teja, mostaza) = (c(0xe8dec6), c(0x3c6a68), c(0xb5654a), c(0xd9a650));
            Tela::nueva(48, |t, x, y| {
                let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let (u, w) = (dx.abs(), dy.abs());
                let (rr, g) = ((dx * dx + dy * dy).sqrt(), dy.atan2(dx)); let e = ((15.5 - u) * (15.5 - u) + (15.5 - w) * (15.5 - w)).sqrt();
                let petalo = 9.6 * (g * 2.0).cos().abs().powf(0.55).max(0.35);
                let v = if e < 2.6 { mostaza } else if e < 5.4 { verde } else if e < 6.6 { crema } else if e < 7.8 { teja }
                    else if rr < 2.3 { mostaza } else if rr < 3.4 { crema } else if rr < petalo - 1.2 { verde } else if rr < petalo { verde * 0.78 }
                    else if (u - w).abs() < 1.1 && rr > 4.6 && rr < 8.4 { teja } else if (u + w - 14.0).abs() < 0.8 && u > 2.0 && w > 2.0 { c(0x9fb5a4) } else { crema };
                let v = v * (0.95 + 0.07 * t.r(x, y, 8, 1) + 0.03 * t.r(x, y, 1, 2));
                if x == 0 || y == 0 { c(0x9c9382) } else if x == 1 || y == 1 { v.mezcla(c(0xffffff), 0.12) } else if x == 31 || y == 31 { v * 0.9 } else { v }
            })
        }
        T::Vidrio => { let mut t = Tela::vacia(49); for y in 0..N { for x in 0..N { let m = x.min(y).min(31 - x).min(31 - y); if m < 2 { t.punto(x, y, c(if m == 0 { 0x9cc3c9 } else { 0xd8eef0 })); } else if (x + y == 20 || x + y == 21 || x + y == 25) && x > 5 && y > 5 { t.punto(x, y, c(0xf4feff)); } } } t }
        T::Cobre => Tela::nueva(50, |t, x, y| { let v = c(0xb9673c).mezcla(c(0xe39a66), t.r(x / 8, y, 2, 1) * 0.3 + t.nube(x, y) * 0.7); if x % 16 == 0 || y % 32 == 0 { v * 0.68 } else if (x % 16 == 3 || x % 16 == 13) && y % 8 == 4 { v * 1.25 } else { v } }),
        T::CobreVerde => Tela::nueva(51, |t, x, y| { let g = rampa(0x6fb09c); let q = t.r(x, y, 4, 7) * 0.6 + t.r(x, y, 2, 8) * 0.4; let v = if q > 0.72 { c(0xa8704a) } else if q > 0.67 { c(0x8a8a68) } else { tono(&g, 0.5 + (t.r(x, y / 2, 4, 2) - 0.5) * 0.5, x, y) }; if x % 16 == 0 || y % 32 == 0 { v * 0.7 } else { v } }),
        T::Lapis => Tela::nueva(52, |t, x, y| { let v = c(0x1d3d94).mezcla(c(0x3f68c9), t.nube(x, y)); if t.r(x, y, 1, 8) > 0.965 { c(0xe5c66a) } else if x.min(y).min(31 - x).min(31 - y) == 0 { v * 0.7 } else { v } }),
        T::Farol => Tela::nueva(53, |_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let m = dx.abs().max(dy.abs()); let r = (dx * dx + dy * dy).sqrt(); if m > 13.0 || (m > 11.0 && (dx.abs() - dy.abs()).abs() < 3.0) { c(0x2e4a50) } else if dx.abs() < 1.0 || dy.abs() < 1.0 { c(0xb5803f) } else { c(0xfff6d0).mezcla(c(0xffb64f), r / 16.0) } }),
        T::ZincRojo => zinc(0xc24a3c), T::ZincAmarillo => zinc(0xe6b23e), T::ZincCeleste => zinc(0x6db4cf), T::ZincVerde => zinc(0x5f9c6a), T::ZincRosa => zinc(0xe08fa4), T::ZincBlanco => zinc(0xe9e5dc),
        T::TelarRojo => telar(0xa32e2c, 0xf0e3cb, 0x1d1a1d), T::TelarGris => telar(0x8b8580, 0xf2ece0, 0x3b3735),
        T::Copao => Tela::nueva(56, |t, x, y| { let k = x % 8; if k == 0 && y % 6 == 2 { c(0xf4ecd0) } else { c(0x3e6a41).mezcla(c(0x86ad60), if k < 4 { k as f32 / 4.0 } else { (8 - k) as f32 / 4.0 } * 0.8 + 0.2 * t.nube(x, y)) } }),
        T::CopaoArriba => { let r = rampa(0x6a9250); Tela::nueva(57, |t, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let g = dy.atan2(dx); let d = dx.abs().max(dy.abs()); let l = (dx * dx + dy * dy).sqrt(); let k = (g * 8.0).cos(); if l < 3.2 { c(0xf0e4c0) * (0.88 + 0.2 * t.r(x, y, 1, 1)) } else if l < 4.4 { r[0] } else if k > 0.86 && (d as i32) % 4 == 1 { c(0xfbf3d6) } else { tono(&r, 0.42 + k * 0.32 - (d - 8.0).max(0.0) * 0.025, x, y) } }) }
        T::Hierba => hierba(58, 0x8f9684, 0xe4ead0, 15, 9.0, 23.0, 1.0),
        T::Coiron => hierba(59, 0xa08a4a, 0xecd68a, 24, 12.0, 24.0, 1.5),
        T::Helecho => { let mut t = Tela::vacia(60); for (g, l) in [(-1.15f32, 17.0f32), (-0.6, 22.0), (0.0, 25.0), (0.6, 22.0), (1.15, 17.0)] { for i in 0..(l * 2.0) as i32 { let f = i as f32 / (l * 2.0); let (x, y) = (16.0 + g.sin() * l * f * (0.7 + 0.5 * f), 31.0 - g.cos() * l * f + g.abs() * 6.0 * f * f); let a = ((1.0 - f) * 4.5) as i32; for k in -a..=a { if i % 3 != 0 || k == 0 { t.punto(x as i32 + k, y as i32 + k.abs() / 2, c(0x8a9a78).mezcla(c(0xd6e2b4), 1.0 - k.abs() as f32 / 6.0)); } } } } t }
        T::Nalca => { let mut t = Tela::vacia(61); for (x, y, r) in [(9, 14, 8.5f32), (23, 11, 8.0), (16, 21, 7.0)] { for j in y..N { let k = x + (16 - x) * (j - y) / (N - y); t.punto(k, j, c(0xa84a44)); t.punto(k + 1, j, c(0x7f3535)); } for j in -9i32..=9 { for i in -9i32..=9 { let (d, g) = (((i * i) as f32 + (j * j) as f32 * 2.2).sqrt(), (j as f32 * 1.5).atan2(i as f32)); if d < r * (0.88 + 0.13 * (g * 9.0).cos()) { t.punto(x + i, y + j, if (g * 4.5).cos().abs() < 0.16 { c(0xa6bf6a) } else { c(0x33622f).mezcla(c(0x6a9a45), 0.5 - j as f32 / 12.0) }); } } } } t }
        T::Ananuca => flor(62, 0xd8362f, 0xf5d36a, 0), T::Suspiro => flor(63, 0x9a6fd0, 0xfdf6e0, 1), T::Topa => flor(64, 0xf2b83a, 0xb5522c, 2),
        T::Hongo => { let mut t = Tela::vacia(65); for (x, y, r) in [(10, 17, 5), (21, 20, 4), (16, 10, 6)] { for j in y..N { t.punto(x, j, c(0xd8e8e0)); t.punto(x + 1, j, c(0xa9c0ba)); } for j in -r..=0 { for i in -r..=r { if i * i + j * j * 2 <= r * r { t.punto(x + i, y + j, if (i * 3 + j * 5) % 7 == 0 { c(0xf2fff6) } else { c(0x3fc3b0).mezcla(c(0x9af5dc), -j as f32 / r as f32) }); } } } } t }
        T::Lava => Tela::nueva(70, |t, x, y| { let (d, _) = t.celdas(x, y, 2); let n = t.nube(x, y); c(0xfff0a0).mezcla(c(0xff8a24), suave(0.0, 0.3, d)).mezcla(c(0xc22f0c), suave(0.25, 0.8, d * 0.8 + n * 0.5)) }),
        T::Obsidiana => Tela::nueva(71, |t, x, y| { let (d, id) = t.celdas(x, y, 3); c(0x6a5f86).mezcla(c(0x17131f).mezcla(c(0x2d2540), id), suave(0.0, 0.1, d)) }),
        T::HieloAzul => { let r = rampa(0x74bfe3); let mut t = Tela::nueva(72, |t, x, y| tono(&r, 0.56 + (t.r(x, y, 8, 2) - 0.5) * 0.24, x, y)); let mut z = Azar::nuevo(72); for k in 0..6 { let (x, y, l) = (z.entero(0, N), z.entero(0, N), z.entero(5, 14)); for i in 0..l { t.punto((x + i).rem_euclid(N), (y - i).rem_euclid(N), c(0xe4f7ff)); if k < 3 { t.punto((x + i + 1).rem_euclid(N), (y - i).rem_euclid(N), c(0xb5e2f5)); } } } t }
        T::Llareta => piedras(73, 5, 0x5f7d2c, 0x86ab3c, 0xa8c955),
        T::CortePalma => corte(74, 0x8a8378, 0xb79f7c, 0xc9b490), T::TroncoPalma => Tela::nueva(75, |t, x, y| { let v = c(0x857d72).mezcla(c(0xaaa294), t.nube(x, y)); if (y + (t.r(x, y, 8, 3) * 2.0) as i32) % 5 == 0 { v * 0.72 } else { v } }),
        T::HojasPalma => { // hojas largas que caen, con sus foliolos
            let r = rampa(0x5c9440); let mut t = Tela::nueva(76, |t, x, y| c(0x1f3f22) * (0.8 + 0.4 * t.nube(x, y)));
            for y in 0..N { for x in 0..N { if t.r(x, y, 4, 7) < 0.26 { t.a[(y * N + x) as usize] = 0.0; } } }
            // dos hojas por cara, en espina de pescado, con sombra entre los folíolos
            for (x0, dir) in [(8i32, 0i32), (24, 3)] { for i in 0..6 { let y0 = i * 16 / 3 + dir; for l in 1..8i32 { let y = y0 + l * 3 / 4; for (dy, q) in [(0i32, 4usize), (1, 3), (2, 2), (3, 1)] { if dy == 3 && l > 5 { continue; } let q = if l < 2 { q.min(2) } else { q }; t.punto((x0 + l).rem_euclid(N), (y + dy).rem_euclid(N), r[q]); t.punto((x0 - l).rem_euclid(N), (y + dy + 2).rem_euclid(N), r[q.max(1) - (dy < 2) as usize]); } } } for y in 0..N { t.punto(x0, y, r[4]); t.punto(x0 - 1, y, r[1]); } }
            t }
        T::TroncoQuillay => corteza(77, 0x6a5e52, 0xa0937f, 4, false), T::HojasQuillay => hojas(78, 0x587c40, 0x97b468, 0.24, None), T::HojasEspino => hojas(79, 0x667a38, 0x9ea650, 0.28, Some(0xf3bf2e)),
        T::CorteArrayan => corte(80, 0xb4622f, 0xd99a68, 0xe8b383), T::TroncoArrayan => { let (r, w) = (rampa(0xc56c34), rampa(0xeacda2)); Tela::nueva(81, |t, x, y| { let k = |x: i32, y: i32| t.r(x, y / 2, 8, 1) * 0.55 + t.r(x, y, 4, 2) * 0.45; let v = k(x, y); if v > 0.62 { tono(&w, 0.62 - (v - k(x - 1, y - 1)) * 2.0, x, y) } else if v > 0.57 { r[1] } else { tono(&r, 0.5 + (t.r(x, y / 3, 2, 3) - 0.5) * 0.4, x, y) } }) } T::HojasArrayan => hojas(82, 0x37753e, 0x68a558, 0.24, Some(0xfbf7ee)),
        T::Encalado => Tela::nueva(83, |t, x, y| c(0xe4dccd).mezcla(c(0xfbf7ee), t.nube(x, y) * 0.8 + 0.2)* (0.985 + 0.03 * t.r(x / 3, y, 1, 7))),
        T::Pirca => piedras(84, 5, 0x6d5c4a, 0x9a7f63, 0xc0a486),
        T::Paja => Tela::nueva(85, |t, x, y| { let k = t.r(x, y / 6, 1, 2) * 0.6 + t.r(x, y, 4, 3) * 0.4; let v = c(0x9a7b3e).mezcla(c(0xdcc27a), k); if y % 16 > 13 { v * 0.7 } else { v } }),
        // teja muslera: canales curvos que montan hilera sobre hilera
        T::Teja => Tela::nueva(86, |t, x, y| { let (u, w, f) = (x % 8, y % 16, y / 16); let lomo = ((u as f32 + 0.5) * std::f32::consts::PI / 8.0).sin(); let tono = (hash2(86, x / 8, f) & 255) as f32 / 255.0; let v = c(0xa9512f).mezcla(c(0xd07a4c), tono * 0.6 + t.nube(x, y) * 0.4); v * (0.58 + 0.5 * lomo) * if w < 2 { 0.72 } else if w == 15 { 1.12 } else { 1.0 } }),
        T::Calamina => zinc(0xb9c2c5), T::TejuelaRoja => tejuela(88, 0x9c3d30, 0xc25c48), T::TejuelaAmarilla => tejuela(89, 0xd09a34, 0xeec25c), T::TejuelaVerde => tejuela(90, 0x3f7a5a, 0x68a37c),
        T::Ventana => { let r = rampa(0xe9dfcb); let mut t = Tela::vacia(91); for y in 0..N { for x in 0..N { let m = x.min(y).min(31 - x).min(31 - y); let cruz = (15..17).contains(&x) || (15..17).contains(&y); if m >= 4 && !cruz { continue; }
            t.punto(x, y, if m == 0 { c(if x == 0 || y == 0 { 0x8a6040 } else { 0x57371f }) } else if m < 4 { if m == 1 { r[if x < y && x < 31 - y || y <= x && y < 31 - x { 4 } else { 1 }] } else if m == 3 && (x == 28 || y == 28) { r[4] } else if m == 3 { r[1] } else { r[2] } } else if x == 15 || y == 15 { r[3] } else { r[1] }); } } t },
        T::Cerco => { let mut t = Tela::vacia(92); for y in 4..N { for x in 0..N { let k = x % 8; if (1..6).contains(&k) && (y > 5 || k == 3) || (10..13).contains(&y) || (23..26).contains(&y) { t.punto(x, y, c(if k == 1 || y == 12 || y == 25 { 0x8a6a4a } else { 0xb8926a })); } } } t }
        T::Asfalto => { let r = rampa(0x4b4d53); let mut t = Tela::nueva(93, |t, x, y| tono(&r, 0.47 + (t.r(x, y, 4, 3) - 0.5) * 0.3 + (t.r(x, y, 2, 2) - 0.5) * 0.22, x, y)); let mut z = Azar::nuevo(93); for _ in 0..34 { let (x, y) = (z.entero(0, N), z.entero(0, N)); t.punto(x, y, r[3]); t.punto((x + 1) % N, (y + 1) % N, r[1]); } t }, T::Vereda => Tela::nueva(94, |t, x, y| { let v = c(0xa9a59b).mezcla(c(0xc4c0b5), t.nube(x, y)); if x % 16 == 0 || y % 16 == 0 { v * 0.72 } else { v } }),
        T::Riel | T::RielCruzado => { let mut t = Tela::vacia(95); let mut p = |x: i32, y: i32, k: Vec3| if q == T::Riel { t.punto(x, y, k) } else { t.punto(y, x, k) }; for y in 0..N { for x in 1..31 { if y % 11 < 5 { p(x, y, c(if y % 11 == 0 { 0x7d5d42 } else { 0x5d4431 })); } } for x in [6, 7, 24, 25] { p(x, y, c(if x % 2 == 0 { 0xd3d8da } else { 0x8a9094 })); } } t }
        T::Parra => { let mut t = Tela::vacia(96); for y in 6..N { t.punto(15, y, c(0x6a4a34)); t.punto(16, y, c(0x7d5a40)); } let mut z = Azar::nuevo(96); for _ in 0..46 { let (x, y) = (z.entero(1, 29), z.entero(2, 18)); let k = c(0x3f7034).mezcla(c(0x86ab4c), z.f32()); for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1), (2, 1)] { t.punto(x + i, y + j, k); } } for (x, y) in [(7, 14), (21, 15), (14, 19)] { for j in 0..6i32 { for i in -2..=2i32 { if i.abs() * 2 + j < 7 { t.punto(x + i, y + j, c(if (i + j) % 2 == 0 { 0x5b2a5e } else { 0x7d4186 })); } } } } t }
        T::Trigo => { let mut t = hierba(97, 0xa8883a, 0xe9c960, 17, 17.0, 26.0, 0.5); let mut z = Azar::nuevo(97); for _ in 0..11 { let (x, y) = (z.entero(3, 29), z.entero(3, 11)); for j in 0..6 { t.punto(x + j % 2, y + j, c(0xf3da84)); } } t }
        T::Copihue => { let mut t = Tela::vacia(98); for y in 0..N { let x = 16 + ((y as f32 * 0.45).sin() * 5.0) as i32; t.punto(x, y, c(0x3b6a38)); if y % 5 == 0 { for j in 0..4 { for i in 0..5 - j { t.punto(x + 1 + i, y + j, c(0x4d8a48)); t.punto(x - 1 - i, y + j + 1, c(0x3f7540)); } } } } for (x, y) in [(8, 9), (22, 14), (11, 20)] { for j in 0..9i32 { let w = 1 + j / 3; for i in -w..=w { t.punto(x + i, y + j, c(if i == -w { 0xa81f3c } else { 0xe0405e })); } } t.punto(x, y + 9, c(0xfbe9c8)); } t }
        T::Chilco => { let mut t = hierba(99, 0x3a6a35, 0x72a050, 10, 14.0, 26.0, 1.6); for (x, y) in [(6, 8), (13, 4), (20, 7), (26, 12), (10, 15)] { for j in 0..4 { t.punto(x, y + j, c(0xd8304a)); t.punto(x + 1, y + j, c(0xb82340)); } t.punto(x - 1, y + 3, c(0xd8304a)); t.punto(x + 2, y + 3, c(0xd8304a)); for j in 4..6 { t.punto(x, y + j, c(0x6a3fb0)); t.punto(x + 1, y + j, c(0x57309a)); } } t }
        T::Pan => { // marraqueta: cuatro cachos, con la partidura al medio
            let r = rampa(0xdb9a4e); let mut t = Tela::vacia(103);
            bulto(&mut t, &[(9.2, 12.8, 7.0, 6.2), (21.8, 11.8, 7.4, 6.2), (9.8, 20.8, 7.4, 6.0), (22.2, 20.0, 7.2, 6.4)], &r);
            for x in 5..28 { let y = 17 - (x - 5) / 14; if t.a[(y * N + x) as usize] > 0.5 { t.punto(x, y, r[0]); } } for y in 9..25 { t.punto(16 - (y - 9) / 9, y, r[1]); }
            for (x, y) in [(7, 9), (8, 9), (20, 8), (21, 8), (22, 8), (8, 18), (21, 17), (22, 17)] { t.punto(x, y, c(0xfff0cc)); } t }
        T::Sopaipilla => { let r = rampa(0xf0a037); let mut t = Tela::vacia(104); bulto(&mut t, &[(15.5, 16.5, 13.0, 12.0)], &r);
            for y in 7..26 { for x in 6..26 { let d = ((x as f32 - 15.5) / 9.6).powi(2) + ((y as f32 - 16.5) / 8.8).powi(2); if d < 1.0 { t.punto(x, y, r[if t.r(x / 2, y / 2, 16, 3) > 0.72 { 2 } else { 3 }]); } } }
            for (x, y) in [(11, 13), (18, 11), (20, 18), (13, 20), (16, 16)] { t.punto(x, y, r[0]); t.punto(x + 1, y, r[0]); t.punto(x, y + 1, r[4]); t.punto(x + 1, y + 1, r[4]); } t }
        T::Empanada => { // media luna con su repulgue y el tostado del horno
            let r = rampa(0xe0a050); let mut t = Tela::vacia(105);
            for y in 0..N { for x in 0..N { let (dx, dy) = ((x as f32 - 15.5) / 14.5, (25.0 - y as f32) / 15.5); let d = (dx * dx + dy * dy).sqrt(); if dy < 0.0 || d >= 1.0 { continue; }
                let g = dy.atan2(dx) / std::f32::consts::PI * 11.0; let q = g.fract();
                t.punto(x, y, if d > 0.76 { r[if q < 0.22 { 0 } else if q < 0.55 { 2 } else { 4 }] } else if d > 0.70 { r[0] } else { let l = 2.6 - dx * 1.1 + dy * 1.7 - (d * d) * 1.0; r[l.round().clamp(1.0, 4.0) as usize] }); } }
            for (x, y) in [(13, 17), (14, 17), (18, 19), (19, 19), (17, 15)] { t.punto(x, y, c(0x9a5626)); } for x in 3..29 { t.punto(x, 25, r[0]); } t }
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
        T::Frutilla => { let r = rampa(0xd42e34); let mut t = Tela::vacia(226); for y in 7..30 { for x in 4..28 { let (dx, dy) = ((x as f32 - 15.5) / 10.2, (y as f32 - 8.0) / 21.0); if dx.abs() < (1.0 - dy.powf(1.9)).max(0.0).sqrt() * (0.82 + 0.18 * (dy * 3.0).min(1.0)) { t.punto(x, y, if (x + (y / 4) * 3) % 6 == 1 && y % 4 == 2 && y > 11 { c(0xffe08c) } else { r[(2.7 - dx * 1.7 - dy * 0.9).round().clamp(0.0, 4.0) as usize] }); } } } let h = rampa(0x4f9a3e); for x in 7..25 { let k = [2, 4, 5, 3, 2, 4][x as usize % 6]; for j in 0..k { t.punto(x, 6 + j, h[if j == 0 { 4 } else if j + 1 == k { 1 } else { 2 }]); } } for y in 2..6 { t.punto(16, y, h[1]); t.punto(15, y, h[3]); } t }
        T::Quinoa => plato(0x8a5a38, 0xead7a8, 0xc9a468, &[(0xfff4d6, 30), (0xb8504a, 9), (0xd8b878, 14)]),
        T::MataMaiz => { let mut t = hierba(230, 0x3f7a34, 0x8dbb52, 9, 26.0, 31.0, 2.4); for x in [9, 22] { for y in 12..22 { for k in 0..3 { t.punto(x + k, y, c(if (y + k) % 2 == 0 { 0xf6cf52 } else { 0xe0a62c })); } } } for x in [8, 16, 23] { for y in 0..5 { t.punto(x + y % 2, y, c(0xe0c07a)); } } t }
        T::MataPapa => mata(231, 0x35662f, 0x6fa04c, 17.0, 0xe6dcf2, 7, 1.7), T::MataTomate => mata(232, 0x35662f, 0x5f9a45, 25.0, 0xe2402e, 8, 2.5), T::MataZapallo => mata(233, 0x3b6b30, 0x74a34e, 13.0, 0xe8963a, 3, 4.4), T::MataPoroto => mata(234, 0x3b7034, 0x7fb552, 28.0, 0xd8e6a0, 9, 1.7),
        T::MataAji => mata(235, 0x2f6330, 0x5a9444, 20.0, 0xe03426, 9, 1.8), T::MataFrutilla => mata(236, 0x3a7a36, 0x6fae50, 12.0, 0xe03a3e, 6, 2.2),
        T::MataQuinoa => { let mut t = hierba(237, 0x5a7a3a, 0x9aae52, 8, 22.0, 28.0, 1.2); let mut z = Azar::nuevo(237); for x in [6, 12, 19, 25] { for _ in 0..40 { let y = z.entero(1, 15); let w = 1 + (y / 5); t.punto(x + z.entero(-w, w + 1), y, c([0xc8404a, 0xe08a3a, 0xe9c050][z.entero(0, 3) as usize])); } } t }
        T::MataTrigo => { let mut t = hierba(238, 0xa8883a, 0xe9c960, 17, 17.0, 26.0, 0.5); let mut z = Azar::nuevo(97); for _ in 0..11 { let (x, y) = (z.entero(3, 29), z.entero(3, 11)); for j in 0..6 { t.punto(x + j % 2, y + j, c(0xf3da84)); } } t }
        T::Humita => { let r = rampa(0xaec26a); let mut t = Tela::vacia(240); for y in 5..28 { for x in 3..29 { let (a, b) = ((x as f32 - 15.5).abs(), (y as f32 - 16.0).abs()); if a < 11.5 - (3.0 - b).max(0.0) * 0.8 && b < 10.5 - (a - 8.0).max(0.0) * 0.8 { t.punto(x, y, r[if (x + y / 9) % 5 == 0 { 1 } else if (x + y / 9) % 5 == 1 { 4 } else if y > 22 { 1 } else { 3 - (x > 20) as usize }]); } } } for x in 6..26 { for w in 0..3 { t.punto(x, 15 + w, c([0xfaf0cc, 0xe8d8a0, 0xb8a468][w as usize])); } } for (x, y) in [(13, 13), (12, 12), (11, 13), (12, 14), (18, 13), (19, 12), (20, 13), (19, 14), (15, 14), (16, 14)] { t.punto(x, y, c(0xf5e8bc)); } t }
        T::PastelChoclo => plato(0x7a4028, 0xf0c050, 0xc98428, &[(0x8a5520, 9), (0xffe08a, 12)]), T::PapasFritas => { let mut t = plato(0xeae6dc, 0xf0c04a, 0xd99a2c, &[]); let mut z = Azar::nuevo(241); for _ in 0..15 { let (x, y) = (z.entero(6, 22), z.entero(6, 16)); for k in 0..7 { t.punto(x + k * 2 / 3, y + k, c(0xf8d062)); t.punto(x + 1 + k * 2 / 3, y + k, c(0xdca036)); } } t }
        T::Milcao => { let r = rampa(0xc99a58); let mut t = Tela::vacia(242); bulto(&mut t, &[(15.5, 17.0, 13.0, 9.5)], &r);
            for y in 8..27 { for x in 3..29 { if t.a[(y * N + x) as usize] > 0.5 { let n = t.r(x / 2, y, 16, 4); if n > 0.8 { t.punto(x, y, r[4]); } else if n < 0.16 { t.punto(x, y, r[1]); } } } }
            let ch = rampa(0xa04a30); for (x, y) in [(9, 14), (19, 12), (15, 19), (22, 19)] { caja_t(&mut t, x, y, x + 3, y + 2, 0x8a3c28); t.punto(x, y, ch[4]); t.punto(x + 1, y, ch[3]); } t }
        T::Curanto => plato(0x4a4038, 0x6a8a4a, 0x3f5a30, &[(0x2c3440, 9), (0xf0a060, 7), (0xe6d0a0, 7), (0xb8504a, 6)]), T::PorotosRiendas => plato(0x8a4a2c, 0xb8603a, 0x8a3e24, &[(0xe9d8c0, 12), (0xf6dc8a, 12), (0xe8803a, 5)]), T::GuisoQuinoa => plato(0x8a4a2c, 0xe6cf96, 0xc8a050, &[(0xfff0cc, 16), (0xe06a34, 6), (0x5f9a45, 6)]), T::Pebre => plato(0x5a5048, 0xd84a34, 0xa83022, &[(0x5fa04a, 14), (0xf6f0e6, 9), (0xf08050, 8)]),
        T::Kuchen => { let mut t = Tela::vacia(243); for y in 12..25 { for x in 4..28 { if x - 4 >= (y - 12) / 3 && 27 - x >= (y - 12) / 3 { t.punto(x, y, c(if y < 17 { 0xf6ecd8 } else { 0xd09a54 })); } } } for x in [7, 12, 17, 22] { ovalo(&mut t, x as f32 + 1.5, 11.0, 2.8, 2.6, 0xe03a3e, 0xb01c2c); } t }
        T::Completo => { let mut t = Tela::vacia(244); ovalo(&mut t, 16.0, 19.0, 14.0, 6.5, 0xe0a052, 0xb87430); ovalo(&mut t, 16.0, 15.5, 14.5, 3.0, 0xc85a40, 0xa03c2a); for x in 4..28 { let y = 13 + ((x as f32 * 0.9).sin() * 1.5) as i32; t.punto(x, y, c(0xfff8e0)); t.punto(x, y + 1, c(0xfff8e0)); if x % 3 == 0 { t.punto(x, 16, c(0x8fb552)); t.punto(x + 1, 16, c(0xe8402c)); } } t }
        T::Merken => plato(0x9a6a44, 0xb83a24, 0x7a2418, &[(0xd8603a, 14), (0x5a2014, 10)]),
        T::Rojo => liso(214, 0xb8302c, 0.08),
        T::TelaAzul => tela(110, 0x2f5d93), T::TelaVerde => tela(111, 0x4c7f4b), T::TelaAmarilla => tela(112, 0xe0ad3c), T::TelaBlanca => tela(113, 0xf1ece2),
        T::Loza => liso(114, 0xf4f5f3, 0.06), T::Fierro => { let r = rampa(0x99a1a7); Tela::nueva(115, |t, x, y| { let k = hash2(115, (x + y * 13) % 32 / 11, y) % 7; r[2].mezcla(if k < 2 { r[3] } else if k == 6 { r[1] } else { r[2] }, 0.6) * if t.r(x, y, 16, 2) > 0.6 { 1.03 } else { 1.0 } }) }, T::Negro => liso(116, 0x2b2d31, 0.3),
        T::Cuero => { let r = rampa(0x80502f); Tela::nueva(117, |t, x, y| { let (d, id) = t.celdas(x, y, 6); let ar = t.celdas(x - 1, y - 1, 6).0; if d < 0.12 { r[1] } else if ar < 0.12 { r[3] } else if id > 0.8 { r[2].mezcla(r[3], 0.4) } else { r[2] } }) },
        T::Espejo => Tela::nueva(118, |t, x, y| c(0xa9c9d3).mezcla(c(0xe8f4f6), if matches!((x + y).rem_euclid(32), 5..=12 | 15..=17) { 1.0 } else { 0.25 } * 0.8 + 0.1 * t.nube(x, y))),
        T::Libros => Tela::nueva(119, |t, x, y| { let k = x / 3; let h = hash2(119 + (y / 16) as u64, k, 1); let col = [0xa13a30u32, 0x2f5d84, 0x3f7045, 0xc79a3a, 0x6a4a78, 0xe5dcc8, 0x3a3b40][(h % 7) as usize]; let v = c(col) * (0.9 + 0.2 * t.r(x, y, 2, 1)); if x % 3 == 0 { v * 0.55 } else if (h >> 8) % 3 == 0 && matches!(y % 16, 4 | 5 | 11) { c(0xe9cf8a) } else { v } }),
        T::Reloj => Tela::nueva(120, |_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let r = (dx * dx + dy * dy).sqrt(); if r > 9.5 { return c(0xc9a25a); } if r > 8.5 { return c(0x3a2c20); } let a = dy.atan2(dx); let marca = r > 6.6 && ((a * 12.0 / std::f32::consts::TAU).rem_euclid(1.0) - 0.5).abs() > 0.38; let hora = (dx.abs() < 1.0 && dy < 0.5 && r < 6.0) || (dy.abs() < 1.0 && dx > -0.5 && r < 4.6); if marca || hora { c(0x22201e) } else { c(0xf6f0e0) } }),
        T::PantallaApagada => Tela::nueva(121, |_, x, y| c(0x15191d).mezcla(c(0x3a444b), if (x - y + 40) % 32 < 5 { 0.6 } else { 0.0 })),
        T::PantallaTele => { let mut t = Tela::vacia(122); let (g, h) = (rampa(0x3f9a48), c(0xf4f6f2));
            for y in 0..N { for x in 0..N { t.punto(x, y, if y < 9 { let k = hash2(122, x / 2, y / 2) % 6; c([0x2c3550, 0x2c3550, 0x3a4668, 0xc8453a, 0xe6d9c0, 0x3a4668][k as usize]) } else if y < 11 { if x % 10 < 5 { c(0xe8b52c) } else { c(0xeef0ec) } } else { g[if ((x + y / 2) / 5) % 2 == 0 { 3 } else { 2 }] }); } }
            for x in 20..31 { t.punto(x, 11, h); } for y in 11..19 { t.punto(20, y, h); t.punto(30, y, h); for x in 21..30 { if (x + y) % 3 == 0 { t.punto(x, y, c(0xb9d8bd)); } } } for x in 0..N { t.punto(x, 19, h); } // el arco y la línea de fondo
            for (x, y, p, q) in [(6, 15, 0xc8302c, 0x2b4fa8), (15, 18, 0xeef0ec, 0x2a2e36)] { caja_t(&mut t, x + 1, y, x + 3, y + 1, 0x3a2418); caja_t(&mut t, x + 1, y + 1, x + 3, y + 2, 0xd9a27a); caja_t(&mut t, x, y + 2, x + 4, y + 6, p); caja_t(&mut t, x, y + 6, x + 4, y + 8, q); t.punto(x, y + 8, c(0xd9a27a)); t.punto(x + 3, y + 8, c(0xd9a27a)); t.punto(x - 1, y + 9, c(0x15181c)); t.punto(x + 3, y + 9, c(0x15181c)); for i in -1..4 { t.punto(x + i, y + 10, g[1]); } }
            caja_t(&mut t, 11, 25, 14, 28, 0xffffff); t.punto(12, 26, c(0x23262c)); t.punto(13, 27, c(0xc2c6c4)); t.punto(11, 28, g[1]); t.punto(12, 28, g[1]); t.punto(13, 28, g[1]);
            caja_t(&mut t, 1, 1, 15, 6, 0x14181d); caja_t(&mut t, 2, 2, 4, 5, 0xc8302c); caja_t(&mut t, 12, 2, 14, 5, 0xeef0ec); for (x, y) in [(6, 2), (6, 3), (6, 4), (9, 2), (10, 2), (10, 3), (9, 3), (9, 4), (10, 4)] { t.punto(x, y, c(0xffd64a)); } t },
        T::PantallaPc => { let mut t = liso(123, 0x173040, 0.1); for (i, w) in [12, 20, 9, 16, 22, 7, 14].into_iter().enumerate() { let y = 4 + i as i32 * 4; caja_t(&mut t, 3 + (i as i32 % 3) * 2, y, 3 + w, y + 2, [0x7fd6a0, 0xe08a4c, 0x8fc7ee][i % 3]); } t }
        T::Fuego | T::FuegoAzul => { let (a, b, d) = if q == T::Fuego { (0x7a1c08, 0xff7a1e, 0xffe38a) } else { (0x12285a, 0x3a8cf0, 0xd6f0ff) }; Tela::nueva(124, |t, x, y| { // lenguas: cada una sube distinto, de la brasa clara a la punta oscura
            let l = |n: i32, f: u64| { let u = (x * n) as f32 * std::f32::consts::TAU / 32.0 + t.r(0, y, 8, f) * 1.6; u.cos() * 0.5 + 0.5 };
            let k = y as f32 / 31.0 * 1.15 + l(2, 1) * 0.30 + l(5, 2) * 0.16 + (t.r(x, y / 2, 4, 5) - 0.5) * 0.3 - 0.34;
            if k < 0.16 { c(a) * 0.8 } else if k < 0.34 { c(a).mezcla(c(b), 0.45) } else if k < 0.58 { c(b) } else if k < 0.84 { c(b).mezcla(c(d), 0.5) } else { c(d) } }) }
        T::Llama => { // tres lenguas en escalones de dos píxeles: brasa roja por fuera, amarillo adentro
            let mut t = Tela::vacia(125); let col = [0xb8300f, 0xf0621a, 0xffa42c, 0xffdf6a, 0xfff4c0].map(c);
            let alto = |x: f32| [(6.0f32, 17.0f32, 6.5f32), (16.0, 30.0, 8.5), (25.0, 21.0, 6.5), (11.0, 11.0, 8.0), (21.0, 12.0, 8.0)].iter().map(|(cx, h, w)| h * (1.0 - ((x - cx).abs() / w).powf(1.4)).max(0.0)).fold(0.0f32, f32::max).max(3.0);
            for y in 0..N { for x in 0..N {
                let (gx, gy) = ((x / 2 * 2) as f32 + 1.0, (y / 2 * 2) as f32 + 1.0); let h = 32.0 - gy; let gira = (h * 0.42).sin() * (h * 0.075); let u = gx - gira; if !(1.0..31.0).contains(&u) { continue; }
                let falta = alto(u) - h; if falta < 0.0 { continue; } let borde = (alto(u - 2.0) - h).min(alto(u + 2.0) - h).min(falta);
                t.punto(x, y, col[if borde < 1.5 { 0 } else if borde < 5.0 { 1 } else if borde < 10.5 { 2 } else if borde < 18.0 { 3 } else { 4 }]);
            } } t }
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
        T::CarneCruda => { let (r, g) = (rampa(0xc8443f), rampa(0xf0cdbb)); let mut t = Tela::vacia(150); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 16.0); let v = dx * 0.86 + dy * 0.5; let w = -dx * 0.5 + dy * 0.86; let l = ((v / 13.0).powi(2) + (w / (8.6 + v * 0.16)).powi(2)).sqrt(); if l < 1.0 { let h = ((v + 6.0).powi(2) + (w + 0.5).powi(2)).sqrt(); t.punto(x, y, if h < 1.6 { c(0x8d2a2c) } else if h < 3.2 { g[4] } else if l > 0.84 { g[if w < 0.0 { 4 } else { 2 }] } else if ((v * 0.55 + (w * 0.5).sin() * 1.6) % 4.0).abs() < 0.7 && v > 0.0 { g[2] } else { r[(2.6 - w * 0.17).round().clamp(1.0, 4.0) as usize] }); } } } t }
        T::CarneAsada => { // el mismo corte, dorado y con las marcas de la parrilla
            let mut t = pintar(T::CarneCruda); let (r, g) = (rampa(0x8f4f2c), rampa(0xd9a468));
            for i in 0..t.p.len() { if t.a[i] > 0.5 { let q = t.p[i]; let l = q.x * 0.35 + q.y * 0.55 + q.z * 0.1; t.p[i] = if q.y > 0.5 { g[if l > 0.75 { 3 } else { 1 }] } else { r[(l * 7.5 - 0.3).round().clamp(1.0, 4.0) as usize] }; } }
            for k in 0..4 { for j in 0..14 { let (x, y) = (5 + k * 6 + j / 2, 8 + j); let i = (y * N + x) as usize; if (0..N).contains(&x) && t.a[i] > 0.5 { t.punto(x, y, c(0x3a1a10)); } } } t }
        T::PolloCrudo | T::PolloAsado => { let r = rampa(if q == T::PolloCrudo { 0xecb39c } else { 0xbf6c28 }); let mut t = Tela::vacia(152); let h = rampa(0xe6dcc6);
            for k in 0..9 { for w in -1..=1 { t.punto(19 + k, 19 + k + w, h[(2 - w) as usize]); } } bulto(&mut t, &[(28.0, 26.0, 2.4, 2.2), (26.0, 28.0, 2.4, 2.2)], &h);
            bulto(&mut t, &[(12.5, 12.5, 10.5, 9.5), (18.0, 18.0, 5.6, 5.0)], &r); for (x, y) in [(8, 7), (9, 6), (10, 6), (7, 8)] { t.punto(x, y, c(if q == T::PolloCrudo { 0xfff2e6 } else { 0xffd590 })); } t }
        T::Huevo => { let mut t = Tela::vacia(153); ovalo(&mut t, 16.0, 17.0, 8.0, 10.5, 0xfaf0e0, 0xdcb98f); t }
        T::HuevoFrito => { let mut t = Tela::vacia(154); ovalo(&mut t, 15.0, 17.0, 12.0, 9.0, 0xffffff, 0xeae4d4); ovalo(&mut t, 21.0, 13.0, 7.0, 6.0, 0xffffff, 0xeae4d4); ovalo(&mut t, 16.0, 16.0, 5.0, 4.6, 0xffc53a, 0xe8921c); t }
        T::PanTostado => { // rebanada de molde, con la corteza y las líneas del tostador
            let (r, m) = (rampa(0xa8602a), rampa(0xe3ab5c)); let mut t = Tela::vacia(155);
            for y in 4..28 { for x in 4..28 { let dentro = |m: i32| { let (a, b) = (x - m, 31 - x - m); let ancho = if y < 14 { a >= 4 && b >= 4 } else { a >= 6 && b >= 6 }; ancho && y >= 5 + m && y < 27 - m && !(y < 7 + m && (a < 6 || b < 6)) }; if dentro(2) { t.punto(x, y, m[if t.r(x / 2, y / 2, 16, 2) > 0.7 { 3 } else { 2 }]); } else if dentro(0) { t.punto(x, y, r[if x < 8 || y < 7 { 3 } else { 1 }]); } } }
            for y in [11, 15, 19, 23] { for x in 9..23 { t.punto(x, y, r[2]); } } t }
        T::Cazuela => { let mut t = Tela::vacia(156); ovalo(&mut t, 16.0, 21.0, 13.0, 8.0, 0x8a4a2c, 0x54281a); ovalo(&mut t, 16.0, 16.0, 13.0, 5.0, 0xe8a83e, 0xc9822a); ovalo(&mut t, 11.0, 15.0, 3.6, 2.4, 0xf6e08a, 0xe8c050); ovalo(&mut t, 19.0, 17.0, 3.0, 2.0, 0xef7a2c, 0xd85a1c); ovalo(&mut t, 21.0, 14.0, 2.6, 1.6, 0x6aa04c, 0x3f7034); t }
        T::Mate => { let mut t = Tela::vacia(157); ovalo(&mut t, 14.0, 20.0, 8.5, 9.0, 0x8a5a34, 0x4a2c1a); ovalo(&mut t, 14.0, 13.0, 6.0, 2.6, 0x7fa04c, 0x4f7034); for k in 0..13 { t.punto(16 + k / 2, 13 - k, c(0xd5dadd)); t.punto(17 + k / 2, 13 - k, c(0x9aa1a6)); } t }
        T::Leche => { // botella de vidrio, de las que dejaban en la puerta
            let mut t = Tela::vacia(157); let v = rampa(0xa9c8d2); let l = rampa(0xe9e4d8);
            for y in 3..30 { let w = if y < 6 { 4 } else if y < 11 { 3 } else if y < 14 { 3 + (y - 10) } else { 7 }; for x in 16 - w..16 + w { let b = x == 16 - w || x == 15 + w || y == 29; t.punto(x, y, if y < 6 { c(if y == 3 { 0xe0584a } else { 0xb83a34 }) } else if b { v[1] } else if y < 9 { v[3] } else { l[if x < 13 + (w < 6) as i32 { 4 } else if x > 19 { 2 } else { 3 }] }); } }
            for y in 15..25 { t.punto(11, y, c(0xffffff)); } caja_t(&mut t, 13, 18, 20, 23, 0x3f78a8); caja_t(&mut t, 15, 20, 18, 21, 0xf4f1e6); t }
        // bloques de la 0.8
        T::Granito => { // moteado de feldespato, cuarzo y mica, en granos con forma
            let r = rampa(0xa59c98); let mut t = Tela::nueva(301, |t, x, y| tono(&r, 0.5 + (t.r(x, y, 8, 1) - 0.5) * 0.35, x, y));
            let mut z = Azar::nuevo(301); for k in 0..58 { let (x, y) = (z.entero(0, N), z.entero(0, N)); let q = [c(0x4d4a4c), c(0xc9a79a), c(0xe9e4de), c(0x7e7674)][k % 4]; for (i, j) in [(0, 0), (1, 0), (0, 1)].into_iter().take(if k % 3 == 0 { 3 } else { 2 }) { t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), q); } } t }
        T::GredaRoja => { let r = rampa(0xb0583a); let q = rampa(0xe0a878); Tela::nueva(302, |t, x, y| { let e = [0, 0, 1, 1, 1, 2, 3, 3, 0, 0, 1, 2, 2, 1, 3, 1][(((y + (t.r(x, y / 8 * 8, 8, 1) * 3.0) as i32) / 2).rem_euclid(16)) as usize]; if e == 3 { q[2] } else { r[1 + e as usize] } }) }
        T::Turba => { // fibras acostadas y cojines de musgo rojizo, chicos y con luz arriba
            let r = rampa(0x5f4230); let m = rampa(0x8f4c2c); let mut t = Tela::nueva(303, |t, x, y| tono(&r, 0.42 + (t.r(x, y, 8, 1) - 0.5) * 0.4, x, y));
            let mut z = Azar::nuevo(303); for _ in 0..17 { let (x, y, w) = (z.entero(0, N), z.entero(0, N), z.entero(3, 6)); for i in 0..w { for (j, k) in [(0, 3), (1, 2), (2, 1)] { if j == 0 && (i == 0 || i == w - 1) { continue; } t.punto((x + i).rem_euclid(N), (y + j).rem_euclid(N), m[k]); } } } t }
        T::Fumarola => { let r = rampa(0xcbb89a); let a = rampa(0xe0b04a); let mut t = Tela::nueva(304, |t, x, y| tono(&r, 0.3 + t.r(x, y, 8, 1) * 0.5, x, y)); for y in 0..N { for x in 0..N { let d = ((x as f32 - 15.5).powi(2) + (y as f32 - 15.5).powi(2)).sqrt() + t.r(x, y, 4, 3) * 3.0; if d < 6.5 { t.punto(x, y, c(0x241c18)); } else if d < 8.5 { t.punto(x, y, c(0x6fc4c0)); } else if d < 12.0 { t.punto(x, y, a[if d < 10.0 { 3 } else { 1 }]); } } } t }
        T::PiedraConfin => piedras(305, 4, 0x564c70, 0x7c7196, 0x8f85a8),
        T::CristalLuna => { let r = rampa(0x9fd8f0); let mut t = Tela::nueva(306, |_, x, y| { let k = (x + y).rem_euclid(16); let j = (x - y).rem_euclid(16); r[if k < 2 { 4 } else if j < 2 { 1 } else if (k < 9) == (j < 9) { 3 } else { 2 }] }); for i in 0..N { for (x, y) in [(i, 0), (i, 31), (0, i), (31, i)] { t.punto(x, y, c(0xf4fdff)); } } t }
        T::UmbralConfin => { let r = rampa(0x4a3a72); let mut t = Tela::nueva(307, |t, x, y| tono(&r, 0.3 + t.r(x, y, 8, 1) * 0.4, x, y)); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = (dx * dx + dy * dy).sqrt(); let g = dy.atan2(dx) + d * 0.32; if d < 12.5 { t.punto(x, y, if d > 11.0 { c(0xcdbdf4) } else if (g * 1.5).sin() > 0.35 { c(0x8a6fe0) } else { c(0x1a1230) }); } } } for (x, y) in [(15, 15), (16, 15), (15, 16), (16, 16)] { t.punto(x, y, c(0xffffff)); } t }
        T::Oxido => { let f = rampa(0x8d9296); let o = rampa(0xb05a2c); Tela::nueva(308, |t, x, y| { let k = t.r(x, y, 8, 1) * 0.6 + t.r(x, y / 2, 4, 2) * 0.4; let onda = [1, 2, 3, 3, 2, 1, 0, 0][(x % 8) as usize]; if k > 0.5 { o[onda.max(1)] } else { f[onda] } }) }
        T::Hueso => { // cara pareja con canales finos y poros; la luz viene de arriba, sin marcar el borde
            let r = rampa(0xddd0b0); let mut t = Tela::nueva(309, |t, x, y| tono(&r, 0.60 + (t.r(x, y, 8, 2) - 0.5) * 0.16, x, y)); let mut z = Azar::nuevo(309);
            for _ in 0..9 { let (x, y, l) = (z.entero(0, N), z.entero(0, N), z.entero(5, 11)); for i in 0..l { t.punto((x + i).rem_euclid(N), y, r[1]); t.punto((x + i).rem_euclid(N), (y + 1).rem_euclid(N), r[4]); } }
            for _ in 0..12 { let (x, y) = (z.entero(0, N), z.entero(0, N)); t.punto(x, y, c(0x9a8a68)); t.punto(x, (y + 1).rem_euclid(N), r[4]); } t }
        T::PiedraMusgosa => { let mut t = pintar(T::Bolones); let m = rampa(0x5f7f38); for y in 0..N { for x in 0..N { let k = t.r(x, y, 8, 40) * 0.65 + t.r(x, y, 4, 41) * 0.35; if k > 0.55 { t.punto(x, y, tono(&m, (k - 0.5) * 2.2, x, y)); } } } t }
        T::MaderaVieja => { let mut t = pintar(T::TablasUlmo); for q in &mut t.p { let l = (q.x + q.y + q.z) / 3.0; *q = q.mezcla(v3(l, l * 1.02, l * 0.98), 0.6) * 0.92; } let mut z = Azar::nuevo(311); for _ in 0..5 { let (x, y, l) = (z.entero(2, 26), z.entero(0, 4) * 8 + 4, z.entero(3, 7)); for i in 0..l { t.punto(x + i, y, c(0x1c1612)); if i > 0 && i < l - 1 { t.punto(x + i, y + 1, c(0x2a221c)); } } } t }
        T::HuevoPiuchen => { // escamas traslapadas de 8x8, con el filo claro y algunas encendidas
            let r = rampa(0x4a3470); let e = rampa(0x8a56c8); Tela::nueva(312, |_, x, y| { let f = y.div_euclid(8); let xx = (x + (f & 1) * 4).rem_euclid(32); let (u, v) = (xx % 8, y.rem_euclid(8)); let viva = hash2(312, xx / 8, f) % 5 == 0; let q = if viva { &e } else { &r };
                let d = ((u as f32 - 3.5).abs() * 1.15).powi(2) + (v as f32).powi(2) * 0.42; if d > 21.0 { r[0] } else if d > 14.0 { q[3] } else { q[if v < 2 { 1 } else { 2 }] } }) }
        T::SombreroCuero | T::SombreroCobre | T::SombreroHierro | T::SombreroLitio => { // chupalla: copa, cinta y ala ancha
            let r = metal(q); let mut t = Tela::vacia(320); let cinta = c(match q { T::SombreroCuero => 0x2c1a10, T::SombreroCobre => 0x2f6b5a, T::SombreroHierro => 0x8a2f28, _ => 0xf0c04a });
            for y in 6..25 { for x in 0..N { let d = (x as f32 - 15.5) / 1.0; let a = d.abs(); let yy = y as f32;
                let copa = yy < 18.0 && a < 7.6 - (8.0 - yy).max(0.0) * 1.2; let ala = ((a / 14.6).powi(2) + ((yy - 19.0) / 4.4).powi(2)) < 1.0;
                if ala && !(copa && yy < 18.0) { t.punto(x, y, r[if yy < 17.5 { 1 } else if yy < 20.0 { 3 } else { 2 }]); }
                if copa { t.punto(x, y, if yy > 13.5 { cinta } else { r[(2.8 - d * 0.22 + if yy < 8.0 { 0.8 } else { 0.0 }).round().clamp(0.0, 4.0) as usize] }); } } } t }
        T::PantalonCuero | T::PantalonCobre | T::PantalonHierro | T::PantalonLitio => { let r = metal(q); let mut t = Tela::vacia(321);
            for y in 4..29 { for x in 0..N { let d = x as f32 - 15.5; let a = d.abs(); let yy = y as f32; if a > 8.0 + yy * 0.10 || (yy > 13.0 && a < 1.2 + (yy - 13.0) * 0.09) { continue; }
                t.punto(x, y, if y < 7 { r[0] } else if y == 7 { r[4] } else { let p = if yy > 13.0 { a - 5.5 } else { d * 0.7 }; let rod = (yy - 18.5).abs() < 2.0 && q != T::PantalonCuero; r[(2.4 - p * if d < 0.0 { -0.34 } else { 0.34 } + rod as i32 as f32 * 0.8 - (yy > 26.0) as i32 as f32).round().clamp(0.0, 4.0) as usize] }); } }
            caja_t(&mut t, 14, 4, 18, 7, 0xe8c25a); t }
        T::ZapatillasCuero | T::ZapatillasCobre | T::ZapatillasHierro | T::ZapatillasLitio => { // un par, de perfil
            let r = metal(q); let mut t = Tela::vacia(322);
            for (ox, oy) in [(5, 4), (0, 13)] { for y in 0..14 { for x in 0..25 { let cana = (4..12).contains(&x) && y < 7; let pie = y >= 6 && y < 11 && x >= 3 && (x as f32) < 14.0 + (y as f32 - 5.0) * 2.0; let suela = (11..14).contains(&y) && (3..24).contains(&x);
                if suela { t.punto(x + ox, y + oy, if y == 11 { c(0xf4f1e8) } else { c(0xb9b4a6) }); } else if cana || pie { let k = if y == 0 || x == 4 { 4 } else if x > 18 { 3 } else if y > 8 { 1 } else { 2 }; t.punto(x + ox, y + oy, r[k]); if (11..17).contains(&x) && (x + y) % 3 == 0 && y < 9 { t.punto(x + ox, y + oy, c(0xf4f1e8)); } } } } } t }
        T::EscamaMar | T::EscamaPiuchen => { let r = rampa(if q == T::EscamaMar { 0x2f9aa6 } else { 0x8a4fc4 }); let mut t = Tela::vacia(323); for y in 3..30 { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 12.0); let w = if dy < 0.0 { (1.0 - (dy / 9.0).powi(2)).max(0.0).sqrt() * 11.0 } else { 11.0 * (1.0 - (dy / 17.0).powf(1.5)) }; if dx.abs() > w { continue; } let filo = dx.abs() > w - 2.0; t.punto(x, y, if filo { r[0] } else if dx.abs() < 1.0 { r[1] } else { r[(3.0 - dx * 0.16 - dy * 0.05).round().clamp(1.0, 4.0) as usize] }); } } for (x, y) in [(10, 7), (11, 6), (12, 6), (10, 8)] { t.punto(x, y, c(0xffffff)); } t }
        T::HuevoSer => { let r = rampa(0xe8e4dc); let mut t = Tela::vacia(324); for y in 3..30 { for x in 0..N { let (dx, dy) = ((x as f32 - 15.5) / 10.5, (y as f32 - 17.5) / if y < 17 { 14.0 } else { 11.5 }); let d = dx * dx + dy * dy; if d < 1.0 { t.punto(x, y, r[(3.6 - (dx + 0.45).powi(2) * 1.4 - (dy + 0.4).powi(2) * 1.4).round().clamp(0.0, 4.0) as usize]); } } } t }
        // ---- la redstone chilena
        T::Chapa => chapa(400),
        T::Franjas => { let (a, b) = (rampa(0xe8b52c), rampa(0x2a2a2e)); Tela::nueva(401, |_, x, y| { let k = (x + y).rem_euclid(16); let r = if k < 8 { &a } else { &b }; let q = k % 8; r[if q == 0 { 3 } else if q == 7 { 1 } else { 2 }] }) }
        T::Celda => { let r = rampa(0x24407e); Tela::nueva(402, |_, x, y| { let (u, v) = (x % 16, y % 16); if u == 0 || v == 0 { c(0xb8c2ca) } else if u == 15 || v == 15 { r[0] } else if v == 5 || v == 10 { c(0x8fa0b4) } else { r[if u + v < 12 { 3 } else if u + v < 21 { 2 } else { 1 }] } }) }
        T::Lente => { let mut t = chapa(403); let m = rampa(0x3a3f46); let v = rampa(0x1f5a78); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = (dx * dx + dy * dy).sqrt(); if d < 10.5 { t.punto(x, y, if d > 8.0 { m[if dx + dy < -4.0 { 4 } else if dx + dy > 5.0 { 1 } else { 2 }] } else if d > 7.0 { m[0] } else { v[if dx + dy > 4.0 { 3 } else if d < 3.4 { 0 } else { 1 }] }); } } } caja_t(&mut t, 11, 10, 14, 13, 0xe9f6fb); t.punto(14, 10, c(0x9fd0e4)); t.punto(11, 13, c(0x9fd0e4)); t }
        T::PlacaVerde => placa_verde(404),
        T::Chip => { let mut t = placa_verde(405); let m = rampa(0x2b2d33); for k in 0..5 { let q = 6 + k * 4; caja_t(&mut t, 4, q, 7, q + 2, 0xd7dde0); caja_t(&mut t, 25, q, 28, q + 2, 0x9aa3a8); caja_t(&mut t, q, 4, q + 2, 7, 0xd7dde0); caja_t(&mut t, q, 25, q + 2, 28, 0x9aa3a8); }
            for y in 7..25 { for x in 7..25 { t.punto(x, y, m[if x == 7 || y == 7 { 4 } else if x == 24 || y == 24 { 0 } else { 2 }]); } } caja_t(&mut t, 10, 10, 12, 12, 0xf0c24a); for (y, a, b) in [(15, 11, 21), (18, 11, 18)] { for x in a..b { if x % 4 != 3 { t.punto(x, y, c(0xaab2b8)); } } } t }
        T::Broca => { let mut t = chapa(406); let r = rampa(0xa9b2b8); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = (dx * dx + dy * dy).sqrt(); if d < 13.0 { let k = (d * 0.26 + dy.atan2(dx) / std::f32::consts::TAU * 2.0).rem_euclid(1.0); t.punto(x, y, if d > 11.8 { c(0x25282c) } else if d < 2.0 { r[4] } else if k < 0.2 { c(0x2f343a) } else if k < 0.42 { r[1] } else if k < 0.8 { r[2] } else { r[4] }); } } } t }
        T::BocaColoca | T::BocaTira => { let mut t = chapa(407); let cuad = q == T::BocaColoca; let m = rampa(if cuad { 0x5f9c6a } else { 0xd97a2e }); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = if cuad { dx.abs().max(dy.abs()) } else { (dx * dx + dy * dy).sqrt() }; if d < 10.6 { t.punto(x, y, if d > 7.6 { m[if d > 9.6 { 1 } else if dx + dy < -2.0 { 4 } else if dx + dy > 6.0 { 2 } else { 3 }] } else if d > 6.6 { c(0x0d0f12) } else if dy > 3.5 { c(0x2a2e34) } else { c(0x171a1e) }); } } } t }
        T::BocaDes => { let mut t = chapa(408); let r = rampa(0xc2c9cd); for y in 5..27 { for x in 3..29 { let k: i32 = (x - 3) % 6; let alto = 7 - (k - 3).abs(); let arriba = y - 5 < alto; let abajo = 26 - y < 7 - ((k + 3) % 6 - 3).abs(); t.punto(x, y, if arriba { r[if k < 3 { 4 } else { 2 }] } else if abajo { r[if (k + 3) % 6 < 3 { 3 } else { 1 }] } else if (13..19).contains(&y) && (x * 5 + y * 3) % 11 < 2 { c(0xb8562c) } else { c(0x1a1416) }); } } t }
        T::BocaEncoge => { let mut t = chapa(409); let r = rampa(0x35b8d8); for y in 3..29 { for x in 3..29 { let d = (x as f32 - 15.5).abs().max((y as f32 - 15.5).abs()) as i32; t.punto(x, y, match d { 12 => c(0x1b2733), 11 | 10 => r[1], 9 => c(0x16202b), 8 | 7 => r[2], 6 => c(0x16202b), 5 | 4 => r[3], 3 => c(0x16202b), _ => r[4] }); } } for (x, y) in [(4, 4), (27, 4), (4, 27), (27, 27)] { for k in 0..5 { let s = |v: i32| if v < 16 { v + k } else { v - k }; t.punto(s(x), s(y), c(0xe8fbff)); } } t }
        T::BocaFabrica => { let mut t = chapa(410); let m = rampa(0xa9713f); for j in 0..3 { for i in 0..3 { let (x0, y0) = (4 + i * 8, 4 + j * 8); for y in 0..8 { for x in 0..8 { t.punto(x0 + x, y0 + y, if x == 0 || y == 0 { m[4] } else if x == 7 || y == 7 { m[1] } else if x == 1 || y == 1 { c(0x3b2413) } else { m[2] }); } } } } t }
        T::Diana => { let p = pintar(T::Paja); let (r, b) = (rampa(0xc8322c), rampa(0xeee6d4)); Tela::nueva(411, |_, x, y| { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = (dx * dx + dy * dy).sqrt(); if d > 14.4 { return p.p[(y * N + x) as usize]; } let l = if dx + dy < -8.0 { 3 } else if dx + dy > 9.0 { 1 } else { 2 }; if d < 3.0 { c(0xf2c23a) } else if ((d - 3.0) / 3.8) as i32 % 2 == 0 { r[l] } else { b[l + 1] } }) }
        T::LedApagado => Tela::nueva(412, |_, x, y| match (x % 4, y % 4) { (3, _) | (_, 3) => c(0x121418), (0, 0) => c(0x565c66), (2, 2) => c(0x272b31), _ => c(0x3a3f47) }),
        T::Rejilla => { let m = rampa(0x35302c); Tela::nueva(413, |_, x, y| { let q = (x + (y / 4) % 2 * 4) % 8; let v = y % 4; if q < 3 && v < 3 && !(q != 1 && v != 1) { c(0x0e0c0b) } else if v == 3 && q < 3 { m[4] } else { m[2] } }) }
        T::Cinta => { let r = rampa(0x3c3d42); Tela::nueva(414, |_, x, y| { let k = (y + (x - 16).abs().min((x - 15).abs())).rem_euclid(16); if x == 0 || x == 31 { r[0] } else if k < 3 { c(0xe0b23a) * if k == 2 { 0.72 } else { 1.0 } } else { r[if y % 8 == 7 { 1 } else if y % 8 == 0 { 3 } else { 2 }] } }) }
        T::Encogedor | T::Agrandador => { let ach = q == T::Encogedor; let r = rampa(if ach { 0x2fa9cf } else { 0xe2762b }); let m = rampa(0x8d969c); let o = c(0x20252c); let mut t = Tela::vacia(415);
            // cuerpo inclinado: mango abajo a la izquierda, punta arriba a la derecha
            let f = |t: &mut Tela, a: (f32, f32), b: (f32, f32), g: f32, r: &[Vec3; 5]| { for y in 0..N { for x in 0..N { let (px, py) = (x as f32 + 0.5, y as f32 + 0.5); let (vx, vy) = (b.0 - a.0, b.1 - a.1); let k = (((px - a.0) * vx + (py - a.1) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0); let (dx, dy) = (px - a.0 - vx * k, py - a.1 - vy * k); let d = (dx * dx + dy * dy).sqrt(); if d < g { t.punto(x, y, if d > g - 1.0 { r[0] } else { r[if dx + dy < -g * 0.35 { 4 } else if dx + dy > g * 0.4 { 1 } else { 2 }] }); } } } };
            f(&mut t, (12.0, 19.0), (9.0, 27.0), 3.2, &m); f(&mut t, (9.0, 18.0), (20.0, 11.0), 5.2, &r); f(&mut t, (20.0, 11.0), (23.5, 8.8), 3.4, &m); ovalo(&mut t, 14.5, 14.5, 2.6, 2.6, 0xf4fbff, if ach { 0x7fe0f2 } else { 0xffd27a });
            // las flechas dicen cuál es cuál: hacia adentro achica, hacia afuera agranda
            for k in 0..3 { let p = if ach { [(24 + k, 6 - k + 1), (30 - k, 0 + k)] } else { [(25 + k, 6 - k), (28 + k, 3 - k)] }; for (x, y) in p { t.punto(x, y, r[4]); } } for (x, y) in if ach { [(25, 3), (28, 6), (27, 1), (30, 4)] } else { [(28, 0), (31, 3), (30, 0), (31, 1)] } { t.punto(x, y, r[3]); } let _ = o; t }
        T::Plano => { let r = rampa(0x2f62b5); let mut t = Tela::vacia(416); for y in 5..28 { for x in 3..29 { t.punto(x, y, r[if y == 5 || x == 3 { 3 } else if y == 27 || x == 28 { 1 } else { 2 }]); } }
            for y in 3..7 { for x in 2..30 { t.punto(x, y, c([0xf4f0e2, 0xe6dfca, 0xcfc5aa, 0x8f866e][(y - 3) as usize])); } } for y in 26..30 { for x in 2..30 { t.punto(x, y, c([0xf4f0e2, 0xe6dfca, 0xcfc5aa, 0x8f866e][(y - 26) as usize])); } }
            let b = c(0xdce9fb); for x in 8..24 { t.punto(x, 10, b); t.punto(x, 22, b); } for y in 10..23 { t.punto(8, y, b); t.punto(23, y, b); } for y in 10..17 { t.punto(16, y, b); } for x in 16..24 { t.punto(x, 16, b); } for k in 0..4 { t.punto(11 + k, 22 - k, c(0x8fb4ea)); } t }
        T::Silicio => { let r = rampa(0x6f7fa0); let mut t = Tela::vacia(417); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 15.5); let d = (dx * dx + dy * dy).sqrt(); if d > 13.0 || dy > 11.0 { continue; } let g = (x - 3) % 5 == 0 || (y - 3) % 5 == 0; let k = (dx + dy) as i32; t.punto(x, y, if d > 12.0 { r[if k < 0 { 4 } else { 0 }] } else if (-4..1).contains(&k) { r[4] } else if g { r[1] } else { r[if k < 8 { 3 } else { 2 }] }); } } t }
        T::CircuitoItem => { let base = placa_verde(404); let mut t = Tela::vacia(418); let r = rampa(0x2f8a4e); for y in 6..27 { for x in 3..29 { t.punto(x, y, if y == 6 || x == 3 { r[4] } else if y >= 25 || x == 28 { r[0] } else { base.p[(y * N + x) as usize] }); } } caja_t(&mut t, 10, 11, 20, 20, 0x25272c); caja_t(&mut t, 10, 11, 20, 12, 0x5a5f68); caja_t(&mut t, 12, 13, 14, 15, 0xf0c24a); for k in 0..4 { let y = 12 + k * 2; t.punto(9, y, c(0xe3e8ea)); t.punto(20, y, c(0xa8b0b5)); } for x in (6..26).step_by(3) { caja_t(&mut t, x, 23, x + 2, 25, 0xf0c24a); } t }
        T::MaquetaItem => { let v = rampa(0x8fc3d6); let mut t = Tela::vacia(419); // un cubo de vidrio con su base y un circuito chico adentro
            for y in 3..29 { for x in 4..28 { let borde = x < 6 || x > 25 || y < 5; if y > 23 { t.punto(x, y, c(if y == 24 { 0xc9945a } else if y == 28 { 0x5e3a1c } else { 0x94602f })); } else if borde { t.punto(x, y, v[if x < 6 || y < 5 { 4 } else { 2 }]); } else { t.punto(x, y, c(if x + y < 22 && x + y > 17 { 0x4d7383 } else { 0x33525f })); } } }
            caja_t(&mut t, 8, 20, 24, 24, 0x2f8a4e); caja_t(&mut t, 8, 20, 24, 21, 0x57b274); caja_t(&mut t, 10, 15, 14, 20, 0xe04a38); caja_t(&mut t, 10, 15, 11, 20, 0xff9a80); caja_t(&mut t, 17, 17, 22, 20, 0x25272c); caja_t(&mut t, 14, 18, 17, 19, 0xf0a868); t }
        T::PelotaFut => { let r = rampa(0xf0f0ec); let mut t = Tela::vacia(326); for y in 2..30 { for x in 2..30 { let (dx, dy) = ((x as f32 - 15.5) / 13.6, (y as f32 - 15.5) / 13.6); let d = dx * dx + dy * dy; if d > 1.0 { continue; }
            let a = dy.atan2(dx); let l = d.sqrt(); let centro = l < 0.34 - 0.05 * (a * 5.0 - 1.57).cos(); let k = ((a + 1.57) / 1.2566).rem_euclid(1.0); let orilla = l > 0.80 && (k < 0.2 || k > 0.8); let costura = (0.34..0.80).contains(&l) && (k < 0.045 || k > 0.955);
            t.punto(x, y, if centro || orilla { c(0x1d2028) } else if costura { c(0x9a9a96) } else { r[(3.5 - dx - dy).round().clamp(1.0, 4.0) as usize] }); } } t }
        T::HuevoSerManchas => { let r = rampa(0xe8e4dc); let mut t = Tela::vacia(325); for (x, y, w, h) in [(10, 9, 4, 3), (18, 7, 3, 3), (14, 14, 5, 4), (21, 15, 3, 4), (8, 18, 4, 4), (16, 22, 5, 3), (12, 26, 3, 2)] { for j in 0..h { for i in 0..w { if (i == 0 || i == w - 1) && (j == 0 || j == h - 1) && w > 3 { continue; } t.punto(x + i, y + j, r[if i + j < 2 { 3 } else { 2 }]); } } } t }
        T::UiPanel | T::UiBoton | T::UiBotonEncima | T::UiPrincipal | T::UiPrincipalEncima | T::UiPeligro | T::UiHundido | T::UiCasilla | T::UiElegida | T::UiBarra | T::UiLleno | T::UiPerilla => { let v = crate::piel::dibujar(q as usize - T::UiPanel as usize); let mut t = Tela::vacia(0); for (i, p) in v.into_iter().enumerate() { t.p[i] = p.vec3(); t.a[i] = p.canales()[3] as f32 / 255.0; } t }
        T::Jugo => { let (a, b) = if q == T::Jugo { (0xe8492f, 0xb5202a) } else { (0xffffff, 0xe6ebec) }; let mut t = Tela::vacia(158); caja_t(&mut t, 9, 6, 23, 28, 0xcfe4e8); for y in 11..27 { for x in 10..22 { let k = t.r(x, y, 4, 1); t.punto(x, y, c(a).mezcla(c(b), k)); } } if q == T::Jugo { for k in 0..12 { t.punto(17 + k / 3, 12 - k, c(0xffd24a)); t.punto(18 + k / 3, 12 - k, c(0xffd24a)); } } t }
        T::Lana => { let mut t = Tela::vacia(159); for (x, y) in [(11.0, 18.0), (20.0, 19.0), (15.0, 12.0), (22.0, 13.0), (9.0, 12.0)] { ovalo(&mut t, x, y, 7.0, 6.0, 0xfbf6ea, 0xd2c8b4); } t }
        T::Cuerito => { let r = rampa(0x9a5c34); let mut t = Tela::vacia(160); for y in 0..N { for x in 0..N { let (dx, dy) = (x as f32 - 15.5, y as f32 - 16.0); let (a, b) = (dx.abs(), dy.abs()); let cuerpo = a < 8.6 - (b - 8.0).max(0.0) * 0.5 + (t.r(x, y, 4, 1) - 0.5) * 1.4 && b < 11.5; let pata = (b - 9.5 - a * 0.12).abs() < 2.5 && a < 13.0; let cogote = a < 3.6 && dy < 0.0 && b < 14.0; if cuerpo || pata || cogote { let o = a > 7.0 || b > 10.5; t.punto(x, y, if a < 1.0 && b < 9.0 { r[1] } else { tono(&r, 0.62 - (dx + dy) * 0.016 - if o { 0.2 } else { 0.0 } + (t.r(x, y, 2, 2) - 0.5) * 0.3, x, y) }); } } } t }
        T::Huiro => { let r = rampa(0x8d8a3a); let mut t = Tela::vacia(66); for (k, x0) in [6, 13, 20, 27].into_iter().enumerate() { for y in 0..N { let x = x0 + ((y as f32 * std::f32::consts::TAU / 32.0 + k as f32 * 1.7).sin() * 2.2).round() as i32; t.punto(x, y, r[1]); t.punto(x + 1, y, r[2]); let w = y % 8; if w < 5 { let l = [2, 4, 5, 4, 2][w as usize]; let s = if (y / 8 + k as i32) % 2 == 0 { 1 } else { -1 }; for i in 1..=l { t.punto(x + s * i + (s > 0) as i32, y, r[if i == l { 1 } else if w < 2 { 4 } else { 3 }]); } } if w == 6 { t.punto(x + 2, y, c(0xc7c060)); t.punto(x - 1, y, c(0xc7c060)); } } } t }
        _ => {
            let i = t as u16 - T::PicotaLenga as u16;
            let (a, b) = [(0xb98252, 0x7d5230), (0x9aa0a8, 0x62666e), (0xe08a4c, 0x9a4f28), (0xe6eaee, 0x9aa2aa), (0x8ff0ec, 0x3aa8b0)][(i / 5) as usize];
            util((i % 5) as u8, a, b)
        }
    }
}
/// Color promedio de cada textura, para las partículas.
fn terminada(t: T) -> Tela {
    let mut p = pintar(t); if es_icono(t) { contorno(&mut p); }
    let i = t as u16; let en = |a: T, b: T| i >= a as u16 && i <= b as u16;
    if en(T::PastoArriba, T::Bolones) || en(T::Ceniza, T::Musgo) || en(T::TroncoAraucaria, T::TroncoAlerce) || en(T::HojasLenga, T::HojasUlmo) || t == T::HojasAlerce || matches!(t, T::Caliche | T::Asfalto | T::TroncoQuillay | T::HojasQuillay | T::TroncoArrayan | T::Obsidiana | T::Surco | T::OroPulido | T::Turba | T::GredaRoja | T::Oxido | T::Granito | T::Hueso) { limpiar(&mut p); }
    // lo que venía en degradado liso pasa a pocos tonos, con bordes de píxel
    if en(T::CuadroVolcan, T::CuadroNoche) || matches!(t, T::CorteAraucaria | T::CorteLenga | T::CorteUlmo | T::CorteAlerce | T::CortePalma | T::CorteArrayan | T::Fierro | T::Espejo | T::Fruta | T::Ambar | T::Llama | T::Farol | T::PantallaTele | T::Pilar | T::Cobre | T::Lapis) {
        let k = if matches!(t, T::Fierro | T::Ambar | T::Cobre | T::Lapis | T::Pilar) { 22.0 } else { 13.0 };
        for q in &mut p.p { let l = (q.x + q.y + q.z) / 3.0; if l > 0.02 { let m = (l * k).round().max(1.0) / k; *q = *q * (m / l); *q = v3(q.x.min(1.0), q.y.min(1.0), q.z.min(1.0)); } }
        if !matches!(t, T::Lapis | T::Cobre) && !en(T::CuadroVolcan, T::CuadroNoche) { limpiar(&mut p); }
    }
    p
}
/// Una textura tal como la dibuja el juego.
pub fn dibujo(t: T) -> Vec<Color> { terminada(t).salida() }
/// Todas las capas, con lo que cambie el paquete, y de cuántos píxeles quedaron.
pub fn capas(p: Option<&puelche::archivos::Paquete>) -> (Vec<Vec<Color>>, usize) {
    // dibujar todo toma un rato: se hace una vez, y las capas de fábrica quedan listas para cambiar de paquete al momento
    static BASE: std::sync::LazyLock<Vec<Vec<Color>>> = std::sync::LazyLock::new(|| { let n = std::thread::available_parallelism().map_or(1, |n| n.get()).min(8); let k = TODAS.len().div_ceil(n); std::thread::scope(|s| { let h: Vec<_> = TODAS.chunks(k).map(|c| s.spawn(move || c.iter().map(|t| dibujo(*t)).collect::<Vec<_>>())).collect(); h.into_iter().flat_map(|h| h.join().unwrap()).collect() }) });
    let mut v: Vec<(usize, Vec<Color>)> = TODAS.iter().zip(BASE.iter()).map(|(t, b)| p.and_then(|p| crate::paquetes::imagen(p, &crate::paquetes::archivo(*t))).unwrap_or_else(|| (LADO, b.clone()))).collect();
    crate::paquetes::pintar(p, &mut v);
    let l = v.iter().map(|q| q.0).max().unwrap_or(LADO).max(LADO);
    (v.into_iter().map(|(n, c)| crate::paquetes::escalar(n, &c, l)).collect(), l)
}
pub fn crear(p: Option<&puelche::archivos::Paquete>) -> (Textura, Vec<Color>, Vec<[u32; LADO]>) {
    let (mut capas, lado) = capas(p); let planas = crate::laminas::crear(&capas, lado); capas.extend(planas);
    let medios = capas.iter().map(|c| {
        let v: Vec<_> = c.iter().filter(|p| p.canales()[3] > 60).collect();
        Color::de_vec3(v.iter().fold(Vec3::CERO, |a, p| a + p.vec3()) / v.len().max(1) as f32)
    }).collect();
    // los píxeles huecos toman el color del dibujo que tienen al lado, y más lejos el medio: así ningún borde se ve negro
    let capas: Vec<Vec<Color>> = capas.into_iter().zip(&medios).map(|(c, m): (Vec<Color>, &Color)| {
        if c.iter().all(|p| p.canales()[3] >= 60) { return c; } let l = lado as i32; let mut hecho: Vec<bool> = c.iter().map(|p| p.canales()[3] >= 60).collect(); let mut c: Vec<Color> = c.into_iter().map(|p| if p.canales()[3] < 60 { m.alfa(0.0) } else { p }).collect();
        for _ in 0..3 { let (antes, ya) = (c.clone(), hecho.clone()); for y in 0..l { for x in 0..l { let i = (y * l + x) as usize; if ya[i] { continue; } let (mut s, mut n) = (Vec3::CERO, 0.0f32); for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1), (-1, 1), (1, -1)] { let (a, b) = (x + dx, y + dy); if (0..l).contains(&a) && (0..l).contains(&b) && ya[(b * l + a) as usize] { s += antes[(b * l + a) as usize].vec3(); n += 1.0; } } if n > 0.0 { c[i] = Color::de_vec3(s / n).alfa(0.0); hecho[i] = true; } } } }
        c }).collect();
    // qué píxeles existen, para darles grosor a los objetos
    let k = lado / LADO; let llenos = capas.iter().map(|c| std::array::from_fn(|y| (0..LADO).fold(0u32, |a, x| a | ((c[y * k * lado + x * k].canales()[3] > 107) as u32) << x))).collect();
    (Textura::arreglo(lado as i32, &capas), medios, llenos)
}
#[cfg(test)]
mod hoja { use super::*; #[test] #[ignore] fn lamina() { let mut o = String::new(); for t in TODAS { let v = terminada(*t).salida(); o += &format!("{t:?}"); for c in v { let q = c.canales(); o += &format!(" {:02x}{:02x}{:02x}{:02x}", q[0], q[1], q[2], q[3]); } o += "\n"; } std::fs::write("/tmp/tex.txt", o).unwrap(); } }
