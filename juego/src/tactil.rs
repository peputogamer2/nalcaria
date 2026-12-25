//! Controles para jugar con los pulgares: palanca que aparece donde apoyas el dedo, mirar deslizando y botones grandes.
use crate::Opciones;
use puelche::prelude::*;

/// Lo que el jugador quiere hacer en este cuadro, venga del teclado o de los dedos.
#[derive(Default, Clone, Copy, Debug)]
pub struct Mando { pub chat: bool, pub lado: f32, pub frente: f32, pub salto: bool, pub salto_nuevo: bool, pub abajo: bool, pub correr: bool, pub volar: bool, pub mira: Vec2, pub romper: bool, pub romper_nuevo: bool, pub colocar: bool, pub colocar_nuevo: bool, pub tomar: bool, pub casilla: Option<usize>, pub inventario: bool, pub pausa: bool, pub vista: bool, pub vuelo_libre: bool, /// Soltar uno, o todo lo que hay en la mano.
    pub soltar: bool, pub soltar_todo: bool, /// Dónde se está tocando el mundo, de -1 a 1 desde el centro.
    pub punto: Option<Vec2>, /// La orden viene de un dedo: tocar a un animal o enemigo le pega.
    pub dedo: bool, /// Apretó el botón de tratar: hablar, alimentar, esquilar u ordeñar.
    pub tratar: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Uso { Palanca, Mirar, Tratar, Subir, Bajar, Volar, Correr, Tomar, Inventario, Pausa, Camara, Chat, Casilla(usize) }
/// Un dedo apoyado: qué hace, dónde partió, si ya giró la cámara, y dónde y desde cuándo está quieto.
struct Dedito { id: u32, uso: Uso, inicio: Vec2, movido: bool, ancla: Vec2, desde: f32, edad: f32 }
#[derive(Default)]
pub struct Tactil { dedos: Vec<Dedito>, picando: Option<u32>, pub dedo: Option<Vec2>, /// Dedo apoyado sobre el mundo y cuánto falta para empezar a romper (0 a 1).
    pub toque: Option<(Vec2, f32)>, fijo: bool, palanca: Option<(Vec2, Vec2)>, corre: bool, /// Qué se le puede hacer al que está al frente; muestra un botón sobre la barra.
    pub trato: Option<&'static str> }

const RADIO: f32 = 58.0;
/// Segundos con el dedo quieto para empezar a romper, y cuánto puede temblar sin contar como movimiento.
const QUIETO: f32 = 14.0;

/// Dónde va cada botón: (uso, centro, radio). Se adapta al ancho de pantalla, al tamaño elegido y a los zurdos.
pub fn botones(t: Vec2, op: &Opciones, vuela: bool, puede: bool) -> Vec<(Uso, Vec2, f32)> {
    let k = op.botones;
    let x = |d: f32| if op.zurdo { d } else { t.x - d };
    let y = |d: f32| t.y - d;
    let mut v = vec![(Uso::Pausa, v2(x(66.0), 36.0), 24.0), (Uso::Tomar, v2(x(128.0), 36.0), 24.0), (Uso::Camara, v2(x(190.0), 36.0), 24.0)];
    if op.conectado || op.charla { v.push((Uso::Chat, v2(x(252.0), 36.0), 24.0)); }
    // la bolsa va pegada a la barra, donde llega el pulgar sin soltar la mira
    let c = casillas(t, true);
    v.push((Uso::Inventario, v2(if op.zurdo { c[0].x - 28.0 } else { c[8].derecha() + 28.0 }, c[0].centro().y), 22.0));
    // Volando, Subir y Bajar quedan uno sobre otro, grandes, justo donde descansa el pulgar.
    if vuela { v.extend([(Uso::Subir, v2(x(44.0 + 50.0 * k), y(66.0 + 152.0 * k)), 48.0 * k), (Uso::Bajar, v2(x(44.0 + 50.0 * k), y(66.0 + 50.0 * k)), 48.0 * k), (Uso::Volar, v2(x(44.0 + 50.0 * k), y(66.0 + 236.0 * k)), 31.0 * k)]); }
    else { v.extend([(Uso::Subir, v2(x(44.0 + 54.0 * k), y(66.0 + 62.0 * k)), 52.0 * k), (Uso::Volar, v2(x(44.0 + 54.0 * k), y(66.0 + 154.0 * k)), 33.0 * k), (Uso::Bajar, v2(x(44.0 + 144.0 * k), y(66.0 + 34.0 * k)), 29.0 * k)]); }
    // como en Bedrock: correr va sobre la palanca, al alcance del otro pulgar
    v.push((Uso::Correr, centro_palanca(t, op) - v2(0.0, RADIO + 14.0 + 26.0 * k), 26.0 * k));
    if !puede { v.retain(|b| b.0 != Uso::Volar); }
    // nunca fuera de la pantalla, aunque los botones sean gigantes
    for b in &mut v { b.1.x = b.1.x.clamp(b.2 + 4.0, t.x - b.2 - 4.0); b.1.y = b.1.y.clamp(b.2 + 4.0, t.y - b.2 - 4.0); }
    v
}
/// Las nueve casillas de abajo, compartidas por el dibujo y el toque.
pub fn casillas(t: Vec2, tactil: bool) -> [Rect; 9] {
    let (l, e, m) = if tactil { let l = if t.x < 1000.0 { 41.0 } else { 47.0 }; (l, 5.0, 8.0) } else { (50.0, 7.0, 18.0) };
    std::array::from_fn(|i| rect(t.x / 2.0 + (i as f32 - 4.5) * (l + e) + e / 2.0, t.y - m - l, l, l))
}

/// Botón que aparece al mirar de cerca a alguien.
fn boton_trato(t: Vec2) -> Rect { let c = casillas(t, true); Rect::centrado(v2(t.x / 2.0, c[0].y - 32.0), 132.0, 40.0) }
/// Lugar de descanso de la palanca, y fijo de la cruceta.
fn centro_palanca(t: Vec2, op: &Opciones) -> Vec2 { v2(if op.zurdo { t.x - 138.0 } else { 138.0 }, t.y - 132.0) }
/// Palancas y botones de un mando, en órdenes para el juego. `corre` se prende con L3 y dura hasta dejar de caminar.
pub fn de_mando(p: &puelche::entrada::Mando, corre: &mut bool, sens: f32, dt: f32, mano: usize) -> Mando {
    use BotonMando::*;
    if p.pulsado(L3) { *corre = !*corre; }
    if p.izq.largo() < 0.3 { *corre = false; }
    // empujar poco da precisión y empujar a fondo gira rápido
    let g = p.der * p.der.largo();
    let paso = (p.pulsado(R1) || p.pulsado(Derecha)) as i32 - (p.pulsado(L1) || p.pulsado(Izquierda)) as i32;
    Mando { lado: p.izq.x, frente: p.izq.y, salto: p.baja(A), salto_nuevo: p.pulsado(A), abajo: p.baja(B), correr: *corre, volar: p.pulsado(Arriba), mira: v2(g.x * 3.4, -g.y * 2.3) * (sens * dt),
        romper: p.baja(R2), romper_nuevo: p.pulsado(R2), colocar: p.baja(L2), colocar_nuevo: p.pulsado(L2), tomar: p.pulsado(X), vista: p.pulsado(R3), soltar: p.pulsado(Abajo), casilla: (paso != 0).then(|| (mano as i32 + paso).rem_euclid(9) as usize), ..Default::default() }
}
impl Mando {
    /// Junta dos formas de jugar a la vez: nada impide usar mando y teclado.
    pub fn mas(self, o: Mando) -> Mando {
        let s = self;
        Mando { lado: (s.lado + o.lado).clamp(-1.0, 1.0), frente: (s.frente + o.frente).clamp(-1.0, 1.0), salto: s.salto || o.salto, salto_nuevo: s.salto_nuevo || o.salto_nuevo, abajo: s.abajo || o.abajo, correr: s.correr || o.correr, volar: s.volar || o.volar, vuelo_libre: s.vuelo_libre || o.vuelo_libre,
            mira: s.mira + o.mira, romper: s.romper || o.romper, romper_nuevo: s.romper_nuevo || o.romper_nuevo, colocar: s.colocar || o.colocar, colocar_nuevo: s.colocar_nuevo || o.colocar_nuevo, tomar: s.tomar || o.tomar,
            casilla: o.casilla.or(s.casilla), inventario: s.inventario || o.inventario, pausa: s.pausa || o.pausa, vista: s.vista || o.vista, soltar: s.soltar || o.soltar, soltar_todo: s.soltar_todo || o.soltar_todo, chat: s.chat || o.chat, punto: s.punto, dedo: s.dedo, tratar: s.tratar || o.tratar }
    }
}
impl Tactil {
    /// Círculo bajo el dedo: se cierra al apoyar y luego se llena mientras se rompe el bloque.
    pub fn cursor(&self, g: &mut Pintor, progreso: f32) {
        let (claro, cobre) = (crate::piel::TIZA, Color::hex(0xe0a030));
        if let Some((c, k)) = self.toque { if k > 0.25 { g.anillo(c, 62.0 - 14.0 * k, 3.0, claro.alfa(0.55 * k)); } }
        let Some(c) = self.dedo else { return };
        g.anillo(c, 50.0, 6.5, Color::hex(0x101c18).alfa(0.45)); g.anillo(c, 49.0, 3.0, claro.alfa(0.9)); g.circulo(c, 5.0, claro.alfa(0.9));
        let n = (progreso.clamp(0.0, 1.0) * 60.0) as i32;
        for i in 0..n { let z = i as f32 / 60.0 * std::f32::consts::TAU - 1.5708; g.circulo(c + v2(z.cos(), z.sin()) * 48.0, 3.6, cobre); }
    }
    pub fn soltar(&mut self) { *self = Tactil { trato: self.trato, ..Default::default() }; }
    fn uso(&self, p: Vec2, t: Vec2, op: &Opciones, vuela: bool, puede: bool) -> Uso {
        // el botón más cercano gana, con un margen: el pulgar tapa lo que toca
        if let Some(b) = botones(t, op, vuela, puede).into_iter().map(|(u, c, r)| ((p - c).largo() - r, u)).filter(|b| b.0 < 9.0).min_by(|a, b| a.0.total_cmp(&b.0)) { return b.1; }
        if let Some(i) = casillas(t, true).iter().position(|r| r.crecer(3.0).contiene(p)) { return Uso::Casilla(i); }
        if self.trato.is_some() && boton_trato(t).crecer(4.0).contiene(p) { return Uso::Tratar; }
        let palanca = if op.zurdo { p.x > t.x * 0.58 } else { p.x < t.x * 0.42 };
        if palanca && p.y > t.y * 0.3 && self.palanca.is_none() { Uso::Palanca } else { Uso::Mirar }
    }
    pub fn leer(&mut self, en: &Entrada, escala: f32, t: Vec2, op: &Opciones, vuela: bool, puede: bool) -> Mando {
        let mut m = Mando { vuelo_libre: op.vuelo_libre, dedo: true, ..Default::default() };
        self.dedo = None; self.toque = None;
        for d in &en.dedos {
            let p = d.pos / escala;
            if d.nuevo {
                let u = self.uso(d.inicio / escala, t, op, vuela, puede);
                self.dedos.retain(|q| q.id != d.id);
                let q = d.inicio / escala; self.dedos.push(Dedito { id: d.id, uso: u, inicio: q, movido: false, ancla: q, desde: 0.0, edad: 0.0 });
                match u {
                    Uso::Palanca => { self.palanca = Some(if op.cruceta { (centro_palanca(t, op), p) } else { (p, p) }); self.corre = false; }
                    Uso::Correr => self.fijo = !self.fijo,
                    Uso::Tratar => m.tratar = true, Uso::Volar => m.volar = true, Uso::Tomar => m.tomar = true,
                    Uso::Casilla(i) => m.casilla = Some(i), Uso::Inventario => m.inventario = true, Uso::Pausa => m.pausa = true, Uso::Camara => m.vista = true, Uso::Chat => m.chat = true,
                    _ => {}
                }
            }
            let Some(i) = self.dedos.iter().position(|q| q.id == d.id) else { continue };
            match self.dedos[i].uso {
                // dejar el dedo sobre una casilla suelta lo que tiene, como en Bedrock
                Uso::Casilla(k) => if d.edad > 0.6 && !d.soltado && (p - self.dedos[i].inicio).largo() < 26.0 { m.casilla = Some(k); m.soltar_todo = true; self.dedos[i].uso = Uso::Camara; },
                Uso::Palanca => if let Some((base, pos)) = &mut self.palanca {
                    *pos = p;
                    let v = *pos - *base;
                    // si el dedo se aleja mucho, la base lo sigue: nunca se "acaba" la palanca
                    if !op.cruceta && v.largo() > RADIO * 1.5 { *base = *pos - v.unitario() * (RADIO * 1.5); }
                    let v = (*pos - *base) / RADIO;
                    let n = v.largo();
                    if op.cruceta { // ocho direcciones, siempre a paso completo
                        if n > 0.22 { let a = (v.y.atan2(v.x) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4; m.lado = a.cos(); m.frente = -a.sin(); }
                    } else if n > 0.14 { let u = v / n; let f = suave(0.14, 0.75, n); m.lado = u.x * f; m.frente = -u.y * f; }
                    self.corre = (self.fijo || (n > 1.22 && !op.cruceta)) && -v.y > n * 0.6;
                    m.correr = self.corre;
                },
                Uso::Mirar => {
                    let a = d.mov / escala;
                    // movimientos rápidos giran un poco más; los lentos dan precisión
                    let r = 0.75 + 0.55 * suave(2.0, 26.0, a.largo());
                    m.mira += a * (0.0062 * r * op.sens);
                    // Un toque corto usa, coloca o pega. Dejar el dedo quieto rompe; si venía girando la cámara, hay que
                    // detenerse más rato y un anillo avisa antes. Mientras rompe se puede arrastrar al bloque de al lado,
                    // y un barrido rápido lo corta.
                    let pica = self.picando == Some(d.id);
                    let q = &mut self.dedos[i];
                    let rapido = a.largo() / (d.edad - q.edad).max(0.008) > 700.0;
                    q.edad = d.edad;
                    if (p - q.ancla).largo() > if pica { 20.0 } else { QUIETO } {
                        q.ancla = p; q.desde = d.edad;
                        // en Libre los bloques se rompen al instante: arrastrar borraría una hilera sin querer
                        if !pica || puede || rapido { q.movido = true; if pica { self.picando = None; } }
                    }
                    let q = &self.dedos[i]; let pica = self.picando == Some(d.id);
                    let falta = if !q.movido { op.rompe } else if puede { 0.8 } else { 0.5 };
                    let k = ((d.edad - q.desde) / falta).min(1.0);
                    let punto = op.gestos.then(|| v2(q.ancla.x / t.x * 2.0 - 1.0, 1.0 - q.ancla.y / t.y * 2.0));
                    if d.soltado && !d.cancelado && d.edad < 0.26 && !q.movido && !pica { m.colocar_nuevo = true; m.punto = punto; }
                    if !d.soltado && self.picando.is_none() { self.toque = Some((p, k)); }
                    if !d.soltado && (pica || (self.picando.is_none() && k >= 1.0)) {
                        m.romper_nuevo = !pica; m.romper = true; m.punto = punto;
                        self.picando = Some(d.id); self.dedo = Some(p);
                        m.mira = m.mira * 0.6;
                    }
                }
                Uso::Subir => { m.salto = true; m.salto_nuevo |= d.nuevo; }
                Uso::Bajar => m.abajo = true,
                _ => {}
            }
        }
        self.dedos.retain(|q| en.dedos.iter().any(|d| d.id == q.id && !d.soltado));
        if self.picando.is_some_and(|p| !self.dedos.iter().any(|q| q.id == p)) { self.picando = None; }
        if !self.dedos.iter().any(|q| q.uso == Uso::Palanca) { self.palanca = None; self.corre = false; self.fijo = false; }
        m
    }
    fn activo(&self, u: Uso) -> bool { self.dedos.iter().any(|q| q.uso == u) }

    pub fn dibujar(&self, g: &mut Pintor, op: &Opciones, vuela: bool, puede: bool) {
        let t = g.tamano();
        let (claro, cobre, fondo) = (crate::piel::TIZA, Color::hex(0xe0a030), Color::hex(0x101c18));
        let (base, pos) = self.palanca.unwrap_or_else(|| { let b = centro_palanca(t, op); (b, b) });
        let a = if self.palanca.is_some() { 1.0 } else { 0.55 };
        g.circulo(base, RADIO, fondo.alfa(0.32 * a)); g.anillo(base, RADIO, 2.0, if self.corre { cobre } else { claro }.alfa(0.5 * a));
        let v = pos - base;
        let v = if v.largo() > RADIO { v.unitario() * RADIO } else { v };
        if op.cruceta { for (dx, dy) in [(0.0, -1.0), (0.0, 1.0), (1.0, 0.0), (-1.0, 0.0f32)] { let d = v2(dx, dy); let q = v2(-dy, dx); let k = if self.palanca.is_some() && v.largo() > 8.0 && v.unitario().punto(d) > 0.38 { cobre.alfa(0.95) } else { claro.alfa(0.7 * a) }; let (p0, p1, p2) = (base + d * 48.0, base + d * 28.0 + q * 13.0, base + d * 28.0 - q * 13.0); if dx + dy < 0.0 { g.triangulo(p0, p1, p2, k); } else { g.triangulo(p0, p1, p2, k); } } }
        else { g.circulo(base + v, 25.0, if self.corre { cobre } else { claro }.alfa(0.75 * a)); }
        if let Some(q) = self.trato { let r = boton_trato(t); let ap = self.activo(Uso::Tratar); g.caja_redonda(r, 20.0, if ap { cobre } else { fondo.alfa(0.78) }); g.borde(r, 20.0, 1.6, claro.alfa(0.6)); g.texto(q, v2(r.centro().x, r.centro().y - 5.0), 10.5, claro, Alinear::Centro); }
        for (u, c, r) in botones(t, op, vuela, puede) {
            let ap = self.activo(u) || (u == Uso::Volar && vuela) || (u == Uso::Correr && self.fijo);
            g.circulo(c, r, if ap { cobre.alfa(0.72) } else { fondo.alfa(0.55 * op.opaco) });
            g.anillo(c, r, 1.6, claro.alfa(if ap { 0.9 } else { 0.55 * op.opaco }));
            let q = claro.alfa((op.opaco + 0.15).min(1.0));
            let k = r / 40.0;
            let p = |x: f32, y: f32| c + v2(x, y) * k;
            let gr = (3.4 * k).max(2.0);
            let raya = |g: &mut Pintor, a: Vec2, b: Vec2| { g.linea(a, b, gr, q); g.circulo(a, gr / 2.0, q); g.circulo(b, gr / 2.0, q); };
            match u {
                Uso::Subir => { raya(g, p(-13.0, 6.0), p(0.0, -8.0)); raya(g, p(0.0, -8.0), p(13.0, 6.0)); }
                Uso::Bajar => { raya(g, p(-13.0, -6.0), p(0.0, 8.0)); raya(g, p(0.0, 8.0), p(13.0, -6.0)); }
                Uso::Volar => { for s in [-1.0, 1.0] { raya(g, p(0.0, 8.0), p(s * 11.0, -6.0)); raya(g, p(s * 11.0, -6.0), p(s * 24.0, -2.0)); } }
                Uso::Camara => { g.circulo(p(0.0, -8.0), 6.5 * k, q); g.caja_redonda(Rect::centrado(p(0.0, 9.0), 22.0 * k, 14.0 * k), 6.0 * k, q); g.caja_redonda(Rect::centrado(p(0.0, -13.0), 26.0 * k, 3.5 * k), 1.5 * k, q); }
                Uso::Chat => { g.caja_redonda(Rect::centrado(p(0.0, -3.0), 30.0 * k, 20.0 * k), 6.0 * k, q); g.triangulo(p(-9.0, 5.0), p(1.0, 5.0), p(-9.0, 14.0), q); }
                Uso::Correr => { for d in [-9.0, 5.0] { raya(g, p(d - 5.0, -11.0), p(d + 6.0, 0.0)); raya(g, p(d + 6.0, 0.0), p(d - 5.0, 11.0)); } }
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
    #[test]
    fn el_mando_da_ordenes_y_se_suma_al_teclado() {
        let mut e = Entrada::default();
        let mut q = EstadoMando { izq: v2(0.0, 1.0), der: v2(1.0, -1.0), r2: 1.0, ..Default::default() };
        q.poner(BotonMando::L3, true); q.poner(BotonMando::L1, true);
        e.recibir(Evento::Mando(1, Some(q)));
        let mut corre = false;
        let m = de_mando(e.mando(), &mut corre, 1.0, 0.016, 0);
        assert!(m.correr && m.romper_nuevo && m.frente > 0.99 && m.mira.x > 0.0 && m.mira.y > 0.0 && m.casilla == Some(8));
        e.recibir(Evento::Mando(1, Some(EstadoMando::default())));
        assert!(!de_mando(e.mando(), &mut corre, 1.0, 0.016, 0).correr);
        let t = Mando { frente: 1.0, casilla: Some(3), ..Default::default() };
        let r = t.mas(m);
        assert!(r.frente == 1.0 && r.casilla == Some(8) && t.mas(Mando::default()).casilla == Some(3));
    }
    const T: Vec2 = v2(1100.0, 500.0);
    fn op() -> Opciones { Opciones { gestos: false, ..Opciones::de_fabrica(true) } }
    #[test]
    fn nada_se_encima_en_pantallas_comunes() {
        for ancho in [800.0, 889.0, 1000.0, 1083.0, 1111.0, 1200.0] { for zurdo in [false, true] { for k in [0.8, 1.0, 1.15] {
            let t = v2(ancho, 500.0);
            for (vuela, gestos) in [(false, false), (true, false), (false, true), (true, true)] {
            let o = Opciones { zurdo, botones: k, gestos, ..op() };
            let b = botones(t, &o, vuela, true);
            for i in 0..b.len() {
                for j in 0..i { assert!((b[i].1 - b[j].1).largo() > b[i].2 + b[j].2, "{:?} sobre {:?} en {ancho}", b[i].0, b[j].0); }
                for r in casillas(t, true) { let q = v2(b[i].1.x.clamp(r.x, r.derecha()), b[i].1.y.clamp(r.y, r.abajo())); assert!((b[i].1 - q).largo() > b[i].2, "{:?} sobre la barra en {ancho} k{k}", b[i].0); }
                assert!(if zurdo == (b[i].0 == Uso::Correr) { b[i].1.x > ancho * 0.42 } else { b[i].1.x < ancho * 0.58 });
            }
            }
        } } }
    }
    #[test]
    fn caminar_y_mirar_a_la_vez() {
        let (mut c, mut e, o) = (Tactil::default(), Entrada::default(), op());
        for (i, p) in [v2(150.0, 350.0), v2(600.0, 200.0)].iter().enumerate() { e.recibir(Evento::Dedo(i as u32, Fase::Baja, p.x * 2.0, p.y * 2.0)); }
        assert!(c.leer(&e, 2.0, T, &o, false, true).frente == 0.0);
        for d in &mut e.dedos { d.nuevo = false; }
        e.recibir(Evento::Dedo(0, Fase::Mueve, 300.0, 700.0 - RADIO * 2.0));
        e.recibir(Evento::Dedo(1, Fase::Mueve, 1280.0, 400.0));
        let m = c.leer(&e, 2.0, T, &o, false, true);
        assert!(m.frente > 0.95 && m.lado.abs() < 0.01 && m.mira.x > 0.1 && !m.romper);
        e.recibir(Evento::Dedo(0, Fase::Mueve, 300.0, 700.0 - RADIO * 2.7));
        assert!(c.leer(&e, 2.0, T, &o, false, true).correr);
        e.recibir(Evento::Foco(false));
        c.leer(&e, 2.0, T, &o, false, true);
        assert!(c.dedos.is_empty() && c.palanca.is_none());
    }
    /// Girar la cámara no rompe ni coloca; detenerse un buen rato sí, y un barrido rápido lo corta.
    #[test]
    fn girar_la_camara_no_rompe() {
        for gestos in [true, false] { for libre in [true, false] {
            let o = Opciones { gestos, ..op() };
            let (mut c, mut e) = (Tactil::default(), Entrada::default());
            let mut ir = |c: &mut Tactil, x: f32, dt: f32| { e.dedos.iter_mut().for_each(|d| { d.nuevo = false; d.edad += dt; }); e.recibir(if e.dedos.is_empty() { Evento::Dedo(0, Fase::Baja, x, 200.0) } else { Evento::Dedo(0, Fase::Mueve, x, 200.0) }); let m = c.leer(&e, 1.0, T, &o, false, libre); for d in &mut e.dedos { d.mov = Vec2::default(); } m };
            ir(&mut c, 700.0, 0.0);
            for x in [718.0, 740.0, 718.0, 700.0] { let m = ir(&mut c, x, 0.2); assert!(!m.romper && !m.romper_nuevo); }
            assert!(!ir(&mut c, 703.0, 0.3).romper && c.toque.is_some());
            assert!(ir(&mut c, 703.0, 0.55).romper_nuevo);
            // temblar no lo corta
            assert!(ir(&mut c, 712.0, 0.05).romper);
            // arrastrar lento sigue con el de al lado, salvo en Libre
            assert!(ir(&mut c, 730.0, 0.1).romper != libre);
            assert!(!ir(&mut c, 830.0, 0.02).romper);
        } }
    }
    #[test]
    fn el_boton_de_tratar_aparece_solo_si_hay_a_quien() {
        let p = boton_trato(T).centro();
        for q in [None, Some("Hablar")] { let (mut c, mut e) = (Tactil { trato: q, ..Default::default() }, Entrada::default()); e.recibir(Evento::Dedo(0, Fase::Baja, p.x, p.y)); assert!(c.leer(&e, 1.0, T, &op(), false, false).tratar == q.is_some()); }
    }
    #[test]
    fn cruceta_y_boton_de_correr() {
        let mut o = op(); o.gestos = true; o.cruceta = true;
        let (mut c, mut e) = (Tactil::default(), Entrada::default());
        let r = botones(T, &o, false, true).iter().find(|b| b.0 == Uso::Correr).unwrap().1;
        e.recibir(Evento::Dedo(0, Fase::Baja, 138.0, 500.0 - 132.0 - 40.0)); e.recibir(Evento::Dedo(1, Fase::Baja, r.x, r.y));
        let m = c.leer(&e, 1.0, T, &o, false, true);
        assert!(m.frente > 0.99 && m.lado.abs() < 0.01 && c.fijo);
        for d in &mut e.dedos { d.nuevo = false; }
        assert!(c.leer(&e, 1.0, T, &o, false, true).correr);
        e.recibir(Evento::Dedo(0, Fase::Mueve, 178.0, 500.0 - 132.0 - 40.0));
        let m = c.leer(&e, 1.0, T, &o, false, true); assert!((m.frente - m.lado).abs() < 0.01 && m.lado > 0.7);
        e.recibir(Evento::Dedo(2, Fase::Baja, 600.0, 200.0)); e.dedos[2].edad = 0.22; e.dedos[2].nuevo = true;
        c.leer(&e, 1.0, T, &o, false, true); assert!(c.toque.is_some_and(|t| t.1 > 0.7));
    }
    #[test]
    fn gestos_opcionales() {
        let mut o = op();
        for g in [false, true] {
            o.gestos = g;
            let (mut c, mut e) = (Tactil::default(), Entrada::default());
            e.recibir(Evento::Dedo(0, Fase::Baja, 600.0, 200.0));
            c.leer(&e, 1.0, T, &o, false, true);
            e.recibir(Evento::Dedo(0, Fase::Sube, 601.0, 200.0));
            let m = c.leer(&e, 1.0, T, &o, false, true);
            assert!(m.colocar_nuevo && m.punto.is_some() == g);
            // mantener quieto rompe donde está el dedo
            let (mut c, mut e) = (Tactil::default(), Entrada::default());
            e.recibir(Evento::Dedo(0, Fase::Baja, 825.0, 125.0));
            c.leer(&e, 1.0, T, &o, false, true);
            e.dedos[0].nuevo = false; e.dedos[0].edad = 0.4;
            let m = c.leer(&e, 1.0, T, &o, false, true);
            assert!(m.romper && m.punto == g.then_some(v2(0.5, 0.5)));
        }
    }
}
