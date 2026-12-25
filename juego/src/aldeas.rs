//! Pueblos chilenos según la zona. Diseños propios: el del centro se inspira en Chiguayante
//! (río a un lado, cerro al otro, la línea del tren al medio y la vieja textil de ladrillo).
use crate::{bloques::*, genera::*, muebles::{self, mueble, F}};
use puelche::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona { Norte, Centro, Sur, Patagonia }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo { Plaza, Iglesia, Municipalidad, Carabineros, Bomberos, Liceo, Posta, Almacen, Casa, Fabrica, Estacion, Huerta, Corral, Palafito, Antena, Muelle, Cancha, Mansion, Garita }
#[derive(Clone, Copy, Debug)]
pub struct Obra { pub x: i32, pub z: i32, pub w: i32, pub d: i32, pub tipo: Tipo, pub s: u64 }
#[derive(Clone, Debug)]
pub struct Aldea { pub x: i32, pub z: i32, pub y: i32, pub zona: Zona, pub altiplano: bool, pub bioma: Bioma, pub costa: bool, pub nombre: &'static str, pub obras: Vec<Obra>, /// Tiene un condominio cerrado, apartado al sur.
    pub barrio: bool }

/// Medio ancho del terreno que se empareja: x de X0 a X1, z de Z0 a Z1 alrededor del centro.
pub const X0: i32 = -46; pub const X1: i32 = 46; pub const Z0: i32 = -58; pub const Z1: i32 = 58;
/// Terreno del condominio.
pub const B0: i32 = -34; pub const B1: i32 = 36; pub const BZ0: i32 = 60; pub const BZ1: i32 = 108;
/// Tamaño de la grilla donde puede aparecer un pueblo.
pub const CELDA: i32 = 380;

pub fn zona_de(b: Bioma) -> Option<Zona> {
    use Bioma::*;
    Some(match b { DesiertoFlorido | Salar | DesiertoAtacama | Altiplano => Zona::Norte, Pradera | MatorralCentral | ValleCentral | PalmarOcoa => Zona::Centro, SelvaValdiviana | Araucania | BosqueDeLengas | Chiloe | Arrayanes => Zona::Sur, Estepa | PatagoniaNevada | CampoDeHielo => Zona::Patagonia, _ => return None })
}
impl Tipo {
    pub fn de(n: u8) -> Option<Tipo> { use Tipo::*; [Plaza, Iglesia, Municipalidad, Carabineros, Bomberos, Liceo, Posta, Almacen, Casa, Fabrica, Estacion, Huerta, Corral, Palafito, Antena, Muelle, Cancha, Mansion, Garita].get(n as usize).copied() }
    pub fn nombre(self) -> &'static str {
        match self { Tipo::Plaza => "Plaza de Armas", Tipo::Iglesia => "Iglesia", Tipo::Municipalidad => "Municipalidad", Tipo::Carabineros => "Retén de Carabineros", Tipo::Bomberos => "Cuartel de Bomberos", Tipo::Liceo => "Liceo", Tipo::Posta => "Posta de salud", Tipo::Almacen => "Almacén", Tipo::Casa => "", Tipo::Fabrica => "Antigua fábrica textil", Tipo::Estacion => "Estación", Tipo::Huerta => "Huerta", Tipo::Corral => "Corral", Tipo::Palafito => "Palafitos", Tipo::Antena => "Mirador de la antena", Tipo::Muelle => "Muelle", Tipo::Cancha => "Cancha", Tipo::Mansion => "Barrio alto", Tipo::Garita => "Portería del condominio" }
    }
}

impl Aldea {
    pub fn nueva(x: i32, z: i32, y: i32, bioma: Bioma, costa: bool, s: u64) -> Aldea {
        let zona = zona_de(bioma).unwrap();
        let nombres: &[&str] = match zona { Zona::Norte => &["Talarca", "Quebrada Luna", "Aguas Claras", "Tarapalca", "Ayquilla"], Zona::Centro => &["Chiguay", "Manquimar", "Leonquén", "Hualpiche"], Zona::Sur => &["Quellimó", "Punta Tejuela", "Curahuapi", "Llanquilef"], Zona::Patagonia => &["Puerto Coirón", "Bahía Zinc", "Río Turquesa", "Última Lenga"] };
        let mut a = Aldea { x, z, y, zona, altiplano: bioma == Bioma::Altiplano, bioma, costa, nombre: nombres[(s % nombres.len() as u64) as usize], obras: vec![], barrio: zona != Zona::Norte && (s >> 11) % 5 < 3 };
        let mut k = s;
        let mut o = |x: i32, z: i32, w: i32, d: i32, tipo: Tipo| { k = revolver(k); a.obras.push(Obra { x, z, w, d, tipo, s: k }); };
        if zona == Zona::Centro {
            // De poniente a oriente: río, costanera, casas, avenida, centro cívico, tren, casas y textil, cerro.
            o(-21, 3, 18, 25, Tipo::Plaza); o(-19, 33, 11, 21, Tipo::Iglesia); o(-20, -14, 16, 12, Tipo::Municipalidad); o(-20, -27, 13, 9, Tipo::Carabineros); o(-21, -57, 18, 24, Tipo::Liceo);
            o(6, 5, 6, 18, Tipo::Estacion); o(19, -57, 20, 46, Tipo::Fabrica); o(-40, 3, 12, 11, Tipo::Bomberos); o(-40, -27, 12, 9, Tipo::Posta); o(19, 3, 10, 8, Tipo::Almacen); o(24, 34, 18, 22, Tipo::Cancha);
            for z in [-57, -48, -39, -17, -9, 17, 33, 42, 51] { o(-40, z, 11, 7, Tipo::Casa); }
            for z in [13, 21] { o(19, z, 10, 7, Tipo::Casa); o(31, z, 10, 7, Tipo::Casa); }
            o(31, 3, 10, 7, Tipo::Casa); o(-18, 56, 14, 2, Tipo::Huerta);
            o(66, 0, 3, 3, Tipo::Antena);
        } else {
            // Cuatro por cinco manzanas; lo cívico rodea la plaza y el resto se sortea.
            let mut resto = vec![Tipo::Posta, Tipo::Almacen, Tipo::Cancha, Tipo::Corral, Tipo::Huerta, Tipo::Huerta];
            resto.resize(13, Tipo::Casa);
            let mut az = Azar::nuevo(s);
            for i in (1..resto.len()).rev() { resto.swap(i, az.entero(0, i as i32 + 1) as usize); }
            for (j, z) in [-54, -32, -10, 12, 34].into_iter().enumerate() { for (i, x) in [-40, -18, 4, 26].into_iter().enumerate() {
                let t = match (i, j) { (1, 2) => Tipo::Plaza, (1, 1) => Tipo::Iglesia, (2, 2) => Tipo::Municipalidad, (2, 1) => Tipo::Carabineros, (1, 3) => Tipo::Bomberos, (2, 3) => Tipo::Liceo, _ => resto.pop().unwrap_or(Tipo::Casa) };
                if t == Tipo::Casa { o(x, z, 8, 9, t); o(x + 10, z + 3, 8, 9, t); } else { o(x, z, 18, 18, t); }
            } }
            if costa { if zona == Zona::Sur { for z in [-46, -36, -26, -16, 16, 26, 36] { o(-57, z, 9, 7, Tipo::Palafito); } } o(-72, -2, 26, 4, Tipo::Muelle); }
        }
        if a.barrio { let mut k = s ^ 0xC01C0; // dos mansiones enormes, o hasta cuatro casas grandes, cada una de su estilo
            let grande = |x: i32| vec![(x, BZ0 + 27, 21, 14, Tipo::Mansion)]; let chicas = |x: i32| vec![(x, BZ0 + 17, 19, 11, Tipo::Mansion), (x, BZ0 + 36, 19, 11, Tipo::Mansion)];
            let j = (s >> 19) % 4;
            let v = [vec![(5, BZ0 + 5, 5, 4, Tipo::Garita)], if j < 2 { grande(-31) } else { chicas(-30) }, if j % 2 == 0 { grande(11) } else { chicas(10) }].concat();
            for (x, z, w, d, t) in v { k = revolver(k); a.obras.push(Obra { x, z, w, d, tipo: t, s: k }); } }
        a
    }
    /// Qué tan dentro del terreno parejo está un punto: 1 adentro, 0 lejos.
    pub fn plano(&self, x: i32, z: i32) -> f32 {
        let (dx, dz) = (x - self.x, z - self.z);
        let (a, b) = ((X0 - dx).max(dx - X1).max(0) as f32, (Z0 - dz).max(dz - Z1).max(0) as f32);
        let k = suave(26.0, 0.0, (a * a + b * b).sqrt());
        if !self.barrio { return k; }
        let (a, b) = ((B0 - dx).max(dx - B1).max(0) as f32, (BZ0 - dz).max(dz - BZ1).max(0) as f32);
        k.max(suave(22.0, 0.0, (a * a + b * b).sqrt()))
    }
    /// Altura del terreno ya adaptada al pueblo.
    pub fn altura(&self, x: i32, z: i32, h: f32) -> f32 {
        let (dx, dz) = ((x - self.x) as f32, (z - self.z) as f32);
        let largo = suave(100.0, 60.0, dz.abs());
        let mut h = mezcla(h, self.y as f32 + 0.5, self.plano(x, z));
        if self.costa { h = mezcla(h, MAR as f32 - 5.5, suave(-47.0, -53.0, dx) * suave(-98.0, -80.0, dx) * largo); }
        if self.zona == Zona::Centro { h = h.max(mezcla(h, self.y as f32 + 36.0 * suave(46.0, 66.0, dx) * suave(98.0, 72.0, dx), largo * suave(44.0, 50.0, dx))); }
        h
    }
    pub fn contiene(&self, x: i32, z: i32) -> bool { let (dx, dz) = (x - self.x, z - self.z); ((X0 - 14..=X1 + 6).contains(&dx) && (Z0 - 4..=Z1 + 4).contains(&dz)) || (self.barrio && (B0..=B1).contains(&dx) && (Z1..=BZ1 + 2).contains(&dz)) }
    /// Edificio importante en un punto, para mostrar su nombre.
    pub fn lugar(&self, x: i32, z: i32) -> Option<Tipo> { let (dx, dz) = (x - self.x, z - self.z); self.obras.iter().find(|o| o.tipo != Tipo::Casa && dx >= o.x - 3 && dx < o.x + o.w + 3 && dz >= o.z - 3 && dz < o.z + o.d + 3).map(|o| o.tipo) }
}

