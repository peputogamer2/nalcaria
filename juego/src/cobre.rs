//! La corriente de cobre: qué hace cada pieza de circuito, cómo se guarda y qué mueve en el mundo.
//! El cálculo de redes y turnos es del motor (`puelche::circuito`); aquí está lo propio de Nalcaria.
use crate::{bloques::*, escala::Maqueta, inventario::{COFRE, Pila}, mundo::Mundo, muebles::{self, cara_frente, familia, ACTIVO, F, GIRO, OTRA}};
use puelche::{circuito::{hacia, Circuito, Parte, Pos, Reaccion, CARAS}, guion::{Guion, Memoria, Valor}, prelude::*};
use std::collections::{HashMap, HashSet, VecDeque};

/// Lo que se le ajusta a una pieza: un número, un texto (el programa, el mensaje, el dibujo) y lo que recuerda.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dato { pub n: i32, pub t: String, pub m: i32, /// Último error del programa; no se guarda.
    pub e: String }
/// Lo de cada pieza que solo importa mientras funciona.
#[derive(Default)]
pub(crate) struct Vivo { cola: VecDeque<(u64, i32)>, antes: [i32; 6], previo: i32, mem: Memoria, guion: Option<(String, Option<Guion>)>, calma: u64, pulso: u64 }
/// Lo que las piezas perciben del mundo.
#[derive(Clone, Default)]
pub struct Entorno { pub hora: f32, pub lluvia: bool, /// Pies de quienes andan cerca, y si son jugadores.
    pub gente: Vec<(Vec3, bool)>, /// Ruidos del último momento: dónde y qué tan fuertes.
    pub ruidos: Vec<(Vec3, f32)> }
/// Lo que pasó y tiene que verse, oírse o mover cosas fuera de la grilla.
#[derive(Clone, Debug)]
pub enum Suceso { Clic(Pos, bool), Nota(Pos, i32, i32), Suelta(Bloque, u16, Vec3, Vec3), Empuja(Pos, usize), Aspira(Pos), Dice(Pos, String), Polvo(Pos), Golpe(Pos) }
pub(crate) enum Accion { Estado(Pos, bool), Usa(Pos, i32), Enciende(Pos), Piston(Pos, bool), Maquina(Pos, i32), Avisa(Suceso), Escribe(Pos, String), Pixel(Pos, i32, i32, i32), Rompio(Pos, String) }

#[derive(Default)]
pub struct Cobre {
    pub c: Circuito, pub datos: HashMap<Pos, Dato>, pub(crate) vivos: HashMap<Pos, Vivo>, pub(crate) canales: HashMap<i32, HashMap<Pos, i32>>, pub(crate) oyen: HashMap<Pos, i32>,
    pub maquetas: HashMap<Pos, Maqueta>, pub ent: Entorno, pub sucesos: Vec<Suceso>, pub(crate) reloj: f32, /// Sube con cada cambio que se ve: quien dibuja compara este número.
    pub version: u64, /// Ajustes y maquetas que cambiaron, para contarlos por la red.
    pub datos_nuevos: HashSet<Pos>, pub maquetas_nuevas: HashSet<Pos>, pub salidas_nuevas: HashSet<Pos>, /// Para una maqueta: lo que llega y lo que sale por cada cara.
    pub bornes: [i32; 6], pub afuera: [i32; 6],
}
pub const NEGRO: [u32; 16] = [0x08090b, 0xff3b30, 0xff8a1e, 0xffd23a, 0x9be22d, 0x2ecc52, 0x1fd6b4, 0x35c3ff, 0x2f6bff, 0x7a4dff, 0xc84bff, 0xff5fb8, 0xffffff, 0xb9c0c8, 0x8a5a33, 0xffb38a];
/// Color de una luz según el número que recibe: 0 apagada, 1 a 15 de la paleta, y con `rgb()` cualquiera.
pub fn color(v: i32) -> Color { if v <= 0 { Color::hex(NEGRO[0]) } else if v >= 1 << 24 { Color::hex(v as u32 & 0xffffff) } else { Color::hex(NEGRO[(v as usize - 1) % 15 + 1]) } }
pub const COLORES: [&str; 16] = ["Apagado", "Rojo", "Naranjo", "Amarillo", "Lima", "Verde", "Turquesa", "Celeste", "Azul", "Morado", "Fucsia", "Rosado", "Blanco", "Gris", "Café", "Durazno"];

