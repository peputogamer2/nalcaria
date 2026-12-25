//! El lado del jugador en multijugador: conectarse, buscar servidores y mantener la partida al día.
use crate::{bloques::*, enemigos::*, fauna::*, genera::ALTO, guardado::Ficha, inventario::*, muebles, partida::{Modo, Partida}, protocolo::*, servidor::cofre_de, sonidos::Sonidos};
use puelche::prelude::*;
use std::{collections::HashMap, net::SocketAddr, time::Instant};

pub struct Enlace { c: Conexion<Dice>, pub id: u32, pub servidor: String, pub gente: Vec<(u32, String)>, pub chat: std::collections::VecDeque<(String, f32)>, copia: HashMap<[i32; 3], [Pila; COFRE]>, reloj_yo: f32, reloj_ficha: f32, reloj_cofres: f32, pub cortado: Option<String>, pub radio: i32, version: u32, /// Dónde aparecer al entrar a la otra dimensión.
    pub destino: Option<Vec3>, pub pvp: bool, despierta: bool, avisa_sueno: bool }
pub struct Bienvenida { semilla: u64, version: u32, modo: Modo, ficha: String, hora: f32, reloj: f32, dif: u8 }
/// Se conecta a `dir` («nombre», «1.2.3.4» o con «:puerto»). Demora: va en otro hilo.
pub fn conectar(dir: &str, nombre: &str, llave: u64, clave: &str) -> Result<(Enlace, Bienvenida), String> {
    let (d, c) = Conexion::abrir(dir, PUERTO, &Pide::Hola { protocolo: PROTOCOLO, nombre: nombre.into(), llave, clave: clave.into() })?;
    let (id, b, servidor, radio, pvp) = match d {
        Dice::Bienvenido { id, semilla, version, modo, radio, nombre, ficha, hora, reloj, pvp, dif } => { let mut f = Ficha::default(); f.poner("modo", modo); (id, Bienvenida { semilla, version, modo: Modo::de(&f), ficha, hora, reloj, dif }, nombre, radio as i32, pvp) }
        Dice::Adios { t } => return Err(t),
        _ => return Err("Ahí no hay un servidor de Nalcaria".into()),
    };
    Ok((Enlace { c, id, servidor, gente: vec![], chat: Default::default(), copia: HashMap::new(), reloj_yo: 0.0, reloj_ficha: 5.0, reloj_cofres: 0.0, cortado: None, radio, version: b.version, destino: None, pvp, despierta: false, avisa_sueno: false }, b))
}
impl Enlace {
    pub fn pide(&self, m: Pide) { self.c.mandar(&m); }
    pub fn nombre(&self, id: u32) -> &str { self.gente.iter().find(|g| g.0 == id).map_or("", |g| &g.1) }
    pub fn anota(&mut self, t: String) { self.chat.push_back((t, 0.0)); if self.chat.len() > 60 { self.chat.pop_front(); } }
}
impl Drop for Enlace { fn drop(&mut self) { self.pide(Pide::Chao { }); } }