/// Dónde van las ventanas de un muro para que quede simétrico respecto de la puerta (o del centro si no hay).
fn vanos(a: i32, b: i32, puerta: i32) -> Vec<i32> {
    let (mut v, i, d) = if puerta > 0 { let i = (a + b - puerta + 1) / 2; (vec![], i, i + puerta - 1) } else { let m = (a + b) / 2; if (b - a) % 2 == 0 { (vec![m], m, m) } else { (vec![m, m + 1], m, m + 1) } };
    let corre = if puerta > 0 && (i - a).min(b - d) < 4 { 2 } else { 3 };
    let mut k = corre;
    while i - k > a || d + k < b { if i - k > a { v.push(i - k); } if d + k < b { v.push(d + k); } k += 3; }
    v
}
/// Escribe en coordenadas del pueblo y recorta a la columna que se está generando. `y` 0 es el suelo.
struct Pon<'a> { b: &'a mut Bloques, x: i32, z: i32, y: i32 }
impl Pon<'_> {
    fn p(&mut self, x: i32, y: i32, z: i32, q: Bloque) {
        let (x, y, z) = (x + self.x, y + self.y, z + self.z);
        if (0..16).contains(&x) && (0..16).contains(&z) && (1..ALTO as i32 - 1).contains(&y) { self.b[indice(x as usize, y as usize, z as usize)] = q; }
    }
    /// Mueble con su otra mitad, si la tiene. `g` es hacia dónde mira el frente: 0 norte, 1 este, 2 sur, 3 oeste.
    fn m(&mut self, x: i32, y: i32, z: i32, f: F, mat: u16, g: u16) { self.q(x, y, z, muebles::nuevo(mueble(f, mat), g)); }
    fn q(&mut self, x: i32, y: i32, z: i32, b: Bloque) { self.p(x, y, z, b); if let Some(d) = muebles::pareja(b) { self.p(x + d[0], y + d[1], z + d[2], con_estado(b, estado(b) | muebles::OTRA)); } }
    fn prendido(&mut self, x: i32, y: i32, z: i32, f: F, mat: u16, g: u16) { let b = muebles::nuevo(mueble(f, mat), g); self.q(x, y, z, con_estado(b, estado(b) | muebles::ACTIVO)); }
    /// Mesa con sillas a los lados norte y sur.
    fn comedor(&mut self, x: i32, y: i32, z: i32, mat: u16) { self.m(x, y, z, F::Mesa, mat, 0); self.m(x, y, z - 1, F::Silla, mat, 2); self.m(x, y, z + 1, F::Silla, mat, 0); }
    fn caja(&mut self, a: [i32; 3], c: [i32; 3], q: Bloque) {
        let (x0, x1) = (a[0].max(-self.x), c[0].min(15 - self.x));
        let (z0, z1) = (a[2].max(-self.z), c[2].min(15 - self.z));
        for y in a[1]..=c[1] { for z in z0..=z1 { for x in x0..=x1 { self.p(x, y, z, q); } } }
    }
    /// Techo a dos aguas con alero; la cumbrera corre a lo largo de z (`eje` falso) o de x.
    ///
    /// La teja y los techos anchos van con poca pendiente (medio bloque por paso), como en la zona central;
    /// la tejuela y la lata angosta van a 45 grados, para botar lluvia y nieve.
    fn dos_aguas(&mut self, o: &Obra, y: i32, muro: Bloque, techo: Bloque, eje: bool) {
        let (an, la) = if eje { (o.d, o.w) } else { (o.w, o.d) };
        let m = muebles::techo_de(techo);
        let suave = m.is_some() && (techo == TEJA || an > 8);
        for i in -1..=an { let h = i.min(an - 1 - i) + 1; for j in -1..=la {
            let (x, z) = if eje { (o.x + j, o.z + i) } else { (o.x + i, o.z + j) };
            let fronton = (j == 0 || j == la - 1) && (0..an).contains(&i);
            let Some(m) = m else { self.p(x, y + h, z, techo); if fronton { for k in 0..h { self.p(x, y + k, z, muro); } } continue };
            if suave {
                if fronton { for k in 0..h / 2 { self.p(x, y + k, z, muro); } }
                let b = muebles::nuevo(mueble(F::Cumbrera, m), 0);
                self.p(x, y + h / 2, z, if h % 2 == 0 { b } else if fronton { techo } else { con_estado(b, muebles::OTRA) });
                continue;
            }
            if (i == 0 || i == an - 1) && (0..la).contains(&j) { self.p(x, y, z, muro); } // solera: cierra el muro bajo el alero
            if fronton { for k in 0..h { self.p(x, y + k, z, muro); } }
            // faldón inclinado hacia afuera; la cumbrera cierra al medio cuando el ancho es impar
            if 2 * i == an - 1 { self.m(x, y + h, z, F::Cumbrera, m, 0); }
            else { let baja = 2 * i < an - 1; self.m(x, y + h, z, F::Tejado, m, match (eje, baja) { (false, true) => 3, (false, false) => 1, (true, true) => 0, (true, false) => 2 }); }
        } }
    }
    /// Muros, piso, ventanas, puerta al frente (z menor, o x mayor si `lado`) y luz interior.
    fn cuerpo(&mut self, o: &Obra, alto: i32, muro: Bloque, piso: Bloque, ancho_puerta: i32, lado: bool) {
        let (x0, x1, z0, z1) = (o.x, o.x + o.w - 1, o.z, o.z + o.d - 1);
        self.caja([x0, 0, z0], [x1, 0, z1], piso);
        self.caja([x0, 1, z0], [x1, alto, z1], muro);
        self.caja([x0 + 1, 1, z0 + 1], [x1 - 1, alto, z1 - 1], AIRE);
        // zócalo de piedra contra la humedad y pilares en las esquinas
        if muro != PIRCA {
            let z = if muro == LADRILLO { SILLAR } else { LAJA };
            for x in x0..=x1 { self.p(x, 1, z0, z); self.p(x, 1, z1, z); } for k in z0..=z1 { self.p(x0, 1, k, z); self.p(x1, 1, k, z); }
            let e = match muro { LADRILLO => SILLAR, ESTUCO_AMARILLO | ESTUCO_ROSADO | ESTUCO_CELESTE | ESTUCO_VERDE | TINGLADO_ROJO | TINGLADO_CELESTE | TINGLADO_VERDE | TINGLADO_AMARILLO => ESTUCO_BLANCO, _ => PILAR };
            for (x, k) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] { self.caja([x, 2, k], [x, alto, k], e); }
        }
        let v = match muro { ADOBE | ENCALADO => 2, PIRCA => 1, LADRILLO => 3, ESTUCO_CELESTE | TEJUELA_AZUL | ESTUCO_BLANCO => 7, TEJUELA_ROJA | ESTUCO_ROSADO | TINGLADO_BLANCO => 6, TEJUELA_VERDE | ESTUCO_CREMA | TINGLADO_VERDE => 8, TEJUELA_AMARILLA => 0, _ => 1 };
        for y in [2, 6] { if y < alto { for y in y..=if y + 1 < alto && muro != ADOBE && muro != PIRCA { y + 1 } else { y } {
            for x in vanos(x0, x1, if lado { 0 } else { ancho_puerta }) { self.m(x, y, z0, F::Ventanal, v, 0); } for x in vanos(x0, x1, 0) { self.m(x, y, z1, F::Ventanal, v, 2); }
            for z in vanos(z0, z1, 0) { self.m(x0, y, z, F::Ventanal, v, 3); } for z in vanos(z0, z1, if lado { ancho_puerta } else { 0 }) { self.m(x1, y, z, F::Ventanal, v, 1); }
        } } }
        let m = ancho_puerta - 1;
        if lado { let z = (z0 + z1 - m) / 2; self.caja([x1, 1, z], [x1, 2 + (m > 1) as i32, z + m], AIRE); if m < 2 { for k in 0..=m { self.puerta(x1, z + k, 1, muro, k == 1); } } } else { let x = (x0 + x1 - m) / 2; self.caja([x, 1, z0], [x + m, 2 + (m > 1) as i32, z0], AIRE); if m < 2 { for k in 0..=m { self.puerta(x + k, z0, 0, muro, k == 1); } } }
        for z in (z0 + 3..z1 - 1).step_by(6) { for x in (x0 + 3..x1 - 1).step_by(6) { for k in x0 + 1..x1 { self.m(k, alto + 1, z, F::Losa, 3, 0); } self.m(x, alto, z, F::LamparaTecho, 0, 0); } }
    }
    /// Puerta de madera a tono con el muro; `par` es la segunda hoja de una doble.
    fn puerta(&mut self, x: i32, z: i32, g: u16, muro: Bloque, par: bool) {
        let mat = match muro { TINGLADO_ROJO | TEJUELA_ROJA | ESTUCO_ROSADO | TINGLADO_BLANCO => 6, ESTUCO_CELESTE | TINGLADO_CELESTE | TEJUELA_AZUL | ESTUCO_BLANCO => 7, ESTUCO_VERDE | TINGLADO_VERDE | TEJUELA_VERDE | ESTUCO_CREMA | TINGLADO_AMARILLO => 8, ADOBE | PIRCA | ENCALADO => 2, LADRILLO | ESTUCO_AMARILLO => 3, _ => 1 };
        let b = muebles::nuevo(mueble(F::Puerta, mat), g);
        self.q(x, 1, z, if par { con_estado(b, estado(b) | muebles::ESPEJO) } else { b });
    }
    /// Chapitel de base cuadrada, con sus faldones hacia los cuatro lados.
    fn chapitel(&mut self, x: i32, y: i32, z: i32, r0: i32, te: Bloque) {
        let m = muebles::techo_de(te).unwrap_or(0);
        for k in 0..=r0 { let r = r0 - k; let y = y + k * 2; self.caja([x - r, y, z - r], [x + r, y, z + r], te);
            for d in -r..=r { self.m(x + d, y + 1, z - r, F::Tejado, m, 0); self.m(x + d, y + 1, z + r, F::Tejado, m, 2); if d.abs() < r { self.m(x - r, y + 1, z + d, F::Tejado, m, 3); self.m(x + r, y + 1, z + d, F::Tejado, m, 1); } } }
    }
    /// Alerito sobre la puerta, con faroles a los lados.
fn alero(&mut self, x: i32, n: i32, z: i32, te: Bloque) { if let Some(m) = muebles::techo_de(te) { for d in -1..=n { self.m(x + d, 3, z - 1, F::Tejado, m, 0); } } for d in [-1, n] { self.m(x + d, 2, z - 1, F::Aplique, 1, 0); } }
    fn arbol(&mut self, x: i32, z: i32, t: i32, r: i32, tronco: Bloque, hoja: Bloque) {
        for dy in -r..=r { for dz in -r..=r { for dx in -r..=r { if dx * dx + dz * dz + dy * dy * 2 <= r * r + 1 { self.p(x + dx, t + dy + 1, z + dz, hoja); } } } }
        for y in 1..=t { self.p(x, y, z, tronco); }
        self.p(x, 0, z, TIERRA);
    }
    fn bandera(&mut self, x: i32, z: i32) {
        for y in 1..=8 { self.p(x, y, z, CALAMINA); }
        for (dx, dy, q) in [(1, 8, LAPIS), (2, 8, ZINC_BLANCO), (3, 8, ZINC_BLANCO), (1, 7, ZINC_ROJO), (2, 7, ZINC_ROJO), (3, 7, ZINC_ROJO)] { self.p(x + dx, dy, z, q); }
    }
    fn faro(&mut self, x: i32, z: i32) { self.caja([x, 1, z], [x, 3, z], CERCO); self.p(x, 4, z, FAROL); }
}