/// Muebles y bloques que hacen caso a la corriente.
pub fn obedece(b: Bloque) -> bool { crate::tronadura::fuerza(b) > 0.0 || matches!(familia(b), Some((F::Puerta | F::Porton | F::Trampilla | F::Ventanal | F::Cortina | F::LamparaMesa | F::LamparaPie | F::LamparaTecho | F::Aplique | F::Vela | F::Televisor | F::Ventilador | F::Computador | F::Campana | F::Bombo, _))) }
/// Lo que es una pieza para el circuito.
pub fn parte(b: Bloque) -> Option<Parte> {
    if obedece(b) { return Some(Parte::Pieza { lee: 63, da: 0 }); }
    let (f, m) = familia(b)?; let fr = 1u8 << cara_frente(b); let atras = 1u8 << (cara_frente(b) ^ 1); let (izq, der) = lados(b);
    Some(match f {
        F::Cable => Parte::Cable(m as u8), F::Mando | F::Placa | F::Bateria => Parte::Pieza { lee: 0, da: 63 }, F::Sensor => Parte::Pieza { lee: 0, da: 63 & !fr | if m == 0 || m == 2 { fr } else { 0 } },
        F::Compuerta => Parte::Pieza { lee: 1 << izq | 1 << der | atras, da: fr }, F::Modulo if m == 7 => Parte::Pieza { lee: 1 << izq | 1 << der | atras, da: fr | 4 }, F::Modulo if m >= 8 => Parte::Pieza { lee: atras, da: fr }, F::Modulo => Parte::Pieza { lee: 1 << izq | 1 << der | atras, da: fr },
        F::Antena => if m == 0 { Parte::Pieza { lee: 63, da: 0 } } else { Parte::Pieza { lee: 0, da: 63 } }, F::Piston | F::Maquina => Parte::Pieza { lee: 63 & !fr, da: 0 }, F::Led | F::Pantalla | F::Parlante | F::Correa | F::Embudo => Parte::Pieza { lee: 63, da: 0 }, F::Maqueta => Parte::Pieza { lee: 63, da: 63 }, _ => return None,
    })
}
/// Caras izquierda y derecha, mirando hacia el frente.
pub fn lados(b: Bloque) -> (usize, usize) { let g = estado(b) & GIRO; let k = |g: u16| [5usize, 0, 4, 1][(g & 3) as usize]; (k(g + 3), k(g + 1)) }
pub fn es_circuito(b: Bloque) -> bool { let t = tipo(b); t >= muebles::mueble(F::Cable, 0) && t < HUEVOS }
/// Lo que trae de fábrica cada pieza recién puesta.
pub fn de_fabrica(b: Bloque) -> Dato {
    let (n, t) = match familia(b) { Some((F::Modulo, m)) => match m { 0 => (10, ""), 2 => (0, ""), 3 => (20, ""), 4 => (0, ">"), 5 => (1, "+"), 6 => (6, ""), 7 => (4, "# A izquierda, B atrás, C derecha\nS = A + C"), _ => (0, "") }, Some((F::Mando, 0 | 5)) | Some((F::Bateria, _)) => (1, ""), Some((F::Mando, 4)) => (0, ""), Some((F::Mando, _)) => (20, ""), Some((F::Sensor, 1)) => (5, ""), Some((F::Sensor, 5)) => (16, ""), Some((F::Sensor, 6)) => (8, ""), Some((F::Antena, _)) => (1, ""), Some((F::Maquina, 5)) => (8, ""), Some((F::Maquina, _)) => (10, ""), Some((F::Pantalla, _)) => (1, "numero"), Some((F::Parlante, _)) => (0, ""), _ => (0, "") };
    Dato { n, t: t.into(), ..Default::default() }
}
impl Cobre {
    /// Anota lo que hay ahora en `p`. `carga` es que venía guardado: entonces no reacciona hasta que el circuito se asiente.
    pub fn alta(&mut self, p: Pos, b: Bloque, carga: bool) {
        let q = if let (Some(m), true) = (self.maquetas.get(&p), muebles::es(b, F::Maqueta)) { let (lee, da) = m.caras(); Some(Parte::Pieza { lee, da }) } else if muebles::es(b, F::Maqueta) { None } else { parte(b) };
        let antes = self.c.salidas(p).is_some() || self.c.cable(p).is_some();
        if q.is_none() && !antes { return; }
        self.c.poner(p, q); self.version += 1;
        if q.is_none() { self.vivos.remove(&p); self.oyen.remove(&p); for c in self.canales.values_mut() { c.remove(&p); } return; }
        if carga { self.vivos.entry(p).or_default().calma = self.c.turno + 10; }
        if muebles::es(b, F::Antena) { self.oyen.insert(p, self.datos.get(&p).map_or(1, |d| d.n)); }
    }
    pub fn dato(&self, p: Pos, b: Bloque) -> Dato { self.datos.get(&p).cloned().unwrap_or_else(|| de_fabrica(b)) }
    /// Cambia los ajustes de una pieza y la hace pensar de nuevo.
    pub fn ajustar(&mut self, p: Pos, d: Dato) { self.datos.insert(p, d); self.datos_nuevos.insert(p); self.version += 1; if let Some(n) = self.oyen.get_mut(&p) { let v = self.datos[&p].n; let viejo = std::mem::replace(n, v); if let Some(c) = self.canales.get_mut(&viejo) { c.remove(&p); } } if let Some(v) = self.vivos.get_mut(&p) { v.cola.clear(); v.guion = None; v.mem.clear(); } self.c.llamar(p, 1); }
    pub fn olvidar_columna(&mut self, c: (i32, i32)) {
        let v: Vec<Pos> = self.c.posiciones().chain(self.c.posiciones_cables().map(|q| q.0)).filter(|p| (p[0] >> 4, p[2] >> 4) == c).collect();
        for p in v { self.c.poner(p, None); self.vivos.remove(&p); self.oyen.remove(&p); for c in self.canales.values_mut() { c.remove(&p); } }
    }
    /// Un turno. Devuelve lo que hay que hacer en el mundo.
    pub(crate) fn turno(&mut self, leer: &dyn Fn(Pos) -> Bloque, lleno: &dyn Fn(Pos) -> i32) -> Vec<Accion> {
        let mut hace = vec![]; let t = self.c.turno + 1;
        let Cobre { c, datos, vivos, canales, oyen, maquetas, ent, bornes, afuera, .. } = self;
        let suma = |canales: &HashMap<i32, HashMap<Pos, i32>>, k: i32| canales.get(&k).and_then(|c| c.values().copied().filter(|v| *v != 0).max()).unwrap_or(0);
        let mut suenan: Vec<i32> = vec![]; let mut nuevos: Vec<Pos> = vec![]; let mut pantallas: Vec<(Pos, bool, String, [i32; 3])> = vec![];
        c.paso(|p, e, con| {
            let b = leer(p); let Some((f, m)) = familia(b) else {
                // un explosivo: se prende al recibir corriente
                if e.iter().any(|v| *v != 0) && crate::tronadura::fuerza(b) > 0.0 && vivos.entry(p).or_default().calma <= t { hace.push(Accion::Enciende(p)); } return Reaccion::default(); };
            let d = datos.entry(p).or_insert_with(|| de_fabrica(b)); let v = vivos.entry(p).or_default();
            let max = e.iter().copied().filter(|v| *v != 0).max().unwrap_or(0); let on = estado(b) & ACTIVO > 0; let fr = cara_frente(b); let (izq, der) = lados(b); let atras = fr ^ 1;
            let da = |x: i32| [x; 6]; let sube = |k: usize| e[k] != 0 && v.antes[k] == 0; let (a_izq, a_atr, a_der) = (e[izq], e[atras], e[der]);
            let centro = v3(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5);
            let mut r = Reaccion::default();
            match f {
                F::Bateria => r.da = da(d.n.max(1)),
                F::Mando => match m { 0 | 5 => r.da = da(if on { d.n.max(1) } else { 0 }), 4 => r.da = da(d.m), _ => { if on { if v.pulso == 0 { v.pulso = t + d.n.clamp(2, 400) as u64; } if t >= v.pulso { v.pulso = 0; hace.push(Accion::Estado(p, false)); } else { r.da = da(1); r.despertar = Some((v.pulso - t) as u32); } } else { v.pulso = 0; } } },
                F::Placa => { let n = ent.gente.iter().filter(|g| (m == 0 || g.1) && (g.0.x - centro.x).abs() < 0.72 && (g.0.z - centro.z).abs() < 0.72 && g.0.y > centro.y - 0.7 && g.0.y < centro.y + 0.1).count() as i32; if (n > 0) != on { hace.push(Accion::Estado(p, n > 0)); } r.da = da(n); r.despertar = Some(3); }
                F::Sensor => { r.despertar = Some(5); let x = match m {
                    0 => { let s = ((ent.hora - 0.25) * std::f32::consts::TAU).sin(); let s = (s.max(0.0) * 15.0).ceil() as i32; let s = if ent.lluvia { s / 2 } else { s }; r.despertar = Some(40); if d.n == 1 { 15 - s } else { s } }
                    1 => ent.gente.iter().filter(|g| (g.0 + v3(0.0, 0.8, 0.0) - centro).largo() < d.n.clamp(1, 24) as f32 && (d.m == 0 || g.1 == (d.m == 1))).count() as i32,
                    2 => { r.despertar = Some(20); ent.lluvia as i32 * 15 } 3 => { r.despertar = Some(8); lleno(hacia(p, fr)) }
                    4 => { let q = leer(hacia(p, fr)) as i32; r.despertar = Some(2); if v.previo != q + 1 { if v.previo != 0 { v.pulso = t + 4; } v.previo = q + 1; } if t < v.pulso { 15 } else { 0 } }
                    5 => { r.despertar = Some(2); let mut q = p; let mut hay = 0; for i in 1..=d.n.clamp(1, 32) { q = hacia(q, fr); if solido(leer(q)) { break; } if ent.gente.iter().any(|g| (g.0.x - q[0] as f32 - 0.5).abs() < 0.75 && (g.0.z - q[2] as f32 - 0.5).abs() < 0.75 && q[1] as f32 + 0.5 > g.0.y - 0.1 && (q[1] as f32 + 0.5) < g.0.y + 1.8) { hay = i; break; } } hay }
                    6 => { r.despertar = Some(2); let n = ent.ruidos.iter().filter(|q| (q.0 - centro).largo() < d.n.clamp(1, 24) as f32).map(|q| (q.1 * 15.0) as i32 + 1).max().unwrap_or(0); if n > 0 { v.pulso = t + 8; v.previo = n; } if t < v.pulso { v.previo } else { 0 } }
                    _ => { r.despertar = (t < v.pulso).then_some(2); if d.m > 0 { v.pulso = t + 10; v.previo = d.m; d.m = 0; r.despertar = Some(2); } if t < v.pulso { v.previo } else { 0 } }
                }; r.da = da(x); if m != 0 && m != 2 && m != 7 && (x != 0) != on { hace.push(Accion::Estado(p, x != 0)); } }
                F::Compuerta => { let l = [izq, atras, der]; let n = l.iter().filter(|k| con >> **k & 1 > 0).count(); let si = l.iter().filter(|k| e[**k] != 0).count(); r.da = da(match m { 0 => if n > 0 && si == n { max } else { 0 }, 1 => max, 2 => (si == 0) as i32, _ => if si % 2 == 1 { max } else { 0 } }); }
                F::Modulo => { let x = match m {
                    0 => { let n = d.n.clamp(1, 1200) as u64; if a_atr != v.antes[atras] { v.cola.push_back((t + n - 1, a_atr)); if v.cola.len() > 1500 { v.cola.pop_front(); } } while v.cola.front().is_some_and(|q| q.0 <= t) { v.previo = v.cola.pop_front().unwrap().1; } r.despertar = v.cola.front().map(|q| (q.0 - t).max(1) as u32); if a_izq != 0 || a_der != 0 { v.previo } else { v.previo } }
                    1 => { if a_der != 0 { d.m = 0; } else if a_izq != 0 { d.m = a_izq; } else if sube(atras) { d.m = if d.m == 0 { a_atr } else { 0 }; } d.m }
                    2 => { if a_der != 0 { d.m = 0; } else { if sube(atras) { d.m += 1; } if sube(izq) { d.m -= 1; } if d.n > 0 { d.m = d.m.rem_euclid(d.n); } } d.m }
                    3 => { let n = d.n.clamp(1, 1200) as u64; if a_atr != 0 { v.previo = 0; v.pulso = 0; 0 } else { if t >= v.pulso { v.previo = 1 - v.previo.min(1); v.pulso = t + n; } r.despertar = Some((v.pulso - t).max(1) as u32); v.previo } }
                    4 => { let (x, y) = (if con >> izq & 1 > 0 { a_izq } else { a_atr }, if con >> der & 1 > 0 { a_der } else { d.n }); (match d.t.as_str() { "<" => x < y, "=" => x == y, "≠" => x != y, "≥" => x >= y, "≤" => x <= y, _ => x > y }) as i32 }
                    5 => { let (x, y) = (if con >> izq & 1 > 0 { a_izq } else { a_atr } as i64, if con >> der & 1 > 0 { a_der } else { d.n } as i64); (match d.t.as_str() { "-" => x - y, "×" => x * y, "÷" => if y == 0 { 0 } else { x / y }, "resto" => if y == 0 { 0 } else { x.rem_euclid(y) }, "menor" => x.min(y), "mayor" => x.max(y), _ => x + y }).clamp(-999_999_999, 999_999_999) as i32 }
                    6 => { if sube(atras) || sube(izq) || sube(der) { d.m = (hash2(t ^ (p[1] as u64) << 40, p[0], p[2]) % d.n.max(1) as u64) as i32 + 1; } d.m }
                    7 => {
                        if v.guion.as_ref().is_none_or(|g| g.0 != d.t) { let g = Guion::leer(&d.t); let err = g.as_ref().err().cloned().unwrap_or_default(); if err != d.e { hace.push(Accion::Rompio(p, err)); } v.guion = Some((d.t.clone(), g.ok())); }
                        r.despertar = Some(d.n.clamp(1, 1200) as u32);
                        if let Some((_, Some(g))) = &v.guion {
                            for (n, x) in [("a", a_izq), ("b", a_atr), ("c", a_der)] { v.mem.insert(n.into(), Valor::N(x as f64)); } v.mem.insert("t".into(), Valor::N(t as f64)); let sale = if d.m != 0 { 0.0 } else { 0.0 }; let _ = sale; for n in ["s", "arriba"] { v.mem.entry(n.into()).or_insert(Valor::N(0.0)); }
                            let mut z = Azar::nuevo(hash2(t ^ (p[1] as u64) << 40, p[0], p[2])); let mut dichos = 0;
                            let res = g.correr(&mut v.mem, &mut |n, a| { let x = |i: usize| a.get(i).map_or(0, |v| v.n().clamp(-2e9, 2e9) as i32); let s = || a.iter().map(|v| v.to_string()).collect::<String>(); Some(match n {
                                "azar" => Valor::N(z.entero(1, x(0).clamp(1, 1_000_000) + 1) as f64), "hora" => Valor::N((ent.hora * 24.0) as f64), "lluvia" => Valor::N(ent.lluvia as i32 as f64), "canal" => Valor::N(suma(canales, x(0)) as f64),
                                "emitir" => { let c = canales.entry(x(0)).or_default(); if c.insert(p, x(1)) != Some(x(1)) { suenan.push(x(0)); } Valor::N(0.0) }
                                "rgb" => Valor::N((1 << 24 | x(0).clamp(0, 255) << 16 | x(1).clamp(0, 255) << 8 | x(2).clamp(0, 255)) as f64),
                                "texto" => { pantallas.push((p, true, format!("texto:{}", s()), [0; 3])); Valor::N(0.0) } "letrero" => { pantallas.push((p, true, format!("letrero:{}", s()), [0; 3])); Valor::N(0.0) }
                                "pixel" => { if pantallas.len() < 600 { pantallas.push((p, false, String::new(), [x(0), x(1), x(2)])); } Valor::N(0.0) } "borrar" => { pantallas.push((p, true, "dibujo:".into(), [0; 3])); Valor::N(0.0) }
                                "nota" => { dichos += 1; if dichos < 5 { hace.push(Accion::Avisa(Suceso::Nota(p, x(0), x(1)))); } Valor::N(0.0) } "decir" => { dichos += 1; if dichos < 2 { hace.push(Accion::Avisa(Suceso::Dice(p, s().chars().take(120).collect()))); } Valor::N(0.0) }
                                "gente" => Valor::N(ent.gente.iter().filter(|g| g.1 && (g.0 - centro).largo() < x(0).clamp(1, 32) as f32).count() as f64), _ => return None }) });
                            let err = res.err().unwrap_or_default(); if err != d.e { hace.push(Accion::Rompio(p, err)); }
                            let n = |k: &str| v.mem.get(k).map_or(0, |x| x.n().clamp(-2e9, 2e9) as i32); r.da = da(n("s")); r.da[2] = n("arriba"); v.antes = e; return r;
                        } 0 }
                    8 => bornes[atras], _ => { let x = a_atr; if afuera[fr] != x { afuera[fr] = x; } x }
                }; r.da = da(x); }
                F::Antena => if m == 0 { let k = d.n; if canales.entry(k).or_default().insert(p, max) != Some(max) { suenan.push(k); } } else { r.da = da(suma(canales, d.n)); },
                F::Maqueta => if let Some(q) = maquetas.get_mut(&p) { r.da = q.andar(e, ent); if q.pendiente() { r.despertar = Some(1); } nuevos.push(p); },
                F::Piston => if v.calma <= t && (max != 0) != on { hace.push(Accion::Piston(p, max != 0)); r.despertar = Some(4); } else if v.calma > t { r.despertar = Some(4); },
                F::Maquina => { if v.calma > t { r.despertar = Some(4); } else { if max != 0 && t >= v.pulso && !(m == 5 && on) { hace.push(Accion::Maquina(p, max)); v.pulso = t + d.n.clamp(2, 1200) as u64; } if (max != 0) != on { hace.push(Accion::Estado(p, max != 0)); } if max != 0 { r.despertar = Some((v.pulso.saturating_sub(t)).max(1) as u32); } } }
                F::Parlante => if max != v.previo { if max != 0 && v.calma <= t { hace.push(Accion::Avisa(Suceso::Nota(p, max, d.n))); } v.previo = max; },
                F::Embudo => { if max == 0 { hace.push(Accion::Maquina(p, 0)); } r.despertar = Some(8); }
                F::Led | F::Pantalla | F::Correa => {}
                _ => if v.calma > t { v.previo = max; r.despertar = Some(4); } else if max != v.previo { hace.push(Accion::Usa(p, max)); v.previo = max; },
            }
            v.antes = e; r
        });
        for k in suenan { for (p, n) in oyen.iter() { if *n == k { c.llamar(*p, 1); } } }
        for (p, todo, t, q) in pantallas {
            let b = leer(p); let fr = cara_frente(b); let mut l: Vec<Pos> = (0..6).flat_map(|k| if k == fr || k == 2 { c.oyentes(p, k) } else { vec![hacia(p, k)] }).filter(|q| muebles::es(leer(*q), F::Pantalla)).collect(); l.sort_unstable(); l.dedup();
            if let Some(s) = l.first() { hace.push(if todo { Accion::Escribe(*s, t) } else { Accion::Pixel(*s, q[0], q[1], q[2]) }); }
        }
        let ch = std::mem::take(&mut c.cambiaron); if !ch.is_empty() { self.version += 1; self.salidas_nuevas.extend(ch); }
        hace
    }
    pub fn a_texto(&self) -> String { let e = |t: &str| t.replace('\\', "\\\\").replace('\n', "\\n"); let mut v: Vec<_> = self.datos.iter().collect(); v.sort_by_key(|q| *q.0); v.into_iter().map(|(p, d)| format!("{} {} {} {} {} {}\n", p[0], p[1], p[2], d.n, d.m, e(&d.t))).collect() }
    pub fn de_texto(&mut self, t: &str) { for l in t.lines() { if let Some((p, d)) = dato_de(l) { self.datos.insert(p, d); } } }
}
pub fn dato_de(l: &str) -> Option<(Pos, Dato)> { let v: Vec<&str> = l.splitn(6, ' ').collect(); let n = |i: usize| v.get(i)?.parse::<i32>().ok(); let mut t = String::new(); let mut k = v.get(5).unwrap_or(&"").chars(); while let Some(c) = k.next() { if c == '\\' { t.push(match k.next() { Some('n') => '\n', Some(c) => c, None => break }); } else { t.push(c); } } Some(([n(0)?, n(1)?, n(2)?], Dato { n: n(3)?, m: n(4)?, t, e: String::new() })) }

