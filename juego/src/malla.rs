//! Convierte bloques en triángulos: propaga la luz, oculta lo que no se ve y comprime cada vértice en 8 bytes.
use crate::{bloques::*, muebles};
use crate::genera::{ALTO, ANCHO};
use std::cell::RefCell;
use std::sync::Arc;

pub const SECCIONES: usize = ALTO / 16;
const L: usize = 48; // la columna y sus 8 vecinas
const CAPA: usize = L * L;

pub type Vertice = [u32; 2];
/// Vértice de los muebles, con posición y textura en dieciseisavos: x9 z9 y12 | normal3 u5 v5 capa9 brilla1 | cielo6 luz6 sombra2 separa3.
pub type VerticeM = [u32; 3];
#[derive(Clone, Copy, Default, Debug)]
pub struct Tramo { pub desde: u32, pub cuads: u32 }
#[derive(Default)]
pub struct Triangulos {
    pub solido: Vec<Vertice>, pub agua: Vec<Vertice>, pub mueble: Vec<VerticeM>, pub t_mueble: [Tramo; SECCIONES], /// Tejados, escaleras y losas: mismo búfer que los muebles, pero se ven de lejos.
    pub t_obra: [Tramo; SECCIONES],
    pub t_solido: [Tramo; SECCIONES], /// Hojas y vidrios: necesitan descartar píxeles, así que van aparte.
    pub t_hoja: [Tramo; SECCIONES], /// Plantas y láminas: de lejos no se dibujan.
    pub t_flora: [Tramo; SECCIONES], pub t_agua: [Tramo; SECCIONES],
    /// Secciones sin nada de luz del cielo: cuevas que no hace falta dibujar desde la superficie.
    pub oscura: [bool; SECCIONES],
}
/// Bloques y tintes de las 9 columnas, ordenadas por z y luego x.
pub struct Vecindad { pub b: [Arc<Vec<Bloque>>; 9], pub tinte: Arc<[u16; 256]> }

const CARAS: [([i32; 3], [[i32; 3]; 4]); 6] = [
    ([1, 0, 0], [[1, 0, 1], [1, 0, 0], [1, 1, 0], [1, 1, 1]]), ([-1, 0, 0], [[0, 0, 0], [0, 0, 1], [0, 1, 1], [0, 1, 0]]),
    ([0, 1, 0], [[0, 1, 1], [1, 1, 1], [1, 1, 0], [0, 1, 0]]), ([0, -1, 0], [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]]),
    ([0, 0, 1], [[0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]), ([0, 0, -1], [[1, 0, 0], [0, 0, 0], [0, 1, 0], [1, 1, 0]]),
];

#[derive(Default)]
struct Mesa { b: Vec<Bloque>, cielo: Vec<u8>, luz: Vec<u8>, cola: Vec<u32>, cola2: Vec<u32> }
thread_local! { static MESA: RefCell<Mesa> = RefCell::default(); } // memoria reutilizada por cada hilo

/// Reparte luz a los vecinos, nivel por nivel, hasta que se apaga.
fn propagar(b: &[Bloque], luz: &mut [u8], cola: &mut Vec<u32>, otra: &mut Vec<u32>, alto: usize, tapa: &[bool; TIPOS]) {
    while !cola.is_empty() {
        otra.clear();
        for &i in cola.iter() {
            let i = i as usize;
            let v = luz[i];
            if v < 2 { continue; }
            let (x, z, y) = (i % L, i / L % L, i / CAPA);
            let mut ir = |j: usize| if !tapa[tipo(b[j]) as usize] {
                let n = v - 1;
                if luz[j] < n { luz[j] = n; otra.push(j as u32); }
            };
            if x > 0 { ir(i - 1); } if x < L - 1 { ir(i + 1); }
            if z > 0 { ir(i - L); } if z < L - 1 { ir(i + L); }
            if y > 0 { ir(i - CAPA); } if y + 1 < alto { ir(i + CAPA); }
        }
        std::mem::swap(cola, otra);
    }
}

