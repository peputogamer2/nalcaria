//! Pueblos chilenos según la zona. Diseños propios: el del centro se inspira en Chiguayante
//! (río a un lado, cerro al otro, la línea del tren al medio y la vieja textil de ladrillo).
use crate::{bloques::*, genera::*};
use puelche::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Zona { Norte, Centro, Sur, Patagonia }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tipo { Plaza, Iglesia, Municipalidad, Carabineros, Bomberos, Liceo, Posta, Almacen, Casa, Fabrica, Estacion, Huerta, Corral, Palafito, Antena, Muelle, Cancha }
#[derive(Clone, Copy, Debug)]
pub struct Obra { pub x: i32, pub z: i32, pub w: i32, pub d: i32, pub tipo: Tipo, pub s: u64 }
#[derive(Clone, Debug)]
pub struct Aldea { pub x: i32, pub z: i32, pub y: i32, pub zona: Zona, pub altiplano: bool, pub bioma: Bioma, pub costa: bool, pub nombre: &'static str, pub obras: Vec<Obra> }

/// Medio ancho del terreno que se empareja: x de X0 a X1, z de Z0 a Z1 alrededor del centro.
pub const X0: i32 = -46; pub const X1: i32 = 46; pub const Z0: i32 = -58; pub const Z1: i32 = 58;
/// Tamaño de la grilla donde puede aparecer un pueblo.
pub const CELDA: i32 = 380;

pub fn zona_de(b: Bioma) -> Option<Zona> {
    use Bioma::*;
    Some(match b { DesiertoFlorido | Salar | DesiertoAtacama | Altiplano => Zona::Norte, Pradera | MatorralCentral | ValleCentral => Zona::Centro, SelvaValdiviana | Araucania | BosqueDeLengas | Chiloe | Arrayanes => Zona::Sur, Estepa | PatagoniaNevada | CampoDeHielo => Zona::Patagonia, _ => return None })
}
impl Tipo {
    pub fn nombre(self) -> &'static str {
        match self { Tipo::Plaza => "Plaza de Armas", Tipo::Iglesia => "Iglesia", Tipo::Municipalidad => "Municipalidad", Tipo::Carabineros => "Retén de Carabineros", Tipo::Bomberos => "Cuartel de Bomberos", Tipo::Liceo => "Liceo", Tipo::Posta => "Posta de salud", Tipo::Almacen => "Almacén", Tipo::Casa => "", Tipo::Fabrica => "Antigua fábrica textil", Tipo::Estacion => "Estación", Tipo::Huerta => "Huerta", Tipo::Corral => "Corral", Tipo::Palafito => "Palafitos", Tipo::Antena => "Mirador de la antena", Tipo::Muelle => "Muelle", Tipo::Cancha => "Cancha" }
    }
}

