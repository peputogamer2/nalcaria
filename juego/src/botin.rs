//! Lo que traen los baúles, veladores, roperos y refrigeradores que ya venían en el mundo: se decide al abrirlos por primera vez.
use crate::{aldeas::{Tipo, Zona}, bloques::*, inventario::*, muebles::{self, F}, mundo::Mundo};
use puelche::prelude::*;

type Tabla = &'static [(Bloque, u16, u16, u32)]; // (qué, desde, hasta, peso)
const COCINA: Tabla = &[(PAN, 1, 4, 10), (EMPANADA, 1, 3, 6), (LONGANIZA, 1, 3, 6), (HUEVO, 1, 4, 6), (LECHE, 1, 2, 4), (PEBRE, 1, 2, 5), (MERKEN, 1, 3, 4), (CARNE_CRUDA, 1, 3, 5), (CHORIPAN, 1, 2, 3), (MATE, 1, 1, 4), (KUCHEN, 1, 1, 2)];
const ROPA: Tabla = &[(LANA, 1, 4, 10), (CUERO, 1, 4, 8), (TELAR_ROJO, 1, 3, 5), (TELAR_GRIS, 1, 3, 5), (MANTA_CUERO, 60, 99, 3), (PALO, 1, 4, 4), (LINGOTE_PLATA, 1, 1, 1), (CARBON, 1, 3, 3)];
const CASERO: Tabla = &[(PAN, 1, 3, 8), (SEMILLAS, 1, 5, 9), (PALO, 1, 6, 7), (CARBON, 1, 4, 6), (LANA, 1, 3, 5), (LINGOTE_COBRE, 1, 3, 5), (LINGOTE_HIERRO, 1, 2, 3), (PINON, 1, 5, 4), (BOLEADORAS, 1, 3, 2), (CHORIPAN, 1, 1, 2), (PICOTA_COBRE, 40, 99, 1), (CORVO_COBRE, 40, 99, 1)];
const NORTE: Tabla = &[(QUINOA, 2, 6, 8), (PAPA, 2, 5, 6), (LINGOTE_COBRE, 1, 5, 6), (SALITRE, 2, 7, 6), (LINGOTE_PLATA, 1, 2, 2)];
const CENTRO: Tabla = &[(MAIZ, 2, 5, 7), (TOMATE, 2, 5, 7), (POROTO, 2, 6, 6), (AJI, 1, 4, 5), (ZAPALLO, 1, 2, 4), (PARRA, 1, 3, 3)];
const SUR: Tabla = &[(PAPA, 2, 6, 9), (MILCAO, 1, 2, 5), (COCHAYUYO, 1, 4, 5), (FRUTILLA, 1, 5, 5), (HACHA_PIEDRA, 40, 99, 2), (CURANTO, 1, 1, 1)];
const AUSTRAL: Tabla = &[(LANA, 2, 6, 9), (CARNE_CRUDA, 1, 4, 7), (CARBON, 2, 6, 7), (CUERO, 1, 4, 5), (LINGOTE_HIERRO, 1, 3, 4)];
const TALLER: Tabla = &[(LINGOTE_HIERRO, 1, 5, 9), (LINGOTE_COBRE, 1, 6, 9), (CARBON, 2, 8, 7), (PICOTA_HIERRO, 40, 99, 3), (HACHA_HIERRO, 40, 99, 3), (PALA_HIERRO, 40, 99, 3), (BALDE, 1, 1, 3), (CHISPERO, 50, 99, 2)];
const RETEN: Tabla = &[(LINGOTE_HIERRO, 1, 4, 6), (CORVO_HIERRO, 40, 99, 3), (CORAZA_COBRE, 40, 99, 3), (CORAZA_HIERRO, 40, 99, 1), (PAN, 1, 4, 6), (BOLEADORAS, 2, 6, 5)];
const PIRQUEN: Tabla = &[(CARBON, 2, 8, 10), (LINGOTE_HIERRO, 1, 5, 9), (LINGOTE_COBRE, 2, 6, 7), (LINGOTE_PLATA, 1, 4, 5), (LINGOTE_ORO, 1, 3, 4), (LITIO, 1, 2, 2), (LAPIS, 2, 7, 5), (PAN, 1, 3, 8), (CHORIPAN, 1, 2, 3), (RIEL, 3, 8, 7), (FAROL, 1, 3, 5), (PICOTA_HIERRO, 30, 90, 3), (TRONADURA, 1, 2, 2), (SEMILLAS, 2, 4, 6)];

