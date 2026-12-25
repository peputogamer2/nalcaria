//! El lado del jugador en multijugador: conectarse, buscar servidores y mantener la partida al día.
use crate::{bloques::*, enemigos::*, fauna::*, genera::ALTO, guardado::Ficha, inventario::*, muebles, partida::{Modo, Partida}, protocolo::*, servidor::cofre_de, sonidos::Sonidos};
use puelche::prelude::*;
use std::{collections::HashMap, net::*, sync::mpsc::*, time::{Duration, Instant}};

pub struct Enlace { tx: Sender<Vec<u8>>, rx: Receiver<Dice>, flujo: TcpStream, pub id: u32, pub servidor: String, pub gente: Vec<(u32, String)>, pub chat: std::collections::VecDeque<(String, f32)>, copia: HashMap<[i32; 3], [Pila; COFRE]>, reloj_yo: f32, reloj_ficha: f32, reloj_cofres: f32, pub cortado: Option<String>, pub radio: i32, version: u32, /// Dónde aparecer al entrar a la otra dimensión.
    pub destino: Option<Vec3>, pub pvp: bool, despierta: bool, avisa_sueno: bool }
pub struct Bienvenida { semilla: u64, version: u32, modo: Modo, ficha: String, hora: f32, reloj: f32 }
/// Se conecta a `dir` («nombre», «1.2.3.4» o con «:puerto»). Demora: va en otro hilo.
pub fn conectar(dir: &str, nombre: &str, llave: u64, clave: &str) -> Result<(Enlace, Bienvenida), String> {
    let dir = dir.trim();
    let d = if dir.rsplit_once(':').is_some_and(|(_, p)| p.parse::<u16>().is_ok()) { dir.to_string() } else { format!("{dir}:{PUERTO}") };
    let v: Vec<SocketAddr> = d.to_socket_addrs().map_err(|_| format!("No encuentro «{dir}». Revisa la dirección"))?.collect();
    let mut s = v.iter().find_map(|a| TcpStream::connect_timeout(a, Duration::from_secs(6)).ok()).ok_or_else(|| format!("Nadie contesta en {d}. ¿Está abierto el servidor?"))?;
    let _ = s.set_nodelay(true); let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
    let e = |_| "Se cortó la conexión".to_string();
    mandar(&mut s, &Pide::Hola { protocolo: PROTOCOLO, nombre: nombre.into(), llave, clave: clave.into() }.bytes()).map_err(e)?;
    let (id, b, servidor, radio, pvp) = match Dice::leer(&recibir(&mut s, 1 << 20).map_err(e)?) {
        Some(Dice::Bienvenido { id, semilla, version, modo, radio, nombre, ficha, hora, reloj, pvp }) => { let mut f = Ficha::default(); f.poner("modo", modo); (id, Bienvenida { semilla, version, modo: Modo::de(&f), ficha, hora, reloj }, nombre, radio as i32, pvp) }
        Some(Dice::Adios { t }) => return Err(t),
        _ => return Err("Ahí no hay un servidor de Nalcaria".into()),
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(30))); let _ = s.set_write_timeout(Some(Duration::from_secs(12)));
    let (mut r, mut w) = (s.try_clone().map_err(e)?, s.try_clone().map_err(e)?);
    let (tx, srx) = channel::<Vec<u8>>();
    let (rtx, rx) = channel();
    std::thread::spawn(move || { for b in srx { if mandar(&mut w, &b).is_err() { break; } } let _ = w.shutdown(Shutdown::Both); });
    std::thread::spawn(move || { while let Ok(b) = recibir(&mut r, 1 << 20) { let Some(m) = Dice::leer(&b) else { break }; if rtx.send(m).is_err() { return; } } let _ = rtx.send(Dice::Adios { t: "Se perdió la conexión con el servidor".into() }); });
    Ok((Enlace { tx, rx, flujo: s, id, servidor, gente: vec![], chat: Default::default(), copia: HashMap::new(), reloj_yo: 0.0, reloj_ficha: 5.0, reloj_cofres: 0.0, cortado: None, radio, version: b.version, destino: None, pvp, despierta: false, avisa_sueno: false }, b))
}
impl Enlace {
    pub fn pide(&self, m: Pide) { let _ = self.tx.send(m.bytes()); }
    pub fn nombre(&self, id: u32) -> &str { self.gente.iter().find(|g| g.0 == id).map_or("", |g| &g.1) }
    pub fn anota(&mut self, t: String) { self.chat.push_back((t, 0.0)); if self.chat.len() > 60 { self.chat.pop_front(); } }
}
// al soltar el envío, el hilo termina de mandar lo pendiente y recién ahí cierra
impl Drop for Enlace { fn drop(&mut self) { self.pide(Pide::Chao { }); let _ = self.flujo.shutdown(Shutdown::Read); } }