/// Dibuja la parte del pueblo que cae en la columna (cx, cz).
pub fn construir(a: &Aldea, cx: i32, cz: i32, b: &mut Bloques) {
    let (ox, oz) = (cx * 16 - a.x, cz * 16 - a.z);
    if ox > 90 || ox < -100 || oz > 125 || oz < -95 { return; }
    let mut p = Pon { b, x: -ox, z: -oz, y: a.y };
    let zona = a.zona;
    let (calle, vereda) = match zona { Zona::Norte => (GREDA_CLARA, TIERRA), Zona::Centro => (ASFALTO, VEREDA), Zona::Sur => (RIPIO, TABLAS_ALERCE), Zona::Patagonia => (RIPIO, TABLAS_LENGA) };
    // despeja plantas y árboles que hayan quedado sobre el terreno
    p.caja([X0, 1, Z0], [X1, 26, Z1], AIRE);
    if zona == Zona::Centro {
        p.caja([-46, 0, Z0], [-42, 0, Z1], VEREDA);
        for x in [-26, 14] { p.caja([x - 1, 0, Z0], [x + 4, 0, Z1], VEREDA); p.caja([x, 0, Z0], [x + 3, 0, Z1], calle); }
        for z in [-31, -1, 29] { p.caja([-41, 0, z], [X1, 0, z + 2], calle); }
        p.caja([0, 0, Z0], [4, 0, Z1], RIPIO);
        for z in Z0..=Z1 { p.p(1, 1, z, RIEL); p.p(3, 1, z, RIEL); }
        for z in (Z0 + 4..Z1).step_by(12) { p.faro(-42, z); p.faro(-27, z + 5); p.faro(18, z + 3); p.arbol(-45, z + 6, 5, 2, TRONCO_QUILLAY, HOJAS_QUILLAY); }
        for z in (Z0 + 8..Z1).step_by(16) { p.m(-43, 1, z, F::Banca, 3, 3); p.m(-43, 1, z + 1, F::Banca, 3, 3); }
    } else {
        for x in [-45, -22, 0, 22, 44] { p.caja([x, 0, Z0 + 1], [x + if x == 44 { 2 } else { 3 }, 0, Z1 - 3], calle); }
        for z in [-58, -36, -14, 8, 30, 52] { p.caja([X0 + 1, 0, z], [X1, 0, z + 3], calle); }
        for z in [-37, -15, 7, 29] { for x in [-23, -1, 21, 43] { p.faro(x, z); } }
        if zona != Zona::Norte { p.caja([X0, 0, Z0 + 1], [X0, 0, Z1 - 2], vereda); }
    }
    if a.barrio { // muro, calle propia y portón: no vaya a entrar cualquiera
        p.caja([B0, 1, BZ0 + 4], [B1, 24, BZ1], AIRE);
        p.caja([B0, 0, BZ0 + 8], [B1, 0, BZ1], PASTO);
        p.caja([-1, 0, Z1 - 5], [3, 0, BZ1 - 2], ASFALTO); p.caja([-1, 1, Z1 - 5], [3, 4, BZ0 + 8], AIRE);
        for (q, c) in [([B0, 1, BZ0 + 8], [B1, 1, BZ0 + 8]), ([B0, 1, BZ1], [B1, 1, BZ1]), ([B0, 1, BZ0 + 8], [B0, 1, BZ1]), ([B1, 1, BZ0 + 8], [B1, 1, BZ1])] { p.caja(q, [c[0], 3, c[2]], ESTUCO_BLANCO); p.caja([q[0], 4, q[2]], [c[0], 4, c[2]], SILLAR); }
        p.caja([-1, 1, BZ0 + 8], [3, 4, BZ0 + 8], AIRE);
        for x in [-2, 4] { p.caja([x, 1, BZ0 + 8], [x, 4, BZ0 + 8], SILLAR); p.p(x, 5, BZ0 + 8, FAROL); }
        for x in -1..=3 { p.m(x, 1, BZ0 + 8, F::Porton, 4, 0); }
        for z in (BZ0 + 14..BZ1 - 2).step_by(8) { for x in [-3, 5] { p.arbol(x, z, 9, 2, TRONCO_PALMA, HOJAS_PALMA); } }
    }
    for o in &a.obras {
        let m = 12;
        if o.x + o.w + m < ox || o.x - m > ox + 15 || o.z + o.d + m < oz || o.z - m > oz + 15 { continue; }
        obra(&mut p, a, o);
    }
}