// Lugares sueltos: mientras más cuesta llegar, mejor lo que hay
const HUASO: Tabla = &[(CHORIPAN, 1, 3, 8), (PAN, 2, 5, 8), (CUERO, 2, 6, 8), (LANA, 2, 5, 6), (TRIGO, 3, 8, 6), (SEMILLAS, 3, 8, 6), (SOMBRERO_CUERO, 70, 99, 5), (MANTA_CUERO, 70, 99, 5), (PANTALON_CUERO, 70, 99, 4), (ZAPATILLAS_CUERO, 70, 99, 4), (CORVO_HIERRO, 60, 99, 4), (BOLEADORAS, 4, 10, 5), (LINGOTE_HIERRO, 2, 6, 5), (LINGOTE_PLATA, 1, 4, 3)];
const CAMINANTE: Tabla = &[(PAN, 1, 4, 9), (MATE, 1, 2, 6), (CARNE_ASADA, 1, 3, 7), (LANA, 1, 4, 7), (CUERO, 1, 4, 7), (PALO, 2, 6, 5), (CARBON, 2, 6, 6), (BOLEADORAS, 2, 6, 5), (LINGOTE_COBRE, 1, 5, 5), (PICOTA_COBRE, 40, 99, 2)];
const PUKARA: Tabla = &[(LINGOTE_COBRE, 3, 8, 9), (QUINOA, 3, 8, 8), (LINGOTE_PLATA, 1, 4, 5), (LINGOTE_ORO, 1, 3, 3), (LAPIS, 2, 7, 6), (SOMBRERO_COBRE, 60, 99, 4), (CORAZA_COBRE, 60, 99, 4), (HACHA_COBRE, 60, 99, 4), (OBSIDIANA, 1, 2, 2)];
const SALITRERA: Tabla = &[(SALITRE, 4, 12, 10), (CARBON, 4, 10, 8), (LINGOTE_HIERRO, 2, 6, 8), (TRONADURA, 1, 4, 6), (RIEL, 4, 12, 5), (PICOTA_HIERRO, 50, 99, 4), (ZAPATILLAS_HIERRO, 50, 99, 3), (LINGOTE_PLATA, 1, 4, 4), (CHISPERO, 60, 99, 3)];
const BRUJOS: Tabla = &[(LAPIS, 3, 9, 9), (CUERO, 1, 4, 6), (HONGO, 2, 6, 6), (LINGOTE_ORO, 1, 4, 5), (LITIO, 1, 3, 4), (OBSIDIANA, 1, 4, 4), (HACHA_HIERRO, 60, 99, 3), (PANTALON_HIERRO, 60, 99, 3), (LINGOTE_PLATA, 1, 5, 6)];
const CALEUCHE: Tabla = &[(LINGOTE_ORO, 2, 7, 9), (LINGOTE_PLATA, 3, 9, 9), (ORO_PULIDO, 1, 2, 4), (LITIO, 1, 5, 6), (LAPIS, 3, 9, 6), (CORVO_LITIO, 50, 99, 2), (SOMBRERO_LITIO, 60, 99, 2), (COCHAYUYO, 2, 6, 5), (LANA, 1, 4, 3)];
const FORJA: Tabla = &[(OBSIDIANA, 2, 6, 9), (LINGOTE_HIERRO, 4, 10, 8), (LINGOTE_ORO, 2, 6, 6), (CARBON, 5, 12, 6), (LITIO, 2, 5, 5), (CORAZA_HIERRO, 70, 99, 4), (PICOTA_LITIO, 40, 90, 2), (ZAPATILLAS_LITIO, 60, 99, 2)];
const CUMBRE: Tabla = &[(PAN, 2, 5, 8), (MATE, 1, 2, 6), (LANA, 3, 8, 8), (CARBON, 3, 9, 7), (LINGOTE_HIERRO, 1, 5, 6), (LITIO, 1, 3, 3), (SOMBRERO_HIERRO, 60, 99, 3), (ZAPATILLAS_HIERRO, 60, 99, 3), (CAZUELA, 1, 2, 4)];
const NIDO: Tabla = &[(LINGOTE_ORO, 3, 8, 10), (LINGOTE_PLATA, 3, 8, 8), (LITIO, 1, 4, 5), (LAPIS, 2, 6, 4)];
fn de_lugar(q: crate::estructuras::Lugar) -> (Tabla, i32, i32) {
    use crate::estructuras::Lugar::*;
    match q { Huaso => (HUASO, 4, 8), Arriero => (CAMINANTE, 3, 6), Pukara => (PUKARA, 4, 8), Salitrera => (SALITRERA, 4, 8), Brujos => (BRUJOS, 5, 9), Caleuche => (CALEUCHE, 6, 10), Trauco => (CAMINANTE, 4, 7), TrengTreng => (BRUJOS, 6, 10), Fragua => (FORJA, 5, 9), Faro => (TALLER, 4, 8), Refugio => (CUMBRE, 4, 8), Estancia => (AUSTRAL, 5, 9), Alicanto => (NIDO, 4, 7), Ballena => (CAMINANTE, 3, 6), Geoglifo | Geiser => (NORTE, 3, 5) }
}