/// Servidor encontrado en la red o guardado en la lista.
#[derive(Clone, Debug, Default)]
pub struct Visto { pub dir: String, pub nombre: String, pub hay: u32, pub max: u32, pub clave: bool, pub modo: String, pub mismo: bool, pub ms: f32, pub hace: f32, pub local: bool }
/// Pregunta por servidores en la red de la casa y a los guardados.
pub struct Buscador { u: Option<UdpSocket>, pub vistos: Vec<Visto>, reloj: f32, enviado: Instant, guardados: Vec<(String, Receiver<Option<SocketAddr>>, Option<SocketAddr>)> }
impl Default for Buscador { fn default() -> Self { Buscador { u: None, vistos: vec![], reloj: 0.0, enviado: Instant::now(), guardados: vec![] } } }
impl Buscador {
    pub fn seguir(&mut self, v: &[String]) {
        self.guardados = v.iter().map(|d| { let (tx, rx) = channel(); let q = if d.rsplit_once(':').is_some_and(|(_, p)| p.parse::<u16>().is_ok()) { d.clone() } else { format!("{d}:{PUERTO}") }; std::thread::spawn(move || { let _ = tx.send(q.to_socket_addrs().ok().and_then(|mut v| v.find(|a| a.is_ipv4()))); }); (d.clone(), rx, None) }).collect();
        self.reloj = 0.0; self.vistos.clear();
    }
    pub fn mirar(&mut self, dt: f32) {
        if self.u.is_none() { self.u = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok().filter(|u| u.set_broadcast(true).is_ok() && u.set_nonblocking(true).is_ok()); }
        let Some(u) = &self.u else { return };
        for v in &mut self.vistos { v.hace += dt; }
        self.vistos.retain(|v| v.hace < 7.0);
        for g in &mut self.guardados { if g.2.is_none() { if let Ok(a) = g.1.try_recv() { g.2 = a; } } }
        self.reloj -= dt;
        if self.reloj < 0.0 {
            self.reloj = 2.0; self.enviado = Instant::now();
            let mut b = [0u8; 128]; b[..9].copy_from_slice(b"NALCARIA?");
            let _ = u.send_to(&b, (Ipv4Addr::BROADCAST, PUERTO)); let _ = u.send_to(&b, (Ipv4Addr::LOCALHOST, PUERTO));
            if let Some(i) = crate::servidor::mi_ip() { let o = i.octets(); let _ = u.send_to(&b, (Ipv4Addr::new(o[0], o[1], o[2], 255), PUERTO)); }
            for g in &self.guardados { if let Some(a) = g.2 { let _ = u.send_to(&b, a); } }
        }
        let mut b = [0u8; 256];
        for _ in 0..40 { let Ok((n, de)) = u.recv_from(&mut b) else { break };
            let Ok(t) = std::str::from_utf8(&b[..n]) else { continue };
            let Some(t) = t.strip_prefix("NALCARIA!") else { continue };
            let p: Vec<&str> = t.splitn(6, '|').collect(); if p.len() < 6 { continue; }
            let guardado = self.guardados.iter().find(|g| g.2 == Some(de)).map(|g| g.0.clone());
            // el mismo servidor contesta por la red y por este equipo: basta con uno
            if de.ip().is_loopback() && self.vistos.iter().any(|v| v.local && v.nombre == p[5] && !v.dir.starts_with("127.")) { continue; }
            let v = Visto { local: guardado.is_none(), dir: guardado.unwrap_or(if de.port() == PUERTO { de.ip().to_string() } else { de.to_string() }), nombre: p[5].chars().filter(|c| !c.is_control()).collect(), hay: p[1].parse().unwrap_or(0), max: p[2].parse().unwrap_or(0), clave: p[3] == "1", modo: p[4].into(), mismo: p[0].parse() == Ok(PROTOCOLO), ms: self.enviado.elapsed().as_secs_f32() * 1000.0, hace: 0.0 };
            if !de.ip().is_loopback() { self.vistos.retain(|o| !(o.dir.starts_with("127.") && o.nombre == v.nombre)); }
            if self.vistos.len() < 60 { match self.vistos.iter_mut().find(|o| o.dir == v.dir) { Some(o) => *o = v, None => self.vistos.push(v) } }
        }
    }
}
impl Partida {
    /// Partida que vive en un servidor.
    pub fn conectada(e: Enlace, b: Bienvenida) -> Partida {
        let mut p = Partida::con_version(None, e.servidor.clone(), b.semilla, b.modo, b.version);
        p.hora = b.hora;
        let f = Ficha::de_texto(&b.ficha);
        let dim: u32 = f.num("dimension", 0);
        p.remota = Some(Box::new(e));
        p.cambiar_mundo(if dim == MINCHE || dim == CESARES { dim } else { 0 });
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
    pub fn red_entra(&mut self, m: &Motor, son: &mut Sonidos, dt: f32) {
        let Some(r) = &mut self.remota else { return };
        for c in &mut r.chat { c.1 += dt; }
        let t0 = Instant::now();
        while t0.elapsed().as_micros() < 5000 {
            let Some(r) = &mut self.remota else { return };
            let Ok(d) = r.rx.try_recv() else { break };
            match d {
                Dice::Bienvenido { .. } => {}
                Dice::Adios { t } => { if r.cortado.is_none() { r.pide(Pide::Ficha { t: String::new() }); r.cortado = Some(t); } return; }
                Dice::Columna { x, z, datos } => self.mundo.llega((x, z), &datos),
                Dice::Seres { v, tiros } => self.fauna.de_red(v, tiros),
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
        let v = std::mem::take(&mut self.mundo.pedidos);
        r.reloj_yo -= dt; r.reloj_ficha -= dt; r.reloj_cofres -= dt;
        if r.reloj_yo <= 0.0 || !v.is_empty() { r.reloj_yo = 0.05; r.pide(Pide::Yo { p: self.jug.caja.pies, v: self.jug.v, giro: self.jug.giro, inc: self.jug.inc, marcas, mano: self.bolsa.actual().unwrap_or(0), salud: self.vida.salud }); }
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