impl Aldea {
    pub fn nueva(x: i32, z: i32, y: i32, bioma: Bioma, costa: bool, s: u64) -> Aldea {
        let zona = zona_de(bioma).unwrap();
        let nombres: &[&str] = match zona { Zona::Norte => &["Talarca", "Quebrada Luna", "Aguas Claras", "Tarapalca", "Ayquilla"], Zona::Centro => &["Chiguay", "Manquimar", "Leonquén", "Hualpiche"], Zona::Sur => &["Quellimó", "Punta Tejuela", "Curahuapi", "Llanquilef"], Zona::Patagonia => &["Puerto Coirón", "Bahía Zinc", "Río Turquesa", "Última Lenga"] };
        let mut a = Aldea { x, z, y, zona, altiplano: bioma == Bioma::Altiplano, bioma, costa, nombre: nombres[(s % nombres.len() as u64) as usize], obras: vec![] };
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
        a
    }
    /// Qué tan dentro del terreno parejo está un punto: 1 adentro, 0 lejos.
    pub fn plano(&self, x: i32, z: i32) -> f32 {
        let (dx, dz) = (x - self.x, z - self.z);
        let (a, b) = ((X0 - dx).max(dx - X1).max(0) as f32, (Z0 - dz).max(dz - Z1).max(0) as f32);
        suave(26.0, 0.0, (a * a + b * b).sqrt())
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
    pub fn contiene(&self, x: i32, z: i32) -> bool { let (dx, dz) = (x - self.x, z - self.z); (X0 - 14..=X1 + 6).contains(&dx) && (Z0 - 4..=Z1 + 4).contains(&dz) }
    /// Edificio importante en un punto, para mostrar su nombre.
    pub fn lugar(&self, x: i32, z: i32) -> Option<Tipo> { let (dx, dz) = (x - self.x, z - self.z); self.obras.iter().find(|o| o.tipo != Tipo::Casa && dx >= o.x - 3 && dx < o.x + o.w + 3 && dz >= o.z - 3 && dz < o.z + o.d + 3).map(|o| o.tipo) }
}

/// Escribe en coordenadas del pueblo y recorta a la columna que se está generando. `y` 0 es el suelo.
struct Pon<'a> { b: &'a mut Bloques, x: i32, z: i32, y: i32 }
impl Pon<'_> {
    fn p(&mut self, x: i32, y: i32, z: i32, q: Bloque) {
        let (x, y, z) = (x + self.x, y + self.y, z + self.z);
        if (0..16).contains(&x) && (0..16).contains(&z) && (1..ALTO as i32 - 1).contains(&y) { self.b[indice(x as usize, y as usize, z as usize)] = q; }
    }
    fn caja(&mut self, a: [i32; 3], c: [i32; 3], q: Bloque) {
        let (x0, x1) = (a[0].max(-self.x), c[0].min(15 - self.x));
        let (z0, z1) = (a[2].max(-self.z), c[2].min(15 - self.z));
        for y in a[1]..=c[1] { for z in z0..=z1 { for x in x0..=x1 { self.p(x, y, z, q); } } }
    }
    /// Techo a dos aguas con alero; la cumbrera corre a lo largo de z (`eje` falso) o de x.
    fn dos_aguas(&mut self, o: &Obra, y: i32, muro: Bloque, techo: Bloque, eje: bool) {
        let (an, la) = if eje { (o.d, o.w) } else { (o.w, o.d) };
        for i in -1..=an { let h = i.min(an - 1 - i) + 1; for j in -1..=la {
            let (x, z) = if eje { (o.x + j, o.z + i) } else { (o.x + i, o.z + j) };
            self.p(x, y + h, z, techo);
            if (j == 0 || j == la - 1) && (0..an).contains(&i) { for k in 0..h { self.p(x, y + k, z, muro); } }
        } }
    }
    /// Muros, piso, ventanas, puerta al frente (z menor, o x mayor si `lado`) y luz interior.
    fn cuerpo(&mut self, o: &Obra, alto: i32, muro: Bloque, piso: Bloque, ancho_puerta: i32, lado: bool) {
        let (x0, x1, z0, z1) = (o.x, o.x + o.w - 1, o.z, o.z + o.d - 1);
        self.caja([x0, 0, z0], [x1, 0, z1], piso);
        self.caja([x0, 1, z0], [x1, alto, z1], muro);
        self.caja([x0 + 1, 1, z0 + 1], [x1 - 1, alto, z1 - 1], AIRE);
        let mut y = 2;
        while y < alto { for x in (x0 + 2..x1 - 1).step_by(3) { self.p(x, y, z0, VENTANA); self.p(x, y, z1, VENTANA); } for z in (z0 + 2..z1 - 1).step_by(3) { self.p(x0, y, z, VENTANA); self.p(x1, y, z, VENTANA); } y += 4; }
        let m = ancho_puerta - 1;
        if lado { let z = (z0 + z1 - m) / 2; self.caja([x1, 1, z], [x1, 2 + (m > 1) as i32, z + m], AIRE); } else { let x = (x0 + x1 - m) / 2; self.caja([x, 1, z0], [x + m, 2 + (m > 1) as i32, z0], AIRE); }
        for z in (z0 + 3..z1 - 1).step_by(6) { for x in (x0 + 3..x1 - 1).step_by(6) { self.p(x, alto, z, FAROL); } }
    }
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
    if ox > 90 || ox < -100 || oz > 80 || oz < -95 { return; }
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
        for z in (Z0 + 8..Z1).step_by(16) { p.p(-43, 1, z, TABLAS_ALERCE); p.p(-43, 1, z + 1, TABLAS_ALERCE); }
    } else {
        for x in [-45, -22, 0, 22, 44] { p.caja([x, 0, Z0 + 1], [x + if x == 44 { 2 } else { 3 }, 0, Z1 - 3], calle); }
        for z in [-58, -36, -14, 8, 30, 52] { p.caja([X0 + 1, 0, z], [X1, 0, z + 3], calle); }
        for z in [-37, -15, 7, 29] { for x in [-23, -1, 21, 43] { p.faro(x, z); } }
        if zona != Zona::Norte { p.caja([X0, 0, Z0 + 1], [X0, 0, Z1 - 2], vereda); }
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
    let zincs = [ZINC_ROJO, ZINC_AMARILLO, ZINC_CELESTE, ZINC_VERDE, ZINC_ROSA, ZINC_BLANCO];
    let techo = match zona { Zona::Norte => PAJA, Zona::Centro => TEJA, Zona::Sur => TEJUELA, Zona::Patagonia => CALAMINA };
    let publico = match zona { Zona::Norte => ENCALADO, Zona::Centro => ENCALADO, Zona::Sur => TEJUELA, Zona::Patagonia => ZINC_BLANCO };
    match o.tipo {
        Tipo::Casa => {
            let (muro, alto) = match zona { Zona::Norte => (if a.altiplano { PIRCA } else { ADOBE }, 3), Zona::Centro => ([ENCALADO, LADRILLO, ZINC_AMARILLO, ZINC_CELESTE, ZINC_ROSA, ZINC_VERDE][e(6) as usize], 3), Zona::Sur => (colores[e(5) as usize], 4), Zona::Patagonia => (zincs[e(6) as usize], 3) };
            p.cuerpo(o, alto, muro, piso, 1, false);
            if zona == Zona::Norte && !a.altiplano { p.caja([x0, alto + 1, z0], [x1, alto + 1, z1], PAJA); for x in (x0 + 1..x1).step_by(2) { p.p(x, alto, z0 - 1, TRONCO_ESPINO_); } }
            else { p.dos_aguas(o, alto + 1, muro, if zona == Zona::Centro && e(3) == 0 { CALAMINA } else { techo }, o.w > o.d); }
            // mesa, cama y estufa
            p.p(x0 + 1, 1, z1 - 1, TELAR_ROJO); p.p(x0 + 2, 1, z1 - 1, TELAR_GRIS); p.p(x1 - 1, 1, z1 - 1, TABLAS_ULMO); p.p(x1 - 1, 1, z0 + 2, BASALTO);
            if zona != Zona::Norte { for y in alto + 1..alto + 6 { p.p(x1 - 1, y, z0 + 2, LADRILLO); } }
        }
        Tipo::Palafito => {
            let muro = colores[e(5) as usize];
            for x in (x0..=x1).step_by(2) { for z in (z0..=z1).step_by(3) { for y in -9..0 { p.p(x, y, z, TRONCO_ALERCE); } } }
            p.caja([x0 - 1, 0, z0], [x1 + 2, 0, z1], TABLAS_ALERCE);
            p.cuerpo(o, 4, muro, TABLAS_ALERCE, 1, true);
            p.dos_aguas(o, 5, muro, techo, true);
        }
        Tipo::Iglesia => {
            let c = if zona == Zona::Centro { *o } else { Obra { x: x0 + 4, z: z0 + 4, w: 9, d: 14, ..*o } };
            let (muro, te) = match zona { Zona::Norte => (ENCALADO, PAJA), Zona::Centro => (ENCALADO, TEJA), Zona::Sur => ([TEJUELA_AMARILLA, TEJUELA_AZUL][e(2) as usize], TEJUELA), Zona::Patagonia => (ZINC_CELESTE, CALAMINA) };
            p.cuerpo(&c, 6, muro, piso, 3, false);
            p.dos_aguas(&c, 7, muro, te, false);
            // altar, bancas y torre
            let m = c.x + c.w / 2;
            p.caja([m - 1, 1, c.z + c.d - 3], [m + 1, 1, c.z + c.d - 3], TABLAS_ALERCE); p.p(m, 2, c.z + c.d - 3, FAROL);
            for z in (c.z + 4..c.z + c.d - 4).step_by(2) { for x in c.x + 1..c.x + c.w - 1 { if (x - m).abs() > 0 { p.p(x, 1, z, TABLAS_ULMO); } } }
            let cruz = |p: &mut Pon, x: i32, y: i32, z: i32| { for k in 0..4 { p.p(x, y + k, z, TRONCO_ALERCE); } p.p(x - 1, y + 2, z, TRONCO_ALERCE); p.p(x + 1, y + 2, z, TRONCO_ALERCE); };
            if zona == Zona::Norte { // torre aparte y muro del atrio, como en los pueblos del altiplano
                let t = Obra { x: x0, z: z0 + 4, w: 4, d: 4, ..*o };
                p.caja([t.x, 1, t.z], [t.x + 3, 6, t.z + 3], PIRCA); p.caja([t.x, 7, t.z], [t.x + 3, 9, t.z + 3], ENCALADO);
                for (x, z) in [(1, 0), (2, 0), (1, 3), (2, 3), (0, 1), (0, 2), (3, 1), (3, 2)] { p.p(t.x + x, 8, t.z + z, AIRE); } p.p(t.x + 1, 9, t.z + 1, COBRE); p.caja([t.x, 10, t.z], [t.x + 3, 10, t.z + 3], PAJA); p.caja([t.x + 1, 11, t.z + 1], [t.x + 2, 11, t.z + 2], ENCALADO);
                p.caja([x0 - 1, 1, z0], [x1 + 1, 2, z0], ENCALADO); p.caja([m - 1, 1, z0], [m + 1, 2, z0], AIRE); p.caja([m - 2, 3, z0], [m + 2, 3, z0], ENCALADO);
                cruz(p, m, 13, c.z);
            } else {
                let h = if zona == Zona::Centro { 15 } else { 14 };
                // pórtico con arcos y torre central sobre la entrada
                for x in [c.x, m - 2, m + 2, c.x + c.w - 1] { p.caja([x, 1, c.z - 3], [x, 4, c.z - 3], if zona == Zona::Sur { TRONCO_ALERCE } else { muro }); }
                p.caja([c.x, 0, c.z - 3], [c.x + c.w - 1, 0, c.z - 1], piso); p.caja([c.x, 5, c.z - 3], [c.x + c.w - 1, 5, c.z - 1], te);
                p.caja([m - 2, 6, c.z - 2], [m + 2, h - 2, c.z + 2], muro); p.caja([m - 1, h - 5, c.z - 1], [m + 1, h - 3, c.z + 1], AIRE);
                for d in [-2, 2] { p.caja([m - 1, h - 5, c.z + d], [m + 1, h - 3, c.z + d], AIRE); p.caja([m + d, h - 5, c.z - 1], [m + d, h - 3, c.z + 1], AIRE); }
                p.p(m, h - 3, c.z, COBRE);
                for k in 0..4 { let r = 3 - k; p.caja([m - r, h - 1 + k * 2, c.z - r], [m + r, h + k * 2, c.z + r], te); }
                cruz(p, m, h + 7, c.z);
            }
        }
        Tipo::Municipalidad => {
            let c = achicar(16, 11);
            p.cuerpo(&c, 8, publico, piso, 2, false);
            p.caja([c.x + 1, 4, c.z + 1], [c.x + c.w - 2, 4, c.z + c.d - 2], TABLAS_ULMO); p.caja([c.x + 1, 4, c.z + c.d - 3], [c.x + 3, 4, c.z + c.d - 2], AIRE);
            for k in 0..4 { p.p(c.x + 4 - k, 1 + k, c.z + c.d - 2, TABLAS_ULMO); }
            if zona == Zona::Norte { p.caja([c.x, 9, c.z], [c.x + c.w - 1, 9, c.z + c.d - 1], PAJA); } else { p.dos_aguas(&c, 9, publico, techo, true); }
            for x in (c.x..c.x + c.w).step_by(5) { p.caja([x, 1, c.z - 2], [x, 3, c.z - 2], SILLAR); } p.caja([c.x, 4, c.z - 2], [c.x + c.w - 1, 4, c.z - 1], SILLAR);
            for x in [c.x + 7, c.x + 8] { p.p(x, 7, c.z, LAPIS); }
            p.bandera(c.x + 1, c.z - 3);
        }
        Tipo::Carabineros => {
            let c = achicar(12, 9);
            p.cuerpo(&c, 4, ZINC_BLANCO, piso, 1, false);
            // franja verde y garita
            for y in [1, 4] { for x in c.x..c.x + c.w { for z in [c.z, c.z + c.d - 1] { if !(y == 1 && z == c.z && (x - c.x - 5).abs() < 2) { p.p(x, y, z, ZINC_VERDE); } } } for z in c.z..c.z + c.d { p.p(c.x, y, z, ZINC_VERDE); p.p(c.x + c.w - 1, y, z, ZINC_VERDE); } }
            p.dos_aguas(&c, 5, ZINC_BLANCO, CALAMINA, true);
            p.bandera(c.x + c.w - 1, c.z - 2);
        }
        Tipo::Bomberos => {
            let c = achicar(12, 11);
            p.cuerpo(&c, 6, ZINC_ROJO, VEREDA, 1, false);
            for x in [c.x + 1, c.x + 6] { p.caja([x, 1, c.z], [x + 4, 4, c.z], AIRE); }
            p.caja([c.x, 5, c.z], [c.x + c.w - 1, 5, c.z], ZINC_BLANCO); p.caja([c.x, 7, c.z], [c.x + c.w - 1, 7, c.z + c.d - 1], CALAMINA);
            // carro bomba
            p.caja([c.x + 2, 1, c.z + 2], [c.x + 4, 1, c.z + 7], ASFALTO); p.caja([c.x + 2, 2, c.z + 2], [c.x + 4, 3, c.z + 7], ZINC_ROJO); p.caja([c.x + 2, 3, c.z + 2], [c.x + 4, 3, c.z + 2], VENTANA); p.p(c.x + 3, 4, c.z + 3, FAROL); p.caja([c.x + 3, 4, c.z + 4], [c.x + 3, 4, c.z + 7], CERCO);
            // torre para secar mangueras, con la sirena
            p.caja([c.x + c.w - 3, 7, c.z + c.d - 3], [c.x + c.w - 1, 13, c.z + c.d - 1], ZINC_ROJO); p.p(c.x + c.w - 2, 14, c.z + c.d - 2, COBRE);
        }
        Tipo::Liceo => {
            // pabellón en L de dos pisos alrededor del patio
            let (w, d) = (o.w, o.d.min(22));
            let muro = if zona == Zona::Centro { LADRILLO } else { publico };
            let a1 = Obra { x: x0, z: z0 + d - 8, w, d: 8, ..*o };
            let a2 = Obra { x: x0, z: z0, w: 7, d: d - 7, ..*o };
            for c in [a2, a1] { p.cuerpo(&c, 7, muro, piso, 1, c.w == 7); p.caja([c.x + 1, 4, c.z + 1], [c.x + c.w - 2, 4, c.z + c.d - 2], TABLAS_LENGA); }
            p.caja([x0, 8, z0], [x0 + 6, 8, z0 + d - 1], CALAMINA); p.caja([x0, 8, a1.z], [x1, 8, a1.z + 7], CALAMINA);
            p.caja([x0 + 7, 0, z0], [x1, 0, a1.z - 1], VEREDA); let m = (x0 + 7 + x1) / 2; p.caja([m, 1, a1.z], [m, 2, a1.z], AIRE);
            for x in (x0 + 3..x1).step_by(3) { p.p(x, 1, a1.z + 3, TABLAS_ULMO); p.p(x, 1, a1.z + 5, TABLAS_ULMO); } p.caja([x0 + 4, 2, z0 + d - 2], [x0 + 8, 3, z0 + d - 2], ZINC_VERDE);
            p.bandera(x1 - 4, z0 + 1); p.caja([x0 + 7, 1, z0], [x1, 1, z0], CERCO); p.caja([m, 1, z0], [m + 1, 1, z0], AIRE);
        }
        Tipo::Posta => {
            let c = achicar(12, 9);
            p.cuerpo(&c, 4, ZINC_BLANCO, BALDOSA, 1, false); p.caja([c.x, 5, c.z], [c.x + c.w - 1, 5, c.z + c.d - 1], CALAMINA);
            for (x, y) in [(5, 6), (5, 7), (5, 8), (4, 7), (6, 7)] { p.p(c.x + x, y, c.z, ZINC_CELESTE); }
        }
        Tipo::Almacen => {
            let c = achicar(10, 8);
            let muro = if zona == Zona::Norte { ADOBE } else { ZINC_AMARILLO };
            p.cuerpo(&c, 4, muro, piso, 2, false); p.caja([c.x, 5, c.z], [c.x + c.w - 1, 5, c.z + c.d - 1], techo);
            for x in c.x..c.x + c.w { p.p(x, 3, c.z - 1, if x % 2 == 0 { TELAR_ROJO } else { ZINC_BLANCO }); }
            for (i, q) in [TABLAS_ALERCE, PAJA, HOJAS_ESPINO, COBRE, MUSGO].into_iter().enumerate() { p.p(c.x + 1 + i as i32, 1, c.z + c.d - 2, q); p.p(c.x + 1 + i as i32, 2, c.z + c.d - 2, TABLAS_ULMO); }
        }
        Tipo::Plaza => {
            let q = match zona { Zona::Norte => GREDA_CLARA, Zona::Centro => BALDOSA, _ => VEREDA };
            p.caja([x0, 0, z0], [x1, 0, z1], if zona == Zona::Norte { TIERRA } else { PASTO });
            for k in -(o.w.max(o.d))..=o.w.max(o.d) { for t in 0..2 { if k.abs() <= o.d / 2 { p.p(mx + t, 0, mz + k, q); } if k.abs() <= o.w / 2 { p.p(mx + k, 0, mz + t, q); } } }
            p.caja([x0, 0, z0], [x1, 0, z0], q); p.caja([x0, 0, z1], [x1, 0, z1], q); p.caja([x0, 0, z0], [x0, 0, z1], q); p.caja([x1, 0, z0], [x1, 0, z1], q);
            // odeón al centro
            for z in -4..=4i32 { for x in -4..=4i32 { let r = x * x + z * z; if r <= 18 { p.p(mx + x, 0, mz + z, q); } if r <= 12 { p.p(mx + x, 1, mz + z, SILLAR); } if r <= 14 { p.p(mx + x, 5, mz + z, techo); } if r <= 5 { p.p(mx + x, 6, mz + z, techo); } } }
            for (x, z) in [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2), (-2, 2), (2, -2), (-2, -2)] { p.caja([mx + x, 2, mz + z], [mx + x, 4, mz + z], CERCO); } p.p(mx, 4, mz, FAROL);
            let (tr, ho) = match zona { Zona::Norte => (TRONCO_QUILLAY, HOJAS_ESPINO), Zona::Centro => (TRONCO_ULMO, HOJAS_ULMO), Zona::Sur => (TRONCO_ARRAYAN, HOJAS_ARRAYAN), Zona::Patagonia => (TRONCO_LENGA, HOJAS_LENGA) };
            for (x, z) in [(x0 + 3, z0 + 3), (x1 - 3, z0 + 3), (x0 + 3, z1 - 3), (x1 - 3, z1 - 3)] { p.arbol(x, z, 5, 2, tr, ho); p.p(x + 2, 1, z, TABLAS_ALERCE); }
            if zona == Zona::Centro { for z in [mz - 8, mz + 8] { for x in [x0 + 3, x1 - 3] { p.arbol(x, z, 9, 2, TRONCO_PALMA, HOJAS_PALMA); } } }
            for (x, z) in [(x0 + 1, mz + 3), (x1 - 1, mz - 2)] { p.faro(x, z); p.p(x, 1, z + 2, if zona == Zona::Sur { COPIHUE } else { SUSPIRO }); }
        }
        Tipo::Fabrica => { // textil de ladrillo con techo en dientes de sierra y chimenea
            p.cuerpo(o, 7, LADRILLO, VEREDA, 3, false);
            for z in z0..=z1 { let k = (z - z0) % 6; p.caja([x0, 8, z], [x1, 8 + k / 2, z], if k == 5 { VENTANA } else { CALAMINA }); }
            for z in (z0 + 4..z1 - 3).step_by(5) { for x in (x0 + 3..x1 - 2).step_by(5) { p.caja([x, 1, z], [x + 2, 1, z + 1], TABLAS_LENGA); p.p(x + 1, 2, z, if (x + z) % 2 == 0 { TELAR_ROJO } else { TELAR_GRIS }); } }
            p.caja([x1 - 3, 1, z0 + 2], [x1 - 1, 24, z0 + 4], LADRILLO); p.caja([x1 - 2, 1, z0 + 3], [x1 - 2, 24, z0 + 3], AIRE); p.caja([x1 - 3, 22, z0 + 2], [x1 - 1, 22, z0 + 2], ENCALADO);
        }
        Tipo::Estacion => {
            p.caja([x0 - 1, 0, z0 - 6], [x0 + 1, 1, z1 + 6], VEREDA);
            for z in (z0 - 5..=z1 + 5).step_by(4) { p.p(x0 - 1, 1, z, ZINC_AMARILLO); p.caja([x0 + 1, 2, z], [x0 + 1, 4, z], CERCO); }
            p.caja([x0 - 1, 5, z0 - 6], [x0 + 2, 5, z1 + 6], CALAMINA);
            let c = Obra { x: x0 + 2, w: o.w - 1, ..*o };
            p.cuerpo(&c, 5, ZINC_CELESTE, TABLAS_ULMO, 1, true); p.dos_aguas(&c, 6, ZINC_CELESTE, techo, false); p.caja([c.x, 2, mz], [c.x, 3, mz + 1], AIRE);
            // tren detenido en el andén
            for t in 0..2 { let z = z0 - 8 + t * 14; p.caja([2, 2, z], [4, 2, z + 12], ASFALTO); p.caja([2, 3, z], [4, 3, z + 12], LAPIS); p.caja([2, 4, z], [4, 4, z + 12], VENTANA); p.caja([2, 5, z], [4, 5, z + 12], ZINC_BLANCO); p.caja([3, 3, z + 1], [3, 4, z + 11], AIRE); p.caja([4, 3, z + 5], [4, 4, z + 6], AIRE); }
        }
        Tipo::Huerta => {
            let cult = match zona { Zona::Centro => PARRA, Zona::Norte | Zona::Patagonia => TRIGO, Zona::Sur => if e(2) == 0 { TRIGO } else { NALCA } };
            if o.d > 4 { let m = if zona == Zona::Norte { PIRCA } else { CERCO }; for (a, c) in [([x0, 1, z0], [x1, 1, z0]), ([x0, 1, z1], [x1, 1, z1]), ([x0, 1, z0], [x0, 1, z1]), ([x1, 1, z0], [x1, 1, z1])] { p.caja(a, c, m); } p.caja([mx, 1, z0], [mx + 1, 1, z0], AIRE); }
            for z in z0 + 1..z1.max(z0 + 2) { for x in x0 + 1..x1 { p.p(x, 0, z, TIERRA); if (x - x0) % 3 != 0 { p.p(x, 1, z, cult); } } }
        }
        Tipo::Corral => {
            let m = if zona == Zona::Norte { PIRCA } else { CERCO };
            for (a, c) in [([x0, 1, z0], [x1, 1, z0]), ([x0, 1, z1], [x1, 1, z1]), ([x0, 1, z0], [x0, 1, z1]), ([x1, 1, z0], [x1, 1, z1])] { p.caja(a, c, m); } p.caja([mx, 1, z0], [mx + 1, 1, z0], AIRE);
            let c = Obra { x: x0 + 2, z: z1 - 6, w: 9, d: 6, ..*o };
            p.cuerpo(&c, 3, if zona == Zona::Norte { ADOBE } else { TABLAS_LENGA }, PAJA, 2, false); p.caja([c.x, 4, c.z], [c.x + 8, 4, c.z + 5], techo);
        }
        Tipo::Cancha => {
            p.caja([x0, 0, z0], [x1, 0, z1], if zona == Zona::Norte { TIERRA } else { PASTO }); p.caja([x0, 0, mz], [x1, 0, mz], SAL);
            for z in [z0 + 1, z1 - 1] { p.caja([mx - 2, 1, z], [mx - 2, 3, z], ZINC_BLANCO); p.caja([mx + 3, 1, z], [mx + 3, 3, z], ZINC_BLANCO); p.caja([mx - 2, 3, z], [mx + 3, 3, z], ZINC_BLANCO); }
        }
        Tipo::Muelle => {
            p.caja([x0, 0, z0], [x1, 0, z1], TABLAS_ALERCE);
            for x in (x0..=x1).step_by(5) { for z in [z0, z1] { for y in -10..0 { p.p(x, y, z, TRONCO_ALERCE); } p.p(x, 1, z, CERCO); } }
            let (x, z, y) = (x0 + 4, z1 + 3, MAR + 1 - a.y); // lancha amarilla flotando
            p.caja([x, y - 1, z], [x + 7, y, z + 2], ZINC_AMARILLO); p.caja([x + 1, y, z + 1], [x + 6, y, z + 1], AIRE); p.caja([x + 1, y + 1, z], [x + 3, y + 2, z + 2], ZINC_ROJO); p.p(x + 3, y + 2, z + 1, VENTANA);
        }
        Tipo::Antena => { // cumbre del cerro: torre roja y blanca, y mirador
            p.caja([x0 - 4, 36, z0 - 4], [x1 + 4, 36, z1 + 4], RIPIO);
            for y in 37..60 { let q = if y / 4 % 2 == 0 { ZINC_ROJO } else { ZINC_BLANCO }; let r = if y < 48 { 1 } else { 0 }; if r == 0 { p.p(mx, y, mz, q); } else { for (x, z) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { p.p(mx + x, y, mz + z, q); } if y % 4 == 0 { p.caja([mx - 1, y, mz - 1], [mx + 1, y, mz + 1], q); } } }
            p.p(mx, 60, mz, FAROL);
            p.caja([x0 - 4, 37, z0 - 4], [x0 - 4, 37, z1 + 4], CERCO); p.p(x0 - 2, 37, mz, TABLAS_ALERCE);
        }
    }
}
const TRONCO_ESPINO_: Bloque = TRONCO_QUILLAY;
#[cfg(test)]
mod lugares {
    #[test] #[ignore]
    fn plazas() { let g = crate::genera::Generador::con_version(2026, 2); for (x, z) in [(-954, 588), (-1347, 588), (173, -1349), (1324, -1330)] { if let Some(a) = g.aldea_cercana(x, z, 1) { for o in &a.obras { println!("OBRA {:?} {:?} {} {} {}x{} y{}", a.zona, o.tipo, o.x, o.z, o.w, o.d, a.y); } } } }
}