/// Servidor encontrado en la red o guardado en la lista.
#[derive(Clone, Debug, Default)]
pub struct Visto { pub dir: String, pub nombre: String, pub hay: u32, pub max: u32, pub clave: bool, pub modo: String, pub mismo: bool, pub ms: f32, pub hace: f32, pub local: bool }
/// Pregunta por servidores en la red de la casa y a los guardados.
pub struct Buscador { radar: Radar, pub vistos: Vec<Visto> }
impl Default for Buscador { fn default() -> Self { Buscador { radar: Radar::nuevo(SELLO, PUERTO), vistos: vec![] } } }
impl Buscador {
    pub fn seguir(&mut self, v: &[String]) { self.radar.seguir(v); self.vistos.clear(); }
    pub fn mirar(&mut self, dt: f32) {
        for v in &mut self.vistos { v.hace += dt; }
        self.vistos.retain(|v| v.hace < 7.0);
        for e in self.radar.mirar(dt) {
            let de: SocketAddr = e.de;
            let p: Vec<&str> = e.ficha.splitn(6, '|').collect(); if p.len() < 6 { continue; }
            // el mismo servidor contesta por la red y por este equipo: basta con uno
            if de.ip().is_loopback() && self.vistos.iter().any(|v| v.local && v.nombre == p[5] && !v.dir.starts_with("127.")) { continue; }
            let v = Visto { local: e.guardado.is_none(), dir: e.guardado.unwrap_or(if de.port() == PUERTO { de.ip().to_string() } else { de.to_string() }), nombre: p[5].chars().filter(|c| !c.is_control()).collect(), hay: p[1].parse().unwrap_or(0), max: p[2].parse().unwrap_or(0), clave: p[3] == "1", modo: p[4].into(), mismo: p[0].parse() == Ok(PROTOCOLO), ms: e.ms, hace: 0.0 };
            if !de.ip().is_loopback() { self.vistos.retain(|o| !(o.dir.starts_with("127.") && o.nombre == v.nombre)); }
            if self.vistos.len() < 60 { match self.vistos.iter_mut().find(|o| o.dir == v.dir) { Some(o) => *o = v, None => self.vistos.push(v) } }
        }
    }
}
impl Partida {
    /// Partida que vive en un servidor.
    pub fn conectada(e: Enlace, b: Bienvenida) -> Partida {
        let mut p = Partida::con_version(None, e.servidor.clone(), b.semilla, b.modo, b.version);
        p.hora = b.hora; p.dif = crate::vida::Dificultad::de(b.dif);
        let f = Ficha::de_texto(&b.ficha);
        let dim: u32 = f.num("dimension", 0);
        p.remota = Some(Box::new(e));
        p.cambiar_mundo(if (MINCHE..=CONFIN).contains(&dim) { dim } else { 0 });
        p.jug.caja.pies = p.mundo.gen.inicio();
        // los nuevos no aparecen unos dentro de otros
        if b.ficha.is_empty() { let id = p.remota.as_ref().map_or(0, |r| r.id); let g = id as f32 * 2.4; p.jug.caja.pies += v3(g.cos(), 0.0, g.sin()) * (1.2 + (id % 5) as f32 * 0.5); }
        p.aplicar_ficha(&f);
        p.reloj = b.reloj;
        p
    }
    /// Deja el mundo listo para recibir columnas del servidor.
    pub fn a_remoto(&mut self) { if self.remota.is_some() { self.mundo.remoto = true; self.mundo.cambios = Some(vec![]); let r = self.remota.as_mut().unwrap(); r.copia.clear(); self.fauna.otros.clear(); self.fauna.pvp = r.pvp; } }
    /// Todo lo que llegó desde el último cuadro.
    pub fn red_entra(&mut self, m: &mut Motor, son: &mut Sonidos, dt: f32) {
        let mut sucesos = vec![]; self.red_lee(m, son, dt, &mut sucesos); for s in sucesos { self.suceso(m, son, s); }
    }
    fn red_lee(&mut self, m: &Motor, son: &mut Sonidos, dt: f32, sucesos: &mut Vec<crate::cobre::Suceso>) {
        let Some(r) = &mut self.remota else { return };
        for c in &mut r.chat { c.1 += dt; }
        let t0 = Instant::now();
        while t0.elapsed().as_micros() < 5000 {
            let Some(r) = &mut self.remota else { return };
            let d = match r.c.llega() { Llega::Mensaje(d) => d, Llega::Nada => break, Llega::Cortada => { if r.cortado.is_none() { r.cortado = Some("Se perdió la conexión con el servidor".into()); } return; } };
            match d {
                Dice::Bienvenido { .. } => {}
                Dice::Adios { t } => { if r.cortado.is_none() { r.pide(Pide::Ficha { t: String::new() }); r.cortado = Some(t); } return; }
                Dice::Columna { x, z, datos } => self.mundo.llega((x, z), &datos),
                Dice::Seres { v, tiros } => self.fauna.de_red(v, tiros),
                Dice::Dato { p, n, m, t, e } => { if n == i32::MIN { self.mundo.cobre.datos.remove(&p); } else { self.mundo.cobre.datos.insert(p, crate::cobre::Dato { n, m, t, e }); } self.mundo.cobre.version += 1; }
                Dice::Maqueta { p, t } => { match crate::escala::Maqueta::leer(&t) { Some(q) => { self.mundo.cobre.maquetas.insert(p, q); let b = self.mundo.leer(p[0], p[1], p[2]); self.mundo.cablear(p, b, false); } None => { self.mundo.cobre.maquetas.remove(&p); } } self.mundo.cobre.version += 1; }
                Dice::Corriente { v } => { for (p, s) in v { if let Ok(s) = <[i32; 6]>::try_from(s) { self.mundo.cobre.c.fijar(p, s); } } self.mundo.cobre.version += 1; }
                Dice::Suceso { k, p, a, b, t } => if let Some(s) = crate::ingenio::desempacar(k, p, a, b, t) { sucesos.push(s); },
                Dice::Orden { t } => if let Some(r) = self.cumplir(&t).filter(|r| !r.is_empty()) { self.avisos.push(r); },
                Dice::Pelotas { v } => self.fauna.pelotas.de_red(v),
                Dice::Otros { v } => { let ids: Vec<u32> = v.iter().map(|d| d.id | 1 << 31).collect(); self.fauna.otros.retain(|o| ids.contains(&o.id)); for d in &v { self.fauna.otro(d); } }
                Dice::Gente { v } => r.gente = v,
                Dice::Puso { v } => {
                    if let Some((q, b)) = v.first() { let c = v3(q[0] as f32 + 0.5, q[1] as f32 + 0.5, q[2] as f32 + 0.5); if v.len() < 6 && (c - self.jug.caja.pies).largo() < 24.0 { let mat = def(if *b == AIRE { self.mundo.leer(q[0], q[1], q[2]) } else { *b }).mat; son.tocar(&m.audio, mat, c, 0.6); } }
                    let v: Vec<_> = v.into_iter().filter(|q| muebles::existe(q.1) && (1..ALTO as i32 - 1).contains(&q.0[1])).collect();
                    self.mundo.poner_de_red(&v);
                }
                Dice::Hora { hora, reloj } => { let d = (hora - self.hora + 0.5).rem_euclid(1.0) - 0.5; self.hora = if d.abs() > 0.004 { hora } else { (self.hora + d * 0.3).rem_euclid(1.0) }; self.reloj = reloj; }
                Dice::Botin { e, p, v, muere } => { let Some(e) = TODAS.get(e as usize).copied() else { continue }; if muere { let v: Vec<_> = v.into_iter().filter(|q| muebles::existe(q.0)).collect(); self.resolver(m, son, e, p, Ok(Some(v))); } self.desgastar(1.0); }
                Dice::Jefe { e } => if let Some(e) = TODAS.get(e as usize).copied() { self.vencido(e); },
                Dice::Trato { gasta, da, t } => { if gasta && !self.libre { self.bolsa.gastar(); } if let Some((b, n)) = da.filter(|q| muebles::existe(q.0)) { self.bolsa.agregar(b, n); m.audio.tocar(&son.tomar, Bus::Efectos, 0.4, 1.0); } self.avisos.push(t); }
                Dice::Recibe { dano, de, causa, roba } => {
                    // las causas conocidas ya están escritas; una nueva (el nombre de quien te ganó) se guarda para siempre, y son pocas
                    let causa: &'static str = if causa.starts_with("Te ganó") { Box::leak(causa.into_boxed_str()) } else { TODAS.iter().map(|e| e.mato()).find(|t| *t == causa).unwrap_or("Te derrotaron") };
                    self.recibir(Recibido { dano, de, causa, roba });
                }
                Dice::Chat { t } => { let t: String = t.chars().filter(|c| !c.is_control()).take(300).collect(); r.anota(t); m.audio.tocar(&son.encima, Bus::Interfaz, 0.6, 1.3); }
                Dice::Aviso { t } => self.avisos.push(t),
                Dice::Cofre { c, t } => { let mut p = [None; COFRE]; pilas_de_texto(&t, &mut p); if p.iter().all(|q| q.is_none()) { self.mundo.cofres.remove(&c); r.copia.remove(&c); } else { self.mundo.cofres.insert(c, p); r.copia.insert(c, p); } }
                Dice::Entra { dim, version } => {
                    r.version = version; let destino = r.destino.take();
                    let sube = self.dim() == 0 && dim != 0;
                    self.cambiar_mundo(dim);
                    self.jug.caja.pies = destino.unwrap_or(if dim == 0 { self.regreso } else { self.mundo.gen.inicio() });
                    if sube { self.llego(dim); }
                }
                Dice::Explota { p, fuerza } => if p.largo() < 3e7 { self.mundo.estallar(p, fuerza.clamp(0.0, 60.0)); },
                Dice::Objetos { v } => {
                    let o = &mut self.objetos.v;
                    o.retain(|o| v.iter().any(|d| d.id == o.id));
                    for d in v { if !muebles::existe(d.b) { continue; } match o.iter_mut().find(|o| o.id == d.id) {
                        Some(o) => { let q = d.p - o.s.caja.pies; o.s.caja.pies += if q.largo() > 2.0 { q } else { q * 0.3 }; o.s.v = d.v; o.n = d.n; o.s.suelo = false; }
                        None => o.push(crate::objetos::Objeto { id: d.id, b: d.b, n: d.n, s: Suelto::nuevo(d.p, d.v), espera: 0.0, luz: (1.0, 0.0) }),
                    } }
                }
                Dice::Toma { id, b, n } => if muebles::existe(b) {
                    if let Some(i) = self.objetos.v.iter().position(|o| o.id == id) { let o = self.objetos.v.remove(i); self.objetos.vuelan.push((b, o.s.caja.pies + v3(0.0, 0.2, 0.0), 0.0)); }
                    let r = if self.libre { 0 } else { self.bolsa.agregar(b, n) }; let t = self.azar.entre(0.9, 1.5); m.audio.tocar(&son.recoger, Bus::Efectos, 0.35, t);
                    if r > 0 { self.tirar_adelante(b, r); }
                }
                Dice::Dificultad { n } => self.dif = crate::vida::Dificultad::de(n),
                Dice::Amanece { } => r.despierta = true,
            }
        }
        if let Some(r) = &mut self.remota { if std::mem::take(&mut r.despierta) && self.dormir > 0.0 { self.dormir = 1.7; self.vida.curar(8.0); } else if self.dormir > 1.5 && self.dormir < 1.7 { self.dormir = 1.5; if !r.avisa_sueno { r.avisa_sueno = true; self.avisos.push("Esperando a que los demás se acuesten".into()); } } if self.dormir == 0.0 { r.avisa_sueno = false; } }
    }
    /// Contar al servidor lo que se hizo en este cuadro.
    pub fn red_sale(&mut self, dt: f32) {
        let marcas = self.jug.agachado as u8 | (self.asiento.is_some() as u8) << 1 | ((self.dormir > 0.0 && self.dormir < 1.6) as u8) << 2 | ((self.golpe > 0.6) as u8) << 3 | ((self.vida.golpe > 0.4) as u8) << 4 | (self.jug.corre as u8) << 5 | (!self.vida.viva() as u8) << 6;
        let Some(r) = &mut self.remota else { return };
        if r.cortado.is_some() { return; }
        let v = std::mem::take(self.mundo.cambios.get_or_insert_default());
        for g in v.chunks(200) { r.pide(Pide::Pon { v: g.to_vec() }); }
        for p in std::mem::take(&mut self.mundo.cobre.datos_nuevos) { if let Some(d) = self.mundo.cobre.datos.get(&p) { r.pide(Pide::Dato { p, n: d.n, m: d.m, t: d.t.clone() }); } }
        for p in std::mem::take(&mut self.mundo.cobre.maquetas_nuevas) { r.pide(Pide::Maqueta { p, t: self.mundo.cobre.maquetas.get(&p).map_or(String::new(), |q| q.texto()) }); }
        self.mundo.cobre.salidas_nuevas.clear(); self.mundo.cofres_nuevos.clear();
        let v = std::mem::take(&mut self.mundo.pedidos);
        r.reloj_yo -= dt; r.reloj_ficha -= dt; r.reloj_cofres -= dt;
        if r.reloj_yo <= 0.0 || !v.is_empty() { r.reloj_yo = 0.05; r.pide(Pide::Yo { p: self.jug.caja.pies, v: self.jug.v, giro: self.jug.giro, inc: self.jug.inc, marcas, mano: self.bolsa.actual().unwrap_or(0), salud: self.vida.salud, ropa: self.bolsa.ropa(), tam: self.jug.tam }); }
        if !v.is_empty() { r.pide(Pide::Columnas { v }); }
        if r.reloj_cofres <= 0.0 {
            r.reloj_cofres = 0.15;
            let mut v = vec![];
            for (c, p) in &self.mundo.cofres { if r.copia.get(c) != Some(p) && !(r.copia.get(c).is_none() && p.iter().all(|q| q.is_none())) { v.push((*c, Some(*p))); } }
            for c in r.copia.keys() { if !self.mundo.cofres.contains_key(c) { v.push((*c, None)); } }
            for (c, p) in v { r.pide(Pide::Cofre { c, t: p.map_or(String::new(), |p| pilas_a_texto(&p)) }); match p { Some(p) => { r.copia.insert(c, p); } None => { r.copia.remove(&c); } } }
        }
        if r.reloj_ficha <= 0.0 { r.reloj_ficha = 8.0; self.mandar_ficha(); }
    }
    pub fn mandar_ficha(&mut self) { if !self.lista { return; } let t = self.ficha_jugador().a_texto(); if let Some(r) = &self.remota { r.pide(Pide::Ficha { t }); } }
    /// Golpear a otro jugador si se lo tiene delante.
    pub fn duelo(&mut self, m: &Motor, son: &Sonidos, dir: Vec3, tope: f32) -> bool {
        if self.remota.is_none() { return false; }
        let Some((id, p, d)) = self.fauna.otro_en_mira(self.jug.ojo(), dir, tope.min(3.0)) else { return false };
        if self.fauna.en_mira(self.jug.ojo(), dir, d).is_some() { return false; }
        self.golpe = 1.0; self.espera = 0.05;
        let (dano, empuje, critico) = self.fuerza_golpe();
        m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.6, if critico { 1.25 } else { 1.0 }, p, 20.0);
        if self.fauna.pvp { self.desgastar(1.0); if let Some(r) = &self.remota { r.pide(Pide::PegaA { id, dir, dano, empuje }); } } else { self.avisos.push("Aquí no se puede pelear entre jugadores".into()); }
        true
    }
    /// Cofres guardados como texto.
    pub fn cofres_de_texto(&mut self, t: &str) { for l in t.lines() { if let Some((c, p)) = cofre_de(l) { self.mundo.cofres.insert(c, p); } } }
}
