//! Lugares sueltos que se encuentran explorando: del campo, de la historia y de los cuentos de Chile. Cada bioma tiene los suyos.
//! Salen de la semilla, uno por casilla de 200 bloques cuando el lugar da, y se arman recortados a la columna que se genera.
use crate::{bloques::*, genera::*, muebles::{self, mueble, F}};
use puelche::prelude::*;

pub const G: i32 = 200;
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Lugar { Huaso, Pukara, Salitrera, Brujos, Caleuche, Trauco, TrengTreng, Fragua, Faro, Refugio, Estancia, Geoglifo, Alicanto, Ballena, Geiser, Arriero }
#[derive(Clone, Copy, Debug)]
pub struct Sitio { pub x: i32, pub y: i32, pub z: i32, pub que: Lugar, pub h: u64 }
impl Lugar {
    pub fn nombre(self) -> &'static str {
        use self::Lugar::*;
        match self { Huaso => "Cabaña del huaso", Pukara => "Pukará", Salitrera => "Oficina salitrera", Brujos => "Cueva de los brujos", Caleuche => "El Caleuche", Trauco => "Morada del Trauco", TrengTreng => "Cerro Treng Treng", Fragua => "Fragua del Cherufe", Faro => "Faro", Refugio => "Refugio andino", Estancia => "Estancia", Geoglifo => "Geoglifo", Alicanto => "Nido del Alicanto", Ballena => "Osamenta de ballena", Geiser => "Géiseres", Arriero => "Campamento de arrieros" }
    }
    pub fn radio(self) -> i32 { use self::Lugar::*; match self { Geoglifo => 26, Pukara | Salitrera => 18, Caleuche | TrengTreng | Estancia => 17, Ballena => 14, Huaso | Brujos | Geiser => 12, _ => 9 } }
}
/// Qué puede haber en cada bioma: (qué, peso). Lo que sobre de 100 queda vacío.
fn posibles(b: Bioma) -> &'static [(Lugar, u32)] {
    use Bioma::*;
    match b {
        Pradera | ValleCentral => &[(Lugar::Huaso, 11), (Lugar::TrengTreng, 12), (Lugar::Arriero, 22)], MatorralCentral | PalmarOcoa => &[(Lugar::Huaso, 13), (Lugar::Arriero, 28)],
        Araucania => &[(Lugar::TrengTreng, 32), (Lugar::Arriero, 16)], Chiloe | SelvaValdiviana | Arrayanes => &[(Lugar::Brujos, 26), (Lugar::Trauco, 30)], Alerzal | Turbera => &[(Lugar::Trauco, 42), (Lugar::Brujos, 12)],
        BosqueDeLengas => &[(Lugar::Trauco, 14), (Lugar::Arriero, 20)], DesiertoAtacama | DesiertoFlorido => &[(Lugar::Salitrera, 28), (Lugar::Geoglifo, 24), (Lugar::Pukara, 12)], ValleLuna => &[(Lugar::Alicanto, 34), (Lugar::Geoglifo, 16)],
        Altiplano => &[(Lugar::Pukara, 34), (Lugar::Geiser, 24)], Geiseres => &[(Lugar::Geiser, 90)], Salar => &[(Lugar::Alicanto, 14)], Oceano => &[(Lugar::Caleuche, 14)], Playa => &[(Lugar::Faro, 42), (Lugar::Ballena, 26)],
        Volcan => &[(Lugar::Fragua, 60)], Bioma::Cordillera => &[(Lugar::Refugio, 30), (Lugar::Alicanto, 24)], Andes => &[(Lugar::Refugio, 40), (Lugar::Alicanto, 22)], Estepa | PatagoniaNevada => &[(Lugar::Estancia, 34), (Lugar::Ballena, 8)], Torres => &[(Lugar::Refugio, 60)], CampoDeHielo => &[(Lugar::Refugio, 24)], _ => &[],
    }
}

impl Generador {
    /// Lo que hay en una casilla de la grilla de lugares, si hay algo.
    pub fn sitio(&self, gx: i32, gz: i32) -> Option<Sitio> {
        if self.version < 4 || self.version >= 100 { return None; }
        if let Some(s) = self.sitios.lock().unwrap().get(&(gx, gz)) { return *s; }
        let h = hash2(self.semilla ^ 0x51710, gx, gz);
        let r = (|| {
            let (x, z) = (gx * G + 34 + (h >> 8 & 127) as i32, gz * G + 34 + (h >> 16 & 127) as i32);
            let p = self.punto(x, z);
            if p.pueblo > 0.0 { return None; }
            let mut k = (h % 100) as u32;
            let que = posibles(p.bioma).iter().find(|q| if k < q.1 { true } else { k -= q.1; false })?.0;
            let r = que.radio() * 2 / 3; let v: Vec<i32> = [(0, 0), (-r, -r), (r, -r), (-r, r), (r, r), (r, 0), (-r, 0), (0, r), (0, -r)].iter().map(|d| self.punto(x + d.0, z + d.1)).map(|q| if q.pueblo > 0.0 { 9999 } else { q.alto }).collect();
            let (min, max) = (*v.iter().min().unwrap(), *v.iter().max().unwrap());
            if que == Lugar::Caleuche { return (max < MAR - 9).then_some(Sitio { x, y: MAR, z, que, h }); }
            let tope = match que { Lugar::Refugio | Lugar::Alicanto | Lugar::Brujos | Lugar::Fragua => 16, Lugar::TrengTreng => 12, _ => 8 };
            if max - min > tope || min < MAR { return None; }
            let mut v = v; v.sort(); Some(Sitio { x, y: v[4], z, que, h })
        })();
        self.sitios.lock().unwrap().insert((gx, gz), r); r
    }
    /// El lugar que contiene un punto.
    pub fn sitio_en(&self, x: i32, z: i32) -> Option<Sitio> {
        for gz in (z - 28).div_euclid(G)..=(z + 28).div_euclid(G) { for gx in (x - 28).div_euclid(G)..=(x + 28).div_euclid(G) { if let Some(s) = self.sitio(gx, gz) { if (s.x - x).abs() <= s.que.radio() && (s.z - z).abs() <= s.que.radio() { return Some(s); } } } }
        None
    }
}

