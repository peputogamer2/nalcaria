//! Controles para jugar con los pulgares: palanca que aparece donde apoyas el dedo, mirar deslizando y botones grandes.
use crate::Opciones;
use puelche::prelude::*;

/// Lo que el jugador quiere hacer en este cuadro, venga del teclado o de los dedos.
#[derive(Default, Clone, Copy, Debug)]
pub struct Mando { pub lado: f32, pub frente: f32, pub salto: bool, pub salto_nuevo: bool, pub abajo: bool, pub correr: bool, pub volar: bool, pub mira: Vec2, pub romper: bool, pub romper_nuevo: bool, pub colocar: bool, pub colocar_nuevo: bool, pub tomar: bool, pub casilla: Option<usize>, pub inventario: bool, pub pausa: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Uso { Palanca, Mirar, Romper, Colocar, Subir, Bajar, Volar, Tomar, Inventario, Pausa, Casilla(usize) }
#[derive(Default)]
pub struct Tactil { dedos: Vec<(u32, Uso, Vec2)>, palanca: Option<(Vec2, Vec2)>, corre: bool }

const RADIO: f32 = 58.0;

/// Dónde va cada botón: (uso, centro, radio). Se adapta al ancho de pantalla, al tamaño elegido y a los zurdos.
pub fn botones(t: Vec2, op: &Opciones, vuela: bool) -> Vec<(Uso, Vec2, f32)> {
    let k = op.botones;
    let x = |d: f32| if op.zurdo { d } else { t.x - d };
    let y = |d: f32| t.y - d;
    let mut v = vec![
        (Uso::Romper, v2(x(48.0 + 164.0 * k), y(66.0 + 48.0 * k)), 43.0 * k), (Uso::Colocar, v2(x(48.0 + 164.0 * k), y(66.0 + 146.0 * k)), 37.0 * k),
        (Uso::Subir, v2(x(48.0 + 48.0 * k), y(66.0 + 140.0 * k)), 43.0 * k), (Uso::Bajar, v2(x(48.0 + 48.0 * k), y(66.0 + 42.0 * k)), 35.0 * k),
        (Uso::Volar, v2(x(48.0 + 48.0 * k), y(66.0 + 236.0 * k)), 27.0 * k),
        (Uso::Pausa, v2(x(66.0), 36.0), 24.0), (Uso::Inventario, v2(x(128.0), 36.0), 24.0), (Uso::Tomar, v2(x(190.0), 36.0), 24.0),
    ];
    let _ = vuela;
    // nunca fuera de la pantalla, aunque los botones sean gigantes
    for b in &mut v { b.1.x = b.1.x.clamp(b.2 + 4.0, t.x - b.2 - 4.0); b.1.y = b.1.y.clamp(b.2 + 4.0, t.y - b.2 - 4.0); }
    v
}
/// Las nueve casillas de abajo, compartidas por el dibujo y el toque.
pub fn casillas(t: Vec2, tactil: bool) -> [Rect; 9] {
    let (l, e, m) = if tactil { let l = if t.x < 1000.0 { 41.0 } else { 47.0 }; (l, 5.0, 8.0) } else { (50.0, 7.0, 18.0) };
    std::array::from_fn(|i| rect(t.x / 2.0 + (i as f32 - 4.5) * (l + e) + e / 2.0, t.y - m - l, l, l))
}

impl Tactil {
    pub fn soltar(&mut self) { *self = Tactil::default(); }
    fn uso(&self, p: Vec2, t: Vec2, op: &Opciones, vuela: bool) -> Uso {
        // el botón más cercano gana, con un margen: el pulgar tapa lo que toca
        if let Some(b) = botones(t, op, vuela).into_iter().map(|(u, c, r)| ((p - c).largo() - r, u)).filter(|b| b.0 < 9.0).min_by(|a, b| a.0.total_cmp(&b.0)) { return b.1; }
        if let Some(i) = casillas(t, true).iter().position(|r| r.crecer(3.0).contiene(p)) { return Uso::Casilla(i); }
        let palanca = if op.zurdo { p.x > t.x * 0.58 } else { p.x < t.x * 0.42 };
        if palanca && p.y > t.y * 0.3 && self.palanca.is_none() { Uso::Palanca } else { Uso::Mirar }
    }
    pub fn leer(&mut self, en: &Entrada, escala: f32, t: Vec2, op: &Opciones, vuela: bool) -> Mando {
        let mut m = Mando::default();
        for d in &en.dedos {
            let p = d.pos / escala;
            if d.nuevo {
                let u = self.uso(d.inicio / escala, t, op, vuela);
                self.dedos.retain(|q| q.0 != d.id);
                self.dedos.push((d.id, u, d.inicio / escala));
                match u {
                    Uso::Palanca => { self.palanca = Some((p, p)); self.corre = false; }
                    Uso::Romper => m.romper_nuevo = true, Uso::Colocar => m.colocar_nuevo = true, Uso::Volar => m.volar = true, Uso::Tomar => m.tomar = true,
                    Uso::Casilla(i) => m.casilla = Some(i), Uso::Inventario => m.inventario = true, Uso::Pausa => m.pausa = true,
                    _ => {}
                }
            }
            let Some(i) = self.dedos.iter().position(|q| q.0 == d.id) else { continue };
            match self.dedos[i].1 {
                Uso::Palanca => if let Some((base, pos)) = &mut self.palanca {
                    *pos = p;
                    let v = *pos - *base;
                    // si el dedo se aleja mucho, la base lo sigue: nunca se "acaba" la palanca
                    if v.largo() > RADIO * 1.5 { *base = *pos - v.unitario() * (RADIO * 1.5); }
                    let v = (*pos - *base) / RADIO;
                    let n = v.largo();
                    if n > 0.14 { let u = v / n; let f = suave(0.14, 0.75, n); m.lado = u.x * f; m.frente = -u.y * f; }
                    self.corre = n > 1.22 && -v.y > n * 0.6;
                    m.correr = self.corre;
                },
                // también se mira arrastrando desde Romper y Colocar: apuntar y picar con un solo pulgar
                Uso::Mirar | Uso::Romper | Uso::Colocar => {
                    let a = d.mov / escala;
                    // movimientos rápidos giran un poco más; los lentos dan precisión
                    let r = 0.75 + 0.55 * suave(2.0, 26.0, a.largo());
                    m.mira += a * (0.0062 * r * op.sens);
                    if self.dedos[i].1 == Uso::Romper { m.romper = true; } else if self.dedos[i].1 == Uso::Colocar { m.colocar = true; }
                    if op.gestos && self.dedos[i].1 == Uso::Mirar {
                        // gestos opcionales: toque corto coloca, dejar el dedo quieto rompe
                        let lejos = (p - self.dedos[i].2).largo();
                        if d.soltado && !d.cancelado && d.edad < 0.22 && lejos < 10.0 { m.colocar_nuevo = true; }
                        if d.edad > 0.3 && lejos < 14.0 { m.romper = true; if d.edad - 0.3 < 0.02 { m.romper_nuevo = true; } }
                    }
                }
                Uso::Subir => { m.salto = true; m.salto_nuevo |= d.nuevo; }
                Uso::Bajar => m.abajo = true,
                _ => {}
            }
        }
        self.dedos.retain(|q| en.dedos.iter().any(|d| d.id == q.0 && !d.soltado));
        if !self.dedos.iter().any(|q| q.1 == Uso::Palanca) { self.palanca = None; self.corre = false; }
        m
    }
    fn activo(&self, u: Uso) -> bool { self.dedos.iter().any(|q| q.1 == u) }