fn obra(p: &mut Pon, a: &Aldea, o: &Obra) {
    let zona = a.zona;
    let e = |n: u64| (o.s >> 7) % n;
    let (x0, z0, x1, z1) = (o.x, o.z, o.x + o.w - 1, o.z + o.d - 1);
    let (mx, mz) = ((x0 + x1) / 2, (z0 + z1) / 2);
    let piso = match zona { Zona::Norte => GREDA_CLARA, Zona::Centro => BALDOSA, _ => TABLAS_LENGA };
    // los edificios públicos no llenan la manzana: dejan antejardín
    let achicar = |w: i32, d: i32| if zona == Zona::Centro { *o } else { Obra { x: x0 + (o.w - w) / 2, z: z0 + 2, w, d, ..*o } };
    let colores = [TEJUELA_ROJA, TEJUELA_AMARILLA, TEJUELA_AZUL, TEJUELA_VERDE, TEJUELA];
    let tinglados = [TINGLADO_ROJO, TINGLADO_AMARILLO, TINGLADO_CELESTE, TINGLADO_VERDE, TINGLADO_BLANCO, TINGLADO_NATURAL];
    let latas = [ZINC_ROJO, CALAMINA, ZINC_VERDE];
    let techo = match zona { Zona::Norte => PAJA, Zona::Centro => TEJA, Zona::Sur => TEJUELA, Zona::Patagonia => CALAMINA };
    let publico = match zona { Zona::Norte => ENCALADO, Zona::Centro => ESTUCO_CREMA, Zona::Sur => TINGLADO_NATURAL, Zona::Patagonia => TINGLADO_BLANCO };
    match o.tipo {
        Tipo::Casa => {
            // en frentes pares la puerta es doble, para que la fachada quede simétrica
            let doble = 1 + (o.w % 2 == 0) as i32;
            let puerta = (x0 + x1 - doble + 1) / 2;
            let flor = (o.s >> 21) as u16;
            let alto = match zona {
                // Norte: adobe grueso, techo plano de paja con barro y vigas a la vista. En el altiplano, pirca y paja brava.
                Zona::Norte => {
                    let muro = if a.altiplano { PIRCA } else if e(4) == 0 { ENCALADO } else { ADOBE };
                    p.cuerpo(o, 4, muro, piso, doble, false);
                    if a.altiplano { p.dos_aguas(o, 5, PIRCA, PAJA, o.w > o.d); }
                    else {
                        p.caja([x0, 5, z0], [x1, 5, z1], PAJA);
                        for x in x0..=x1 { p.m(x, 6, z0, F::Losa, 7, 0); p.m(x, 6, z1, F::Losa, 7, 0); } for z in z0..=z1 { p.m(x0, 6, z, F::Losa, 7, 0); p.m(x1, 6, z, F::Losa, 7, 0); }
                        for x in (x0 + 1..x1).step_by(2) { p.p(x, 5, z0 - 1, TRONCO_QUILLAY); }
                        // ramada de sombra junto a la entrada
                        for x in [x0, x1] { p.caja([x, 1, z0 - 2], [x, 3, z0 - 2], CERCO); } for x in x0..=x1 { p.m(x, 4, z0 - 2, F::Cumbrera, 2, 0); p.m(x, 4, z0 - 1, F::Cumbrera, 2, 0); }
                        for x in [puerta - 1, puerta + doble] { p.caja([x, 1, z0], [x, 3, z0], ENCALADO); } for d in 0..doble { p.p(puerta + d, 3, z0, ENCALADO); }
                    }
                    p.m(x0 + 1, 1, z0 - 1, F::Banca, 2, 0); p.p(x1 + 1, 1, z0 + 1, COPAO); p.p(x1 + 1, 2, z0 + 1, COPAO);
                    4
                }
                // Centro: casona colonial estucada, tejas y corredor con pilares; algunas de ladrillo.
                Zona::Centro => {
                    let muro = [ESTUCO_BLANCO, ESTUCO_AMARILLO, ESTUCO_ROSADO, ESTUCO_CELESTE, LADRILLO, ESTUCO_CREMA][e(6) as usize];
                    // las casas van una junto a otra, así que miran a la calle por su costado oriente
                    let pz = (z0 + z1) / 2;
                    p.cuerpo(o, 4, muro, piso, 1, true);
                    p.dos_aguas(o, 5, muro, TEJA, false);
                    p.caja([x1 + 1, 0, z0 - 1], [x1 + 1, 0, z1 + 1], BALDOSA);
                    for z in [z0 - 1, pz - 2, pz + 2, z1 + 1] { for y in 1..=3 { p.m(x1 + 1, y, z, F::Cerco, 3, 0); } }
                    for z in z0 - 1..=z1 + 1 { let b = muebles::nuevo(mueble(F::Losa, 3), 0); p.p(x1 + 1, 4, z, con_estado(b, muebles::OTRA)); }
                    for z in [z0 - 1, pz - 2, pz + 2, z1 + 1] { p.m(x1 + 1, 4, z, F::Cerco, 3, 0); }
                    for z in vanos(z0, z1, 1) { if (z - pz).abs() != 2 { p.m(x1 + 1, 1, z, F::Macetero, flor % 6, 0); } } p.m(x1 + 1, 3, pz + 1, F::Aplique, 0, 1);
                    4
                }
                // Sur: tejuela de alerce, frontón a la calle, altillo y alerito sobre la puerta, como en Chiloé.
                Zona::Sur => {
                    let muro = colores[e(5) as usize];
                    p.cuerpo(o, 4, muro, piso, doble, false);
                    p.dos_aguas(o, 5, muro, if e(3) == 0 { TEJUELA_ROJA } else { TEJUELA }, false);
                    p.alero(puerta, doble, z0, TEJUELA);
                    for x in [puerta, puerta + 1] { for y in [6, 7] { p.m(x, y, z0, F::Ventanal, 1, 0); p.m(x, y, z1, F::Ventanal, 1, 2); } }
                    for d in 0..doble { p.p(puerta + d, 0, z0 - 1, LAJA); } p.p(x0, 1, z0 - 1, CHILCO); p.p(x1, 1, z0 - 1, CHILCO); for x in vanos(x0, x1, doble) { p.m(x, 1, z0 - 1, F::Macetero, flor % 6, 0); }
                    4
                }
                // Patagonia: tinglado pintado, techo de lata de color, ventanas con postigos y altillo.
                Zona::Patagonia => {
                    let muro = tinglados[e(6) as usize];
                    p.cuerpo(o, 4, muro, piso, doble, false);
                    p.dos_aguas(o, 5, muro, latas[if muro == TINGLADO_ROJO { 1 } else { e(3) as usize }], false);
                    p.alero(puerta, doble, z0, CALAMINA);
                    for x in [puerta, puerta + 1] { p.m(x, 6, z0, F::Ventanal, 6, 0); p.m(x, 6, z1, F::Ventanal, 6, 2); }
                    let mat = if muro == TINGLADO_CELESTE { 6 } else { 7 };
                    for x in vanos(x0, x1, doble) { p.m(x, 1, z0 - 1, F::Macetero, flor % 6, 0); for y in [2, 3] { let b = muebles::nuevo(mueble(F::Trampilla, mat), 0); let x = if x < puerta { x - 1 } else { x + 1 }; p.q(x, y, z0 - 1, con_estado(b, estado(b) | muebles::ACTIVO)); } }
                    4
                }
            };
            casa(p, a, o, alto);
            if zona != Zona::Norte { let tope = if zona == Zona::Centro { 8 } else { 10 }; for y in 4..tope { p.p(x1 - 1, y, z0 + 2, LADRILLO); } p.m(x1 - 1, tope, z0 + 2, F::Losa, 4, 0); }
        }
        Tipo::Palafito => {
            let muro = colores[e(5) as usize];
            for x in (x0..=x1).step_by(2) { for z in (z0..=z1).step_by(3) { for y in -9..0 { p.p(x, y, z, TRONCO_ALERCE); } } }
            p.caja([x0 - 1, 0, z0], [x1 + 2, 0, z1], TABLAS_ALERCE);
            p.cuerpo(o, 4, muro, TABLAS_ALERCE, 1, true);
            p.dos_aguas(o, 5, muro, techo, true);
            casa(p, a, o, 4);
        }
        Tipo::Iglesia => {
            let c = if zona == Zona::Centro { *o } else { Obra { x: x0 + 4, z: z0 + 4, w: 9, d: 14, ..*o } };
            let (muro, te) = match zona { Zona::Norte => (ENCALADO, PAJA), Zona::Centro => (ESTUCO_AMARILLO, TEJA), Zona::Sur => ([TEJUELA_AMARILLA, TEJUELA_AZUL][e(2) as usize], TEJUELA), Zona::Patagonia => (TINGLADO_BLANCO, ZINC_ROJO) };
            p.cuerpo(&c, 6, muro, piso, 3, false);
            p.dos_aguas(&c, 7, muro, te, false);
            // altar, bancas y torre
            let m = c.x + c.w / 2;
            for x in m - 1..=m + 1 { p.m(x, 1, c.z + c.d - 3, F::Mesa, 3, 0); } for x in [m - 1, m + 1] { p.m(x, 2, c.z + c.d - 3, F::Vela, 0, 0); } p.p(m, 2, c.z + c.d - 3, COPIHUE); p.m(c.x + 1, 1, c.z + 1, F::Piano, 2, 1);
            for z in c.z + 1..c.z + c.d - 3 { p.m(m, 1, z, F::Alfombra, 0, 0); }
            for z in (c.z + 4..c.z + c.d - 4).step_by(2) { for x in c.x + 1..c.x + c.w - 1 { if (x - m).abs() > 0 { p.m(x, 1, z, F::Banca, 2, 0); } } }
            let cruz = |p: &mut Pon, x: i32, y: i32, z: i32| { for k in 0..4 { p.p(x, y + k, z, TRONCO_ALERCE); } p.p(x - 1, y + 2, z, TRONCO_ALERCE); p.p(x + 1, y + 2, z, TRONCO_ALERCE); };
            if zona == Zona::Norte { // torre aparte y muro del atrio, como en los pueblos del altiplano
                let t = Obra { x: x0, z: z0 + 4, w: 4, d: 4, ..*o };
                p.caja([t.x, 1, t.z], [t.x + 3, 6, t.z + 3], PIRCA); p.caja([t.x, 7, t.z], [t.x + 3, 9, t.z + 3], ENCALADO);
                for (x, z) in [(1, 0), (2, 0), (1, 3), (2, 3), (0, 1), (0, 2), (3, 1), (3, 2)] { p.p(t.x + x, 8, t.z + z, AIRE); } p.m(t.x + 1, 9, t.z + 1, F::Campana, 0, 0); p.caja([t.x, 10, t.z], [t.x + 3, 10, t.z + 3], PAJA); p.caja([t.x + 1, 11, t.z + 1], [t.x + 2, 11, t.z + 2], ENCALADO);
                p.caja([x0 - 1, 1, z0], [x1 + 1, 2, z0], ENCALADO); p.caja([m - 1, 1, z0], [m + 1, 2, z0], AIRE); p.caja([m - 2, 3, z0], [m + 2, 3, z0], ENCALADO);
                cruz(p, m, 13, c.z);
            } else {
                let h = if zona == Zona::Centro { 15 } else { 14 };
                // pórtico con arcos y torre central sobre la entrada
                for x in [c.x, m - 2, m + 2, c.x + c.w - 1] { p.caja([x, 1, c.z - 3], [x, 4, c.z - 3], if zona == Zona::Sur { TRONCO_ALERCE } else { muro }); }
                p.caja([c.x, 0, c.z - 3], [c.x + c.w - 1, 0, c.z - 1], piso); p.caja([c.x, 5, c.z - 3], [c.x + c.w - 1, 5, c.z - 1], te);
                p.caja([m - 2, 6, c.z - 2], [m + 2, h - 2, c.z + 2], muro); p.caja([m - 1, h - 5, c.z - 1], [m + 1, h - 3, c.z + 1], AIRE);
                for d in [-2, 2] { p.caja([m - 1, h - 5, c.z + d], [m + 1, h - 3, c.z + d], AIRE); p.caja([m + d, h - 5, c.z - 1], [m + d, h - 3, c.z + 1], AIRE); }
                p.m(m, h - 3, c.z, F::Campana, 0, 0);
                p.chapitel(m, h - 1, c.z, 3, te);
                cruz(p, m, h + 7, c.z);
            }
        }
        Tipo::Municipalidad => {
            let c = achicar(16, 11);
            p.cuerpo(&c, 8, publico, piso, 2, false);
            p.caja([c.x + 1, 4, c.z + 1], [c.x + c.w - 2, 4, c.z + c.d - 2], TABLAS_ULMO); p.caja([c.x + 2, 4, c.z + c.d - 2], [c.x + 4, 4, c.z + c.d - 2], AIRE); // solo sobre los peldaños: arriba queda piso al lado
            for k in 0..4 { p.m(c.x + 4 - k, 1 + k, c.z + c.d - 2, F::Peldano, 2, 1); }
            for x in [c.x + 7, c.x + 10, c.x + 13] { p.m(x, 1, c.z + 6, F::Escritorio, 2, 2); p.m(x, 1, c.z + 5, F::Silla, 2, 2); p.prendido(x, 2, c.z + 6, F::Computador, 0, 0); p.m(x, 1, c.z + 8, F::Silla, 2, 0); }
            for x in [c.x + 1, c.x + 2] { p.m(x, 1, c.z + 1, F::Banca, 2, 2); } for x in c.x + 11..c.x + 14 { p.m(x, 1, c.z + 1, F::Estante, 2, 2); }
            p.m(c.x + c.w - 2, 1, c.z + 3, F::Basurero, 1, 0); p.m(c.x + 5, 1, c.z + 1, F::Macetero, 0, 0); p.m(c.x + c.w - 2, 1, c.z + c.d - 2, F::RelojPie, 2, 3);
            for (i, x) in (c.x + 5..c.x + 14).step_by(2).enumerate() { p.m(x, 6, c.z + c.d - 2, F::Cuadro, i as u16 % 6, 0); p.m(x, 5, c.z + 6, F::Mesa, 2, 0); p.m(x + 1, 5, c.z + 6, F::Mesa, 2, 0); p.m(x, 5, c.z + 5, F::Silla, 2, 2); p.m(x, 5, c.z + 7, F::Silla, 2, 0); }
            if zona == Zona::Norte { p.caja([c.x, 9, c.z], [c.x + c.w - 1, 9, c.z + c.d - 1], PAJA); } else { p.dos_aguas(&c, 9, publico, techo, true); }
            for x in (c.x..c.x + c.w).step_by(5) { p.caja([x, 1, c.z - 2], [x, 3, c.z - 2], SILLAR); } p.caja([c.x, 4, c.z - 2], [c.x + c.w - 1, 4, c.z - 1], SILLAR);
            for x in [c.x + 7, c.x + 8] { p.p(x, 7, c.z, LAPIS); }
            p.bandera(c.x + 1, c.z - 3);
        }
        Tipo::Carabineros => {
            let c = achicar(12, 9);
            p.cuerpo(&c, 4, ESTUCO_BLANCO, piso, 1, false);
            // franja verde y garita
            for y in [1, 4] { for x in c.x..c.x + c.w { for z in [c.z, c.z + c.d - 1] { if !(y == 1 && z == c.z && (x - c.x - 5).abs() < 2) { p.p(x, y, z, TINGLADO_VERDE); } } } for z in c.z..c.z + c.d { p.p(c.x, y, z, TINGLADO_VERDE); p.p(c.x + c.w - 1, y, z, TINGLADO_VERDE); } }
            p.dos_aguas(&c, 5, ESTUCO_BLANCO, CALAMINA, true);
            for x in [c.x + 3, c.x + 4] { p.m(x, 1, c.z + 4, F::Meson, 1, 0); } p.m(c.x + 3, 2, c.z + 4, F::Radio, 1, 0); p.m(c.x + 4, 1, c.z + 5, F::Silla, 1, 0); p.m(c.x + 1, 1, c.z + 1, F::Banca, 1, 2); p.m(c.x + 2, 1, c.z + 1, F::Banca, 1, 2);
            p.m(c.x + c.w - 2, 1, c.z + c.d - 3, F::Cama, 3, 0); p.m(c.x + c.w - 4, 1, c.z + c.d - 3, F::Cama, 3, 0); p.m(c.x + c.w - 3, 1, c.z + c.d - 2, F::Velador, 1, 0); p.m(c.x + 1, 1, c.z + c.d - 2, F::Ropero, 1, 0); p.m(c.x + 2, 1, c.z + c.d - 2, F::Estante, 1, 0); p.m(c.x + c.w - 2, 1, c.z + 1, F::Bosca, 1, 2); p.m(c.x + c.w - 3, 1, c.z + 1, F::Hervidor, 0, 2);
            p.bandera(c.x + c.w - 1, c.z - 2);
        }
        Tipo::Bomberos => {
            let c = achicar(12, 11);
            p.cuerpo(&c, 6, TINGLADO_ROJO, VEREDA, 1, false);
            for x in [c.x + 1, c.x + 6] { p.caja([x, 1, c.z], [x + 4, 4, c.z], AIRE); }
            p.caja([c.x, 5, c.z], [c.x + c.w - 1, 5, c.z], ZINC_BLANCO); p.caja([c.x, 7, c.z], [c.x + c.w - 1, 7, c.z + c.d - 1], CALAMINA);
            // carro bomba
            p.caja([c.x + 2, 1, c.z + 2], [c.x + 4, 1, c.z + 7], ASFALTO); p.caja([c.x + 2, 2, c.z + 2], [c.x + 4, 3, c.z + 7], ZINC_ROJO); p.caja([c.x + 2, 3, c.z + 2], [c.x + 4, 3, c.z + 2], VENTANA); p.p(c.x + 3, 4, c.z + 3, FAROL); for z in c.z + 4..=c.z + 7 { p.m(c.x + 3, 4, z, F::Repisa, 1, 1); } for y in 7..14 { p.m(c.x + c.w - 2, y, c.z + c.d - 4, F::Escala, 1, 0); }
            for z in [c.z + 3, c.z + 5] { p.m(c.x + c.w - 2, 1, z, F::Ropero, 0, 3); } p.m(c.x + c.w - 2, 1, c.z + 7, F::Banca, 0, 3); p.m(c.x + 7, 1, c.z + c.d - 3, F::Cama, 0, 0); p.m(c.x + 9, 1, c.z + c.d - 3, F::Cama, 0, 0); p.m(c.x + 1, 1, c.z + c.d - 2, F::CocinaGas, 2, 0); p.m(c.x + 2, 1, c.z + c.d - 2, F::Meson, 0, 0); p.m(c.x + 2, 2, c.z + c.d - 2, F::Hervidor, 2, 0); p.m(c.x + 3, 1, c.z + c.d - 2, F::Refrigerador, 2, 0);
            // torre para secar mangueras, con la sirena
            p.caja([c.x + c.w - 3, 7, c.z + c.d - 3], [c.x + c.w - 1, 13, c.z + c.d - 1], TINGLADO_ROJO); p.chapitel(c.x + c.w - 2, 14, c.z + c.d - 2, 1, CALAMINA);
        }
        Tipo::Liceo => {
            // pabellón en L de dos pisos alrededor del patio
            let (w, d) = (o.w, o.d.min(22));
            let muro = if zona == Zona::Centro { LADRILLO } else { publico };
            let a1 = Obra { x: x0, z: z0 + d - 8, w, d: 8, ..*o };
            let a2 = Obra { x: x0, z: z0, w: 7, d: d - 7, ..*o };
            for c in [a2, a1] { p.cuerpo(&c, 7, muro, piso, 1, c.w == 7); p.caja([c.x + 1, 4, c.z + 1], [c.x + c.w - 2, 4, c.z + c.d - 2], TABLAS_LENGA); }
            // una escalera por pabellón, y salas arriba
            p.caja([x1 - 5, 4, z0 + d - 2], [x1 - 2, 4, z0 + d - 2], AIRE); for k in 0..4 { p.m(x1 - 2 - k, 1 + k, z0 + d - 2, F::Peldano, 2, 1); }
            p.caja([x0 + 1, 4, z0 + 2], [x0 + 1, 4, z0 + 5], AIRE); for k in 0..4 { p.m(x0 + 1, 1 + k, z0 + 5 - k, F::Peldano, 2, 2); }
            for x in (x0 + 3..x1 - 6).step_by(3) { p.m(x, 5, a1.z + 3, F::Mesa, 1, 0); p.m(x, 5, a1.z + 2, F::Silla, 1, 2); } for x in x0 + 5..x0 + 8 { p.m(x, 6, z0 + d - 2, F::Pizarron, 0, 0); } for z in z0 + 7..z0 + 11 { p.m(x0 + 1, 5, z, F::Estante, 1, 1); }
            p.caja([x0, 8, z0], [x0 + 6, 8, z0 + d - 1], CALAMINA); p.caja([x0, 8, a1.z], [x1, 8, a1.z + 7], CALAMINA);
            p.caja([x0 + 7, 0, z0], [x1, 0, a1.z - 1], VEREDA); let m = (x0 + 7 + x1) / 2; p.caja([m, 1, a1.z], [m, 2, a1.z], AIRE);
            for x in (x0 + 3..x1).step_by(3) { for z in [a1.z + 2, a1.z + 4] { if x == (a1.x * 2 + a1.w - 1) / 2 { continue; } p.m(x, 1, z, F::Mesa, 1, 0); p.m(x, 1, z - 1, F::Silla, 1, 2); } } for x in x0 + 5..x0 + 9 { p.m(x, 2, z0 + d - 2, F::Pizarron, 0, 0); } p.m(x0 + 10, 1, z0 + d - 3, F::Escritorio, 1, 0); p.m(x0 + 10, 1, z0 + d - 2, F::Silla, 1, 0);
            for z in [z0 + 8, z0 + 11] { p.m(x0 + 2, 1, z, F::Mesa, 1, 0); p.m(x0 + 3, 1, z, F::Mesa, 1, 0); p.prendido(x0 + 2, 2, z, F::Computador, 0, 0); p.m(x0 + 2, 1, z - 1, F::Silla, 1, 2); p.m(x0 + 3, 1, z - 1, F::Silla, 1, 2); } p.m(x0 + 4, 1, z0 + 2, F::Bombo, 0, 0); p.m(x0 + 4, 1, z0 + 1, F::Guitarra, 0, 2);
            p.bandera(x1 - 4, z0 + 1); p.caja([x0 + 7, 1, z0], [x1, 1, z0], CERCO); p.caja([m, 1, z0], [m + 1, 1, z0], AIRE);
        }
        Tipo::Posta => {
            let c = achicar(12, 9);
            p.cuerpo(&c, 4, ESTUCO_BLANCO, BALDOSA, 1, false); p.dos_aguas(&c, 5, ESTUCO_BLANCO, if zona == Zona::Centro { TEJA } else { CALAMINA }, true); p.alero((c.x * 2 + c.w - 1) / 2, 1, c.z, CALAMINA); for y in 1..3 { p.m(c.x + 1, y, c.z - 2, F::Cerco, 5, 0); }
            for x in [2, 5, 8] { p.m(c.x + x, 1, c.z + c.d - 3, F::Cama, 5, 0); p.m(c.x + x + 1, 1, c.z + c.d - 2, F::Velador, 0, 0); p.m(c.x + x + 1, 2, c.z + c.d - 2, F::LamparaMesa, 0, 0); p.m(c.x + x + 1, 1, c.z + c.d - 3, F::Cortina, 5, 1); }
            p.m(c.x + 2, 1, c.z + 2, F::Escritorio, 0, 0); p.prendido(c.x + 2, 2, c.z + 2, F::Computador, 0, 0); p.m(c.x + 2, 1, c.z + 3, F::Silla, 0, 0); p.m(c.x + c.w - 2, 1, c.z + 2, F::Lavamanos, 0, 3); p.m(c.x + c.w - 2, 2, c.z + 3, F::Espejo, 0, 3); p.m(c.x + c.w - 2, 1, c.z + 4, F::Ropero, 0, 3); for x in [c.x + 7, c.x + 8] { p.m(x, 1, c.z + 1, F::Banca, 0, 2); }
            for (x, y) in [(1, 3), (1, 4), (1, 5), (0, 4), (2, 4)] { p.p(c.x + x, y, c.z - 2, ESTUCO_CELESTE); }
        }
        Tipo::Almacen => {
            let c = achicar(10, 8);
            let muro = if zona == Zona::Norte { ADOBE } else { TINGLADO_AMARILLO };
            p.cuerpo(&c, 4, muro, piso, 2, false); if zona == Zona::Norte { p.caja([c.x, 5, c.z], [c.x + c.w - 1, 5, c.z + c.d - 1], PAJA); } else { p.dos_aguas(&c, 5, muro, techo, true); }
            for x in c.x..c.x + c.w { p.m(x, 4, c.z - 1, F::Tejado, if x % 2 == 0 { 6 } else { 3 }, 0); }
            for i in 0..5 { p.m(c.x + 1 + i, 1, c.z + c.d - 2, if i % 2 == 0 { F::Barril } else { F::Baul }, i as u16 % 4, 0); p.m(c.x + 1 + i, 2, c.z + c.d - 2, F::Repisa, 1, 0); }
            for i in 0..3 { p.m(c.x + 1 + i, 1, c.z + 3, F::Meson, 1, 0); } p.m(c.x + 1, 2, c.z + 3, F::Frutera, 1, 0); p.prendido(c.x + 2, 2, c.z + 3, F::Radio, 1, 0); p.p(c.x + 3, 2, c.z + 3, PAN); p.m(c.x + c.w - 2, 1, c.z + c.d - 2, F::Refrigerador, 0, 0); p.m(c.x + c.w - 3, 1, c.z + c.d - 2, F::Refrigerador, 2, 0); p.m(c.x + c.w - 2, 1, c.z + 2, F::Barril, 0, 0);
        }
        Tipo::Plaza => {
            let q = match zona { Zona::Norte => GREDA_CLARA, Zona::Centro => BALDOSA, _ => VEREDA };
            p.caja([x0, 0, z0], [x1, 0, z1], if zona == Zona::Norte { TIERRA } else { PASTO });
            for k in -(o.w.max(o.d))..=o.w.max(o.d) { for t in 0..2 { if k.abs() <= o.d / 2 { p.p(mx + t, 0, mz + k, q); } if k.abs() <= o.w / 2 { p.p(mx + k, 0, mz + t, q); } } }
            p.caja([x0, 0, z0], [x1, 0, z0], q); p.caja([x0, 0, z1], [x1, 0, z1], q); p.caja([x0, 0, z0], [x0, 0, z1], q); p.caja([x1, 0, z0], [x1, 0, z1], q);
            // odeón al centro
            for z in -4..=4i32 { for x in -4..=4i32 { let r = x * x + z * z; if r <= 18 { p.p(mx + x, 0, mz + z, q); } if r <= 12 { p.p(mx + x, 1, mz + z, SILLAR); } if r <= 14 { p.p(mx + x, 5, mz + z, techo); } if r <= 5 { p.p(mx + x, 6, mz + z, techo); } } }
            for (x, z) in [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2)] { p.caja([mx + x, 2, mz + z], [mx + x, 4, mz + z], CERCO); } p.m(mx, 4, mz, F::LamparaTecho, 0, 0);
            for (x, z, g) in [(0, -4, 0), (4, 0, 1), (0, 4, 2), (-4, 0, 3)] { p.m(mx + x, 1, mz + z, F::Peldano, 9, g); }
            let (tr, ho) = match zona { Zona::Norte => (TRONCO_QUILLAY, HOJAS_ESPINO), Zona::Centro => (TRONCO_ULMO, HOJAS_ULMO), Zona::Sur => (TRONCO_ARRAYAN, HOJAS_ARRAYAN), Zona::Patagonia => (TRONCO_LENGA, HOJAS_LENGA) };
            for (x, z) in [(x0 + 3, z0 + 3), (x1 - 3, z0 + 3), (x0 + 3, z1 - 3), (x1 - 3, z1 - 3)] { p.arbol(x, z, 5, 2, tr, ho); p.m(x + 2, 1, z, F::Banca, 3, if z < mz { 2 } else { 0 }); p.m(x + 3, 1, z, F::Banca, 3, if z < mz { 2 } else { 0 }); } p.m(x0 + 2, 1, mz - 1, F::Basurero, 1, 0); p.m(mx, 2, mz + 1, F::Guitarra, 0, 0); p.m(mx - 1, 2, mz, F::Bombo, 1, 0);
            if zona == Zona::Centro { for z in [mz - 8, mz + 8] { for x in [x0 + 3, x1 - 3] { p.arbol(x, z, 9, 2, TRONCO_PALMA, HOJAS_PALMA); } } }
            for (x, z) in [(x0 + 1, mz + 3), (x1 - 1, mz - 2)] { p.faro(x, z); p.p(x, 1, z + 2, if zona == Zona::Sur { COPIHUE } else { SUSPIRO }); }
        }
        Tipo::Fabrica => { // textil de ladrillo con techo en dientes de sierra y chimenea
            p.cuerpo(o, 7, LADRILLO, VEREDA, 3, false);
            for z in z0..=z1 { let k = (z - z0) % 6; p.caja([x0, 8, z], [x1, 8 + k / 2, z], if k == 5 { VENTANA } else { CALAMINA }); }
            for z in (z0 + 4..z1 - 3).step_by(5) { for x in (x0 + 3..x1 - 2).step_by(5) { p.m(x, 1, z, F::Telar, 1, 0); p.m(x + 1, 1, z, F::Telar, 1, 0); p.m(x, 1, z - 1, F::Piso, 1, 0); p.p(x + 2, 1, z, if (x + z) % 2 == 0 { TELAR_ROJO } else { TELAR_GRIS }); } }
            p.caja([x1 - 3, 1, z0 + 2], [x1 - 1, 24, z0 + 4], LADRILLO); p.caja([x1 - 2, 1, z0 + 3], [x1 - 2, 24, z0 + 3], AIRE); p.caja([x1 - 3, 22, z0 + 2], [x1 - 1, 22, z0 + 2], ENCALADO);
        }
        Tipo::Estacion => {
            p.caja([x0 - 1, 0, z0 - 6], [x0 + 1, 1, z1 + 6], VEREDA);
            for z in (z0 - 5..=z1 + 5).step_by(4) { p.p(x0 - 1, 1, z, ZINC_AMARILLO); p.m(x0 + 1, 2, z + 1, F::Banca, 3, 3); p.m(x0 + 1, 2, z + 2, F::Banca, 3, 3); p.caja([x0 + 1, 2, z], [x0 + 1, 4, z], CERCO); }
            p.caja([x0 - 1, 5, z0 - 6], [x0 + 2, 5, z1 + 6], CALAMINA);
            let c = Obra { x: x0 + 2, w: o.w - 1, ..*o };
            p.cuerpo(&c, 5, TINGLADO_CELESTE, TABLAS_ULMO, 1, true); p.dos_aguas(&c, 6, TINGLADO_CELESTE, techo, false); p.caja([c.x, 2, mz], [c.x, 3, mz + 1], AIRE);
            // tren detenido en el andén
            for t in 0..2 { let z = z0 - 8 + t * 14; p.caja([2, 2, z], [4, 2, z + 12], ASFALTO); p.caja([2, 3, z], [4, 3, z + 12], LAPIS); p.caja([2, 4, z], [4, 4, z + 12], VENTANA); p.caja([2, 5, z], [4, 5, z + 12], ZINC_BLANCO); p.caja([3, 3, z + 1], [3, 4, z + 11], AIRE); p.caja([4, 3, z + 5], [4, 4, z + 6], AIRE); }
        }
        Tipo::Huerta => {
            // lo que se siembra en cada zona: (trigo, choclo, papa, tomate, zapallo, poroto, ají, frutilla, quínoa)
            let cult: &[u16] = match zona { Zona::Norte => if a.altiplano { &[8, 2] } else { &[3, 1, 6] }, Zona::Centro => &[1, 3, 4, 5, 0], Zona::Sur => &[2, 0, 7, 2], Zona::Patagonia => &[2, 7] };
            let parra = zona == Zona::Centro && o.d <= 4;
            if o.d > 4 { let m = if zona == Zona::Norte { PIRCA } else { CERCO }; for (a, c) in [([x0, 1, z0], [x1, 1, z0]), ([x0, 1, z1], [x1, 1, z1]), ([x0, 1, z0], [x0, 1, z1]), ([x1, 1, z0], [x1, 1, z1])] { p.caja(a, c, m); } for x in [mx, mx + 1] { p.m(x, 1, z0, F::Porton, 1, 0); } }
            for z in z0 + 1..z1.max(z0 + 2) { for x in x0 + 1..x1 { p.p(x, 0, z, TIERRA); if (x - x0) % 3 != 0 { if parra { p.p(x, 1, z, PARRA); } else { let m = cult[((z - z0) / 3) as usize % cult.len()]; p.p(x, 1, z, muebles::en_etapa(mueble(F::Mata, m), if (x * 5 + z * 7).rem_euclid(6) == 0 { 2 } else { 3 })); } } else if (z - z0) % 6 == 3 && !parra { p.p(x, 0, z, AGUA); } } }
        }
        Tipo::Corral => {
            let m = if zona == Zona::Norte { PIRCA } else { CERCO };
            for (a, c) in [([x0, 1, z0], [x1, 1, z0]), ([x0, 1, z1], [x1, 1, z1]), ([x0, 1, z0], [x0, 1, z1]), ([x1, 1, z0], [x1, 1, z1])] { p.caja(a, c, m); } for x in [mx, mx + 1] { p.m(x, 1, z0, F::Porton, 1, 0); }
            for x in [x1 - 4, x1 - 3] { p.m(x, 1, z0 + 4, F::Comedero, 1, 0); } p.m(x1 - 2, 1, z1 - 2, F::Nido, 1, 0); p.m(x1 - 4, 1, z1 - 2, F::Nido, 1, 0); p.m(x0 + 1, 1, z0 + 1, F::Barril, 1, 0);
            let c = Obra { x: x0 + 2, z: z1 - 6, w: 9, d: 6, ..*o };
            p.cuerpo(&c, 3, if zona == Zona::Norte { ADOBE } else { TABLAS_LENGA }, PAJA, 2, false); if zona == Zona::Norte { p.caja([c.x, 4, c.z], [c.x + 8, 4, c.z + 5], techo); } else { p.dos_aguas(&c, 4, TABLAS_LENGA, techo, true); }
        }
        Tipo::Cancha => {
            p.caja([x0, 0, z0], [x1, 0, z1], if zona == Zona::Norte { TIERRA } else { PASTO }); p.caja([x0 + 1, 0, mz], [x1 - 1, 0, mz], SAL); for x in [x0 + 1, x1 - 1] { p.caja([x, 0, z0 + 1], [x, 0, z1 - 1], SAL); } for z in [z0 + 1, z1 - 1] { p.caja([x0 + 1, 0, z], [x1 - 1, 0, z], SAL); } for (z, d) in [(z0 + 5, -1), (z1 - 5, 1)] { p.caja([mx - 4, 0, z], [mx + 5, 0, z], SAL); for k in 1..4 { p.p(mx - 4, 0, z + d * k, SAL); p.p(mx + 5, 0, z + d * k, SAL); } }
            for z in [z0 + 1, z1 - 1] { p.caja([mx - 2, 1, z], [mx - 2, 3, z], ZINC_BLANCO); p.caja([mx + 3, 1, z], [mx + 3, 3, z], ZINC_BLANCO); p.caja([mx - 2, 3, z], [mx + 3, 3, z], ZINC_BLANCO); }
        }
        Tipo::Muelle => {
            p.caja([x0, 0, z0], [x1, 0, z1], TABLAS_ALERCE);
            for x in (x0..=x1).step_by(5) { for z in [z0, z1] { for y in -10..0 { p.p(x, y, z, TRONCO_ALERCE); } p.p(x, 1, z, CERCO); } }
            let (x, z, y) = (x0 + 4, z1 + 3, MAR + 1 - a.y); // lancha amarilla flotando
            p.caja([x, y - 1, z], [x + 7, y, z + 2], ZINC_AMARILLO); p.caja([x + 1, y, z + 1], [x + 6, y, z + 1], AIRE); p.caja([x + 1, y + 1, z], [x + 3, y + 2, z + 2], ZINC_ROJO); p.p(x + 3, y + 2, z + 1, VENTANA);
        }
        Tipo::Garita => {
            p.cuerpo(o, 3, ESTUCO_BLANCO, BALDOSA, 1, false); p.caja([x0 - 1, 4, z0 - 1], [x1 + 1, 4, z1 + 1], SILLAR);
            p.m(x1 - 1, 1, z1 - 1, F::Escritorio, 0, 3); p.prendido(x1 - 1, 2, z1 - 1, F::Televisor, 0, 3); p.m(x0 + 1, 1, z1 - 1, F::Silla, 0, 1);
        }
        Tipo::Mansion => mansion(p, a, o),
        Tipo::Antena => { // cumbre del cerro: torre roja y blanca, y mirador
            p.caja([x0 - 4, 36, z0 - 4], [x1 + 4, 36, z1 + 4], RIPIO);
            for y in 37..60 { let q = if y / 4 % 2 == 0 { ZINC_ROJO } else { ZINC_BLANCO }; let r = if y < 48 { 1 } else { 0 }; if r == 0 { p.p(mx, y, mz, q); } else { for (x, z) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { p.p(mx + x, y, mz + z, q); } if y % 4 == 0 { p.caja([mx - 1, y, mz - 1], [mx + 1, y, mz + 1], q); } } }
            p.p(mx, 60, mz, FAROL);
            p.caja([x0 - 4, 37, z0 - 4], [x0 - 4, 37, z1 + 4], CERCO); p.m(x0 - 2, 37, mz, F::Banca, 3, 3);
        }
    }
}
/// Casa moderna de dos pisos, con ventanales, piscina, auto del año y ni un libro abierto.
fn mansion(p: &mut Pon, a: &Aldea, o: &Obra) {
    let (x0, z0, x1, z1) = (o.x, o.z, o.x + o.w - 1, o.z + o.d - 1);
    let mx = (x0 + x1) / 2;
    let e = |k: u32, n: u64| (o.s >> k) % n;
    // el estilo depende de la posición y del sorteo: dos vecinas nunca salen iguales
    let estilo = ((a.x / 7 + a.z / 5).rem_euclid(4) as u64 + (o.x > 0) as u64 + 2 * (o.z > BZ0 + 30) as u64) % 4;
    let grande = o.w > 19;
    let fondo = if grande { 9 } else { 7 }; // antejardín
    let (muro, piso, losa) = [(ESTUCO_BLANCO, BALDOSA, TABLAS_ULMO), (LADRILLO, BALDOSA, TABLAS_ALERCE), ([ESTUCO_CREMA, ESTUCO_AMARILLO][e(23, 2) as usize], TABLAS_ULMO, TABLAS_ULMO), (TINGLADO_NATURAL, TABLAS_LENGA, TABLAS_LENGA)][estilo as usize];
    p.cuerpo(o, 8, muro, piso, 2, false);
    p.caja([x0 + 1, 4, z0 + 1], [x1 - 1, 4, z1 - 1], losa);
    let baranda = |p: &mut Pon, a: [i32; 2], b: [i32; 2], y: i32, f: F, m: u16| { for z in a[1]..=b[1] { for x in a[0]..=b[0] { if x == a[0] || x == b[0] || z == a[1] { p.m(x, y, z, f, m, 0); } } } };
    match estilo {
        0 => { // moderna: cajas blancas corridas, madera, vidrio de muro a muro y terraza arriba
            p.caja([x0, 9, z0], [x1, 9, z1], SILLAR); for x in x0..=x1 { p.m(x, 10, z0, F::Panel, 0, 0); p.m(x, 10, z1, F::Panel, 0, 0); } for z in z0 + 1..z1 { p.m(x0, 10, z, F::Panel, 0, 0); p.m(x1, 10, z, F::Panel, 0, 0); }
            for (a, b) in [(x0 + 2, mx - 3), (mx + 4, x1 - 2)] { p.caja([a, 1, z0], [b, 3, z0], VIDRIO); p.caja([a, 5, z0], [b, 7, z0], VIDRIO); }
            p.caja([mx - 1, 4, z0], [mx + 2, 8, z0], TABLAS_ULMO); p.caja([mx, 5, z0], [mx + 1, 7, z0], VIDRIO); p.caja([x0, 4, z0], [mx - 2, 4, z0], SILLAR); p.caja([mx + 3, 4, z0], [x1, 4, z0], SILLAR);
            // el segundo piso vuela sobre el jardín, apoyado en dos pilares finos
            p.caja([x0, 4, z0 - 3], [mx - 2, 4, z0 - 1], SILLAR); p.caja([x0, 9, z0 - 3], [mx - 2, 9, z0 - 1], SILLAR); for y in 5..=8 { p.p(x0, y, z0 - 3, SILLAR); p.p(mx - 2, y, z0 - 3, SILLAR); }
            for y in 1..=3 { p.m(x0, y, z0 - 3, F::Cerco, 5, 0); p.m(mx - 2, y, z0 - 3, F::Cerco, 5, 0); }
            baranda(p, [x0 + 1, z0 - 3], [mx - 3, z0 - 1], 5, F::Panel, 0); p.caja([x0 + 3, 5, z0], [x0 + 3, 6, z0], AIRE); p.m(x0 + 3, 5, z0, F::Puerta, 5, 0);
            for (x, z) in [(x0 + 5, z0 - 2), (mx - 4, z0 - 2)] { p.m(x, 5, z, F::Sillon, 0, 0); }
            for x in (mx + 4..x1).step_by(2) { p.caja([x, 5, z0 - 1], [x, 8, z0 - 1], CERCO); } // celosía de madera
            // pérgola y sala al aire libre en la azotea
            for (x, z) in [(mx + 3, z0 + 3), (x1 - 2, z0 + 3), (mx + 3, z1 - 3), (x1 - 2, z1 - 3)] { p.caja([x, 10, z], [x, 12, z], CERCO); } for x in (mx + 3..=x1 - 2).step_by(2) { for z in z0 + 3..=z1 - 3 { p.m(x, 13, z, F::Losa, 1, 0); } }
            p.m(mx + 5, 10, z0 + 4, F::Sofa, 0, 0); p.m(mx + 6, 10, z0 + 4, F::Sofa, 0, 0); for x in [x0 + 2, x0 + 5, x0 + 8] { p.m(x, 10, z0 + 2, F::Macetero, (x & 3) as u16, 0); }
            p.caja([mx - 1, 0, z0 - fondo], [mx + 2, 0, z0 - 1], LAJA);
        }
        1 => { // georgiana: ladrillo, columnas blancas de dos pisos, frontón y dos chimeneas
            p.dos_aguas(o, 9, LADRILLO, TEJUELA, true);
            for x in x0..=x1 { p.p(x, 4, z0, ESTUCO_BLANCO); p.p(x, 8, z0, ESTUCO_BLANCO); }
            for x in [mx - 3, mx - 1, mx + 2, mx + 4] { p.caja([x, 1, z0 - 4], [x, 7, z0 - 4], ESTUCO_BLANCO); p.p(x, 1, z0 - 4, SILLAR); }
            p.caja([mx - 4, 8, z0 - 4], [mx + 5, 8, z0 - 1], ESTUCO_BLANCO); for k in 0..5 { p.caja([mx - 4 + k, 9 + k / 2, z0 - 4], [mx + 5 - k, 9 + k / 2, z0 - 1], if k % 2 == 0 { ESTUCO_BLANCO } else { SILLAR }); }
            p.caja([mx - 4, 0, z0 - 4], [mx + 5, 0, z0 - 1], BALDOSA); p.caja([mx - 1, 4, z0 - 3], [mx + 2, 4, z0 - 1], ESTUCO_BLANCO); baranda(p, [mx - 1, z0 - 3], [mx + 2, z0 - 1], 5, F::Cerco, 0); // balcón sobre la entrada
            p.m(mx, 3, z0 - 2, F::LamparaTecho, 0, 0);
            for x in [x0 + 1, x1 - 1] { p.caja([x, 9, z1 - 3], [x, 14, z1 - 2], LADRILLO); p.caja([x, 15, z1 - 3], [x, 15, z1 - 2], SILLAR); }
            for x in vanos(x0, x1, 2) { p.m(x, 1, z0 - 1, F::Macetero, 2, 0); }
            for k in 0..4 { for x in [mx - 2 - k, mx + 3 + k] { p.caja([x, 1, z0 - fondo], [x, 1, z0 - fondo], HOJAS_ULMO); } } p.caja([mx, 0, z0 - fondo], [mx + 1, 0, z0 - 5], LADRILLO);
        }
        2 => { // casona patronal: teja, corredor con pilares en los dos pisos y pileta
            p.dos_aguas(o, 9, muro, TEJA, true);
            p.caja([x0 - 1, 0, z0 - 4], [x1 + 1, 0, z0 - 1], BALDOSA); p.caja([x0 - 1, 4, z0 - 3], [x1 + 1, 4, z0 - 1], TABLAS_ULMO);
            for x in (x0 - 1..=x1 + 1).step_by(4).chain([x1 + 1]) { for y in 1..=3 { p.p(x, y, z0 - 3, TRONCO_QUILLAY); } for y in 5..=7 { p.m(x, y, z0 - 3, F::Cerco, 3, 0); } }
            baranda(p, [x0 - 1, z0 - 3], [x1 + 1, z0 - 1], 5, F::Cerco, 3);
            for z in z0 - 4..z0 { for x in x0 - 1..=x1 + 1 { let b = muebles::nuevo(mueble(F::Losa, 3), 0); p.p(x, 8, z, b); } }
            p.caja([mx + 5, 5, z0], [mx + 5, 6, z0], AIRE); p.m(mx + 5, 5, z0, F::Puerta, 3, 0);
            for (i, x) in (x0 + 1..x1).step_by(3).enumerate() { if (x - mx).abs() > 2 { p.m(x, 1, z0 - 1, if i % 2 == 0 { F::Macetero } else { F::Banca }, if i % 2 == 0 { (i % 6) as u16 } else { 3 }, 0); } p.m(x, 5, z0 - 1, F::Macetero, (i % 6) as u16, 0); }
            let pz = z0 - fondo + 1; p.caja([mx - 1, 0, pz - 1], [mx + 2, 0, z0 - 5], LAJA); p.caja([mx - 1, 1, pz - 1], [mx + 2, 1, pz + 1], SILLAR); p.caja([mx, 1, pz], [mx + 1, 1, pz], AGUA); p.p(mx, 1, pz, SILLAR); p.p(mx, 2, pz, SILLAR); p.p(mx, 3, pz, FAROL);
        }
        _ => { // refugio de montaña: tronco, piedra, techo empinado y un frontón entero de vidrio
            p.caja([x0, 1, z0], [x1, 1, z0], SILLAR); for x in [x0, mx - 3, mx + 4, x1] { p.caja([x, 1, z0], [x, 8, z0], TRONCO_ALERCE); p.caja([x, 1, z1], [x, 8, z1], TRONCO_ALERCE); } for z in [z0, z1] { for x in [x0, x1] { p.caja([x, 1, z], [x, 3, z], SILLAR); } }
            p.dos_aguas(o, 9, TINGLADO_NATURAL, CALAMINA, false);
            let alto = o.w / 4; p.caja([mx - 2, 5, z0], [mx + 3, 7, z0], VIDRIO); for k in 0..alto { let r = (4 - k * 2).max(0); p.caja([mx - r + 1, 9 + k, z0], [mx + r, 9 + k, z0], VIDRIO); }
            p.caja([x1 - 1, 9, z0 + 3], [x1, 15, z0 + 4], SILLAR); p.caja([x0 - 1, 0, z0 - 4], [x1 + 1, 0, z0 - 1], TABLAS_LENGA);
            for x in [mx - 2, mx + 3] { p.caja([x, 1, z0 - 3], [x, 3, z0 - 3], TRONCO_ALERCE); } p.caja([mx - 3, 4, z0 - 4], [mx + 4, 4, z0 - 1], TABLAS_LENGA); baranda(p, [mx - 3, z0 - 4], [mx + 4, z0 - 1], 5, F::Cerco, 2);
            p.m(x0 + 3, 1, z0 - 3, F::Fogon, 0, 0); for (x, g) in [(x0 + 1, 1), (x0 + 5, 3)] { p.m(x, 1, z0 - 3, F::Banca, 2, g); } p.caja([mx, 0, z0 - fondo], [mx + 1, 0, z0 - 5], LAJA);
            for (x, z) in [(x0 + 1, z0 - fondo + 1), (x1 - 4, z0 - fondo + 1)] { p.arbol(x, z, 5, 2, TRONCO_ARAUCARIA, HOJAS_ARAUCARIA); }
        }
    }
    // escalera al fondo
    p.caja([x1 - 5, 4, z1 - 1], [x1 - 2, 4, z1 - 1], AIRE); for k in 0..4 { p.m(x1 - 2 - k, 1 + k, z1 - 1, F::Peldano, 2, 1); }
    for x in [x0 + 5, mx + 4] { for y in [3, 7] { p.prendido(x, y, z0 + 4, F::LamparaTecho, 0, 0); } }
    // abajo: living enorme, piano que nadie toca y cocina con mesón
    for x in [x0 + 3, x0 + 4, x0 + 5] { p.m(x, 1, z0 + 5, F::Sofa, 0, 0); p.m(x, 1, z0 + 3, F::Alfombra, 0, 0); } p.m(x0 + 4, 1, z0 + 2, F::Mesa, 0, 0); p.prendido(x0 + 4, 2, z0 + 2, F::Televisor, 0, 2);
    p.m(x0 + 1, 1, z0 + 6, F::Bosca, 0, 1); p.m(x0 + 2, 1, z1 - 2, F::Piano, 0, 1); p.m(x0 + 3, 1, z1 - 2, F::Piso, 0, 0); for (i, x) in (x0 + 2..mx).step_by(2).enumerate() { p.m(x, 2, z1 - 1, F::Cuadro, i as u16 % 6, 0); }
    for k in 0..3 { p.m(x1 - 1, 1, z0 + 2 + k, F::Meson, 0, 3); p.m(x1 - 3, 1, z0 + 2 + k, F::Piso, 0, 0); } p.m(x1 - 1, 1, z0 + 5, F::CocinaGas, 1, 3); p.m(x1 - 1, 1, z0 + 6, F::Refrigerador, 1, 3); p.m(x1 - 1, 2, z0 + 3, F::Juguera, 1, 3); p.m(x1 - 1, 1, z0 + 7, F::Lavaplatos, 0, 3);
    for x in [mx + 3, mx + 4] { p.comedor(x, 1, z0 + 6, 2); } p.m(mx + 3, 2, z0 + 6, F::Frutera, 0, 0); p.m(mx - 2, 1, z0 + 1, F::RelojPie, 2, 2);
    // arriba: dormitorios separados por un tabique y baño con tina
    for (x, t) in [(x0 + 3, 0), (x0 + 8, 4)] { p.m(x, 5, z1 - 3, F::Cama, t, 0); p.m(x + 1, 5, z1 - 3, F::Cama, t, 0); p.m(x - 1, 5, z1 - 2, F::Velador, 0, 0); p.prendido(x - 1, 6, z1 - 2, F::LamparaMesa, 0, 0); p.m(x, 5, z1 - 5, F::Alfombra, t, 0); }
    p.caja([x0 + 6, 5, z1 - 4], [x0 + 6, 7, z1 - 1], ESTUCO_BLANCO);
    p.m(x0 + 1, 5, z0 + 3, F::Ropero, 0, 1); p.m(x0 + 1, 5, z0 + 5, F::Ropero, 0, 1); p.m(x1 - 1, 5, z0 + 2, F::Bano, 0, 3); p.m(x1 - 1, 5, z0 + 4, F::Lavamanos, 0, 3); p.m(x1 - 1, 6, z0 + 4, F::Espejo, 0, 3); p.m(x1 - 3, 5, z0 + 3, F::Tina, 0, 0); p.m(mx, 5, z0 + 3, F::Escritorio, 0, 0); p.prendido(mx, 6, z0 + 3, F::Computador, 0, 0);
    // afuera: camino a la calle, piscina con reposeras, auto y arbustos podados
    let (a, b) = if o.x < 0 { (mx, -2) } else { (4, mx) }; p.caja([a, 0, z0 - fondo], [b, 0, z0 - fondo], LAJA);
    if estilo < 2 {
        let px = x0 + if estilo == 0 { 1 } else { 0 }; let zp = z0 - fondo + 1;
        let ancho = if estilo == 1 { mx - 6 - px } else { 5 };
        p.caja([px - 1, 0, zp - 1], [px + ancho + 1, 0, zp + 3], BALDOSA); p.caja([px, -1, zp], [px + ancho, 0, zp + 2], AGUA); p.caja([px, -2, zp], [px + ancho, -2, zp + 2], ESTUCO_CELESTE);
        p.m(px + 1, 1, zp + 3, F::Banca, 0, 0); if estilo == 0 { p.m(px + 3, 1, zp + 3, F::Banca, 0, 0); }
    }
    let auto = [ZINC_BLANCO, OBSIDIANA, ZINC_ROJO, SILLAR][e(27, 4) as usize];
    let (ax, az) = (x1 - 2, z0 - fondo + 1);
    if estilo != 3 { p.caja([ax - 1, 0, az - 1], [ax + 3, 0, az + 4], ASFALTO); p.caja([ax, 1, az], [ax + 2, 1, az + 4], auto); for (i, k) in [(0, 0), (2, 0), (0, 4), (2, 4)] { p.p(ax + i, 1, az + k, ASFALTO); } p.caja([ax, 2, az + 1], [ax + 2, 2, az + 3], VENTANA); p.caja([ax, 3, az + 1], [ax + 2, 3, az + 3], auto); }
    for x in [mx - 3, mx + 5] { if estilo != 3 && estilo != 1 { p.caja([x, 1, z0 - fondo + 1], [x, 2, z0 - fondo + 1], HOJAS_ULMO); } }
    // las grandes tienen quincho atrás
    if grande { p.caja([mx - 4, 0, z1 + 2], [mx + 5, 0, z1 + 5], LAJA); for x in [mx - 4, mx + 5] { for z in [z1 + 2, z1 + 5] { p.caja([x, 1, z], [x, 3, z], TRONCO_QUILLAY); } } for x in mx - 4..=mx + 5 { for z in z1 + 2..=z1 + 5 { p.m(x, 4, z, F::Losa, 1, 0); } } p.m(mx - 2, 1, z1 + 4, F::Parrilla, 0, 0); for x in mx + 1..=mx + 3 { p.comedor(x, 1, z1 + 3, 2); } }
}
/// Interior de una vivienda: dormitorio al fondo, cocina a un lado y living al otro. Todo cabe desde 6 × 5 por dentro.
fn casa(p: &mut Pon, a: &Aldea, o: &Obra, alto: i32) {
    let e = |n: u64| (o.s >> 11) % n;
    let (x0, z0, x1, z1) = (o.x + 1, o.z + 1, o.x + o.w - 2, o.z + o.d - 2);
    let (mad, tela) = (e(4) as u16, (o.s >> 17) as u16 % 6);
    let campo = a.zona == Zona::Norte || e(3) == 0;
    // cocina: contra la pared oriente
    // (si la entrada está ahí, contra la pared norte)
    let lado = o.tipo == Tipo::Palafito || a.zona == Zona::Centro;
    let (co, me, la, g) = if lado { ((x1 - 2, z0), (x1 - 1, z0), (x1 - 3, z0), 2) } else { ((x1, z0 + 1), (x1, z0), (x1, z0 + 2), 3) };
    p.m(co.0, 1, co.1, if campo { F::CocinaLena } else { F::CocinaGas }, (e(2) * 2) as u16, g);
    p.m(co.0, 2, co.1, F::Tostador, 0, g);
    p.m(me.0, 1, me.1, F::Meson, mad, g); p.m(me.0, 2, me.1, if campo { F::Tetera } else { F::Hervidor }, 0, g);
    p.m(la.0, 1, la.1, F::Lavaplatos, 0, g);
    // dormitorio: contra el muro del fondo
    p.m(x0, 1, z1 - 1, F::Cama, tela, 0); p.m(x0 + 1, 1, z1, F::Velador, mad, 0); p.m(x0 + 1, 2, z1, F::LamparaMesa, e(4) as u16, 0);
    p.m(x0 + 2, 1, z1, F::Ropero, mad, 0);
    p.m(x1, 1, z1, F::Bano, 0, 3); p.m(x1 - 1, 1, z1, F::Lavamanos, 0, 0); p.m(x1 - 1, 2, z1, F::Espejo, mad, 0);
    if o.w > 9 || o.d > 8 { p.m(x1 - 2, 1, z1, F::Lavadora, 0, 0); }
    // living: junto a la entrada
    p.m(x0, 1, z0, F::Estante, mad, 1); p.m(x0, 1, z0 + 1, F::Sillon, tela % 5, 1);
    if campo { p.m(x0, 2, z0 + 2, F::Aplique, 2, 1); p.m(x0 + 1, 1, z0, F::Baul, mad, 2); } else { p.m(x0 + 1, 1, z0, F::Velador, mad, 2); p.m(x0 + 1, 2, z0, if e(2) == 0 { F::Televisor } else { F::Radio }, 0, 2); }
    p.m(x0 + 1, 1, z0 + 1, F::Alfombra, tela, 0);
    if o.d > 8 { p.comedor((x0 + x1) / 2 + 1, 1, z0 + 3, mad); p.m((x0 + x1) / 2 + 1, 2, z0 + 3, F::Frutera, mad, 0); }
    else if o.w > 9 { let x = (x0 + x1) / 2 + if lado { 0 } else { 2 }; p.m(x, 1, z0 + 2, F::Mesa, mad, 0); p.m(x, 2, z0 + 2, F::Frutera, mad, 0); p.m(x - 1, 1, z0 + 2, F::Silla, mad, 1); p.m(x + 1, 1, z0 + 2, F::Silla, mad, 3); p.m(x1 - 3, 1, z1, F::Refrigerador, e(4) as u16, 0); }
    if !campo && o.d > 8 { p.m(x1, 1, z0 + 3, F::Refrigerador, e(4) as u16, 3); }
    p.m(x0 + 3, 2, z1, F::Cuadro, e(6) as u16, 0);
    let _ = alto;
}
#[cfg(test)]
mod puertas {
    use super::*;
    use std::collections::HashMap;
    /// Mira cada puerta de muchos pueblos y prueba si un jugador puede cruzarla caminando.
    #[test]
    fn todas_se_pueden_cruzar() {
        let (mut malas, mut total): (HashMap<String, usize>, usize) = (HashMap::new(), 0);
        for semilla in [2026u64, 7, 99] {
            let g = Generador::con_version(semilla, VERSION);
            let mut n = [0; 4];
            for a in (-4..5).flat_map(|z| (-4..5).map(move |x| (x, z))).filter_map(|(x, z)| g.aldea(x, z)) {
                if n[a.zona as usize] >= 2 { continue; }
                n[a.zona as usize] += 1;
                let mut cols = HashMap::new();
                for cz in (a.z - 76) >> 4..=(a.z + 112) >> 4 { for cx in (a.x - 80) >> 4..=(a.x + 90) >> 4 { cols.insert((cx, cz), g.columna(cx, cz)); } }
                let lee = |x: i32, y: i32, z: i32| cols.get(&(x >> 4, z >> 4)).map_or(AIRE, |c| c.b[indice((x & 15) as usize, y as usize, (z & 15) as usize)]);
                for (c, col) in &cols { for y in a.y..a.y + 4 { for z in 0..16 { for x in 0..16 {
                    let b = col.b[indice(x, y as usize, z)];
                    if !muebles::es(b, F::Puerta) || estado(b) & muebles::OTRA > 0 { continue; }
                    let (x, z) = (c.0 * 16 + x as i32, c.1 * 16 + z as i32);
                    let f = muebles::frente(estado(b));
                    total += 1;
                    let o = a.obras.iter().find(|o| x - a.x >= o.x - 2 && x - a.x < o.x + o.w + 2 && z - a.z >= o.z - 3 && z - a.z < o.z + o.d + 2).map(|o| o.tipo);
                    // dos pasos afuera y uno adentro, con el cuerpo completo
                    for (k, lado) in [(2, "afuera 2"), (1, "afuera"), (-1, "adentro")] {
                        let p = v3((x + f[0] * k) as f32 + 0.5, y as f32 + 0.02, (z + f[2] * k) as f32 + 0.5);
                        let c = Caja { pies: p, ancho: 0.6, alto: crate::jugador::ALTO };
                        let (lo, hi) = (c.min(), c.max());
                        let mut q = None;
                        for yy in y..=y + 1 { for zz in lo.z.floor() as i32..=hi.z.floor() as i32 { for xx in lo.x.floor() as i32..=hi.x.floor() as i32 {
                            let b = lee(xx, yy, zz);
                            let mut v = vec![];
                            muebles::solidos(b, [xx, yy, zz], |dx, dz| lee(xx + dx, yy, zz + dz), &mut v);
                            if def(b).forma != Figura::Mueble && solido(b) { v.push(Solido { min: v3(xx as f32, yy as f32, zz as f32), max: v3(xx as f32 + 1.0, yy as f32 + 1.0, zz as f32 + 1.0) }); }
                            // lo que no pasa de medio bloque se sube caminando
                            if v.iter().any(|s| s.toca(lo, hi) && s.max.y > y as f32 + 0.6) { q = Some(def(b).nombre); }
                        } } }
                        if let Some(q) = q { *malas.entry(format!("{:?} {:?} {lado}: {q}", a.zona, o)).or_default() += 1; }
                    }
                } } } }
            }
        }
        let mut v: Vec<_> = malas.into_iter().collect();
        v.sort();
        assert!(total > 300, "solo {total} puertas");
        assert!(v.is_empty(), "{total} puertas; tapadas: {v:#?}");
    }
}
#[cfg(test)]
mod lugares {
    #[test]     fn escaleras() {
        use super::*; use crate::jugador::*;
        let (mut n, mut mal) = (0, vec![]);
        for (x, z) in [(-954, 588), (173, -1349), (-1347, -1692), (1337, 197)] {
            let g = Generador::con_version(2026, VERSION);
            let a = g.aldea_cercana(x, z, 1).unwrap();
            let mut m = crate::mundo::Mundo::nuevo(2026, VERSION, None, 9);
            for o in a.obras.iter().filter(|o| matches!(o.tipo, Tipo::Municipalidad | Tipo::Liceo | Tipo::Mansion)) {
                let q = v3((a.x + o.x) as f32, 80.0, (a.z + o.z) as f32);
                for _ in 0..3000 { m.cargar_sin_dibujar(q); if (-2..=3).all(|i| (-2..=3).all(|j| m.cargada(a.x + o.x + i * 16, a.z + o.z + j * 16))) { break; } std::thread::sleep(std::time::Duration::from_millis(3)); }
                for z in a.z + o.z..a.z + o.z + o.d { for x in a.x + o.x..a.x + o.x + o.w {
                    let b = m.leer(x, a.y + 1, z);
                    if !muebles::es(b, F::Peldano) { continue; }
                    let f = muebles::frente(estado(b)); // lado bajo
                    if !muebles::es(m.leer(x - f[0], a.y + 2, z - f[2]), F::Peldano) { continue; }
                    n += 1;
                    let mut j = Jugador::nuevo(v3(x as f32 + 0.5 + f[0] as f32 * 0.9, a.y as f32 + 1.0, z as f32 + 0.5 + f[2] as f32 * 0.9));
                    j.puede_volar = false; j.giro = (-f[0] as f32).atan2(f[2] as f32);
                    for _ in 0..240 { j.mover(&m, Orden { frente: 1.0, ..Default::default() }, 1.0 / 60.0); }
                    let sube = j.caja.pies.y;
                    let p = j.caja.pies;
                    // arriba se puede salir de la escalera caminando hacia algún lado
                    let sale = [1.0f32, -1.0, 0.0].iter().any(|l| { let mut j = j.clone(); for _ in 0..60 { j.mover(&m, Orden { lado: *l, frente: 1.0 - l.abs(), ..Default::default() }, 1.0 / 60.0); } j.caja.pies.y > a.y as f32 + 4.9 && v2(j.caja.pies.x - p.x, j.caja.pies.z - p.z).largo() > 1.0 }) || v2(p.x - x as f32, p.z - z as f32).largo() > 5.0;
                    if sube < a.y as f32 + 4.9 || !sale { mal.push(format!("{:?} en {x},{z}: llega a {:.1} y sale {sale}", o.tipo, sube - a.y as f32)); }
                } }
            }
        }
        assert!(n >= 8 && mal.is_empty(), "{n} escaleras; malas: {mal:#?}");
    }
    #[test]
    #[ignore]
    fn listar() { let g = crate::genera::Generador::con_version(2026, 2); for (x, z) in [(-954, 588), (173, -1349), (-1347, 588)] { if let Some(a) = g.aldea_cercana(x, z, 1) { for o in &a.obras { println!("OBRA {:?} {:?} x{} z{} {}x{} y{}", a.zona, o.tipo, a.x + o.x, a.z + o.z, o.w, o.d, a.y); } } } }
}