/// Pone en coordenadas del lugar, recortado a la columna. `y` 0 es el suelo.
struct Obra<'a> { b: &'a mut Bloques, x: i32, y: i32, z: i32 }
impl Obra<'_> {
    fn i(&self, x: i32, y: i32, z: i32) -> Option<usize> { let (x, y, z) = (x + self.x, y + self.y, z + self.z); ((0..16).contains(&x) && (0..16).contains(&z) && (1..ALTO as i32 - 1).contains(&y)).then(|| indice(x as usize, y as usize, z as usize)) }
    fn p(&mut self, x: i32, y: i32, z: i32, q: Bloque) { if let Some(i) = self.i(x, y, z) { self.b[i] = q; } }
    fn ve(&self, x: i32, y: i32, z: i32) -> Option<Bloque> { self.i(x, y, z).map(|i| self.b[i]) }
    fn caja(&mut self, a: [i32; 3], c: [i32; 3], q: Bloque) { for y in a[1]..=c[1] { for z in a[2].max(-self.z)..=c[2].min(15 - self.z) { for x in a[0].max(-self.x)..=c[0].min(15 - self.x) { self.p(x, y, z, q); } } } }
    fn m(&mut self, x: i32, y: i32, z: i32, f: F, mat: u16, g: u16) { let b = muebles::nuevo(mueble(f, mat), g); self.p(x, y, z, b); if let Some(d) = muebles::pareja(b) { self.p(x + d[0], y + d[1], z + d[2], con_estado(b, estado(b) | muebles::OTRA)); } }
    fn on(&mut self, x: i32, y: i32, z: i32, f: F, mat: u16, g: u16) { let b = muebles::nuevo(mueble(f, mat), g); self.p(x, y, z, con_estado(b, estado(b) | muebles::ACTIVO)); }
    /// Despeja encima y rellena debajo hasta tierra firme.
    fn asiento(&mut self, a: [i32; 2], c: [i32; 2], alto: i32, piso: Bloque, relleno: Bloque) {
        for z in a[1].max(-self.z)..=c[1].min(15 - self.z) { for x in a[0].max(-self.x)..=c[0].min(15 - self.x) {
            for y in 1..=alto { self.p(x, y, z, AIRE); }
            // lo que quedó cortado más arriba también se limpia, para no dejar copas volando
            for y in alto + 1..alto + 22 { if self.ve(x, y, z).is_some_and(|b| matches!(def(b).forma, Figura::Hoja | Figura::Planta) || crate::fluidos::tronco(b) || crate::clima::capas(b) > 0) { self.p(x, y, z, AIRE); } }
            self.p(x, 0, z, piso);
            for y in 1..24 { match self.ve(x, -y, z) { Some(b) if !opaco(b) => self.p(x, -y, z, relleno), _ => break } }
        } }
    }
    /// Muros con esquinas, hasta `h` de alto.
    fn muros(&mut self, a: [i32; 2], c: [i32; 2], h: i32, muro: Bloque, esq: Bloque) { for y in 1..=h { for x in a[0]..=c[0] { for z in [a[1], c[1]] { self.p(x, y, z, if x == a[0] || x == c[0] { esq } else { muro }); } } for z in a[1] + 1..c[1] { for x in [a[0], c[0]] { self.p(x, y, z, muro); } } } }
    /// Techo a dos aguas con la cumbrera a lo largo de x.
    fn techo(&mut self, a: [i32; 2], c: [i32; 2], y: i32, muro: Bloque, techo: Bloque) {
        let m = muebles::techo_de(techo).unwrap_or(0); let an = c[1] - a[1] + 1;
        for i in -1..=an { let h = i.min(an - 1 - i) + 1; for x in a[0] - 1..=c[0] + 1 { let z = a[1] + i;
            if (x == a[0] || x == c[0]) && (0..an).contains(&i) { for k in 0..h { self.p(x, y + k, z, muro); } } else if (i == 0 || i == an - 1) && x > a[0] && x < c[0] { self.p(x, y, z, muro); }
            if 2 * i == an - 1 { self.m(x, y + h, z, F::Cumbrera, m, 0); } else { self.m(x, y + h, z, F::Tejado, m, if 2 * i < an - 1 { 0 } else { 2 }); } } }
    }
}

