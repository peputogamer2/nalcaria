//! Servidor de multijugador: guarda el mundo, mueve a los seres y le cuenta a cada jugador lo que tiene cerca.
//! Sirve igual dentro del juego (red local), en la app para hostear y en un equipo arrendado sin pantalla.
use crate::{bloques::*, clima::Clima, enemigos::*, fauna::*, genera::VERSION, guardado::*, inventario::*, mundo::{Col, Mundo}, muebles, protocolo::*};
pub use crate::partida::Modo;
use puelche::prelude::*;
use std::{collections::{HashMap, HashSet, VecDeque}, io::Write, net::*, path::PathBuf, sync::{atomic::*, mpsc::*, Arc, Mutex}, time::{Duration, Instant}};

#[derive(Clone, Debug)]
pub struct Ajustes { pub dir: PathBuf, pub nombre: String, pub puerto: u16, pub clave: String, pub max: usize, pub pvp: bool, pub radio: i32, pub modo: Modo, pub semilla: u64, pub admins: Vec<String>, /// Llave del dueño cuando se abre desde el juego: manda sin estar en la lista, y sus cosas vuelven a su partida.
    pub anfitrion: Option<u64>, /// Escuchar solo en este equipo.
    pub solo_aqui: bool }
impl Ajustes {
    pub fn en(dir: PathBuf) -> Ajustes { Ajustes { dir, nombre: "Servidor de Nalcaria".into(), puerto: PUERTO, clave: String::new(), max: 12, pvp: true, radio: 8, modo: Modo::Supervivencia, semilla: 0, admins: vec![], anfitrion: None, solo_aqui: false } }
    /// Lee `servidor.txt`; lo que falte queda de fábrica.
    pub fn leer(dir: PathBuf) -> Ajustes {
        let f = Ficha::leer(&dir.join("servidor.txt"));
        let d = Self::en(dir);
        Ajustes { nombre: f.texto("nombre").filter(|t| !t.is_empty()).unwrap_or(&d.nombre).chars().take(40).collect(), puerto: f.num("puerto", d.puerto), clave: f.texto("clave").unwrap_or("").into(), max: f.num("jugadores", d.max).clamp(1, 60), pvp: f.num("pvp", d.pvp), radio: f.num("radio", d.radio).clamp(4, 14), modo: f.texto("modo").map_or(d.modo, |_| Modo::de(&f)), semilla: f.num("semilla", 0), admins: f.texto("admins").unwrap_or("").split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect(), ..d }
    }
    pub fn guardar(&self) -> std::io::Result<()> {
        let mut f = Ficha::default();
        f.poner("nombre", &self.nombre); f.poner("puerto", self.puerto); f.poner("clave", &self.clave); f.poner("jugadores", self.max); f.poner("pvp", self.pvp); f.poner("radio", self.radio); f.poner("modo", self.modo.clave()); f.poner("semilla", self.semilla); f.poner("admins", self.admins.join(","));
        f.guardar(&self.dir.join("servidor.txt"))
    }
}
/// Lo que la app o el juego pueden mirar mientras corre.
#[derive(Default, Clone)]
pub struct Estado { pub andando: bool, pub gente: Vec<String>, pub registro: VecDeque<String>, pub ms: f32, pub columnas: usize, pub error: String }
pub struct Mango { pub estado: Arc<Mutex<Estado>>, parar: Arc<AtomicBool>, pub ordenes: Sender<String>, hilo: Option<std::thread::JoinHandle<()>>, pub puerto: u16 }
impl Mango {
    pub fn parar(&mut self) { self.parar.store(true, Ordering::Relaxed); if let Some(h) = self.hilo.take() { let _ = h.join(); } }
    pub fn mirar(&self) -> Estado { self.estado.lock().unwrap().clone() }
    pub fn andando(&self) -> bool { self.hilo.as_ref().is_some_and(|h| !h.is_finished()) }
}
impl Drop for Mango { fn drop(&mut self) { self.parar(); } }

type Aviso = Arc<Vec<u8>>;
enum Evento { Entra(u32, TcpStream, SyncSender<Aviso>, String, u64, String, u32), Dice(u32, Pide), Sale(u32) }
struct Cliente { id: u32, nombre: String, llave: u64, tx: SyncSender<Aviso>, flujo: TcpStream, dim: u32, p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32, ubicado: bool, ficha: String, pide: VecDeque<Col>, admin: bool, clima: Clima, cuenta: u32, golpe: Instant, chat: f32, dormido: f32, fuera: bool, ip: IpAddr }
impl Cliente { fn di(&mut self, b: &Aviso) { if self.tx.try_send(b.clone()).is_err() { self.fuera = true; } } fn dice(&mut self, d: Dice) { self.di(&Arc::new(d.bytes())); } }
struct Sala { dim: u32, mundo: Mundo, fauna: Fauna, tocadas: HashMap<[i32; 3], (u32, f32)> }

pub struct Servidor { a: Ajustes, semilla: u64, version: u32, hora: f32, reloj: f32, jefes: u8, salas: Vec<Sala>, gente: Vec<Cliente>, estado: Arc<Mutex<Estado>>, z: Azar, vetados: HashSet<String>, ficha0: Ficha, tic: u32 }