    pub fn dibujar(&self, g: &mut Pintor, op: &Opciones, vuela: bool) {
        let t = g.tamano();
        let (claro, cobre, fondo) = (Color::hex(0xf4ecdc), Color::hex(0xe08a4c), Color::hex(0x101d23));
        let (base, pos) = self.palanca.unwrap_or_else(|| { let b = v2(if op.zurdo { t.x - 138.0 } else { 138.0 }, t.y - 132.0); (b, b) });
        let a = if self.palanca.is_some() { 1.0 } else { 0.55 };
        g.circulo(base, RADIO, fondo.alfa(0.32 * a)); g.anillo(base, RADIO, 2.0, if self.corre { cobre } else { claro }.alfa(0.5 * a));
        let v = pos - base;
        let v = if v.largo() > RADIO { v.unitario() * RADIO } else { v };
        g.circulo(base + v, 25.0, if self.corre { cobre } else { claro }.alfa(0.75 * a));
        for (u, c, r) in botones(t, op, vuela) {
            let ap = self.activo(u) || (u == Uso::Volar && vuela);
            g.circulo(c, r, if ap { cobre.alfa(0.72) } else { fondo.alfa(0.42) });
            g.anillo(c, r, 1.6, claro.alfa(if ap { 0.9 } else { 0.42 }));
            let q = claro.alfa(0.92);
            let k = r / 40.0;
            let p = |x: f32, y: f32| c + v2(x, y) * k;
            let gr = (3.4 * k).max(2.0);
            let raya = |g: &mut Pintor, a: Vec2, b: Vec2| { g.linea(a, b, gr, q); g.circulo(a, gr / 2.0, q); g.circulo(b, gr / 2.0, q); };
            match u {
                Uso::Romper => { g.borde(Rect::centrado(c, 32.0 * k, 32.0 * k), 5.0 * k, gr, q); for (a, b) in [(p(-4.0, -15.0), p(3.0, -5.0)), (p(3.0, -5.0), p(-5.0, 3.0)), (p(-5.0, 3.0), p(4.0, 15.0)), (p(3.0, -5.0), p(15.0, -2.0))] { raya(g, a, b); } }
                Uso::Colocar => { g.borde(Rect::centrado(c, 32.0 * k, 32.0 * k), 5.0 * k, gr, q); raya(g, p(-8.0, 0.0), p(8.0, 0.0)); raya(g, p(0.0, -8.0), p(0.0, 8.0)); }
                Uso::Subir => { raya(g, p(-13.0, 6.0), p(0.0, -8.0)); raya(g, p(0.0, -8.0), p(13.0, 6.0)); }
                Uso::Bajar => { raya(g, p(-13.0, -6.0), p(0.0, 8.0)); raya(g, p(0.0, 8.0), p(13.0, -6.0)); }
                Uso::Volar => { for s in [-1.0, 1.0] { raya(g, p(0.0, 8.0), p(s * 11.0, -6.0)); raya(g, p(s * 11.0, -6.0), p(s * 24.0, -2.0)); } }
                Uso::Pausa => { raya(g, p(-7.0, -11.0), p(-7.0, 11.0)); raya(g, p(7.0, -11.0), p(7.0, 11.0)); }
                Uso::Inventario => for (x, y) in [(-8.0, -8.0), (8.0, -8.0), (-8.0, 8.0), (8.0, 8.0)] { g.caja_redonda(Rect::centrado(p(x, y), 12.0 * k, 12.0 * k), 3.0 * k, q); },
                Uso::Tomar => { g.anillo(c, 11.0 * k, gr, q); for (x, y) in [(0.0, 1.0), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] { raya(g, p(x * 11.0, y * 11.0), p(x * 19.0, y * 19.0)); } }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    const T: Vec2 = v2(1100.0, 500.0);
    fn op() -> Opciones { Opciones::de_fabrica(true) }
    #[test]
    fn nada_se_encima_en_pantallas_comunes() {
        for ancho in [800.0, 889.0, 1000.0, 1083.0, 1111.0, 1200.0] { for zurdo in [false, true] { for k in [0.8, 1.0, 1.15] {
            let t = v2(ancho, 500.0);
            let o = Opciones { zurdo, botones: k, ..op() };
            let b = botones(t, &o, true);
            for i in 0..b.len() {
                for j in 0..i { assert!((b[i].1 - b[j].1).largo() > b[i].2 + b[j].2, "{:?} sobre {:?} en {ancho}", b[i].0, b[j].0); }
                for r in casillas(t, true) { let q = v2(b[i].1.x.clamp(r.x, r.derecha()), b[i].1.y.clamp(r.y, r.abajo())); assert!((b[i].1 - q).largo() > b[i].2, "{:?} sobre la barra en {ancho} k{k}", b[i].0); }
                assert!(if zurdo { b[i].1.x < ancho * 0.58 } else { b[i].1.x > ancho * 0.42 });
            }
        } } }
    }
    #[test]
    fn caminar_mirar_y_romper_a_la_vez() {
        let (mut c, mut e, o) = (Tactil::default(), Entrada::default(), op());
        let r = botones(T, &o, false)[0].1;
        for (i, p) in [v2(150.0, 350.0), v2(600.0, 200.0), r].iter().enumerate() { e.recibir(Evento::Dedo(i as u32, Fase::Baja, p.x * 2.0, p.y * 2.0)); }
        let m = c.leer(&e, 2.0, T, &o, false);
        assert!(m.romper_nuevo && m.romper && m.frente == 0.0);
        for d in &mut e.dedos { d.nuevo = false; }
        e.recibir(Evento::Dedo(0, Fase::Mueve, 300.0, 700.0 - RADIO * 2.0));
        e.recibir(Evento::Dedo(1, Fase::Mueve, 1280.0, 400.0));
        let m = c.leer(&e, 2.0, T, &o, false);
        assert!(m.frente > 0.95 && m.lado.abs() < 0.01 && m.mira.x > 0.1 && m.romper);
        e.recibir(Evento::Dedo(0, Fase::Mueve, 300.0, 700.0 - RADIO * 2.7));
        assert!(c.leer(&e, 2.0, T, &o, false).correr);
        e.recibir(Evento::Foco(false));
        c.leer(&e, 2.0, T, &o, false);
        assert!(c.dedos.is_empty() && c.palanca.is_none());
    }
    #[test]
    fn gestos_opcionales() {
        let mut o = op();
        for g in [false, true] {
            o.gestos = g;
            let (mut c, mut e) = (Tactil::default(), Entrada::default());
            e.recibir(Evento::Dedo(0, Fase::Baja, 600.0, 200.0));
            c.leer(&e, 1.0, T, &o, false);
            e.recibir(Evento::Dedo(0, Fase::Sube, 601.0, 200.0));
            assert_eq!(c.leer(&e, 1.0, T, &o, false).colocar_nuevo, g);
        }
    }
}