/// Dibuja en la columna los lugares que la tocan.
pub fn construir(g: &Generador, cx: i32, cz: i32, puntos: &[Punto; 256], b: &mut Bloques) {
    let (ox, oz) = (cx * 16, cz * 16);
    for gz in (oz - 28).div_euclid(G)..=(oz + 43).div_euclid(G) { for gx in (ox - 28).div_euclid(G)..=(ox + 43).div_euclid(G) {
        let Some(s) = g.sitio(gx, gz) else { continue };
        let r = s.que.radio() + 2; if s.x + r < ox || s.x - r > ox + 15 || s.z + r < oz || s.z - r > oz + 15 { continue; }
        let mut o = Obra { b, x: s.x - ox, y: s.y, z: s.z - oz };
        levantar(&mut o, &s, &|x, z| { let (x, z) = (x + s.x - ox, z + s.z - oz); ((0..16).contains(&x) && (0..16).contains(&z)).then(|| puntos[(z * 16 + x) as usize].alto - s.y) });
    } }
}
fn levantar(o: &mut Obra, s: &Sitio, suelo: &dyn Fn(i32, i32) -> Option<i32>) {
    let mut az = Azar::nuevo(s.h ^ 0x77); let baul = |g: u16| (F::Baul, g);
    match s.que {
        Lugar::Huaso => { // adobe encalado, corredor con pilares y techo de teja
            o.asiento([-7, -6], [7, 6], 10, PASTO, TIERRA);
            o.caja([-5, 0, -3], [5, 0, 3], BALDOSA); o.muros([-5, -3], [5, 3], 3, ENCALADO, ADOBE); o.techo([-5, -3], [5, 3], 4, ENCALADO, TEJA);
            o.caja([-5, 0, -5], [5, 0, -4], TABLAS_LENGA); for x in [-5, 0, 5] { for y in 1..=2 { o.p(x, y, -5, TRONCO_QUILLAY); } o.p(x, 3, -5, TABLAS_LENGA); } o.caja([-5, 3, -5], [5, 3, -5], TABLAS_LENGA); for x in -6..=6 { o.m(x, 4, -5, F::Losa, 1, 0); o.m(x, 4, -4, F::Losa, 1, 0); }
            o.m(0, 1, -3, F::Puerta, 1, 0); for x in [-3, 3] { o.m(x, 2, -3, F::Ventanal, 1, 0); o.p(x, 2, 3, VENTANA); } o.p(5, 2, 0, VENTANA);
            o.m(-4, 1, 2, F::Cama, 0, 2); o.m(-2, 1, 2, F::Velador, 1, 0); o.on(-2, 2, 2, F::LamparaMesa, 0, 0); o.m(4, 1, 2, F::CocinaLena, 0, 0); o.m(3, 1, 2, F::Meson, 1, 0); o.m(2, 1, 0, F::Mesa, 1, 0); o.m(3, 1, 0, F::Silla, 1, 1); o.m(1, 1, 0, F::Silla, 1, 3);
            let (f, g) = baul(3); o.m(-4, 1, -2, f, 1, g); o.m(4, 1, -2, F::Barril, 1, 0); o.m(-4, 2, -1, F::Cuadro, 0, 1); o.m(-3, 1, -4, F::Banca, 1, 0); o.m(0, 1, 2, F::Guitarra, 0, 0);
            o.m(6, 1, 4, F::Horno, 0, 0); for x in -7..=-4 { o.p(x, 1, 6, CERCO); } for z in 4..=6 { o.p(-7, 1, z, CERCO); } o.p(-6, 1, 5, HIERBA); o.p(-5, 1, 5, HIERBA); o.m(-6, 1, 4, F::Comedero, 1, 0);
        }
        Lugar::Arriero => { // toldo, fogón y monturas
            o.asiento([-4, -3], [4, 4], 5, PASTO, TIERRA); for (x, z) in [(-3, -2), (0, -2), (-3, 1), (0, 1)] { o.p(x, 1, z, CERCO); o.p(x, 2, z, CERCO); } o.caja([-3, 3, -2], [0, 3, 1], TELAR_ROJO);
            o.m(-2, 1, 0, F::Cama, 1, 1); let (f, g) = baul(1); o.m(-2, 1, -1, f, 2, g); o.on(3, 1, 1, F::Fogon, 0, 0); for (x, z) in [(2, 3), (4, 3)] { o.p(x, 1, z, TRONCO_QUILLAY); } o.m(4, 1, -1, F::Barril, 2, 0); o.p(2, 1, -2, CERCO); o.p(3, 1, -2, CERCO); o.p(4, 1, -2, CERCO);
        }
        Lugar::Pukara => { // tres anillos de pirca que suben el cerro, con recintos redondos
            for z in -18..=18 { for x in -18..=18 { let Some(h) = suelo(x, z) else { continue }; let d = v2(x as f32, z as f32).largo(); let k = hash2(s.h, x, z);
                for (r, alto) in [(16.0f32, 2), (11.0, 3), (6.0, 3)] { if (d - r).abs() < 0.72 && !(z < 0 && x.abs() <= 1) { for y in 1..=alto - (k % 4 == 0) as i32 { o.p(x, h + y, z, if k % 7 == 0 { BOLONES } else { PIRCA }); } } }
                if d < 5.2 { for y in 1..5 { o.p(x, h + y, z, AIRE); } o.p(x, h, z, if k % 3 == 0 { RIPIO } else { GREDA_CLARA }); }
                for (cx, cz) in [(-10, 9), (10, 9), (0, 13), (-13, -4), (12, -6)] { let e = v2((x - cx) as f32, (z - cz) as f32).largo(); if (e - 2.4).abs() < 0.6 && !(z < cz && x == cx) { for y in 1..=2 { o.p(x, h + y, z, PIRCA); } } else if e < 1.9 && k % 3 == 0 { o.p(x, h, z, ADOBE); } } } }
            if let Some(h) = suelo(0, 3) { o.m(0, h + 1, 3, F::Baul, 0, 0); } if let Some(h) = suelo(-10, 9) { o.m(-10, h + 1, 9, F::Barril, 0, 0); } if let Some(h) = suelo(10, 9) { o.m(10, h + 1, 9, F::Baul, 0, 0); } if let Some(h) = suelo(0, 0) { o.on(0, h + 1, 0, F::Fogon, 0, 0); }
        }
        Lugar::Salitrera => { // chimenea, galpón de lata comido por el óxido, rieles y ripio de la faena
            o.asiento([-17, -14], [17, 14], 14, GREDA_CLARA, GREDA);
            for y in 1..=17 { let r = if y < 6 { 2 } else { 1 }; for z in -r..=r { for x in -r..=r { if (x as i32).abs() == r || (z as i32).abs() == r { o.p(12 + x, y, -9 + z, if y == 17 && (x + z) % 2 == 0 { AIRE } else { LADRILLO }); } } } }
            for z in -4..=8 { for x in -12..=2 { let borde = x == -12 || x == 2 || z == -4 || z == 8; let k = hash2(s.h, x, z); let alto = 5 - (k % 3 == 0) as i32 * (k >> 5 & 3) as i32; if borde { for y in 1..=alto { if !(z == -4 && (-7..=-4).contains(&x) && y < 4) { o.p(x, y, z, if (x + z) % 5 == 0 { TRONCO_ULMO } else if k >> 9 & 3 == 0 && y > 2 { AIRE } else { OXIDO }); } } } else { o.p(x, 0, z, if k % 3 == 0 { TABLAS_ULMO } else { RIPIO }); if (x + 12) % 5 == 0 || k >> 12 & 3 > 1 { o.p(x, 6, z, if k >> 14 & 3 > 0 { OXIDO } else { AIRE }); } } } }
            for x in -17..=17 { o.p(x, 1, 11, if x % 9 == 0 { AIRE } else { RIEL_CRUZADO }); } o.caja([5, 1, 10], [8, 2, 12], OXIDO); o.caja([6, 2, 11], [7, 2, 11], CALICHE);
            for (x, z, r) in [(9, 3, 3i32), (-14, -10, 3), (-6, -11, 2)] { for dz in -r..=r { for dx in -r..=r { let h = r - dx.abs().max(dz.abs()); for y in 1..=h { o.p(x + dx, y, z + dz, if az.suerte(0.25) { CALICHE } else { RIPIO }); } } } }
            o.m(-10, 1, 6, F::Baul, 2, 0); o.m(-9, 1, 6, F::Barril, 2, 0); o.m(0, 1, 6, F::Baul, 2, 0); o.m(0, 1, 2, F::Escritorio, 2, 1); o.m(-11, 1, 0, F::Estante, 2, 3); o.p(12, 1, -9, FAROL);
        }
        Lugar::Brujos => { // un cerrito con musgo y, abajo, la cueva de la Recta Provincia
            for z in -11..=11 { for x in -11..=11 { let d = v2(x as f32, z as f32).largo(); if d < 11.5 { let h = ((11.5 - d) * 0.55) as i32; let k = hash2(s.h, x, z); for y in -7..=h { o.p(x, y, z, if y == h { MUSGO } else if k % 3 == 0 { PIEDRA_MUSGOSA } else { ROCA }); } for y in h + 1..h + 12 { if d < 9.0 && o.ve(x, y, z).is_some_and(|b| b != AIRE) { o.p(x, y, z, AIRE); } } } } }
            for z in -7..=7 { for x in -7..=7 { let d = v2(x as f32, z as f32).largo(); if d < 7.3 { o.p(x, -7, z, if (d - 4.5).abs() < 0.5 { BASALTO } else { PIEDRA_MUSGOSA }); for y in -6..=-3 + (d < 4.0) as i32 { o.p(x, y, z, AIRE); } } } }
            for k in 0..11 { let z = -5 - k; let y = -6 + k; for x in -1..=1 { for j in 0..3 { o.p(x, y + j, z, AIRE); } o.p(x, y - 1, z, PIEDRA_MUSGOSA); } if y > 3 { break; } }
            for k in 0..6 { let a = k as f32 * 1.047; let (x, z) = ((a.cos() * 6.0).round() as i32, (a.sin() * 6.0).round() as i32); if z > -5 { for y in -6..=-4 { o.p(x, y, z, BASALTO); } o.on(x, -3, z, F::Vela, 0, 0); } }
            o.on(0, -6, 0, F::Fogon, 0, 0); o.m(-3, -6, 4, F::Baul, 3, 0); o.m(3, -6, 4, F::Baul, 3, 0); o.m(0, -6, 5, F::Estante, 3, 0); o.m(5, -6, 1, F::Estante, 3, 1); o.p(-5, -6, 1, HONGO); o.p(-5, -6, -1, HONGO); o.m(2, -6, -1, F::Mesa, 3, 0); o.m(2, -5, -1, F::Libros, 0, 0); for (x, z) in [(-5, 3), (4, -3), (-3, -4)] { o.p(x, -3, z, TELARANA); }
        }
        Lugar::Caleuche => { // el barco que navega de noche, todo iluminado y con las velas rotas
            for z in -15i32..=15 { let an = if z < -9 { ((z + 15) as f32 * 0.72) as i32 } else if z > 11 { 3 } else { 4 }; for x in -an..=an { let borde = x.abs() == an || z == 15;
                for y in -2..=2 { if y == -2 && x.abs() > an - 2 { continue; } o.p(x, y, z, if y == 1 && !borde { MADERA_VIEJA } else if borde || y == -2 { TABLAS_ULMO } else { AIRE }); } o.p(x, 1, z, MADERA_VIEJA); if borde { o.p(x, 2, z, if (z + x) % 3 == 0 { CERCO } else { MADERA_VIEJA }); } else { for y in 2..5 { o.p(x, y, z, AIRE); } } } }
            for z in 8..=14 { for x in -3..=3i32 { let b = x.abs() == 3 || z == 8 || z == 14; for y in 2..=4 { o.p(x, y, z, if b { if y == 3 && (x + z) % 2 == 0 { VENTANA } else { MADERA_VIEJA } } else { AIRE }); } o.p(x, 5, z, MADERA_VIEJA); if b { o.p(x, 6, z, CERCO); } } } o.p(0, 2, 8, AIRE); o.p(0, 3, 8, AIRE);
            for (mz, alto) in [(-7, 15), (2, 18)] { for y in 2..=alto { o.p(0, y, mz, TRONCO_ULMO); } for (yy, w) in [(alto - 3, 4i32), (alto - 9, 5)] { for x in -w..=w { o.p(x, yy, mz, TRONCO_ULMO); for y in 1..=4 { if hash2(s.h ^ y as u64, x, mz + yy) % 6 > 0 { o.p(x, yy - y, mz - 1, TELAR_GRIS); } } } } o.p(0, alto + 1, mz, FAROL); }
            for z in [-12, -4, 6] { for x in [-3, 3] { o.p(x, 3, z, FAROL); } } o.p(0, 4, 11, FAROL);
            o.m(-2, 2, 13, F::Baul, 2, 0); o.m(2, 2, 13, F::Baul, 2, 0); o.m(0, 2, 12, F::Mesa, 2, 0); o.on(0, 3, 12, F::Vela, 0, 0); o.m(2, 2, -3, F::Barril, 2, 0); o.m(-2, 2, 5, F::Barril, 2, 0); o.m(1, 2, 5, F::Piano, 2, 2); o.m(-2, 2, 10, F::Cama, 1, 0);
        }
        Lugar::Trauco => { // choza dentro de un tronco, con su hacha y su bastón
            o.asiento([-5, -5], [5, 5], 9, MUSGO, TIERRA);
            for z in -4..=4 { for x in -4..=4 { let d = v2(x as f32, z as f32).largo(); for y in 1..=5 { if (3.0..4.3).contains(&d) { o.p(x, y, z, if hash2(s.h, x * 7 + y, z) % 5 == 0 { MUSGO } else { TRONCO_ALERCE }); } } if d < 5.0 { let y = 6 + ((5.0 - d) * 0.7) as i32; o.p(x, y, z, PAJA); o.p(x, y - 1, z, if d > 3.0 { PAJA } else { AIRE }); } if d < 3.0 { o.p(x, 0, z, TABLAS_ALERCE); } } }
            for y in 1..=2 { o.p(0, y, -4, AIRE); o.p(0, y, -3, AIRE); } o.p(4, 3, 0, VENTANA); o.m(-2, 1, 1, F::Cama, 1, 2); o.m(2, 1, 1, F::Baul, 3, 1); o.on(0, 1, 2, F::Bosca, 0, 0); o.p(0, 4, 0, FAROL); o.m(2, 1, -1, F::Barril, 3, 1); for (x, z) in [(-5, -4), (5, -3), (4, 5), (-4, 5)] { o.p(x, 1, z, if x > 0 { NALCA } else { HONGO }); }
        }
        Lugar::TrengTreng => { // el cerro que creció para salvar a la gente del agua: una culebra de piedra enroscada
            for z in -16..=16 { for x in -16..=16 { let Some(h) = suelo(x, z) else { continue }; let d = v2(x as f32, z as f32).largo(); if d < 16.0 { let sube = ((16.0 - d) * 0.62).min(7.0) as i32; let top = sube.max(h); for y in h.min(0)..=top { o.p(x, y, z, if y == top { PASTO } else { TIERRA }); } } } }
            for k in 0..230 { let t = k as f32 / 230.0; let a = t * 12.6; let r = 14.0 * (1.0 - t) + 2.4; let y = (((16.0 - r) * 0.62).min(7.0)) as i32; let g = 1.0 + 0.6 * (t * 3.1).sin(); let (x, z) = ((a.cos() * r).round() as i32, (a.sin() * r).round() as i32); for dy in 0..=1 { for (dx, dz) in [(0, 0), (1, 0), (0, 1)] { if dy == 0 || g > 1.3 { o.p(x + dx, y + 1 + dy, z + dz, if k % 14 < 3 { BASALTO } else { PIEDRA_MUSGOSA }); } } } }
            o.caja([-2, 8, -3], [1, 10, 1], PIEDRA_MUSGOSA); o.caja([-1, 9, -5], [0, 9, -4], PIEDRA_MUSGOSA); for x in [-2, 1] { o.p(x, 10, -3, FAROL); } // la cabeza, con los ojos encendidos
            o.caja([-1, 4, 3], [1, 6, 6], AIRE); o.m(0, 4, 4, F::Baul, 0, 2); o.p(0, 6, 5, HONGO); for z in 6..=11 { o.caja([-1, 4, z], [1, 5, z], AIRE); }
        }
        Lugar::Fragua => { // yunque de obsidiana, canaletas de lava y un arco de basalto
            o.asiento([-8, -8], [8, 8], 12, BASALTO, BASALTO); for z in -8..=8 { for x in -8..=8 { let d = v2(x as f32, z as f32).largo(); if d > 8.4 { continue; } o.p(x, 0, z, if (d - 5.0).abs() < 0.6 { LAVA } else if hash2(s.h, x, z) % 5 == 0 { CENIZA } else { BASALTO }); if (d - 5.0).abs() < 0.6 { o.p(x, -1, z, BASALTO); } if d > 7.2 && z > -6 { for y in 1..=1 + (hash2(s.h, x, z) % 3) as i32 { o.p(x, y, z, BASALTO); } } } }
            for z in -5..=-4 { for x in -1..=1 { o.p(x, 0, z, SILLAR); } } for x in [-4, 4] { for y in 1..=6 { o.p(x, y, 0, OBSIDIANA); } } for (x, y) in [(-3, 7), (-2, 8), (-1, 8), (0, 8), (1, 8), (2, 8), (3, 7)] { o.p(x, y, 0, BASALTO); } o.p(0, 7, 0, ARDIENTE);
            o.p(0, 1, 0, OBSIDIANA); o.m(-2, 1, 3, F::Baul, 2, 0); o.m(2, 1, 3, F::Baul, 2, 0); o.on(0, 1, 3, F::Horno, 0, 0); o.p(3, 1, 2, VETA_ORO); o.p(-3, 1, 2, VETA_HIERRO);
        }
        Lugar::Faro => { o.asiento([-6, -5], [6, 5], 26, RIPIO, ROCA);
            for y in 1..=18 { let r: f32 = 3.4 - y as f32 * 0.06; for z in -4..=4 { for x in -4..=4 { let d = v2(x as f32, z as f32).largo(); if d <= r + 0.3 && d > r - 0.75 { o.p(x, y, z, if (y - 1) / 4 % 2 == 0 { ESTUCO_BLANCO } else { ZINC_ROJO }); } } } }
            for y in 1..=19 { o.m(0, y, 1, F::Escala, 1, 0); o.p(0, y, 2, TABLAS_ULMO); } for z in -4..=4 { for x in -4..=4i32 { let d = v2(x as f32, z as f32).largo(); if d < 4.3 { if (x, z) != (0, 1) { o.p(x, 19, z, BALDOSA); } if d > 3.3 { o.p(x, 20, z, CERCO); } else if d > 1.7 { o.p(x, 20, z, AIRE); } if d < 2.9 && d > 1.8 { for y in 20..=22 { o.p(x, y, z, if y < 22 { VIDRIO } else { ZINC_ROJO }); } } if d <= 1.8 { o.p(x, 23, z, ZINC_ROJO); } } } } o.p(2, 20, -2, AIRE); o.p(2, 21, -2, AIRE); o.caja([-1, 20, -1], [-1, 21, 0], FAROL); o.p(0, 20, 1, AIRE);
            for y in 1..=2 { o.p(0, y, -3, AIRE); } o.p(0, 1, 0, AIRE); o.m(2, 1, 0, F::Baul, 1, 1); o.m(-2, 1, 0, F::Barril, 1, 3); o.m(-5, 1, 2, F::Banca, 1, 0);
        }
        Lugar::Refugio => { // una A de lata roja que aguanta la nieve
            o.asiento([-5, -5], [5, 5], 9, ROCA, ROCA); for i in 0..=5 { for z in -4..=4 { for x in [-5 + i, 5 - i] { o.p(x, 1 + i, z, ZINC_ROJO); } if z.abs() == 4 { for x in -4 + i..=4 - i { o.p(x, 1 + i, z, TABLAS_LENGA); } } else { for x in -4 + i..=4 - i { o.p(x, 1 + i, z, AIRE); } } } } o.caja([-4, 0, -4], [4, 0, 4], TABLAS_LENGA);
            o.m(0, 1, -4, F::Puerta, 1, 0); o.p(0, 4, -4, VENTANA); o.p(0, 3, 4, VENTANA); o.on(3, 1, 0, F::Bosca, 0, 1); o.m(-3, 1, 2, F::Cama, 0, 2); o.m(-3, 1, -2, F::Cama, 0, 2); o.m(3, 1, 2, F::Baul, 1, 1); o.m(3, 1, -2, F::Barril, 1, 1); o.on(0, 5, 0, F::LamparaTecho, 0, 0); o.m(0, 1, 1, F::Mesa, 1, 0); o.m(1, 1, 1, F::Silla, 1, 1); o.m(-1, 1, 1, F::Silla, 1, 3); for y in 1..=6 { o.p(6, y, -5, CERCO); } o.p(7, 6, -5, TELAR_ROJO); o.p(7, 5, -5, TELAR_ROJO);
        }
        Lugar::Estancia => { // galpón de esquila, corral y casa de patrones
            o.asiento([-16, -10], [16, 10], 12, PASTO, TIERRA); o.caja([-14, 0, -5], [0, 0, 5], TABLAS_LENGA); o.muros([-14, -5], [0, 5], 4, TINGLADO_BLANCO, TABLAS_LENGA); o.techo([-14, -5], [0, 5], 5, TINGLADO_BLANCO, ZINC_ROJO); for y in 1..=3 { for x in -8..=-6 { o.p(x, y, -5, AIRE); } } for x in [-12, -10, -4, -2] { o.p(x, 2, -5, VENTANA); o.p(x, 2, 5, VENTANA); }
            for x in [-12, -9, -6, -3] { o.p(x, 1, 3, CERCO); o.p(x, 1, 4, CERCO); o.p(x + 1, 1, 4, LANA); } o.m(-13, 1, -4, F::Baul, 1, 3); o.m(-1, 1, -4, F::Barril, 1, 1); o.m(-1, 1, 4, F::Baul, 1, 1); o.m(-13, 1, 0, F::Telar, 1, 3); o.p(-7, 4, 0, FAROL);
            for x in 3..=15 { for z in [-8, 8] { o.p(x, 1, z, CERCO); } } for z in -8..=8 { for x in [3, 15] { if z != 0 { o.p(x, 1, z, CERCO); } } } o.m(9, 1, 5, F::Comedero, 1, 0); o.m(8, 1, 5, F::Comedero, 1, 0); for (x, z) in [(12, -5), (12, 5)] { o.p(x, 1, z, PAJA); } 
        }
        Lugar::Geoglifo => { // una llama y un sol dibujados sacando la piedra oscura: se ven desde el aire
            const D: [&str; 17] = ["......................", "..#.#.........##..##..", "..#.#..........####...", ".####........########.", "..##..........####....", "..##.........##..##...", "..##..................", "..###################.", "..###################.", "...##################.", "...##################.", "...##..##......##..##.", "...##..##......##..##.", "...##..##......##..##.", "...##..##......##..##.", "...###.###.....###.###", "......................"];
            for z in -17..17i32 { for x in -22..22i32 { if let Some(h) = suelo(x, z) { let c = D[((z + 17) / 2) as usize].as_bytes()[((x + 22) / 2) as usize]; o.p(x, h, z, if c == b'#' { SAL } else { GREDA_ROJA }); o.p(x, h + 1, z, AIRE); } } }
        }
        Lugar::Alicanto => { // hoyo entre rocas con el oro que se come
            for z in -7..=7 { for x in -7..=7 { let Some(h) = suelo(x, z) else { continue }; let d = v2(x as f32, z as f32).largo(); let k = hash2(s.h, x, z); if d > 7.4 { continue; } if d > 4.6 { for y in 1..=1 + (k % 3) as i32 { o.p(x, h + y, z, if k % 11 == 0 { VETA_ORO } else { GRANITO }); } } else { for y in h + 1..h + 7 { o.p(x, y, z, AIRE); } o.p(x, h, z, GRANITO); if d < 2.6 { o.p(x, h + 1, z, if k % 3 == 0 { VETA_ORO } else { PAJA }); } } } }
            if let Some(h) = suelo(0, 0) { o.p(0, h + 1, 0, AIRE); o.m(0, h + 1, 0, F::Nido, 0, 0); } if let Some(h) = suelo(3, 3) { o.m(3, h + 1, 3, F::Baul, 0, 0); } if let Some(h) = suelo(-3, 2) { o.p(-3, h + 1, 2, CRISTAL); }
        }
        Lugar::Ballena => { let h = 0; for z in -12..=12 { if z < 9 { if let Some(q) = suelo(0, z) { o.p(0, q.max(h) + 1, z, HUESO); } } if (-6..=7).contains(&z) && z % 2 == 0 { let r = 4 - (z.abs() / 4); for w in [-1, 1] { for k in 1..=r { o.p(w * k, h + 1 + (k > 1) as i32, z, HUESO); } for y in 2..=2 + r { o.p(w * (r + 1), h + y, z, HUESO); } o.p(w * r, h + 3 + r, z, HUESO); } } }
            for z in -12..=-8 { let w = (z + 13).min(3); for x in -w..=w { o.p(x, h + 2, z, HUESO); if z > -11 && x.abs() < w { o.p(x, h + 3, z, HUESO); } } } if let Some(h) = suelo(1, 4) { for y in 1..3 { o.p(1, h + y, 4, AIRE); } o.m(1, h + 1, 4, F::Baul, 0, 0); } }
        Lugar::Geiser => { for z in -11..=11 { for x in -11..=11 { let Some(h) = suelo(x, z) else { continue }; let d = v2(x as f32, z as f32).largo(); let k = hash2(s.h, x, z); if d < 11.0 { o.p(x, h, z, if k % 3 == 0 { SAL } else if k % 3 == 1 { GREDA_CLARA } else { RIPIO }); o.p(x, h + 1, z, AIRE); } } }
            for (x, z) in [(0, 0), (-6, 3), (5, -5), (4, 6), (-4, -6), (8, 1)] { if let Some(h) = suelo(x, z) { o.p(x, h, z, FUMAROLA); } for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { if let Some(h) = suelo(x + dx, z + dz) { o.p(x + dx, h, z + dz, SAL); } } } if let Some(h) = suelo(-1, 5) { for z in 4..=6 { for x in -2..=0 { if let Some(q) = suelo(x, z) { if q == h { o.p(x, h, z, AGUA); } } } } } if let Some(h) = suelo(6, -9) { o.m(6, h + 1, -9, F::Barril, 0, 0); } }
    }
}
/// Una quebrada: tajo largo y angosto que se abre desde la superficie y deja las vetas a la vista. Devuelve hasta dónde baja en ese punto.
pub fn quebrada(g: &Generador, x: i32, z: i32) -> Option<(f32, i32)> {
    const Q: i32 = 190; let mut mejor: Option<(f32, i32)> = None;
    for gz in (z - 64).div_euclid(Q)..=(z + 64).div_euclid(Q) { for gx in (x - 64).div_euclid(Q)..=(x + 64).div_euclid(Q) {
        let h = hash2(g.semilla ^ 0x9EB, gx, gz); if h % 100 >= 34 { continue; }
        let (cx, cz) = ((gx * Q + 64 + (h >> 8 & 63) as i32) as f32, (gz * Q + 64 + (h >> 16 & 63) as i32) as f32);
        let a = (h >> 24 & 255) as f32 / 255.0 * std::f32::consts::PI; let largo = 34.0 + (h >> 32 & 31) as f32 * 0.9;
        let (dx, dz) = (x as f32 - cx, z as f32 - cz); if dx * dx + dz * dz > (largo + 16.0).powi(2) { continue; }
        let (sa, ca) = a.sin_cos(); let t = dx * ca + dz * sa; let k = 1.0 - (t / largo).powi(2); if k <= 0.0 { continue; }
        let ancho = (3.2 + (h >> 40 & 3) as f32) * k.sqrt(); let w = -dx * sa + dz * ca + (t * 0.075).sin() * 7.0; if w.abs() >= ancho + 1.7 { continue; } // lo caro solo cerca del tajo
        let w = w + g.detalle.d2(x as f32 / 11.0, z as f32 / 11.0) * 1.6; if w.abs() >= ancho { continue; }
        let e = 1.0 - w.abs() / ancho; if mejor.is_none_or(|m| e > m.0) { mejor = Some((e, 14 + (h >> 44 & 7) as i32 + ((1.0 - k) * 40.0) as i32)); }
    } }
    mejor
}
pub type Sitios = std::sync::Mutex<std::collections::HashMap<(i32, i32), Option<Sitio>>>;

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Todos los lugares existen en el mundo, sus columnas calzan entre sí y los que tienen baúl lo dejan sobre piso firme y alcanzable.
    #[test]
    fn se_encuentran_todos_los_lugares() {
        let mut n: std::collections::HashMap<Lugar, i32> = Default::default(); let mut baules = 0;
        for s in 1..=4u64 { let g = Generador::nuevo(s); for gz in -26..26 { for gx in -26..26 { if let Some(q) = g.sitio(gx, gz) {
            let e = n.entry(q.que).or_insert(0); *e += 1; if *e > 2 { continue; }
            let r = q.que.radio(); let mut hay = 0;
            for cz in (q.z - r) >> 4..=(q.z + r) >> 4 { for cx in (q.x - r) >> 4..=(q.x + r) >> 4 { let c = g.columna(cx, cz); for (i, b) in c.b.iter().enumerate() { assert!(muebles::existe(*b)); let y = i as i32 / 256; if muebles::es(*b, F::Baul) && y >= q.y - 12 { hay += 1; assert!(muebles::sostiene(c.b[i - 256]) || solido(c.b[i - 256]), "{:?}: baúl en el aire", q.que); assert!(!opaco(c.b[i + 256]), "{:?}: baúl tapado", q.que); } } } }
            if !matches!(q.que, Lugar::Geoglifo | Lugar::Geiser) { assert!(hay > 0, "{:?} en {} {} sin baúl", q.que, q.x, q.z); } baules += hay;
        } } } }
        println!("{n:?} {baules}"); assert_eq!(n.len(), 16, "faltan lugares: {n:?}");
    }
}
#[cfg(test)]
mod listado { use super::*; #[test] #[ignore] fn sitios() { let g = Generador::nuevo(2026); let mut v: std::collections::HashMap<Lugar, Sitio> = Default::default(); for gz in -20..20 { for gx in -20..20 { if let Some(s) = g.sitio(gx, gz) { let d = |s: &Sitio| s.x.abs() + s.z.abs(); let e = v.entry(s.que).or_insert(s); if d(&s) < d(e) { *e = s; } } } } for s in v.values() { println!("SITIO {:?} {} {} {}", s.que, s.x, s.y, s.z); } let mut n = 0; for z in -40..40 { for x in -40..40 { if let Some((e, f)) = quebrada(&g, x * 23, z * 23) { if e > 0.9 && n < 4 && g.punto(x * 23, z * 23).alto > MAR + 15 && f < 24 { n += 1; println!("QUEBRADA {} {}", x * 23, z * 23); } } } } } }
#[cfg(test)]
mod mapa { use super::*; #[test] #[ignore] fn mapa() { let g = Generador::nuevo(2026); let mut o = format!("P6 900 900 255\n").into_bytes(); let mut alto = vec![]; for z in 0..900 { for x in 0..900 { let p = g.punto((x - 450) * 8, (z - 450) * 8); alto.push(p.alto); let c = match p.bioma { Bioma::Oceano => 0x2050a0u32, Bioma::Andes => 0xffffff, Bioma::Cordillera => 0xb0b0b0, Bioma::Volcan => 0x402020, Bioma::ValleLuna => 0xd06030, Bioma::PalmarOcoa => 0x90d040, Bioma::Alerzal => 0x105030, Bioma::Turbera => 0x804020, Bioma::Torres => 0xff40ff, Bioma::Geiseres => 0x40ffff, Bioma::Altiplano => 0xc0a060, Bioma::DesiertoAtacama | Bioma::DesiertoFlorido => 0xe8d080, Bioma::Playa => 0xffffa0, Bioma::PatagoniaNevada | Bioma::CampoDeHielo => 0xd0e8ff, Bioma::Estepa => 0xa0a040, _ => 0x40a040 }; let k = (p.alto as f32 / 150.0).clamp(0.3, 1.2); for s in [16, 8, 0] { o.push((((c >> s & 255) as f32 * k).min(255.0)) as u8); } } } std::fs::write("/tmp/mapa.ppm", o).unwrap(); let mut m: Vec<(i32, i32, i32)> = alto.iter().enumerate().map(|(i, a)| (*a, (i as i32 % 900 - 450) * 8, (i as i32 / 900 - 450) * 8)).collect(); m.sort(); for q in m.iter().rev().step_by(400).take(8) { println!("ALTO {q:?}"); } } }
#[cfg(test)]
mod cronometro { use super::*; #[test] #[ignore] fn cuanto_toma_una_columna() { for v in [3, 4] { let g = Generador::con_version(2026, v); let t = std::time::Instant::now(); let mut n = 0; for (x, z) in [(1760, -1040), (560, -160), (-300, -880), (-1480, 1760), (0, 0), (1500, 1400)] { for i in 0..8 { for j in 0..8 { std::hint::black_box(g.columna((x >> 4) + i, (z >> 4) + j)); n += 1; } } } println!("COL v{v}: {:.2} ms por columna", t.elapsed().as_secs_f64() * 1000.0 / n as f64); } } }
#[cfg(test)]
mod huellas { use super::*; #[test] #[ignore] fn huella() { for v in [1, 2, 3, 4] { let g = Generador::con_version(2026, v); let mut h = 7u64; for i in -6..6 { for j in -6..6 { for b in g.columna(i * 7, j * 7).b { h = revolver(h ^ b as u64); } } } println!("HUELLA {v} {h}"); } } }