/// ¿Este mueble puede venir con cosas?
fn guarda(b: Bloque) -> bool { matches!(muebles::familia(b), Some((F::Baul | F::Comoda | F::Ropero | F::Velador | F::Refrigerador | F::Barril | F::Meson | F::Escritorio, _))) }
impl Mundo {
    /// Llena un mueble original del mundo si es la primera vez que se abre. Devuelve si le puso algo.
    pub fn surtir(&mut self, c: [i32; 3]) -> bool {
        let b = self.leer(c[0], c[1], c[2]);
        if !guarda(b) || self.gen.version < 3 || self.gen.version >= 100 || self.saqueados.contains(&c) || self.cofres.contains_key(&c) { return false; }
        // lo que puso un jugador no trae nada: tiene que estar igual que cuando se generó
        let col = self.gen.columna(c[0] >> 4, c[2] >> 4);
        if tipo(col.b[crate::genera::indice((c[0] & 15) as usize, c[1] as usize, (c[2] & 15) as usize)]) != tipo(b) { return false; }
        self.saqueados.insert(c);
        let mut z = Azar::nuevo(self.gen.semilla ^ revolver((c[0] as u32 as u64) << 32 | c[2] as u32 as u64) ^ c[1] as u64);
        let a = self.gen.aldea_cercana(c[0], c[2], 1).filter(|a| a.contiene(c[0], c[2]));
        let lugar = a.as_ref().and_then(|a| a.lugar(c[0], c[2]));
        let f = muebles::familia(b).unwrap().0;
        let zona: Tabla = match a.as_ref().map(|a| a.zona) { Some(Zona::Norte) => NORTE, Some(Zona::Centro) => CENTRO, Some(Zona::Sur) => SUR, Some(Zona::Patagonia) => AUSTRAL, None => PIRQUEN };
        let sitio = self.gen.sitio_en(c[0], c[2]).map(|q| de_lugar(q.que)); let zona = sitio.map_or(zona, |q| q.0);
        let (t, n) = match (f, lugar) {
            _ if sitio.is_some() => { let (t, a, b) = sitio.unwrap(); if f == F::Baul { (t, z.entero(a, b)) } else { (t, z.entero(1, 4)) } }
            _ if a.is_none() => (PIRQUEN, z.entero(4, 9)),
            (_, Some(Tipo::Fabrica | Tipo::Estacion | Tipo::Bomberos)) => (TALLER, z.entero(2, 6)), (_, Some(Tipo::Carabineros | Tipo::Garita)) => (RETEN, z.entero(2, 5)),
            (F::Refrigerador | F::Meson, _) => (COCINA, z.entero(1, 5)), (F::Ropero | F::Comoda, _) => (ROPA, z.entero(1, 5)), (F::Baul, _) => (CASERO, z.entero(3, 8)), (F::Barril, _) => (zona, z.entero(2, 5)), _ => (CASERO, z.entero(0, 3)),
        };
        // en las casas la mayoría de los muebles está vacía: lo bueno se busca en baúles y barriles
        if a.is_some() && z.suerte(if matches!(f, F::Baul | F::Barril) { 0.25 } else { 0.72 }) { return false; }
        let n = if a.is_some() { (n + 1) / 2 } else { n };
        let mut v = [None; COFRE];
        for _ in 0..n {
            let t = if z.suerte(0.3) { zona } else { t };
            let total: u32 = t.iter().map(|q| q.3).sum(); let mut k = z.entero(0, total as i32) as u32;
            let q = t.iter().find(|q| { if k < q.3 { true } else { k -= q.3; false } }).unwrap();
            let i = z.entero(0, COFRE as i32) as usize; if v[i].is_none() { v[i] = Some((q.0, z.entero(q.1 as i32, q.2 as i32 + 1) as u16)); }
        }
        // las casas de los cuicos traen algo mejor
        if lugar == Some(Tipo::Mansion) && z.suerte(0.5) { v[13] = Some(if z.suerte(0.3) { (LINGOTE_ORO, 2) } else { (LINGOTE_PLATA, 3) }); }
        if v.iter().all(|p| p.is_none()) { return false; }
        self.cofres.insert(c, v); true
    }
    pub fn saqueados_a(&self) -> String { self.saqueados.iter().map(|c| format!("{} {} {}\n", c[0], c[1], c[2])).collect() }
    pub fn saqueados_de(&mut self, t: &str) { self.saqueados = t.lines().filter_map(|l| { let v: Vec<i32> = l.split(' ').filter_map(|n| n.parse().ok()).collect(); v.try_into().ok() }).collect(); }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    /// En el pueblo de partida hay muebles con cosas; al volver a mirarlos no se llenan de nuevo, y los que pone un jugador vienen vacíos.
    #[test]
    fn los_muebles_del_pueblo_traen_cosas_una_sola_vez() {
        let mut m = Mundo::nuevo(2026, crate::genera::VERSION, None, 5);
        let a = m.gen.aldea_cercana(0, 0, 6).expect("sin pueblos"); let q = v3(a.x as f32, a.y as f32 + 1.0, a.z as f32); println!("{} en {} {} {}", a.nombre, a.x, a.y, a.z);
        let t = std::time::Instant::now();
        while m.estado().0 < 75 && t.elapsed().as_secs() < 60 { m.cargar_sin_dibujar(q); std::thread::sleep(std::time::Duration::from_millis(2)); }
        let (mut n, mut llenos, mut cosas) = (0, vec![], std::collections::BTreeMap::new());
        for x in a.x - 64..a.x + 64 { for z in a.z - 64..a.z + 64 { for y in a.y - 4..a.y + 25 { let b = m.leer(x, y, z); if !guarda(b) { continue; } n += 1; if m.surtir([x, y, z]) { llenos.push([x, y, z]); for q in m.cofres[&[x, y, z]].iter().flatten() { *cosas.entry(def(q.0).nombre).or_insert(0) += q.1; } } } } }
        println!("{n} muebles, {} con algo: {cosas:?}", llenos.len());
        assert!(llenos.len() > 5 && cosas.len() > 8);
        m.cofres.clear(); assert!(llenos.iter().all(|c| !m.surtir(*c)));
    }
}