pub fn construir(v: &Vecindad) -> Triangulos { MESA.with(|m| hacer(v, &mut m.borrow_mut())) }

fn hacer(v: &Vecindad, m: &mut Mesa) -> Triangulos {
    // tablas rápidas por tipo de bloque
    static TAPA: std::sync::LazyLock<[bool; TIPOS]> = std::sync::LazyLock::new(|| std::array::from_fn(|i| opaco(i as Bloque)));
    // para la luz también tapan los tejados y las losas, aunque no llenen su celda
    static SOMBRA: std::sync::LazyLock<[bool; TIPOS]> = std::sync::LazyLock::new(|| std::array::from_fn(|i| opaco(i as Bloque) || muebles::de_obra(i as Bloque)));
    let (tapa, sombra): (&[bool; TIPOS], &[bool; TIPOS]) = (&TAPA, &SOMBRA);
    let fichas = fichas();
    // solo se trabaja hasta la altura ocupada
    let tope = v.b.iter().map(|b| (b.len() / 256).max(1) - 1).max().unwrap(); // cada columna llega solo hasta su último bloque
    let alto = (tope + 2).min(ALTO);
    m.b.clear(); m.b.resize(CAPA * alto, AIRE);
    for y in 0..alto { for z in 0..L { for c in 0..3 {
        let o = y * 256 + (z % ANCHO) * 16;
        let d = y * CAPA + z * L + c * 16;
        if let Some(f) = v.b[z / ANCHO * 3 + c].get(o..o + 16) { m.b[d..d + 16].copy_from_slice(f); }
    } } }
    m.cielo.clear(); m.cielo.resize(CAPA * alto, 0);
    m.luz.clear(); m.luz.resize(CAPA * alto, 0);
    m.cola.clear();
    // Luz del cielo: baja derecho por cada columna…
    let mut piso = [0u16; CAPA];
    for (c, piso) in piso.iter_mut().enumerate() {
        let (mut n, mut y) = (15u8, alto);
        while y > 0 {
            let i = (y - 1) * CAPA + c;
            let q = m.b[i];
            if q != AIRE && sombra[tipo(q) as usize] { break; }
            if q != AIRE && (tipo(q) == AGUA || fichas[tipo(q) as usize].forma == Figura::Hoja) { n = n.saturating_sub(1); }
            if n == 0 { break; }
            m.cielo[i] = n;
            y -= 1;
        }
        *piso = y as u16;
    }
    // …y luego se cuela por los costados. Solo parten las celdas que tienen algo oscuro al lado.
    for z in 0..L { for x in 0..L {
        let c = z * L + x;
        let mut hasta = piso[c] as usize;
        for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let (a, b) = (x as i32 + dx, z as i32 + dz);
            if (0..L as i32).contains(&a) && (0..L as i32).contains(&b) { hasta = hasta.max(piso[b as usize * L + a as usize] as usize); }
        }
        for y in piso[c] as usize..alto { let i = y * CAPA + c; if y < hasta || m.cielo[i] < 15 { m.cola.push(i as u32); } else { break; } }
        // bajo hojas la luz es distinta entre vecinos aunque ambos vean el cielo
    } }
    propagar(&m.b, &mut m.cielo, &mut m.cola, &mut m.cola2, alto, sombra);
    m.cola.clear();
    let mut hay_obra = false;
    for (i, q) in m.b.iter().enumerate() { if *q == AIRE { continue; } let k = tipo(*q) as usize; hay_obra |= sombra[k] && !tapa[k]; if fichas[k].luz == 0 { continue; } let n = luz(*q); if n > 0 { m.luz[i] = n; m.cola.push(i as u32); } }
    propagar(&m.b, &mut m.luz, &mut m.cola, &mut m.cola2, alto, sombra);

    // un tejado o una losa no llena su celda: lo que la toca se ilumina con la luz de alrededor, no en negro
    let mut prestada: Vec<(usize, u8, u8)> = vec![];
    if hay_obra { for (i, q) in m.b.iter().enumerate() {
        if *q == AIRE || tapa[tipo(*q) as usize] || !sombra[tipo(*q) as usize] { continue; }
        let (mut a, mut b) = (0, 0);
        for d in [1isize, -1, L as isize, -(L as isize), CAPA as isize, -(CAPA as isize)] { let j = i as isize + d; if j < 0 { continue; } match m.cielo.get(j as usize) { Some(c) => { a = a.max(*c); b = b.max(m.luz[j as usize]); } None => a = 15 } }
        prestada.push((i, a, b));
    } }
    for (i, a, b) in prestada { m.cielo[i] = a; m.luz[i] = b; }
    let mut s = Triangulos { solido: Vec::with_capacity(8192), ..Default::default() };
    let (b, cielo, brillo) = (&m.b, &m.cielo, &m.luz);
    // fuera por arriba hay cielo abierto; por abajo, nada
    let leer = |i: isize| -> (Bloque, u32, u32) { if i < 0 { (CIMIENTO, 0, 0) } else if i as usize >= b.len() { (AIRE, 15, 0) } else { let i = i as usize; (b[i], cielo[i] as u32, brillo[i] as u32) } };
    let paso = |d: [i32; 3]| d[1] as isize * CAPA as isize + d[2] as isize * L as isize + d[0] as isize;
    // Desplazamientos ya calculados: por cara y esquina, los tres vecinos que dan sombra suave.
    let esquinas: [[[isize; 3]; 4]; 6] = std::array::from_fn(|c| std::array::from_fn(|k| {
        let (n, q) = (CARAS[c].0, CARAS[c].1[k]);
        let ejes: Vec<usize> = (0..3).filter(|e| n[*e] == 0).collect();
        let lado = |e: usize| { let mut d = n; d[e] = q[e] * 2 - 1; d };
        let mut dd = lado(ejes[0]); dd[ejes[1]] = q[ejes[1]] * 2 - 1;
        [paso(lado(ejes[0])), paso(lado(ejes[1])), paso(dd)]
    }));
    let mut chicos: Vec<VerticeM> = vec![];
    let (mut hojas, mut flora): (Vec<Vertice>, Vec<Vertice>) = (Vec::with_capacity(4096), Vec::with_capacity(2048));
    for sec in 0..SECCIONES {
        let (i0, a0, h0, f0, m0) = (s.solido.len(), s.agua.len(), hojas.len(), flora.len(), s.mueble.len());
        let c0 = chicos.len();
        let mut max_cielo = 0;
        for y in sec * 16..((sec + 1) * 16).min(alto) { for z in 0..16usize { for x in 0..16usize {
            let i = (y * CAPA + (z + 16) * L + x + 16) as isize;
            let q = b[i as usize];
            if q == AIRE { continue; }
            let d = &fichas[tipo(q) as usize];
            // enterrado por los seis lados: no hay nada que dibujar
            if d.forma == Figura::Cubo && y > 0 && y + 1 < alto { let i = i as usize; if [i + 1, i - 1, i + L, i - L, i + CAPA, i - CAPA].iter().all(|j| tapa[tipo(b[*j]) as usize]) { continue; } }
            let tinte = if d.tinte { v.tinte[z * 16 + x] } else { 0xffff } as u32;
            let vert = |p: [i32; 3], n: u32, ao: u32, uv: u32, f: u32, t: u32, c: u32, l: u32| -> Vertice {
                [p[0] as u32 | (p[1] as u32) << 5 | (p[2] as u32) << 13 | n << 18 | ao << 21 | uv << 23 | f << 25 | (t & 15) << 27, t >> 4 | c << 4 | l << 10 | tinte << 16]
            };
            let p0 = [x as i32, y as i32, z as i32];
            if d.forma == Figura::Planta {
                let (_, c, l) = leer(i);
                max_cielo = max_cielo.max(c);
                let t = d.lado as u32;
                for (a, e) in [([0, 0], [1, 1]), ([1, 1], [0, 0]), ([1, 0], [0, 1]), ([0, 1], [1, 0])] {
                    for (uv, (h, yy)) in [(a, 0), (e, 0), (e, 1), (a, 1)].into_iter().enumerate() {
                        flora.push(vert([p0[0] + h[0], p0[1] + yy, p0[2] + h[1]], 6, 3, uv as u32, yy as u32, t, c * 4, l * 4));
                    }
                }
                continue;
            }
            if d.forma == Figura::Mueble {
                let (_, cl, l) = leer(i);
                let obra = sombra[tipo(q) as usize];
                let nevada = crate::clima::capas(q);
                max_cielo = max_cielo.max(cl);
                if muebles::es(q, muebles::F::Maqueta) { continue; } // se dibuja aparte, con lo que tenga adentro
                let (ps, g) = if muebles::es(q, muebles::F::Cable) { (muebles::cableado(q, (0..6).filter(|k| muebles::cable_une(q, leer(i + paso(puelche::circuito::CARAS[*k])).0, *k)).fold(0u8, |a, k| a | 1 << k)), 0) } else { muebles::piezas(muebles::visto(q, |dx, dz| b[(i + dx as isize + dz as isize * L as isize) as usize])) };
                for p in ps { for (cara, (n, qs, uv)) in muebles::caras(p).into_iter().enumerate() {
                    // una caja sin espesor solo tiene dos caras
                    let eje = (0..3).find(|e| n[*e] != 0).unwrap();
                    if (0..3).any(|e| e != eje && p.a[e] == p.b[e]) { continue; }
                    let nn = muebles::girar_normal(n, g);
                    let vs = qs.map(|v| muebles::girar_punto(v, g));
                    // pegada al borde y con un cubo al lado: no se ve
                    let e = (0..3).find(|e| nn[*e] != 0).unwrap();
                    if vs[0][e] == if nn[e] > 0 { 16 } else { 0 } { let r = leer(i + paso(nn.map(i32::from))).0; if tapa[tipo(r) as usize] || (nevada > 0 && n[1] == 0 && crate::clima::capas(r) >= nevada) || (obra && r == q && (n[0] != 0 || (n[2] != 0 && matches!(ps.len(), 1)))) { continue; } }
                    let k = CARAS.iter().position(|c| c.0 == nn.map(i32::from)).unwrap() as u32;
                    // lo que sobresale de su celda (el respaldo de una silla) tiene textura negativa: se corre una vuelta entera
                    let cor = [0, 1].map(|e| if uv.iter().any(|t| (t[e] as i32) < 0) { 16 } else { 0 });
                    for (v, t) in vs.iter().zip(uv) {
                        let t = [t[0] as i32 + cor[0], t[1] as i32 + cor[1]];
                        let w = |j: usize| (p0[j] * 16 + v[j] as i32) as u32;
                        let ao = if v[1] == 0 && k != 2 { 1 } else if v[1] < 4 { 2 } else { 3 };
                        let (cl, l) = if p.brilla { (0, 60) } else { (cl * 4, l * 4) };
                        if obra || nevada > 0 { &mut s.mueble } else { &mut chicos }.push([w(0) | w(2) << 9 | w(1) << 18, k | (t[0] as u32) << 3 | (t[1] as u32) << 8 | (p.t as u32) << 13 | (p.brilla as u32) << 22, cl | l << 6 | ao << 12 | (p.sep[cara] as u32) << 14]);
                    }
                } }
                continue;
            }
            if d.forma == Figura::Placa { // lámina apoyada en el suelo, visible desde arriba
                let (_, c, l) = leer(i);
                max_cielo = max_cielo.max(c);
                for (k, h) in [[0, 1], [1, 1], [1, 0], [0, 0]].into_iter().enumerate() { flora.push(vert([p0[0] + h[0], p0[1], p0[2] + h[1]], 7, 3, k as u32, 0, d.arriba as u32, c * 4, l * 4)); }
                continue;
            }
            let es_liq = liquido(q);
            let arriba_agua = es_liq && tipo(leer(i + CAPA as isize).0) == tipo(q);
            for (n, (dir, pts)) in CARAS.iter().enumerate() {
                let j = i + paso(*dir);
                let (r, c, l) = leer(j);
                // caras tapadas o entre bloques iguales transparentes no se dibujan
                if tapa[tipo(r) as usize] || (d.forma != Figura::Cubo && d.forma != Figura::Hoja && (r == q || (es_liq && tipo(r) == tipo(q)))) { continue; }
                // entre hojas solo se dibuja lo que se alcanza a ver por los claros de la de afuera
                if d.forma == Figura::Hoja && r != AIRE && fichas[tipo(r) as usize].forma == Figura::Hoja && !CARAS.iter().any(|c| { let k = leer(j + paso(c.0)).0; k == AIRE }) { continue; }
                if tipo(q) == AGUA && (r == HUIRO || (r != AIRE && n != 2 && fichas[tipo(r) as usize].forma != Figura::Planta)) { continue; }
                max_cielo = max_cielo.max(c);
                let t = [d.lado, d.lado, d.arriba, d.abajo, d.lado, d.lado][n] as u32;
                let mut vs = [[0u32; 2]; 4];
                let mut aos = [0u32; 4];
                for k in 0..4 {
                    let e = &esquinas[n][k];
                    let (r1, r2, r3) = (leer(i + e[0]), leer(i + e[1]), leer(i + e[2]));
                    let (o1, o2) = (tapa[tipo(r1.0) as usize], tapa[tipo(r2.0) as usize]);
                    let o3 = tapa[tipo(r3.0) as usize] || (o1 && o2);
                    let ao = if o1 && o2 { 0 } else { 3 - o1 as u32 - o2 as u32 - o3 as u32 };
                    let sum = |a: u32, f: fn(&(Bloque, u32, u32)) -> u32| a + if o1 { a } else { f(&r1) } + if o2 { a } else { f(&r2) } + if o3 { a } else { f(&r3) };
                    let p = [p0[0] + pts[k][0], p0[1] + pts[k][1], p0[2] + pts[k][2]];
                    // la superficie de un líquido se inclina: cada esquina promedia las celdas que la tocan
                    let mut tinte = tinte;
                    let mut baja = false;
                    if es_liq && pts[k][1] == 1 && !arriba_agua {
                        let (mut suma, mut peso, mut lleno) = (0.0f32, 0.0f32, false);
                        for dz in pts[k][2] - 1..=pts[k][2] { for dx in pts[k][0] - 1..=pts[k][0] {
                            let o = i + dx as isize + dz as isize * L as isize;
                            let r = leer(o).0;
                            if tipo(r) == tipo(q) { if tipo(leer(o + CAPA as isize).0) == tipo(q) { lleno = true; } let h = crate::fluidos::altura(r); let w = if h > 0.8 { 10.0 } else { 1.0 }; suma += h * w; peso += w; } else if r == HUIRO { suma += 8.9; peso += 10.0; } else if !tapa[tipo(r) as usize] { peso += 1.0; }
                        } }
                        if !lleno { baja = true; tinte = ((1.0 - suma / peso.max(0.1)) * 32.0) as u32 & 31; }
                    }
                    let vert = |p: [i32; 3], n: u32, ao: u32, uv: u32, f: u32, t: u32, c: u32, l: u32| -> Vertice { [p[0] as u32 | (p[1] as u32) << 5 | (p[2] as u32) << 13 | n << 18 | ao << 21 | uv << 23 | f << 25 | (t & 15) << 27, t >> 4 | c << 4 | l << 10 | tinte << 16] };
                    let f = if es_liq { if baja { 3 } else { 0 } } else if d.forma == Figura::Hoja { 2 } else { 0 };
                    aos[k] = if es_liq { 3 } else { ao } + sum(c, |r| r.1) / 20;
                    vs[k] = vert(p, n as u32, if es_liq { 3 } else { ao }, k as u32, f, t, sum(c, |r| r.1), sum(l, |r| r.2));
                }
                // elegir la diagonal correcta evita un quiebre feo en las sombras de esquina
                if aos[0] + aos[2] < aos[1] + aos[3] { vs.rotate_left(1); }
                if tipo(q) == AGUA { s.agua.extend(vs); } else if matches!(d.forma, Figura::Hoja | Figura::Vidrio) { hojas.extend(vs); } else { s.solido.extend(vs); }
            }
        } } }
        s.t_solido[sec] = Tramo { desde: i0 as u32 / 4, cuads: (s.solido.len() - i0) as u32 / 4 };
        s.t_hoja[sec] = Tramo { desde: h0 as u32 / 4, cuads: (hojas.len() - h0) as u32 / 4 };
        s.t_flora[sec] = Tramo { desde: f0 as u32 / 4, cuads: (flora.len() - f0) as u32 / 4 };
        s.t_obra[sec] = Tramo { desde: m0 as u32 / 4, cuads: (s.mueble.len() - m0) as u32 / 4 };
        s.t_mueble[sec] = Tramo { desde: c0 as u32 / 4, cuads: (chicos.len() - c0) as u32 / 4 };
        s.t_agua[sec] = Tramo { desde: a0 as u32 / 4, cuads: (s.agua.len() - a0) as u32 / 4 };
        s.oscura[sec] = max_cielo == 0;
    }
    let k = s.mueble.len() as u32 / 4;
    for t in &mut s.t_mueble { t.desde += k; }
    s.mueble.extend(chicos);
    // todo queda en un solo búfer por columna: un grupo detrás del otro
    let (a, b) = (s.solido.len() as u32 / 4, (s.solido.len() + hojas.len()) as u32 / 4);
    for t in &mut s.t_hoja { t.desde += a; }
    for t in &mut s.t_flora { t.desde += b; }
    s.solido.reserve_exact(hojas.len() + flora.len());
    s.solido.extend(hojas); s.solido.extend(flora);
    s
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::genera::*;
    fn vecindad(f: impl Fn(i32, i32) -> Vec<Bloque>) -> Vecindad { Vecindad { b: std::array::from_fn(|i| Arc::new(f(i as i32 % 3 - 1, i as i32 / 3 - 1))), tinte: Arc::new([0; 256]) } }
    #[test]
    fn un_cubo_solo_tiene_seis_caras() {
        let v = vecindad(|x, z| { let mut b = vec![AIRE; 256 * ALTO]; if (x, z) == (0, 0) { b[indice(5, 40, 5)] = ROCA; b[indice(6, 40, 5)] = ROCA; } b });
        assert_eq!(construir(&v).solido.len(), 10 * 4); // dos cubos pegados: 12 caras menos las 2 ocultas
    }
    #[test]
    fn el_farol_ilumina_a_traves_del_borde_de_columna() {
        let v = vecindad(|x, _| { let mut b = vec![AIRE; 256 * ALTO]; for i in 0..256 { for y in 0..60 { b[y * 256 + i] = ROCA; } } for i in 0..256 { for y in 20..23 { b[y * 256 + i] = AIRE; } } if x == 1 { b[indice(0, 21, 8)] = FAROL; } b });
        let t = construir(&v);
        assert!(t.solido.iter().any(|v| v[1] >> 10 & 63 >= 52));
        assert!(t.oscura[1]);
    }
    #[test]
    fn medir_velocidad() {
        let g = Generador::nuevo(11);
        let n = 12;
        let t = std::time::Instant::now();
        let c: Vec<_> = (0..n * n).map(|i| Arc::new(g.columna(i % n, i / n).b)).collect();
        let a = t.elapsed().as_secs_f32() * 1000.0 / (n * n) as f32;
        let t = std::time::Instant::now();
        let mut q = 0;
        for z in 1..n - 1 { for x in 1..n - 1 { let v = Vecindad { b: std::array::from_fn(|i| c[((z + i as i32 / 3 - 1) * n + x + i as i32 % 3 - 1) as usize].clone()), tinte: Arc::new([0; 256]) }; let r = construir(&v); q += r.solido.len() / 4; } }
        let m = ((n - 2) * (n - 2)) as f32;
        println!("generar {a:.2} ms/columna, malla {:.2} ms/columna, {:.0} caras", t.elapsed().as_secs_f32() * 1000.0 / m, q as f32 / m);
    }
}