/// Dibujo de una pantalla guardado como texto: «dibujo:ANCHOxALTO:cuadro|cuadro…», con un dígito hexadecimal por píxel y repeticiones.
#[derive(Clone, PartialEq, Debug)]
pub struct Dibujo { pub w: i32, pub h: i32, pub cuadros: Vec<Vec<u8>> }
impl Dibujo {
    pub fn nuevo(w: i32, h: i32) -> Dibujo { Dibujo { w, h, cuadros: vec![vec![0; (w * h) as usize]] } }
    pub fn leer(t: &str, w: i32, h: i32) -> Dibujo { (|| { let (m, r) = t.strip_prefix("dibujo:")?.split_once(':')?; let (a, b) = m.split_once('x')?; let (a, b) = (a.parse::<i32>().ok()?, b.parse::<i32>().ok()?); if !(1..=128).contains(&a) || !(1..=128).contains(&b) { return None; }
        let cuadros: Vec<Vec<u8>> = r.split('|').take(16).map(|c| { let mut v = vec![]; let mut n = 0usize; for k in c.chars() { if let Some(x) = "ghijklmnopqrstuvwxyz".find(k) { n = n * 20 + x; } else if let Some(d) = k.to_digit(16) { for _ in 0..n.max(1).min((a * b) as usize) { v.push(d as u8); } n = 0; } } v.resize((a * b) as usize, 0); v }).collect(); Some(Dibujo { w: a, h: b, cuadros }) })().unwrap_or_else(|| Dibujo::nuevo(w, h)) }
    pub fn texto(&self) -> String { let l: Vec<char> = "ghijklmnopqrstuvwxyz".chars().collect(); let c: Vec<String> = self.cuadros.iter().map(|c| c.chunk_by(|a, b| a == b).map(|g| { let mut n = g.len(); let mut s = String::new(); if n > 1 { while n > 0 { s.insert(0, l[n % 20]); n /= 20; } } s + &format!("{:x}", g[0]) }).collect()).collect(); format!("dibujo:{}x{}:{}", self.w, self.h, c.join("|")) }
}
/// Varias pantallas juntas que funcionan como una.
#[derive(Clone, Debug, PartialEq)]
pub struct Grupo { /// Celda de arriba a la izquierda, mirando la pantalla de frente: ahí viven los ajustes.
    pub jefe: Pos, pub w: i32, pub h: i32, pub g: u16 }