fn escuchar(a: &Ajustes) -> std::io::Result<TcpListener> { let ip = if a.solo_aqui { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED }; let l = TcpListener::bind((ip, a.puerto))?; l.set_nonblocking(true)?; Ok(l) }
/// Echa a andar el servidor en su propio hilo. Si el puerto está ocupado, lo dice aquí mismo.
pub fn iniciar(mut a: Ajustes) -> Result<Mango, String> {
    let l = escuchar(&a).map_err(|e| if e.kind() == std::io::ErrorKind::AddrInUse { format!("El puerto {} ya está ocupado: ¿hay otro servidor abierto?", a.puerto) } else { format!("No se pudo abrir el puerto {}: {e}", a.puerto) })?;
    a.puerto = l.local_addr().map_or(a.puerto, |d| d.port());
    let puerto = a.puerto;
    let udp = if a.solo_aqui { None } else { UdpSocket::bind((Ipv4Addr::UNSPECIFIED, puerto)).ok().filter(|u| u.set_nonblocking(true).is_ok()) };
    let (estado, parar) = (Arc::new(Mutex::new(Estado { andando: true, ..Default::default() })), Arc::new(AtomicBool::new(false)));
    let (tx, rx) = channel();
    let (e, p) = (estado.clone(), parar.clone());
    let hilo = std::thread::Builder::new().name("servidor".into()).spawn(move || Servidor::nuevo(a, e).correr(l, udp, p, rx)).map_err(|e| e.to_string())?;
    Ok(Mango { estado, parar, ordenes: tx, hilo: Some(hilo), puerto })
}
fn atender(id: u32, mut s: TcpStream, tx: Sender<Evento>) {
    let _ = s.set_nodelay(true); let _ = s.set_nonblocking(false);
    let _ = s.set_read_timeout(Some(Duration::from_secs(10))); let _ = s.set_write_timeout(Some(Duration::from_secs(12)));
    // lo primero es presentarse, y en pocos bytes
    let Some(Pide::Hola { protocolo, nombre, llave, clave }) = recibir(&mut s, 512).ok().and_then(|b| Pide::leer(&b)) else { return };
    let (Ok(mut w), Ok(copia)) = (s.try_clone(), s.try_clone()) else { return };
    let (stx, srx) = sync_channel::<Aviso>(6000);
    std::thread::spawn(move || { for b in srx { if mandar(&mut w, &b).is_err() { break; } } let _ = w.flush(); let _ = w.shutdown(Shutdown::Both); });
    if tx.send(Evento::Entra(id, copia, stx, nombre, llave, clave, protocolo)).is_err() { return; }
    let _ = s.set_read_timeout(Some(Duration::from_secs(40)));
    let (mut n, mut t) = (0, Instant::now());
    while let Ok(b) = recibir(&mut s, 64 << 10) {
        let Some(m) = Pide::leer(&b) else { break };
        // nadie que esté jugando manda tanto
        n += 1; if t.elapsed().as_secs() >= 2 { n = 0; t = Instant::now(); } else if n > 900 { break; }
        if tx.send(Evento::Dice(id, m)).is_err() { return; }
    }
    let _ = tx.send(Evento::Sale(id));
}
impl Servidor {
    fn nuevo(a: Ajustes, estado: Arc<Mutex<Estado>>) -> Servidor {
        let mut f = Ficha::leer(&a.dir.join("mundo.txt"));
        if f.texto("semilla").is_none() {
            let azar = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
            f.poner("nombre", &a.nombre); f.poner("semilla", if a.semilla == 0 { revolver(azar) % 1_000_000_000 } else { a.semilla }); f.poner("version", VERSION); f.poner("modo", a.modo.clave());
        }
        let vetados = std::fs::read_to_string(a.dir.join("vetados.txt")).unwrap_or_default().lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect();
        let a = Ajustes { modo: if a.anfitrion.is_some() { Modo::de(&f) } else { a.modo }, ..a };
        let mut s = Servidor { semilla: f.num("semilla", 1), version: f.num("version", 1), hora: f.num("hora", 0.36f32).rem_euclid(1.0), reloj: f.num("jugado", 0.0f32), jefes: f.num("jefes", 0), a, salas: vec![], gente: vec![], estado, z: Azar::nuevo(5), vetados, ficha0: f, tic: 0 };
        s.sala(0);
        s
    }
    fn anota(&self, t: impl Into<String>) { let t = t.into(); let mut e = self.estado.lock().unwrap(); e.registro.push_back(t); if e.registro.len() > 400 { e.registro.pop_front(); } }
    fn sala(&mut self, dim: u32) -> usize {
        if let Some(i) = self.salas.iter().position(|s| s.dim == dim) { return i; }
        let d = if dim == 0 { self.a.dir.clone() } else { self.a.dir.join(format!("dim{dim}")) };
        let mut mundo = Mundo::nuevo(self.semilla, if dim == 0 { self.version } else { dim }, Some(d.clone()), self.a.radio + 1);
        mundo.mudo = true; mundo.cambios = Some(vec![]);
        for l in std::fs::read_to_string(d.join("cofres.txt")).unwrap_or_default().lines() { if let Some((c, p)) = cofre_de(l) { mundo.cofres.insert(c, p); } }
        let mut fauna = Fauna::nueva(self.semilla ^ dim as u64);
        fauna.de_texto(&std::fs::read_to_string(d.join("animales.txt")).unwrap_or_default());
        fauna.jefe_vivo = self.jefes & if dim == MINCHE { 1 } else { 2 } == 0; fauna.pvp = self.a.pvp;
        self.salas.push(Sala { dim, mundo, fauna, tocadas: HashMap::new() });
        self.salas.len() - 1
    }
    fn archivo(&self, nombre: &str) -> PathBuf { self.a.dir.join("jugadores").join(format!("j_{}.txt", nombre.to_lowercase())) }
    fn a_todos(&mut self, d: Dice) { let b = Arc::new(d.bytes()); for c in &mut self.gente { c.di(&b); } }
    fn avisa(&mut self, t: impl Into<String>) { let t = t.into(); self.anota(t.clone()); self.a_todos(Dice::Chat { t }); }
    fn lista(&mut self) { let v = self.gente.iter().map(|c| (c.id, c.nombre.clone())).collect(); self.a_todos(Dice::Gente { v }); self.estado.lock().unwrap().gente = self.gente.iter().map(|c| c.nombre.clone()).collect(); }
    fn guardar(&mut self) {
        for s in &mut self.salas {
            s.mundo.guardar();
            let d = s.mundo.dir.clone().unwrap();
            let cofres: String = s.mundo.cofres.iter().map(|(c, p)| cofre_a(c, p)).collect();
            for (a, t) in [("cofres.txt", cofres), ("animales.txt", s.fauna.a_texto())] { if let Err(e) = escribir_seguro(&d.join(a), t.as_bytes()) { eprintln!("No se pudo guardar {a}: {e}"); } }
        }
        for (k, v) in [("hora", self.hora), ("jugado", self.reloj)] { self.ficha0.poner(k, v); }
        self.ficha0.poner("jefes", self.jefes);
        let _ = self.ficha0.guardar(&self.a.dir.join("mundo.txt"));
        for c in 0..self.gente.len() { self.guardar_jugador(c); }
    }
    fn guardar_jugador(&mut self, i: usize) {
        let c = &self.gente[i];
        if c.ficha.is_empty() { return; }
        let _ = escribir_seguro(&self.archivo(&c.nombre), format!("llave={}\n{}", c.llave, c.ficha).as_bytes());
        // lo del dueño vuelve también a su partida de un jugador
        if self.a.anfitrion == Some(c.llave) { for l in c.ficha.clone().lines() { if let Some((k, v)) = l.split_once('=') { if !matches!(k, "semilla" | "version" | "modo" | "libre" | "nombre" | "hora" | "jugado" | "jefes" | "llave") { self.ficha0.poner(k, v); } } } let _ = self.ficha0.guardar(&self.a.dir.join("mundo.txt")); }
    }
    fn correr(mut self, l: TcpListener, udp: Option<UdpSocket>, parar: Arc<AtomicBool>, ordenes: Receiver<String>) {
        let (tx, rx) = channel::<Evento>();
        let mut sig = 1u32;
        self.anota(format!("«{}» escuchando en el puerto {}", self.a.nombre, self.a.puerto));
        let (mut antes, mut guardado) = (Instant::now(), Instant::now());
        let vivos: Arc<Mutex<HashMap<IpAddr, u32>>> = Default::default();
        while !parar.load(Ordering::Relaxed) {
            let t0 = Instant::now();
            for _ in 0..8 { let Ok((s, d)) = l.accept() else { break };
                // pocas conexiones por dirección, para que nadie llene el servidor solo
                let mut v = vivos.lock().unwrap(); let n = v.entry(d.ip()).or_insert(0);
                if *n >= 10 || self.gente.len() > self.a.max + 8 { continue; }
                *n += 1; drop(v);
                let (id, tx, vivos) = (sig, tx.clone(), vivos.clone()); sig += 1;
                let _ = std::thread::Builder::new().stack_size(256 << 10).spawn(move || { atender(id, s, tx); let mut v = vivos.lock().unwrap(); if let Some(n) = v.get_mut(&d.ip()) { *n -= 1; if *n == 0 { v.remove(&d.ip()); } } });
            }
            if let Some(u) = &udp { self.responder(u); }
            while let Ok(e) = rx.try_recv() { match e {
                Evento::Entra(id, s, tx, nombre, llave, clave, protocolo) => self.entra(id, s, tx, nombre, llave, clave, protocolo),
                Evento::Dice(id, m) => if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.oye(i, m); },
                Evento::Sale(id) => if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.gente[i].fuera = true; },
            } }
            while let Ok(o) = ordenes.try_recv() { let r = self.orden(&o); for l in r.lines() { self.anota(l); } }
            let dt = antes.elapsed().as_secs_f32().min(0.2); antes = Instant::now();
            self.paso(dt);
            while let Some(i) = self.gente.iter().position(|c| c.fuera) { self.guardar_jugador(i); let c = self.gente.remove(i); let _ = c.flujo.shutdown(Shutdown::Read); self.avisa(format!("{} se fue", c.nombre)); self.lista(); }
            if guardado.elapsed().as_secs() > 60 { guardado = Instant::now(); self.guardar(); }
            let ms = t0.elapsed().as_secs_f32() * 1000.0;
            { let mut e = self.estado.lock().unwrap(); e.ms += (ms - e.ms) * 0.1; e.columnas = self.salas.iter().map(|s| s.mundo.estado().0).sum(); }
            if let Some(d) = Duration::from_millis(50).checked_sub(t0.elapsed()) { std::thread::sleep(d); }
        }
        // dar un momento para que lleguen las últimas fichas
        self.a_todos(Dice::Adios { t: "El servidor se cerró".into() });
        let t = Instant::now();
        while t.elapsed().as_millis() < 300 && !self.gente.is_empty() { while let Ok(e) = rx.try_recv() { if let Evento::Dice(id, m @ Pide::Ficha { .. }) = e { if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.oye(i, m); } } } std::thread::sleep(Duration::from_millis(20)); }
        self.guardar();
        self.anota("Servidor cerrado y mundo guardado");
        let mut e = self.estado.lock().unwrap(); e.andando = false; e.gente.clear();
    }
    /// Contesta a quien busca servidores. La pregunta tiene que pesar tanto como la respuesta: así no sirve para atacar a otros.
    fn responder(&self, u: &UdpSocket) {
        let mut b = [0u8; 256];
        for _ in 0..16 { let Ok((n, de)) = u.recv_from(&mut b) else { return }; if n < 128 || !b.starts_with(b"NALCARIA?") { continue; }
            let nombre: String = self.a.nombre.chars().take(24).collect();
            let mut r = format!("NALCARIA!{PROTOCOLO}|{}|{}|{}|{}|{}", self.gente.len(), self.a.max, !self.a.clave.is_empty() as u8, self.a.modo.clave(), nombre).into_bytes(); r.truncate(128);
            let _ = u.send_to(&r, de); }
    }
    fn entra(&mut self, id: u32, s: TcpStream, tx: SyncSender<Aviso>, nombre: String, llave: u64, clave: String, protocolo: u32) {
        let echa = |t: String| { let _ = tx.try_send(Arc::new(Dice::Adios { t }.bytes())); };
        let Ok(ip) = s.peer_addr().map(|a| a.ip()) else { return };
        let mio = self.a.anfitrion == Some(llave);
        if protocolo != PROTOCOLO { return echa(if protocolo < PROTOCOLO { "Tu juego es más antiguo que el servidor: actualízalo".into() } else { "El servidor es más antiguo que tu juego: hay que actualizarlo".into() }); }
        if !nombre_valido(&nombre) { return echa("Ese nombre no sirve: usa de 2 a 16 letras o números".into()); }
        if !mio && clave != self.a.clave { return echa(if clave.is_empty() { "Este servidor pide una clave".into() } else { "La clave no es esa".into() }); }
        if self.vetados.contains(&nombre.to_lowercase()) || self.vetados.contains(&ip.to_string()) { return echa("No puedes entrar a este servidor".into()); }
        let guardada = std::fs::read_to_string(self.archivo(&nombre)).unwrap_or_default();
        // el nombre queda ligado a la llave de quien lo usó primero
        if let Some(k) = guardada.lines().find_map(|l| l.strip_prefix("llave=")) { if k.parse() != Ok(llave) { return echa(format!("El nombre {nombre} ya es de otra persona en este servidor")); } }
        if let Some(i) = self.gente.iter().position(|c| c.nombre.to_lowercase() == nombre.to_lowercase()) { if self.gente[i].llave != llave { return echa("Ya hay alguien con ese nombre".into()); } self.gente[i].dice(Dice::Adios { t: "Entraste desde otro lugar".into() }); self.guardar_jugador(i); self.gente.remove(i); }
        if self.gente.len() >= self.a.max && !mio { return echa("El servidor está lleno".into()); }
        let mut ficha: String = guardada.lines().filter(|l| !l.starts_with("llave=")).map(|l| format!("{l}\n")).collect();
        // la partida del dueño manda: pudo seguir jugando solo después de la última vez
        if mio { ficha = std::fs::read_to_string(self.a.dir.join("mundo.txt")).unwrap_or_default(); }
        let f = Ficha::de_texto(&ficha);
        let dim = f.num("dimension", 0u32); let dim = if dim == MINCHE || dim == CESARES { dim } else { 0 };
        let _ = self.sala(dim);
        let admin = mio || self.a.admins.contains(&nombre.to_lowercase());
        let mut c = Cliente { id, nombre: nombre.clone(), llave, tx, flujo: s, dim, p: Vec3::CERO, v: Vec3::CERO, giro: 0.0, inc: 0.0, marcas: 0, mano: 0, salud: 20.0, ubicado: false, ficha: String::new(), pide: VecDeque::new(), admin, clima: Clima::default(), cuenta: 0, golpe: Instant::now(), chat: 0.0, dormido: 0.0, fuera: false, ip };
        c.dice(Dice::Bienvenido { id, semilla: self.semilla, version: self.version, modo: self.a.modo.clave().into(), radio: self.a.radio as u8, nombre: self.a.nombre.clone(), ficha, hora: self.hora, reloj: self.reloj, pvp: self.a.pvp });
        self.gente.push(c);
        self.avisa(format!("{nombre} entró")); self.lista();
    }
    fn oye(&mut self, i: usize, m: Pide) {
        let c = &mut self.gente[i];
        let (id, dim, p) = (c.id, c.dim, c.p);
        let Some(k) = self.salas.iter().position(|s| s.dim == dim) else { return };
        let cerca = |q: Vec3, d: f32| (q - p).largo() < d;
        match m {
            Pide::Hola { .. } => {}
            Pide::Yo { p, v, giro, inc, marcas, mano, salud } => { if p.largo() > 3e7 || p.y.abs() > 2000.0 { return; } (c.p, c.v, c.giro, c.inc, c.marcas, c.mano, c.salud, c.ubicado) = (p, v, giro, inc, marcas, mano, salud, true); }
            Pide::Columnas { v } => { let (x, z) = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32); let l = self.a.radio + 3; let u = c.ubicado; c.pide.extend(v.into_iter().take(200).filter(|q| !u || ((q.0 - x).abs() <= l && (q.1 - z).abs() <= l))); c.pide.truncate(600); }
            Pide::Pon { v } => {
                let s = &mut self.salas[k];
                let (mut bien, mut mal) = (vec![], vec![]);
                for (q, b) in v.into_iter().take(256) { let centro = v3(q[0] as f32 + 0.5, q[1] as f32 + 0.5, q[2] as f32 + 0.5);
                    if muebles::existe(b) && cerca(centro, 14.0) && s.mundo.cargada(q[0], q[2]) && (1..crate::genera::ALTO as i32 - 1).contains(&q[1]) { bien.push((q, b)); } else { mal.push((q, s.mundo.leer(q[0], q[1], q[2]))); } }
                if !mal.is_empty() { c.dice(Dice::Puso { v: mal }); }
                if bien.is_empty() { return; }
                // si otro tocó lo mismo recién, el resultado se le cuenta también a quien lo puso
                let t = self.reloj;
                let choque = bien.iter().any(|(q, _)| s.tocadas.get(q).is_some_and(|o| o.0 != id && t - o.1 < 1.5));
                for (q, _) in &bien { s.tocadas.insert(*q, (id, t)); }
                s.mundo.poner_de_red(&bien);
                let b = Arc::new(Dice::Puso { v: bien }.bytes());
                for o in &mut self.gente { if o.dim == dim && (o.id != id || choque) { o.di(&b); } }
            }
            Pide::Pega { id: ser, dir, dano, empuje } => {
                let f = &mut self.salas[k].fauna;
                let Some(j) = f.seres.iter().position(|s| s.id == ser) else { return };
                let (e, q) = (f.seres[j].e, f.seres[j].p);
                if !cerca(q, if e.jefe() { 16.0 } else { 7.0 }) { return; }
                let r = f.golpear(j, dir, dano.clamp(0.0, 14.0), empuje.clamp(0.0, 2.0));
                self.resultado(i, e, q, r);
            }
            Pide::PegaA { id: a, dir, dano, empuje } => {
                if !self.a.pvp { return; }
                if c.golpe.elapsed().as_millis() < 90 { return; } c.golpe = Instant::now();
                let causa = format!("Te ganó {}", c.nombre);
                let de = p; let _ = dir;
                if let Some(o) = self.gente.iter_mut().find(|o| o.id == a && o.dim == dim && (o.p - p).largo() < 6.5) { o.dice(Dice::Recibe { dano: dano.clamp(0.0, 14.0), de: o.p - (o.p - de) / empuje.clamp(0.5, 2.0), causa, roba: None }); }
            }
            Pide::Trata { id: ser, mano } => {
                let f = &mut self.salas[k].fauna;
                let Some(j) = f.seres.iter().position(|s| s.id == ser && (s.p - p).largo() < 8.0) else { return };
                if let Some((gasta, da, t)) = f.tratar(j, (mano > 0).then_some(mano)) { c.dice(Dice::Trato { gasta, da, t }); }
            }
            Pide::Lanza { p: q, v } => if cerca(q, 6.0) && v.largo() < 40.0 { let f = &mut self.salas[k].fauna; if f.tiros.len() < 200 { f.tiros.push(Tiro { p: q, v, dano: 4.0, clase: 2, vida: 3.0, mio: true, de: id, causa: "Te enredaron las boleadoras" }); } },
            Pide::Roba { id: ser, b, n } => if muebles::existe(b) { if let Some(s) = self.salas[k].fauna.seres.iter_mut().find(|s| s.id == ser && s.e == Especie::Lanza && s.lleva.is_none()) { s.lleva = Some((b, n.clamp(1, MAX))); } },
            Pide::Chat { t } => {
                let t: String = t.chars().filter(|c| !c.is_control()).take(200).collect(); let t = t.trim().to_string();
                if t.is_empty() { return; }
                c.chat += 1.0; if c.chat > 6.0 { return c.dice(Dice::Aviso { t: "Más lento: estás escribiendo mucho".into() }); }
                if let Some(o) = t.strip_prefix('/') {
                    let (admin, nombre) = (c.admin, c.nombre.clone());
                    let r = if o.starts_with("ayuda") || o.starts_with("lista") || admin { self.anota(format!("{nombre}: /{o}")); self.orden(o) } else { "Eso solo lo pueden hacer los administradores".into() };
                    if let Some(c) = self.gente.iter_mut().find(|c| c.id == id) { for l in r.lines() { c.dice(Dice::Chat { t: l.into() }); } }
                } else { let t = format!("<{}> {t}", c.nombre); self.avisa(t); }
            }
            Pide::Ficha { t } => if t.len() < 24 << 10 { c.ficha = t; },
            Pide::Cofre { c: q, t } => {
                if !cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 14.0) { return; }
                let s = &mut self.salas[k];
                let mut v = [None; COFRE]; pilas_de_texto(&t, &mut v);
                if v.iter().all(|p| p.is_none()) { s.mundo.cofres.remove(&q); } else { s.mundo.cofres.insert(q, v); }
                let b = Arc::new(Dice::Cofre { c: q, t: pilas_a_texto(&v) }.bytes());
                for o in &mut self.gente { if o.dim == dim && o.id != id { o.di(&b); } }
            }
            Pide::Viaja { dim } => {
                let dim = if dim == MINCHE || dim == CESARES { dim } else { 0 };
                let version = if dim == 0 { self.version } else { dim };
                c.pide.clear(); c.dim = dim; c.ubicado = false; c.dice(Dice::Entra { dim, version });
                let _ = self.sala(dim);
            }
            Pide::Chao { } => c.fuera = true,
        }
    }
    fn resultado(&mut self, i: usize, e: Especie, q: Vec3, r: Result<Option<Vec<(Bloque, u16)>>, String>) {
        let c = &mut self.gente[i];
        let dim = c.dim;
        match r {
            Err(t) => c.dice(Dice::Aviso { t }),
            Ok(None) => c.dice(Dice::Botin { e: e as u8, p: q, v: vec![], muere: false }),
            Ok(Some(v)) => {
                let nombre = c.nombre.clone();
                c.dice(Dice::Botin { e: e as u8, p: q, v, muere: true });
                let Some(j) = crate::aventura::JEFES.iter().find(|j| j.1 == e) else { return };
                self.jefes |= j.0;
                if let Some(s) = self.salas.iter_mut().find(|s| s.dim == dim) { s.fauna.jefe_vivo = false; s.fauna.tiros.clear(); }
                let b = Arc::new(Dice::Jefe { e: e as u8 }.bytes());
                for o in &mut self.gente { if o.dim == dim { o.di(&b); } }
                self.avisa(format!("{nombre} dio el último golpe a {}", e.nombre()));
            }
        }
    }
    /// Órdenes de los administradores y de la consola. Devuelve lo que se contesta.
    fn orden(&mut self, o: &str) -> String {
        let o = o.trim().trim_start_matches('/');
        let (a, resto) = o.split_once(' ').unwrap_or((o, "")); let resto = resto.trim();
        let busca = |s: &Servidor, n: &str| s.gente.iter().position(|c| c.nombre.to_lowercase() == n.to_lowercase());
        match a {
            "ayuda" => "/lista · /dia · /noche · /decir TEXTO · /echar NOMBRE · /vetar NOMBRE · /perdonar NOMBRE · /admin NOMBRE · /pvp si|no · /guardar".into(),
            "lista" => if self.gente.is_empty() { "No hay nadie conectado".into() } else { format!("Conectados ({}/{}): {}", self.gente.len(), self.a.max, self.gente.iter().map(|c| c.nombre.as_str()).collect::<Vec<_>>().join(", ")) },
            "dia" | "noche" => { self.hora = if a == "dia" { 0.3 } else { 0.85 }; self.a_todos(Dice::Hora { hora: self.hora, reloj: self.reloj }); format!("Ahora es de {a}").replace("de dia", "de día") }
            "decir" => { self.avisa(format!("[Servidor] {resto}")); String::new() }
            "echar" | "vetar" => {
                if a == "vetar" && nombre_valido(resto) { self.vetados.insert(resto.to_lowercase()); let t: String = self.vetados.iter().map(|v| format!("{v}\n")).collect(); let _ = escribir_seguro(&self.a.dir.join("vetados.txt"), t.as_bytes()); }
                match busca(self, resto) { Some(i) => { self.gente[i].dice(Dice::Adios { t: if a == "vetar" { "Te vetaron de este servidor" } else { "Te echaron del servidor" }.into() }); self.gente[i].fuera = true; format!("{} fuera (venía de {})", self.gente[i].nombre, self.gente[i].ip) } None => if a == "vetar" { format!("{resto} ya no podrá entrar") } else { format!("No hay nadie que se llame {resto}") } }
            }
            "perdonar" => { let q = self.vetados.remove(&resto.to_lowercase()); let t: String = self.vetados.iter().map(|v| format!("{v}\n")).collect(); let _ = escribir_seguro(&self.a.dir.join("vetados.txt"), t.as_bytes()); if q { format!("{resto} puede volver a entrar") } else { format!("{resto} no estaba vetado") } }
            "admin" => { if !nombre_valido(resto) { return "Falta el nombre".into(); } self.a.admins.push(resto.to_lowercase()); self.a.admins.sort(); self.a.admins.dedup(); if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } if let Some(i) = busca(self, resto) { self.gente[i].admin = true; self.gente[i].dice(Dice::Aviso { t: "Ahora eres administrador".into() }); } format!("{resto} es administrador") }
            "pvp" => { self.a.pvp = !resto.starts_with('n'); for s in &mut self.salas { s.fauna.pvp = self.a.pvp; } let t = if self.a.pvp { "Los jugadores ya pueden pegarse" } else { "Los jugadores ya no pueden pegarse" }; self.avisa(t); String::new() }
            "guardar" => { self.guardar(); "Mundo guardado".into() }
            _ => "No conozco esa orden. Prueba con /ayuda".into(),
        }
    }
    fn paso(&mut self, dt: f32) {
        self.tic = self.tic.wrapping_add(1);
        if self.gente.is_empty() { return; } // sin gente el tiempo se detiene
        self.reloj += dt; self.hora = (self.hora + dt / crate::partida::DIA).fract();
        for c in &mut self.gente { c.chat = (c.chat - dt).max(0.0); c.dormido = if c.marcas & 4 > 0 { c.dormido + dt } else { 0.0 }; c.cuenta += 1; }
        // si todos los de arriba están acostados, amanece
        let arriba: Vec<&Cliente> = self.gente.iter().filter(|c| c.dim == 0 && c.ubicado).collect();
        if !arriba.is_empty() && !(0.24..0.76).contains(&self.hora) && arriba.iter().all(|c| c.dormido > 1.8) { self.hora = 0.27; let (hora, reloj) = (self.hora, self.reloj); self.a_todos(Dice::Hora { hora, reloj }); self.a_todos(Dice::Amanece { }); for c in &mut self.gente { c.dormido = 0.0; } }
        if self.tic % 40 == 0 { let (hora, reloj) = (self.hora, self.reloj); self.a_todos(Dice::Hora { hora, reloj }); }
        for k in 0..self.salas.len() {
            let dim = self.salas[k].dim;
            let aqui: Vec<(u32, Vec3)> = self.gente.iter().filter(|c| c.dim == dim && c.ubicado).map(|c| (c.id, c.p)).collect();
            let s = &mut self.salas[k];
            if aqui.is_empty() { continue; }
            s.mundo.atender(&aqui.iter().map(|a| a.1).collect::<Vec<_>>(), dt);
            s.mundo.crecer(dt, &mut self.z);
            let truenos = std::mem::take(&mut s.mundo.mechas.estallidos);
            for (p, f) in &truenos { s.fauna.sacudir(&s.mundo, *p, *f, &aqui); }
            let truenos: Vec<Aviso> = truenos.into_iter().map(|(p, fuerza)| Arc::new(Dice::Explota { p, fuerza }.bytes())).collect();
            // a los muertos nadie los persigue
            let vivos: Vec<(u32, Vec3)> = self.gente.iter().filter(|c| c.dim == dim && c.ubicado).map(|c| (c.id, if c.salud > 0.0 { c.p } else { c.p - v3(0.0, 90.0, 0.0) })).collect();
            s.fauna.noche = !(0.24..0.79).contains(&self.hora) && dim == 0; s.fauna.peligro = self.a.modo == Modo::Supervivencia;
            s.fauna.actualizar(&s.mundo, None, &vivos, dt, 18);
            for c in std::mem::take(&mut s.fauna.huevos) { if s.mundo.leer(c[0], c[1], c[2]) == AIRE && muebles::sostiene(s.mundo.leer(c[0], c[1] - 1, c[2])) && !(-3..=3).any(|x| (-3..=3).any(|z| s.mundo.leer(c[0] + x, c[1], c[2] + z) == HUEVO)) { s.mundo.poner(&[(c, HUEVO)]); } }
            s.fauna.nacidos.clear(); s.fauna.humos.clear();
            if dim == 0 && !aqui.is_empty() { let q = aqui[self.tic as usize / 40 % aqui.len()]; if let Some(c) = self.gente.iter_mut().find(|c| c.id == q.0) { c.clima.solo_nieve(&mut s.mundo, q.1, self.reloj, dt * aqui.len() as f32, &mut self.z); } }
            let golpes = std::mem::take(&mut s.fauna.golpes);
            let flechados = std::mem::take(&mut s.fauna.flechados);
            // cambios que hizo el propio mundo: agua, lava, siembra, nieve
            let mut v = std::mem::take(s.mundo.cambios.as_mut().unwrap());
            if self.tic % 200 == 0 { let t = self.reloj; s.tocadas.retain(|_, o| t - o.1 < 3.0); }
            let b = (!v.is_empty()).then(|| { v.truncate(4096); Arc::new(Dice::Puso { v }.bytes()) });
            let otros: Vec<DOtro> = self.gente.iter().filter(|c| c.dim == dim && c.ubicado).map(|c| DOtro { id: c.id, p: c.p, v: c.v, giro: c.giro, inc: c.inc, marcas: c.marcas, mano: c.mano, salud: c.salud }).collect();
            for c in self.gente.iter_mut().filter(|c| c.dim == dim) {
                if let Some(b) = &b { c.di(b); }
                for t in &truenos { c.di(t); }
                for _ in 0..6 { // de a pocas columnas por vuelta, para no tapar lo demás
                    let Some(q) = c.pide.front().copied() else { break };
                    let Some(d) = s.mundo.empacada(q) else { let q = c.pide.pop_front().unwrap(); c.pide.push_back(q); if c.cuenta % 4 != 0 { break; } continue };
                    c.pide.pop_front();
                    c.dice(Dice::Columna { x: q.0, z: q.1, datos: d });
                    for (k, p) in s.mundo.cofres.iter().filter(|(k, _)| (k[0] >> 4, k[2] >> 4) == q) { c.dice(Dice::Cofre { c: *k, t: pilas_a_texto(p) }); }
                }
                if !c.ubicado { continue; }
                if self.tic % 2 == 0 { c.dice(s.fauna.a_red(c.p)); }
                let v = otros.iter().filter(|o| o.id != c.id && (o.p - c.p).largo() < 150.0).cloned().collect(); c.dice(Dice::Otros { v });
            }
            for (id, r) in golpes { if let Some(c) = self.gente.iter_mut().find(|c| c.id == id) { c.dice(Dice::Recibe { dano: r.dano, de: r.de, causa: r.causa.into(), roba: r.roba }); } }
            for (de, ser, dano, dir) in flechados {
                let f = &mut self.salas[k].fauna;
                let Some(j) = f.seres.iter().position(|s| s.id == ser) else { continue };
                let (e, q) = (f.seres[j].e, f.seres[j].p);
                let r = f.golpear(j, dir, dano, 0.6);
                if let Some(i) = self.gente.iter().position(|c| c.id == de) { self.resultado(i, e, q, r); }
            }
        }
    }
}
pub fn cofre_a(c: &[i32; 3], p: &[Pila; COFRE]) -> String { format!("{} {} {}|{}\n", c[0], c[1], c[2], pilas_a_texto(p)) }
pub fn cofre_de(l: &str) -> Option<([i32; 3], [Pila; COFRE])> { let (c, t) = l.split_once('|')?; let v: Vec<i32> = c.split(' ').filter_map(|n| n.parse().ok()).collect(); let mut p = [None; COFRE]; pilas_de_texto(t, &mut p); Some((v.try_into().ok()?, p)) }
/// Para la app: modo de un mundo copiado, y partidas propias que se pueden hostear.
pub fn modo_de(d: &std::path::Path) -> Modo { Modo::de(&Ficha::leer(&d.join("mundo.txt"))) }
pub fn mundos_propios() -> Vec<(PathBuf, String)> { listar().into_iter().map(|(p, f)| { let n = f.texto("nombre").unwrap_or("Mundo").to_string(); (p, n) }).collect() }
/// Direcciones de este equipo en la red de la casa.
pub fn mi_ip() -> Option<Ipv4Addr> { let u = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?; u.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?; match u.local_addr().ok()?.ip() { IpAddr::V4(i) if !i.is_loopback() && !i.is_unspecified() => Some(i), _ => None } }
/// Modo sin pantalla: para un equipo arrendado. Las órdenes se escriben en la consola.
pub fn consola(dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let a = Ajustes::leer(dir.clone());
    if !dir.join("servidor.txt").exists() { let _ = a.guardar(); println!("Se creó {} con los ajustes de fábrica", dir.join("servidor.txt").display()); }
    let mut m = match iniciar(a) { Ok(m) => m, Err(e) => { eprintln!("{e}"); std::process::exit(1); } };
    println!("Escribe «ayuda» para ver las órdenes y «cerrar» para guardar y salir.");
    let (tx, rx) = channel::<String>();
    std::thread::spawn(move || for l in std::io::stdin().lines() { let Ok(l) = l else { break }; if tx.send(l).is_err() { break; } });
    loop {
        let v: Vec<String> = m.estado.lock().unwrap().registro.drain(..).collect();
        for l in v { println!("{l}"); }
        if let Ok(l) = rx.try_recv() { if matches!(l.trim(), "cerrar" | "salir" | "stop") { break; } let _ = m.ordenes.send(l); }
        if !m.andando() { break; }
        std::thread::sleep(Duration::from_millis(100));
    }
    m.parar();
    for l in m.mirar().registro { println!("{l}"); }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    struct J { s: TcpStream, rx: Receiver<Dice>, id: u32, ficha: String }
    impl J {
        fn nuevo(puerto: u16, nombre: &str, llave: u64, clave: &str) -> Result<J, String> {
            let mut s = TcpStream::connect(("127.0.0.1", puerto)).unwrap();
            mandar(&mut s, &Pide::Hola { protocolo: PROTOCOLO, nombre: nombre.into(), llave, clave: clave.into() }.bytes()).unwrap();
            let (id, ficha) = match Dice::leer(&recibir(&mut s, 1 << 20).map_err(|e| e.to_string())?) { Some(Dice::Bienvenido { id, ficha, .. }) => (id, ficha), Some(Dice::Adios { t }) => return Err(t), o => panic!("{o:?}") };
            let (tx, rx) = channel(); let mut r = s.try_clone().unwrap();
            std::thread::spawn(move || while let Ok(b) = recibir(&mut r, 1 << 20) { if tx.send(Dice::leer(&b).expect("mensaje ilegible")).is_err() { break; } });
            Ok(J { s, rx, id, ficha })
        }
        fn di(&mut self, m: Pide) { mandar(&mut self.s, &m.bytes()).unwrap(); }
        fn yo(&mut self, p: Vec3, marcas: u8) { self.di(Pide::Yo { p, v: Vec3::CERO, giro: 0.0, inc: 0.0, marcas, mano: 0, salud: 20.0 }); }
        fn espera<T>(&self, f: impl Fn(&Dice) -> Option<T>) -> Option<T> { let t = Instant::now(); while t.elapsed().as_secs() < 8 { if let Ok(d) = self.rx.recv_timeout(Duration::from_millis(200)) { if let Some(r) = f(&d) { return Some(r); } } } None }
    }
    fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("nalcaria-srv-{n}-{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); d }
    #[test]
    fn dos_jugadores_se_ven_construyen_pelean_y_todo_se_guarda() {
        let d = dir("dos");
        let a = Ajustes { puerto: 0, clave: "pan".into(), semilla: 2026, radio: 4, solo_aqui: true, ..Ajustes::en(d.clone()) };
        let mut m = iniciar(a.clone()).unwrap();
        assert!(J::nuevo(m.puerto, "Ana", 1, "").is_err() && J::nuevo(m.puerto, "../malo", 1, "pan").is_err());
        let (mut x, mut y) = (J::nuevo(m.puerto, "Ana", 1, "pan").unwrap(), J::nuevo(m.puerto, "Beto", 2, "pan").unwrap());
        assert!(J::nuevo(m.puerto, "ana", 99, "pan").is_err(), "nombre ajeno");
        let p = v3(-971.0, 67.0, 590.0);
        x.yo(p, 0); y.yo(p + v3(2.0, 0.0, 0.0), 0);
        let c = ((p.x as i32 - 1) >> 4, p.z as i32 >> 4);
        x.di(Pide::Columnas { v: vec![c, (9999, 9999)] });
        let datos = x.espera(|d| if let Dice::Columna { x, z, datos } = d { ((*x, *z) == c).then(|| datos.clone()) } else { None }).expect("columna");
        let (b, _, _) = desempacar(&datos, 192).unwrap();
        println!("columna de {} bytes por la red", datos.len());
        // la columna es idéntica a la que generaría el mundo local
        let g = crate::genera::Generador::con_version(2026, VERSION).columna(c.0, c.1);
        assert!(b.iter().zip(&g.b).all(|(a, b)| a == b));
        assert_eq!(x.espera(|d| if let Dice::Otros { v } = d { v.first().map(|o| o.id) } else { None }), Some(y.id));
        assert!(x.espera(|d| if let Dice::Seres { v, .. } = d { (!v.is_empty()).then_some(()) } else { None }).is_some());
        // poner y ver
        let q = [-972, 80, 591];
        x.di(Pide::Pon { v: vec![(q, ROCA), ([5000, 70, 5000], ROCA)] });
        assert_eq!(y.espera(|d| if let Dice::Puso { v } = d { v.iter().find(|k| k.0 == q).map(|k| k.1) } else { None }), Some(ROCA));
        x.di(Pide::PegaA { id: y.id, dir: v3(1.0, 0.0, 0.0), dano: 999.0, empuje: 1.0 });
        assert_eq!(y.espera(|d| if let Dice::Recibe { dano, causa, .. } = d { Some((*dano, causa.clone())) } else { None }), Some((14.0, "Te ganó Ana".into())));
        x.di(Pide::Chat { t: "hola ¿qué tal?".into() });
        assert!(y.espera(|d| if let Dice::Chat { t } = d { (t == "<Ana> hola ¿qué tal?").then_some(()) } else { None }).is_some());
        x.di(Pide::Chat { t: "/echar Beto".into() });
        assert!(x.espera(|d| if let Dice::Chat { t } = d { t.contains("administradores").then_some(()) } else { None }).is_some());
        x.di(Pide::Cofre { c: q, t: format!("{PAN}:7") }); x.di(Pide::Ficha { t: "x=1\nbolsa=3:4\n".into() });
        // los dos se acuestan de noche y amanece
        m.ordenes.send("noche".into()).unwrap();
        for _ in 0..30 { x.yo(p, 4); y.yo(p, 4); std::thread::sleep(Duration::from_millis(80)); }
        assert!(y.espera(|d| matches!(d, Dice::Amanece { }).then_some(())).is_some());
        // basura y conexiones a medias no molestan a nadie
        for k in 0..6u8 { let mut s = TcpStream::connect(("127.0.0.1", m.puerto)).unwrap(); let _ = s.write_all(&[k, 0, 0, k, 9, 9, 9, 9, 9, 200, 255]); }
        std::thread::sleep(Duration::from_millis(200));
        assert!(m.andando());
        m.parar();
        assert!(std::fs::read_to_string(d.join("cofres.txt")).unwrap().contains(&format!("{PAN}:7")));
        let mut m = iniciar(a).unwrap();
        let mut x = J::nuevo(m.puerto, "Ana", 1, "pan").unwrap();
        assert!(x.ficha.contains("bolsa=3:4"));
        x.yo(p, 0); x.di(Pide::Columnas { v: vec![(q[0] >> 4, q[2] >> 4)] });
        let b = x.espera(|d| if let Dice::Columna { datos, .. } = d { desempacar(datos, 192) } else { None }).unwrap().0;
        assert_eq!(b[crate::genera::indice((q[0] & 15) as usize, 80, (q[2] & 15) as usize)], ROCA);
        m.parar(); let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn aguanta_ocho_jugadores() {
        let d = dir("ocho");
        let mut m = iniciar(Ajustes { puerto: 0, semilla: 2026, radio: 6, solo_aqui: true, ..Ajustes::en(d.clone()) }).unwrap();
        let mut v: Vec<J> = (0..8).map(|k| J::nuevo(m.puerto, &format!("Jug{k}"), k + 1, "").unwrap()).collect();
        m.ordenes.send("noche".into()).unwrap();
        for t in 0..160 { for (k, j) in v.iter_mut().enumerate() { j.yo(v3(-971.0 + k as f32 * 40.0, 67.0, 590.0 + t as f32 * 0.3), 0); while j.rx.try_recv().is_ok() {} } std::thread::sleep(Duration::from_millis(50)); }
        let e = m.mirar();
        println!("ocho jugadores repartidos: {:.1} ms por vuelta de 50, {} columnas", e.ms, e.columnas);
        assert!(e.gente.len() == 8 && e.ms < 40.0);
        m.parar(); let _ = std::fs::remove_dir_all(&d);
    }
}
