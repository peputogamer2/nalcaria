//! Bolsa del jugador: 9 espacios a mano y 27 guardados.
use crate::{bloques::*, utiles::{se_gasta, vale, Receta}};
pub const MAX: u16 = 99;
pub type Pila = Option<(Bloque, u16)>;
#[derive(Clone)]
pub struct Bolsa { pub p: [Pila; 36], pub mano: usize, pub cursor: Pila, /// Lo que se lleva puesto: sombrero, pecho, pantalón y zapatillas.
    pub puesta: [Pila; 4] }
pub const COFRE: usize = 27;
pub fn pilas_a_texto(p: &[Pila]) -> String { p.iter().map(|p| p.map_or("-".into(), |q| format!("{}:{}", q.0, q.1))).collect::<Vec<_>>().join(",") }
pub fn pilas_de_texto(s: &str, p: &mut [Pila]) { for (t, p) in s.split(',').zip(p) { *p = t.split_once(':').and_then(|(a, n)| Some((a.parse::<Bloque>().ok()?, n.parse::<u16>().ok()?))).filter(|q| q.0 > 0 && crate::muebles::existe(q.0) && (1..=MAX).contains(&q.1)); } }
impl Bolsa {
    pub fn vacia() -> Bolsa { Bolsa { p: [None; 36], mano: 0, cursor: None, puesta: [None; 4] } }
    pub fn libre() -> Bolsa { let mut b = Self::vacia(); for (i, q) in [PASTO, ROCA, TABLAS_ALERCE, TEJUELA, ZINC_AMARILLO, VIDRIO, FAROL, TRONCO_ARAUCARIA, SUSPIRO].into_iter().enumerate() { b.p[i] = Some((q, MAX)); } b }
    pub fn actual(&self) -> Option<Bloque> { self.p[self.mano].map(|p| p.0) }
    /// Suma a pilas existentes y luego a espacios vacíos. Devuelve lo que no cupo.
    pub fn agregar(&mut self, b: Bloque, mut n: u16) -> u16 {
        // lo que se gasta no se junta: cada uno con su propio desgaste
        if se_gasta(b) { return match self.p.iter_mut().find(|q| q.is_none()) { Some(q) => { *q = Some((b, n)); 0 } None => n }; }
        for q in self.p.iter_mut().flatten() { if q.0 == b { let k = n.min(MAX - q.1.min(MAX)); q.1 += k; n -= k; } }
        for q in &mut self.p { if n > 0 && q.is_none() { let k = n.min(MAX); *q = Some((b, k)); n -= k; } }
        n
    }
    /// ¿Hay lugar para al menos uno?
    pub fn cabe(&self, b: Bloque) -> bool { self.p.iter().any(|q| q.is_none_or(|q| q.0 == b && q.1 < MAX && !se_gasta(b))) }
    pub fn cuantos(&self, b: Bloque) -> u32 { self.p.iter().flatten().filter(|q| q.0 == b).map(|q| q.1 as u32).sum() }
    /// Saca uno de lo que sirva para ese ingrediente.
    pub fn quitar_uno(&mut self, b: Bloque) -> bool { let Some(q) = self.p.iter_mut().find(|q| q.is_some_and(|q| crate::utiles::vale(b, q.0))) else { return false }; let v = q.as_mut().unwrap(); if v.1 > 1 { v.1 -= 1; } else { *q = None; } true }
    pub fn quitar(&mut self, b: Bloque, mut n: u16) -> bool {
        if self.cuantos(b) < n as u32 { return false; }
        for q in &mut self.p { if let Some(v) = q { if v.0 == b { let k = n.min(v.1); v.1 -= k; n -= k; if v.1 == 0 { *q = None; } } } }
        true
    }
    /// ¿Alcanza para esta receta? Cualquier tabla sirve donde se piden tablas.
    pub fn alcanza(&self, r: &Receta) -> bool { r.de.iter().all(|d| self.sirven(d.0) >= d.1 as u32) }
    pub fn sirven(&self, pide: Bloque) -> u32 { self.p.iter().flatten().filter(|q| vale(pide, q.0)).map(|q| q.1 as u32).sum() }
    /// Fabrica si alcanza y cabe el resultado; si no, no toca nada.
    pub fn fabricar(&mut self, r: &Receta) -> bool {
        if !self.alcanza(r) { return false; }
        let mut o = self.clone();
        for (pide, n) in &r.de { let mut n = *n; for q in &mut o.p { if let Some(v) = q { if n > 0 && vale(*pide, v.0) { let k = n.min(v.1); v.1 -= k; n -= k; if v.1 == 0 { *q = None; } } } } }
        if o.agregar(r.da, r.n) > 0 { return false; }
        *self = o; true
    }
    pub fn gastar(&mut self) { if let Some(v) = &mut self.p[self.mano] { v.1 -= 1; if v.1 == 0 { self.p[self.mano] = None; } } }
    /// Clic en un espacio: tomar, dejar, juntar o intercambiar. Con `una` se deja o toma de a poco.
    pub fn clic(&mut self, i: usize, una: bool) { Self::clic_en(&mut self.cursor, &mut self.p[i], una) }
    /// Lo mismo para cualquier casilla: también las de un baúl.
    pub fn clic_en(cursor: &mut Pila, casilla: &mut Pila, una: bool) {
        match (&mut *cursor, casilla) {
            (c @ None, s @ Some(_)) => if una && !se_gasta(s.unwrap().0) { let v = s.as_mut().unwrap(); let k = v.1.div_ceil(2); *c = Some((v.0, k)); v.1 -= k; if v.1 == 0 { *s = None; } } else { *c = s.take(); },
            (Some(c), Some(v)) if v.0 == c.0 && se_gasta(c.0) => std::mem::swap(c, v),
            (Some(c), s) if una && !se_gasta(c.0) && s.is_none_or(|v| v.0 == c.0 && v.1 < MAX) => { let v = s.get_or_insert((c.0, 0)); v.1 += 1; c.1 -= 1; if c.1 == 0 { *cursor = None; } }
            (Some(c), Some(v)) if v.0 == c.0 => { let k = c.1.min(MAX - v.1); v.1 += k; c.1 -= k; if c.1 == 0 { *cursor = None; } }
            (c, s) => std::mem::swap(c, s),
        }
    }
    /// Pone un bloque a mano: si ya está lo selecciona, si no usa un espacio libre o el actual.
    pub fn traer(&mut self, b: Bloque, n: u16) {
        if let Some(i) = self.p[..9].iter().position(|p| p.is_some_and(|q| q.0 == b)) { self.mano = i; return; }
        if self.p[self.mano].is_some() { if let Some(i) = self.p[..9].iter().position(|p| p.is_none()) { self.mano = i; } }
        self.p[self.mano] = Some((b, n));
    }
    /// Defensa total y lo que resiste a los golpes grandes, como en Minecraft.
    pub fn defensa(&self) -> (f32, f32) { self.puesta.iter().flatten().fold((0.0, 0.0), |a, q| (a.0 + crate::utiles::coraza(q.0), a.1 + crate::utiles::dureza(q.0))) }
    /// Lo que se ve puesto, en un número: tres bits por prenda.
    pub fn ropa(&self) -> u16 { self.puesta.iter().enumerate().fold(0, |a, (i, q)| a | q.and_then(|q| crate::utiles::prenda(q.0)).map_or(0, |p| p.1 as u16 + 1) << (i * 3)) }
    /// Se pone la prenda de esa casilla; lo que hubiera en su lugar vuelve a la casilla.
    pub fn vestir(&mut self, i: usize) -> bool { let Some((k, _)) = self.p[i].and_then(|q| crate::utiles::prenda(q.0)) else { return false }; std::mem::swap(&mut self.p[i], &mut self.puesta[k]); true }
    pub fn a_texto(&self) -> String { pilas_a_texto(&self.p) }
    pub fn de_texto(s: &str) -> Bolsa { let mut b = Self::vacia(); pilas_de_texto(s, &mut b.p); b }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn agrega_junta_y_quita() {
        let mut b = Bolsa::vacia();
        assert_eq!(b.agregar(ROCA, 150), 0);
        assert_eq!((b.p[0], b.p[1]), (Some((ROCA, 99)), Some((ROCA, 51))));
        assert!(b.quitar(ROCA, 120) && !b.quitar(ROCA, 31) && b.cuantos(ROCA) == 30);
        assert_eq!(b.agregar(ARENA, 5000), 5000 - 35 * 99);
    }
    #[test]
    fn clics_no_crean_ni_pierden_bloques() {
        let mut b = Bolsa::vacia(); b.agregar(ROCA, 80); b.agregar(ARENA, 40);
        let mut z = puelche::azar::Azar::nuevo(4);
        for _ in 0..20000 {
            b.clic(z.entero(0, 36) as usize, z.suerte(0.5));
            let c = |q| b.cuantos(q) + b.cursor.filter(|p| p.0 == q).map_or(0, |p| p.1 as u32);
            assert_eq!((c(ROCA), c(ARENA)), (80, 40));
        }
        assert_eq!(Bolsa::de_texto(&b.a_texto()).p, b.p);
    }
}