impl Grupo {
    /// Hacia la derecha de quien mira.
    pub fn derecha(&self) -> Pos { let d = muebles::frente(self.g + 3); [d[0], d[1], d[2]] }
    pub fn celdas(&self) -> impl Iterator<Item = Pos> + '_ { let d = self.derecha(); (0..self.h).flat_map(move |y| (0..self.w).map(move |x| [self.jefe[0] + d[0] * x, self.jefe[1] - y, self.jefe[2] + d[2] * x])) }
}
impl Mundo {
    fn b3(&self, p: Pos) -> Bloque { self.leer(p[0], p[1], p[2]) }
    /// El grupo al que pertenece una pantalla: el rectángulo más grande que se arma desde su esquina.
    pub fn grupo_de(&self, p: Pos) -> Option<Grupo> {
        let b = self.b3(p); if !muebles::es(b, F::Pantalla) { return None; } let g = estado(b) & GIRO; let igual = |q: Pos| { let o = self.b3(q); muebles::es(o, F::Pantalla) && estado(o) & GIRO == g };
        let d = muebles::frente(g + 3); let mas = |q: Pos, x: i32, y: i32| [q[0] + d[0] * x, q[1] + y, q[2] + d[2] * x];
        let mut q = p; while igual(mas(q, 0, 1)) && q[1] - p[1] < 32 { q = mas(q, 0, 1); } for _ in 0..32 { if igual(mas(q, -1, 0)) { q = mas(q, -1, 0); } else { break; } } while igual(mas(q, 0, 1)) && q[1] - p[1] < 32 { q = mas(q, 0, 1); }
        let mut w = 1; while w < 24 && igual(mas(q, w, 0)) { w += 1; } let mut h = 1; while h < 16 && (0..w).all(|x| igual(mas(q, x, -h))) { h += 1; }
        let r = Grupo { jefe: q, w, h, g }; if r.celdas().any(|c| c == p) { Some(r) } else { Some(Grupo { jefe: p, w: 1, h: 1, g }) }
    }
    /// El número que recibe una pantalla por cualquiera de sus celdas.
    pub fn valor_de(&self, g: &Grupo) -> i32 { g.celdas().map(|p| self.cobre.c.alrededor(p)).filter(|v| *v != 0).max().unwrap_or(0) }
    /// Cambió un bloque: el circuito se entera, y también lo que está al lado y obedece.
    pub(crate) fn cablear(&mut self, p: Pos, b: Bloque, carga: bool) {
        let c = es_circuito(b);
        if !c { if self.cobre.c.salidas(p).is_none() && self.cobre.c.cable(p).is_none() && !(obedece(b) && (0..6).any(|k| es_circuito(self.b3(hacia(p, k))))) { return; } if !carga && self.cobre.datos.remove(&p).is_some() { self.cobre.datos_nuevos.insert(p); } if self.cobre.maquetas.remove(&p).is_some() { self.cobre.maquetas_nuevas.insert(p); } }
        self.cobre.alta(p, b, carga);
        if c { for k in 0..6 { let q = hacia(p, k); let o = self.b3(q); if obedece(o) && self.cobre.c.salidas(q).is_none() { self.cobre.alta(q, o, true); } } }
    }
    /// Entra una columna: se anotan sus piezas.
    pub(crate) fn cablear_columna(&mut self, c: (i32, i32), b: &[Bloque]) { let v: Vec<(Pos, Bloque)> = b.iter().enumerate().filter(|(_, q)| es_circuito(**q)).map(|(i, q)| ([c.0 * 16 + (i % 16) as i32, (i / 256) as i32, c.1 * 16 + (i / 16 % 16) as i32], *q)).collect(); for (p, b) in v { self.cablear(p, b, true); } }
    /// Hace avanzar los circuitos a 20 turnos por segundo.
    pub fn latir(&mut self, dt: f32) {
        if self.remoto { if self.cobre.c.pendiente() { self.cobre.c.asentar(); } return; }
        self.cobre.reloj = (self.cobre.reloj + dt).min(0.2);
        while self.cobre.reloj >= 0.05 {
            self.cobre.reloj -= 0.05; if self.cobre.c.vacio() { self.cobre.ent.ruidos.clear(); continue; }
            let mut q = std::mem::take(&mut self.cobre);
            let lleno = |p: Pos| { let r = raiz(self, p); if !guarda(self.b3(r)) { return 0; } let n: f32 = self.cofres.get(&r).map_or(0.0, |c| c.iter().flatten().map(|q| if crate::utiles::se_gasta(q.0) { 1.0 } else { q.1 as f32 / 99.0 }).sum()); if n == 0.0 { 0 } else { 1 + (n / COFRE as f32 * 14.0) as i32 } };
            let hace = q.turno(&|p| self.b3(p), &lleno); q.ent.ruidos.clear();
            self.cobre = q;
            for a in hace { self.actuar(a); }
        }
    }
    fn marcar(&mut self, p: Pos, si: bool) { let b = self.b3(p); let f = |b: Bloque| con_estado(b, estado(b) & !ACTIVO | if si { ACTIVO } else { 0 }); let n = f(b); if n == b { return; } let mut v = vec![(p, n)]; if let Some(d) = muebles::pareja(b) { let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]]; let o = self.b3(q); if tipo(o) == tipo(b) { v.push((q, f(o))); } } self.poner(&v); }
    fn actuar(&mut self, a: Accion) {
        match a {
            Accion::Estado(p, si) => { self.marcar(p, si); if matches!(familia(self.b3(p)), Some((F::Mando | F::Placa, _))) { self.cobre.sucesos.push(Suceso::Clic(p, si)); } }
            Accion::Enciende(p) => self.encender(p, 4.0), Accion::Avisa(s) => self.cobre.sucesos.push(s),
            Accion::Usa(p, v) => { let b = self.b3(p); match familia(b) { Some((F::Campana | F::Bombo, _)) => if v != 0 { self.cobre.sucesos.push(Suceso::Golpe(p)); }, Some(_) => { self.marcar(p, v != 0); if !matches!(familia(b), Some((F::LamparaMesa | F::LamparaPie | F::LamparaTecho | F::Aplique | F::Vela, _))) { self.cobre.sucesos.push(Suceso::Clic(p, v != 0)); } } None => {} } }
            Accion::Rompio(p, e) => if let Some(d) = self.cobre.datos.get_mut(&p) { d.e = e; self.cobre.datos_nuevos.insert(p); },
            Accion::Escribe(p, t) => if let Some(g) = self.grupo_de(p) { let b = self.b3(g.jefe); let mut d = self.cobre.dato(g.jefe, b); if d.t != t { d.t = t; self.cobre.datos.insert(g.jefe, d); self.cobre.datos_nuevos.insert(g.jefe); self.cobre.version += 1; } },
            Accion::Pixel(p, x, y, c) => if let Some(g) = self.grupo_de(p) { let b = self.b3(g.jefe); let mut d = self.cobre.dato(g.jefe, b); let (w, h) = (g.w * 16, g.h * 16); let (w, h) = (w.min(128), h.min(128)); let mut q = Dibujo::leer(&d.t, w, h); if (1..=q.w).contains(&x) && (1..=q.h).contains(&y) { let i = ((y - 1) * q.w + x - 1) as usize; let c = c.rem_euclid(16) as u8; if q.cuadros[0][i] != c { q.cuadros[0][i] = c; d.t = q.texto(); self.cobre.datos.insert(g.jefe, d); self.cobre.datos_nuevos.insert(g.jefe); self.cobre.version += 1; } } },
            Accion::Piston(p, si) => self.piston(p, si), Accion::Maquina(p, v) => self.maquina(p, v),
        }
    }
    /// Se puede empujar: nada que guarde cosas, que tenga ajustes, ni que sea de dos partes.
    fn empujable(&self, p: Pos) -> bool { let b = self.b3(p); !(matches!(tipo(b), CIMIENTO | OBSIDIANA | UMBRAL_MINCHE | UMBRAL_CESARES | UMBRAL_CONFIN) || def(b).dureza < 0.0 || guarda(b) || muebles::pareja(b).is_some() || muebles::es(b, F::Maqueta) || muebles::es(b, F::Brazo) || (es_circuito(b) && self.cobre.datos.get(&p).is_some_and(|d| *d != de_fabrica(b))) || (muebles::es(b, F::Piston) && estado(b) & ACTIVO > 0)) }
    fn piston(&mut self, p: Pos, si: bool) {
        let b = self.b3(p); let Some((F::Piston, m)) = familia(b) else { return }; if (estado(b) & ACTIVO > 0) == si { return; }
        let k = cara_frente(b); let f = hacia(p, k); let brazo = con_estado(muebles::mueble(F::Brazo, m), estado(b) & !ACTIVO);
        let mut v = vec![(p, con_estado(b, estado(b) & !ACTIVO | if si { ACTIVO } else { 0 }))];
        if si {
            let mut l = vec![]; let mut q = f;
            loop { let o = self.b3(q); if o == AIRE || reemplazable(o) { break; } if l.len() >= 12 || !self.empujable(q) || !(2..crate::genera::ALTO as i32 - 2).contains(&hacia(q, k)[1]) { return; } l.push((q, o)); q = hacia(q, k); }
            if q[1] < 1 || !self.cargada(q[0], q[2]) { return; }
            for (q, o) in l.iter().rev() { v.push((hacia(*q, k), *o)); } v.push((f, brazo)); self.poner(&v);
            for (q, _) in &l { self.cobre.sucesos.push(Suceso::Empuja(hacia(*q, k), k)); } self.cobre.sucesos.push(Suceso::Empuja(f, k));
        } else {
            let lejos = hacia(f, k); let o = self.b3(lejos); if !muebles::es(self.b3(f), F::Brazo) { self.poner(&v); return; }
            if m == 1 && o != AIRE && !reemplazable(o) && self.empujable(lejos) { v.push((f, o)); v.push((lejos, AIRE)); } else { v.push((f, AIRE)); } self.poner(&v);
        }
        self.cobre.sucesos.push(Suceso::Clic(p, si));
    }
    /// Mete algo en un baúl. Devuelve lo que no cupo.
    pub fn meter_en(&mut self, p: Pos, b: Bloque, mut n: u16) -> u16 {
        let p = raiz(self, p); if !guarda(self.b3(p)) || muebles::es(self.b3(p), F::Basurero) { return n; } self.surtir(p); let gasta = crate::utiles::se_gasta(b); let c = self.cofres.entry(p).or_insert([None; COFRE]);
        if !gasta { for q in c.iter_mut().flatten() { if q.0 == b { let k = n.min(99 - q.1.min(99)); q.1 += k; n -= k; } } } for q in c.iter_mut() { if n > 0 && q.is_none() { let k = n.min(99); *q = Some((b, k)); n -= k; if gasta { n = 0; } } }
        self.cofres_nuevos.insert(p); n
    }
    /// Saca de un baúl lo primero que cumpla: de a uno, o entero si se gasta con el uso.
    pub fn sacar_de(&mut self, p: Pos, si: impl Fn(Bloque) -> bool) -> Option<(Bloque, u16)> {
        let p = raiz(self, p); if !guarda(self.b3(p)) { return None; } self.surtir(p); let c = self.cofres.get_mut(&p)?; let q: &mut Pila = c.iter_mut().find(|q| q.is_some_and(|q| si(q.0)))?; let (b, n) = q.unwrap();
        let r = if crate::utiles::se_gasta(b) { *q = None; (b, n) } else { *q = (n > 1).then_some((b, n - 1)); (b, 1) }; if c.iter().all(|q| q.is_none()) { self.cofres.remove(&p); } self.cofres_nuevos.insert(p); Some(r)
    }
    fn maquina(&mut self, p: Pos, v: i32) {
        let b = self.b3(p); let k = cara_frente(b); let (f, atras) = (hacia(p, k), hacia(p, k ^ 1)); let boca = v3(f[0] as f32 + 0.5, f[1] as f32 + 0.35, f[2] as f32 + 0.5); let d = CARAS[k]; let sopla = v3(d[0] as f32, d[1] as f32, d[2] as f32);
        // todas trabajan con el baúl que tengan atrás o al lado
        let baules: Vec<Pos> = std::iter::once(atras).chain((0..6).map(|c| hacia(p, c)).filter(|q| *q != f && *q != atras)).filter(|q| { let r = raiz(self, *q); guarda(self.b3(r)) }).collect();
        let bota = |s: &mut Mundo, b: Bloque, n: u16| s.cobre.sucesos.push(Suceso::Suelta(b, n, boca, sopla * 1.5));
        match familia(b) {
            Some((F::Embudo, _)) => { // baja lo que haya en el baúl de arriba, y lo que tenga adentro al de abajo
                let (sube, baja) = (hacia(p, 2), hacia(p, 3));
                if guarda(self.b3(raiz(self, baja))) { if let Some((q, n)) = self.sacar_de(p, |_| true) { let r = self.meter_en(baja, q, n); if r > 0 { self.meter_en(p, q, r); } } }
                if !muebles::es(self.b3(sube), F::Embudo) { if let Some((q, n)) = self.sacar_de(sube, |_| true) { let r = self.meter_en(p, q, n); if r > 0 { self.meter_en(sube, q, r); } } } self.cobre.sucesos.push(Suceso::Aspira(p));
            }
            Some((F::Maquina, 0)) => { let o = self.b3(f); if o == AIRE || liquido(o) || def(o).dureza < 0.0 || matches!(tipo(o), CIMIENTO | OBSIDIANA) || guarda(o) || muebles::es(o, F::Brazo) || muebles::es(o, F::Maqueta) { return; }
                let mut z = Azar::nuevo(hash2(self.cobre.c.turno, f[0], f[2])); let l = if es_circuito(o) || def(o).forma == Figura::Mueble { vec![(tipo(o), 1)] } else { crate::utiles::suelta(o, &mut z) }; let mut w = vec![(f, AIRE)]; if let Some(d) = muebles::pareja(o) { w.push(([f[0] + d[0], f[1] + d[1], f[2] + d[2]], AIRE)); } self.poner(&w); self.cobre.sucesos.push(Suceso::Polvo(f));
                for (q, n) in l { let mut n = n; for c in &baules { n = self.meter_en(*c, q, n); } if n > 0 { self.cobre.sucesos.push(Suceso::Suelta(q, n, boca, Vec3::CERO)); } } }
            Some((F::Maquina, 1)) => { let o = self.b3(f); if !reemplazable(o) || (o != AIRE && !liquido(o)) { return; } let sirve = |q: Bloque| q < 2048 && matches!(def(q).forma, Figura::Cubo | Figura::Hoja | Figura::Vidrio) || es_circuito(q); if self.cobre.ent.gente.iter().any(|g| (g.0.x - boca.x).abs() < 0.8 && (g.0.z - boca.z).abs() < 0.8 && g.0.y < f[1] as f32 + 1.0 && g.0.y > f[1] as f32 - 1.8) { return; }
                for c in baules { if let Some((q, _)) = self.sacar_de(c, sirve) { let n = muebles::nuevo(q, estado(b) & GIRO); self.poner(&[(f, if def(q).forma == Figura::Mueble { n } else { q })]); self.cobre.sucesos.push(Suceso::Clic(f, true)); return; } } }
            Some((F::Maquina, 2)) => for c in baules { if let Some((q, n)) = self.sacar_de(c, |_| true) {
                match q { TRONADURA if self.b3(f) == AIRE => { self.poner(&[(f, TRONADURA)]); self.encender(f, 4.0); } CHISPERO if self.puede_arder(f) => { self.poner(&[(f, FUEGO)]); if n > 1 { self.meter_en(c, q, n - 1); } } BALDE_AGUA | BALDE_LAVA if reemplazable(self.b3(f)) => { self.poner(&[(f, if q == BALDE_AGUA { AGUA } else { LAVA })]); self.meter_en(c, BALDE, 1); }
                    _ => self.cobre.sucesos.push(Suceso::Suelta(q, n, boca, sopla * (4.0 + v.min(15) as f32 * 0.8) + v3(0.0, 1.5, 0.0))) } self.cobre.sucesos.push(Suceso::Clic(p, true)); return; } },
            Some((F::Maquina, 3)) => self.cobre.sucesos.push(Suceso::Aspira(p)),
            Some((F::Maquina, 4)) => for c in baules { // se junta lo que haya del mismo objeto: seis cables vuelven a ser un lingote
                let r = raiz(self, c); self.surtir(r); let mut hay: Vec<(Bloque, u16)> = vec![]; for (q, n) in self.cofres.get(&r).iter().flat_map(|c| c.iter().flatten()) { match hay.iter_mut().find(|h| h.0 == *q && !crate::utiles::se_gasta(*q)) { Some(h) => h.1 = (h.1 + n).min(99), None => hay.push((*q, *n)) } }
                let Some((q, (usa, l))) = hay.into_iter().find_map(|(q, n)| crate::utiles::desarmar(q, n).map(|d| (q, d))) else { continue };
                if crate::utiles::se_gasta(q) { self.sacar_de(c, |x| x == q); } else { for _ in 0..usa { self.sacar_de(c, |x| x == q); } }
                { for (q, n) in l { let n = self.meter_en(f, q, n); if n > 0 { bota(self, q, n); } } self.cobre.sucesos.push(Suceso::Polvo(f)); return; } },
            Some((F::Maquina, 5)) => self.encoger_zona(p),
            Some((F::Maquina, 6)) => { // fabrica lo que dice su ajuste con lo que haya en los baúles
                let Some(que) = self.cobre.datos.get(&p).and_then(|d| d.t.parse::<Bloque>().ok()) else { return };
                for r in crate::utiles::UTILES.iter().filter(|r| r.da == que && r.junto.is_none()) {
                    let hay = |s: &Mundo, q: Bloque| -> u32 { baules.iter().filter_map(|c| s.cofres.get(&raiz(s, *c))).flat_map(|c| c.iter().flatten()).filter(|x| crate::utiles::vale(q, x.0)).map(|x| x.1 as u32).sum() };
                    if !r.de.iter().all(|(q, n)| hay(self, *q) >= *n as u32) { continue; }
                    for (q, n) in &r.de { for _ in 0..*n { for c in &baules { if self.sacar_de(*c, |x| crate::utiles::vale(*q, x)).is_some() { break; } } } }
                    let (q, n) = (r.da, r.n); let s = self.meter_en(f, q, n); if s > 0 { bota(self, q, s); } self.cobre.sucesos.push(Suceso::Clic(p, true)); return;
                } }
            _ => {}
        }
    }
}
pub fn guarda(b: Bloque) -> bool { familia(b).is_some_and(|f| matches!(muebles::FAMILIAS[f.0 as usize].uso, muebles::Uso::Guardar | muebles::Uso::Basurero)) }
/// Celda que guarda las cosas de un mueble de dos partes.
pub fn raiz(m: &Mundo, p: Pos) -> Pos { let b = m.leer(p[0], p[1], p[2]); if estado(b) & OTRA > 0 { if let Some(d) = muebles::pareja(b) { return [p[0] + d[0], p[1] + d[1], p[2] + d[2]]; } } p }
#[cfg(test)]
mod pruebas {
    use super::*; use crate::{muebles::{mueble, ESPEJO}, utiles::{desarmar, UTILES}};
    fn anda(m: &mut Mundo, turnos: i32) { for _ in 0..turnos { m.latir(0.0501); } }
    fn mesa() -> (Mundo, Pos) { let (mut m, c) = crate::mundo::pruebas::listo(); let mut v = vec![]; for x in -10..=10 { for z in -10..=10 { v.push(([c[0] + x, c[1] - 1, c[2] + z], ROCA)); for y in 0..8 { v.push(([c[0] + x, c[1] + y, c[2] + z], AIRE)); } } } m.poner(&v); (m, c) }
    /// Todo lo de cobre se consigue en Supervivencia, y desarmarlo nunca regala material.
    #[test]
    fn todo_se_puede_fabricar() {
        let base: Vec<Bloque> = vec![ROCA, ARENA, TABLAS_LENGA, PALO, CARBON, LINGOTE_COBRE, LINGOTE_HIERRO, LINGOTE_PLATA, LINGOTE_ORO, LITIO, LAPIS, LANA, CUERO, COCHAYUYO, mueble(F::Horno, 0)];
        let mut hay: HashSet<Bloque> = base.into_iter().collect(); for _ in 0..8 { let v: Vec<Bloque> = UTILES.iter().filter(|r| r.junto.is_none_or(|f| hay.contains(&mueble(f, 0))) && r.de.iter().all(|d| hay.iter().any(|h| crate::utiles::vale(d.0, *h)))).map(|r| r.da).collect(); hay.extend(v); }
        for b in catalogo().filter(|b| es_circuito(*b) || def(*b).grupo == crate::bloques::Grupo::Cobre).chain([SILICIO, CIRCUITO, ENCOGEDOR, AGRANDADOR, PLANO]) { if matches!(familia(b), Some((F::Brazo | F::Maqueta, _))) { continue; } assert!(hay.contains(&b), "no se puede hacer {}", def(b).nombre); }
        for r in UTILES.iter().filter(|r| r.junto.is_none()) { if let Some((n, v)) = desarmar(r.da, r.n) { let mas_barata = UTILES.iter().filter(|q| q.da == r.da && q.junto.is_none()).any(|q| v.iter().all(|(b, k)| q.de.iter().any(|d| d.0 == *b && d.1 >= *k))); assert!(n <= r.n && mas_barata, "{} regala", def(r.da).nombre); } }
    }
    #[test]
    fn palanca_puerta_compuerta_y_retardo() {
        let (mut m, c) = mesa(); let q = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z];
        // palanca → cable → lámpara, y un retardo de 10 turnos hacia otra lámpara. Frente 1 = +x
        let g = (0..4).find(|g| muebles::frente(*g) == [1, 0, 0]).unwrap(); let pal = con_estado(mueble(F::Mando, 0), OTRA); let lam = mueble(F::LamparaMesa, 0);
        m.poner(&[(q(0, 0, 0), pal), (q(1, 0, 0), mueble(F::Cable, 0)), (q(2, 0, 0), mueble(F::Cable, 0)), (q(2, 0, 1), lam), (q(3, 0, 0), con_estado(mueble(F::Modulo, 0), g)), (q(4, 0, 0), mueble(F::Cable, 0)), (q(5, 0, 0), lam)]); anda(&mut m, 14);
        let on = |m: &Mundo, p: Pos| estado(m.b3(p)) & ACTIVO > 0; let (l1, l2) = (on(&m, q(2, 0, 1)), on(&m, q(5, 0, 0)));
        m.poner(&[(q(0, 0, 0), con_estado(pal, OTRA | ACTIVO))]); anda(&mut m, 5); assert!(on(&m, q(2, 0, 1)), "la lámpara no prende (antes {l1})"); assert_eq!(on(&m, q(5, 0, 0)), l2, "el retardo no retrasa"); anda(&mut m, 12); assert!(on(&m, q(5, 0, 0)), "el retardo no llega");
        m.poner(&[(q(0, 0, 0), pal)]); anda(&mut m, 30); assert!(!on(&m, q(2, 0, 1)) && !on(&m, q(5, 0, 0)));
        // un botón se suelta solo
        let bot = con_estado(mueble(F::Mando, 1), OTRA); m.poner(&[(q(0, 0, 3), bot)]); anda(&mut m, 2); m.poner(&[(q(0, 0, 3), con_estado(bot, OTRA | ACTIVO))]); anda(&mut m, 5); assert!(on(&m, q(0, 0, 3))); anda(&mut m, 30); assert!(!on(&m, q(0, 0, 3)));
    }
    #[test]
    fn piston_empuja_y_el_pegajoso_trae() {
        let (mut m, c) = mesa(); let q = |x: i32, y: i32| [c[0] + x, c[1] + y, c[2]]; let up = OTRA;
        for (x, pega) in [(0, 0), (4, 1)] { m.poner(&[(q(x, 0), con_estado(mueble(F::Piston, pega), up)), (q(x, 1), ROCA), (q(x, 2), ARENA)]); anda(&mut m, 12);
            m.poner(&[(q(x + 1, 0), mueble(F::Bateria, 0))]); anda(&mut m, 8); assert!(muebles::es(m.b3(q(x, 1)), F::Brazo) && m.b3(q(x, 2)) == ROCA && m.b3(q(x, 3)) == ARENA, "no empuja: {:?}", (1..4).map(|y| def(m.b3(q(x, y))).nombre).collect::<Vec<_>>());
            m.poner(&[(q(x + 1, 0), AIRE)]); anda(&mut m, 10); assert_eq!((m.b3(q(x, 1)), m.b3(q(x, 2))), if pega == 1 { (ROCA, AIRE) } else { (AIRE, ROCA) }); }
        // romper el pistón se lleva el brazo, y el cimiento no se mueve
        m.poner(&[(q(0, 0), con_estado(mueble(F::Piston, 0), up)), (q(0, 1), CIMIENTO)]); m.poner(&[(q(1, 0), mueble(F::Bateria, 0))]); anda(&mut m, 20); assert_eq!(m.b3(q(0, 1)), CIMIENTO); let _ = ESPEJO;
    }
    #[test]
    fn el_chip_piensa_y_la_pantalla_muestra() {
        let (mut m, c) = mesa(); let q = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z]; let g = (0..4).find(|g| muebles::frente(*g) == [1, 0, 0]).unwrap();
        m.poner(&[(q(0, 0, 0), mueble(F::Bateria, 0)), (q(1, 0, 0), con_estado(mueble(F::Modulo, 7), g)), (q(2, 0, 0), mueble(F::Pantalla, 0)), (q(1, 1, 0), mueble(F::Led, 0))]);
        m.cobre.ajustar(q(0, 0, 0), Dato { n: 5, ..Default::default() }); m.cobre.ajustar(q(1, 0, 0), Dato { n: 1, t: "S = B * 2 + 1\nARRIBA = 3\ntexto(\"Van \", S)".into(), ..Default::default() }); anda(&mut m, 10);
        assert_eq!(m.cobre.c.alrededor(q(2, 0, 0)), 11); assert_eq!(m.cobre.c.alrededor(q(1, 1, 0)), 3); assert_eq!(m.cobre.datos[&q(2, 0, 0)].t, "texto:Van 11"); assert!(m.cobre.datos[&q(1, 0, 0)].e.is_empty());
        m.cobre.ajustar(q(1, 0, 0), Dato { n: 1, t: "si si si".into(), ..Default::default() }); anda(&mut m, 4); assert!(m.cobre.datos[&q(1, 0, 0)].e.contains("línea 1"));
        // un grupo de 3 × 2 es una sola pantalla, y el dibujo va y vuelve igual
        for x in 0..3 { for y in 0..2 { m.poner(&[(q(x, y, 5), mueble(F::Pantalla, 0))]); } } let gr = m.grupo_de(q(1, 0, 5)).unwrap(); assert_eq!((gr.w, gr.h), (3, 2)); for x in 0..3 { for y in 0..2 { assert_eq!(m.grupo_de(q(x, y, 5)).unwrap(), gr); } }
        let mut d = Dibujo::nuevo(48, 32); for i in 0..1536 { d.cuadros[0][i] = (i * 7 % 16) as u8 * (i % 97 < 40) as u8; } assert_eq!(Dibujo::leer(&d.texto(), 48, 32), d);
        let g2 = LetraPixel::de_ttf(crate::piel::LETRA, 10).unwrap(); let (mu, _) = crate::luces::mural((3, 2), &Dato { n: 1, t: "texto:Hola".into(), ..Default::default() }, 0, 0.0, 0.0, false, &g2, &g2); assert!(mu.p.iter().filter(|p| p.canales()[0] > 200).count() > 60);
    }
    #[test]
    fn las_maquinas_trabajan() {
        let (mut m, c) = mesa(); let q = |x: i32, z: i32| [c[0] + x, c[1], c[2] + z]; let g = (0..4).find(|g| muebles::frente(*g) == [1, 0, 0]).unwrap(); let baul = mueble(F::Baul, 0); let on = |m: &mut Mundo, k: u16, z: i32, d: Option<Dato>, dentro: &[(Bloque, u16)]| { m.poner(&[(q(0, z), baul), (q(1, z), con_estado(mueble(F::Maquina, k), g))]); m.surtir(q(0, z)); m.cofres.insert(q(0, z), [None; COFRE]); for (b, n) in dentro { m.meter_en(q(0, z), *b, *n); } if let Some(d) = d { m.cobre.ajustar(q(1, z), d); } anda(m, 12); m.poner(&[([c[0] + 1, c[1] + 1, c[2] + z], mueble(F::Bateria, 0))]); };
        let hay = |m: &Mundo, z: i32, b: Bloque| m.cofres.get(&q(0, z)).map_or(0, |c| c.iter().flatten().filter(|p| p.0 == b).map(|p| p.1).sum::<u16>());
        m.poner(&[(q(2, -8), TIERRA)]); on(&mut m, 0, -8, None, &[]); anda(&mut m, 15); assert!(m.b3(q(2, -8)) == AIRE && hay(&m, -8, TIERRA) == 1, "perforadora");
        on(&mut m, 1, -5, None, &[(ROCA, 3)]); anda(&mut m, 25); assert!(m.b3(q(2, -5)) == ROCA && hay(&m, -5, ROCA) == 2, "colocadora");
        on(&mut m, 2, -2, None, &[(PAN, 2)]); anda(&mut m, 3); assert!(m.cobre.sucesos.iter().any(|s| matches!(s, Suceso::Suelta(PAN, 1, ..))), "tiradora");
        m.cobre.sucesos.clear(); let cable = mueble(F::Cable, 0); on(&mut m, 4, 1, None, &[(cable, 14), (PICOTA_HIERRO, 99)]); anda(&mut m, 40); let s: Vec<_> = m.cobre.sucesos.iter().filter_map(|s| if let Suceso::Suelta(b, n, ..) = s { Some((*b, *n)) } else { None }).collect(); assert!(s.iter().filter(|q| q.0 == LINGOTE_COBRE).map(|q| q.1).sum::<u16>() == 2 && s.contains(&(LINGOTE_HIERRO, 3)) && hay(&m, 1, cable) == 2, "descrafteadora {s:?} quedan {}", hay(&m, 1, cable));
        m.cobre.sucesos.clear(); on(&mut m, 6, 4, Some(Dato { n: 4, t: cable.to_string(), ..Default::default() }), &[(LINGOTE_COBRE, 2)]); anda(&mut m, 40); assert!(m.cobre.sucesos.iter().filter(|s| matches!(s, Suceso::Suelta(b, 6, ..) if *b == cable)).count() == 2 && hay(&m, 4, LINGOTE_COBRE) == 0, "fabricadora");
        // un embudo baja las cosas de un baúl a otro
        let y = |k: i32| [c[0] + 8, c[1] + k, c[2]]; m.poner(&[(y(0), baul), (y(1), mueble(F::Embudo, 0)), (y(2), baul)]); for k in [0, 2] { m.surtir(y(k)); m.cofres.insert(y(k), [None; COFRE]); } m.meter_en(y(2), LAPIS, 5); anda(&mut m, 120); assert_eq!(m.cofres.get(&y(0)).map_or(0, |c| c.iter().flatten().map(|p| p.1).sum::<u16>()), 5, "embudo");
    }
    /// Un circuito encogido sigue siendo el mismo circuito, y vuelve entero a su tamaño.
    #[test]
    fn encogido_sigue_funcionando() {
        let (mut m, c) = mesa(); let q = |x: i32, y: i32, z: i32| [c[0] + x, c[1] + y, c[2] + z]; let g = (0..4).find(|g| muebles::frente(*g) == [1, 0, 0]).unwrap();
        // entrada → NO → salida, en fila de x = 2 a 9, frente a la encogedora
        m.poner(&[(q(1, 0, 0), con_estado(mueble(F::Maquina, 5), g))]); m.cobre.ajustar(q(1, 0, 0), Dato { n: 8, ..Default::default() }); 
        let mut v = vec![(q(2, 0, 0), con_estado(mueble(F::Modulo, 8), g)), (q(5, 0, 0), con_estado(mueble(F::Compuerta, 2), g)), (q(9, 0, 0), con_estado(mueble(F::Modulo, 9), g))]; for x in [3, 4, 6, 7, 8] { v.push((q(x, 0, 0), mueble(F::Cable, 1))); } v.push((q(5, 0, 2), LADRILLO)); m.poner(&v); let copia: Vec<Bloque> = (2..=9).flat_map(|x| (-2..=3).map(move |z| (x, z))).map(|(x, z)| m.b3(q(x, 0, z))).collect(); anda(&mut m, 10);
        let bat = q(1, 1, 0); m.poner(&[(bat, mueble(F::Bateria, 0))]); anda(&mut m, 14); let (p, k) = m.cobre.maquetas.iter().next().map(|(p, k)| (*p, k.clone())).unwrap_or_else(|| panic!("no encogió {:?}", m.cobre.sucesos)); assert_eq!(k.n, 8); assert!(k.v.iter().filter(|b| **b != AIRE).count() == 9, "{}", k.v.iter().filter(|b| **b != AIRE).count());
        assert!(es_circuito(m.b3(p)) && crate::escala::Maqueta::leer(&k.texto()).is_some_and(|o| o.v == k.v)); m.poner(&[(bat, AIRE)]); anda(&mut m, 5);
        // adentro el NO da corriente mientras no llega nada
        let led = [p[0] + 1, p[1], p[2]]; let ent = [p[0] - 1, p[1], p[2]]; let atras = m.b3(ent); m.poner(&[(led, mueble(F::Led, 0))]); anda(&mut m, 12); assert!(m.cobre.c.alrededor(led) != 0, "la maqueta no entrega");
        m.poner(&[(ent, mueble(F::Bateria, 0))]); anda(&mut m, 12); assert_eq!(m.cobre.c.alrededor(led), 0, "la maqueta no escucha"); m.poner(&[(ent, atras), (led, AIRE)]); anda(&mut m, 12);
        // y la encogedora la devuelve igual
        if atras == con_estado(mueble(F::Maquina, 5), g) { m.cobre.ajustar(ent, Dato { n: 8, ..Default::default() }); } m.poner(&[(bat, mueble(F::Bateria, 0))]); anda(&mut m, 14); let vuelta: Vec<Bloque> = (2..=9).flat_map(|x| (-2..=3).map(move |z| (x, z))).map(|(x, z)| m.b3(q(x, 0, z))).collect(); assert_eq!(copia.iter().map(|b| tipo(*b)).collect::<Vec<_>>(), vuelta.iter().map(|b| tipo(*b)).collect::<Vec<_>>());
    }
    /// Los circuitos no pueden pesar: mil piezas prendiendo y apagando.
    #[test]
    fn mil_piezas_son_livianas() {
        let (mut m, c) = mesa(); let mut v = vec![]; for y in [0, 2, 4] { for x in -9..=9 { for z in -9..=9 { let b = if (x + z) % 2 == 0 { mueble(F::Modulo, 3) } else { mueble(F::Led, 0) }; v.push(([c[0] + x, c[1] + y, c[2] + z], b)); } } } m.poner(&v); let t = std::time::Instant::now(); anda(&mut m, 200); let ms = t.elapsed().as_secs_f64() * 1000.0 / 200.0; println!("{} piezas: {ms:.3} ms por turno", v.len()); assert!(ms < 6.0, "{ms} ms");
    }
}
