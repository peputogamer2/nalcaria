//! Servidor de multijugador: guarda el mundo, mueve a los seres y le cuenta a cada jugador lo que tiene cerca.
//! Sirve igual dentro del juego (red local), en la app para hostear y en un equipo arrendado sin pantalla.
use crate::{bloques::*, clima::Clima, enemigos::*, fauna::*, genera::VERSION, guardado::*, inventario::*, mundo::{Col, Mundo}, muebles, protocolo::*};
pub use crate::partida::Modo;
pub use puelche::red::juego::mi_ip;
pub use crate::vida::Dificultad;
use puelche::prelude::*;
use std::{collections::{HashMap, HashSet, VecDeque}, net::*, path::PathBuf, sync::{atomic::*, mpsc::*, Arc, Mutex}, time::{Duration, Instant}};

#[derive(Clone, Debug)]
pub struct Ajustes { pub dir: PathBuf, pub nombre: String, pub puerto: u16, pub clave: String, pub max: usize, pub pvp: bool, pub radio: i32, pub modo: Modo, pub dif: Dificultad, pub semilla: u64, pub admins: Vec<String>, /// Llave del dueño cuando se abre desde el juego: manda sin estar en la lista, y sus cosas vuelven a su partida.
    pub anfitrion: Option<u64>, /// Escuchar solo en este equipo.
    pub solo_aqui: bool, /// Si los administradores pueden usar los comandos que cambian el mundo.
    pub comandos: bool, pub fuego: bool, /// Pedirle al router que deje entrar a otras casas, y dirección escrita a mano para compartir.
    pub otras: bool, pub direccion: String }
impl Ajustes {
    pub fn en(dir: PathBuf) -> Ajustes { Ajustes { dir, nombre: "Servidor de Nalcaria".into(), puerto: PUERTO, clave: String::new(), max: 12, pvp: true, radio: 8, modo: Modo::Supervivencia, dif: Dificultad::Normal, semilla: 0, admins: vec![], anfitrion: None, solo_aqui: false, comandos: true, fuego: true, otras: false, direccion: String::new() } }
    /// Lee `servidor.txt`; lo que falte queda de fábrica.
    pub fn leer(dir: PathBuf) -> Ajustes {
        let f = Ficha::leer(&dir.join("servidor.txt"));
        let d = Self::en(dir);
        Ajustes { nombre: f.texto("nombre").filter(|t| !t.is_empty()).unwrap_or(&d.nombre).chars().take(40).collect(), puerto: f.num("puerto", d.puerto), clave: f.texto("clave").unwrap_or("").into(), max: f.num("jugadores", d.max).clamp(1, 60), pvp: f.num("pvp", d.pvp), radio: f.num("radio", d.radio).clamp(4, 14), comandos: f.num("comandos", true), fuego: f.num("fuego", true), otras: f.num("otras_casas", false), direccion: f.texto("direccion").unwrap_or("").into(), modo: f.texto("modo").map_or(d.modo, |_| Modo::de(&f)), dif: Dificultad::de(f.num("dificultad", d.dif as u8)), semilla: f.num("semilla", 0), admins: f.texto("admins").unwrap_or("").split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).collect(), ..d }
    }
    pub fn guardar(&self) -> std::io::Result<()> {
        let mut f = Ficha::default();
        f.poner("nombre", &self.nombre); f.poner("puerto", self.puerto); f.poner("clave", &self.clave); f.poner("jugadores", self.max); f.poner("pvp", self.pvp); f.poner("comandos", self.comandos); f.poner("fuego", self.fuego); f.poner("otras_casas", self.otras); f.poner("direccion", self.direccion.trim()); f.poner("radio", self.radio); f.poner("modo", self.modo.clave()); f.poner("dificultad", self.dif as u8); f.poner("semilla", self.semilla); f.poner("admins", self.admins.join(","));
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

struct Cliente { id: u32, nombre: String, llave: u64, cable: Enchufe, dim: u32, p: Vec3, v: Vec3, giro: f32, inc: f32, marcas: u8, mano: u16, salud: f32, ropa: u16, ubicado: bool, ficha: String, pide: VecDeque<Col>, admin: bool, clima: Clima, cuenta: u32, golpe: Instant, chat: f32, dormido: f32, fuera: bool, sin_objetos: bool, sin_pelotas: bool, tam: f32 }
impl Cliente { fn di(&mut self, b: &Aviso) { if !self.cable.mandar(b) { self.fuera = true; } } fn dice(&mut self, d: Dice) { self.di(&aviso(&d)); } }
struct Sala { dim: u32, mundo: Mundo, fauna: Fauna, objetos: crate::objetos::Objetos, tocadas: HashMap<[i32; 3], (u32, f32)> }

pub struct Servidor { a: Ajustes, semilla: u64, version: u32, hora: f32, reloj: f32, jefes: u8, salas: Vec<Sala>, gente: Vec<Cliente>, estado: Arc<Mutex<Estado>>, z: Azar, vetados: HashSet<String>, ficha0: Ficha, tic: u32, bodega: Arc<Mutex<Vec<String>>>, clima: crate::clima::Pronostico }

/// Echa a andar el servidor en su propio hilo. Si el puerto está ocupado, lo dice aquí mismo.
pub fn iniciar(mut a: Ajustes) -> Result<Mango, String> {
    let ip = if a.solo_aqui { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
    let l = Puerta::abrir(ip, a.puerto, Reglas::default(), |m| matches!(m, Pide::Hola { .. })).map_err(|e| if e.kind() == std::io::ErrorKind::AddrInUse { format!("El puerto {} ya está ocupado: ¿hay otro servidor abierto?", a.puerto) } else { format!("No se pudo abrir el puerto {}: {e}", a.puerto) })?;
    a.puerto = l.puerto;
    let puerto = a.puerto;
    let udp = if a.solo_aqui { None } else { Faro::abrir(puerto, SELLO) };
    let (estado, parar) = (Arc::new(Mutex::new(Estado { andando: true, ..Default::default() })), Arc::new(AtomicBool::new(false)));
    let (tx, rx) = channel();
    let (e, p) = (estado.clone(), parar.clone());
    let hilo = std::thread::Builder::new().name("servidor".into()).spawn(move || Servidor::nuevo(a, e).correr(l, udp, p, rx)).map_err(|e| e.to_string())?;
    Ok(Mango { estado, parar, ordenes: tx, hilo: Some(hilo), puerto })
}
impl Servidor {
    fn nuevo(a: Ajustes, estado: Arc<Mutex<Estado>>) -> Servidor {
        let mut f = Ficha::leer(&a.dir.join("mundo.txt"));
        if f.texto("semilla").is_none() {
            let azar = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
            f.poner("nombre", &a.nombre); f.poner("semilla", if a.semilla == 0 { revolver(azar) % 1_000_000_000 } else { a.semilla }); f.poner("version", VERSION); f.poner("modo", a.modo.clave());
        }
        let vetados = std::fs::read_to_string(a.dir.join("vetados.txt")).unwrap_or_default().lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect();
        let a = Ajustes { modo: if a.anfitrion.is_some() { Modo::de(&f) } else { a.modo }, dif: if a.anfitrion.is_some() { Dificultad::de(f.num("dificultad", 2)) } else { a.dif }, ..a };
        let bodega = std::fs::read_to_string(a.dir.join("bodega.txt")).unwrap_or_default().lines().map(String::from).collect();
        let mut s = Servidor { semilla: f.num("semilla", 1), version: f.num("version", 1), hora: f.num("hora", 0.36f32).rem_euclid(1.0), reloj: f.num("jugado", 0.0f32), jefes: f.num("jefes", 0), a, salas: vec![], gente: vec![], estado, z: Azar::nuevo(5), vetados, ficha0: f, tic: 0, bodega: Arc::new(Mutex::new(bodega)), clima: crate::clima::Pronostico::Auto };
        s.sala(0);
        s
    }
    fn anota(&self, t: impl Into<String>) { let t = t.into(); let mut e = self.estado.lock().unwrap(); e.registro.push_back(t); if e.registro.len() > 400 { e.registro.pop_front(); } }
    fn sala(&mut self, dim: u32) -> usize {
        if let Some(i) = self.salas.iter().position(|s| s.dim == dim) { return i; }
        let d = if dim == 0 { self.a.dir.clone() } else { self.a.dir.join(format!("dim{dim}")) };
        let mut mundo = Mundo::nuevo(self.semilla, if dim == 0 { self.version } else { dim }, Some(d.clone()), self.a.radio + 1);
        mundo.mudo = true; mundo.propaga = self.a.fuego && self.ficha0.num("incendios", true); mundo.cambios = Some(vec![]);
        for l in std::fs::read_to_string(d.join("cofres.txt")).unwrap_or_default().lines() { if let Some((c, p)) = cofre_de(l) { mundo.cofres.insert(c, p); } }
        let mut fauna = Fauna::nueva(self.semilla ^ dim as u64);
        fauna.de_texto(&std::fs::read_to_string(d.join("animales.txt")).unwrap_or_default()); fauna.pelotas.de_texto(&std::fs::read_to_string(d.join("pelotas.txt")).unwrap_or_default());
        fauna.jefe_vivo = self.jefes & crate::aventura::jefe_de(dim) == 0; fauna.pvp = self.a.pvp;
        mundo.saqueados_de(&std::fs::read_to_string(d.join("saqueados.txt")).unwrap_or_default()); mundo.cobre.de_texto(&std::fs::read_to_string(d.join("circuitos.txt")).unwrap_or_default()); mundo.maquetas_de_texto(&std::fs::read_to_string(d.join("maquetas.txt")).unwrap_or_default()); mundo.bodega = self.bodega.clone();
        let mut objetos = crate::objetos::Objetos::default(); objetos.de_texto(&std::fs::read_to_string(d.join("suelto.txt")).unwrap_or_default());
        self.salas.push(Sala { dim, mundo, fauna, objetos, tocadas: HashMap::new() });
        self.salas.len() - 1
    }
    fn archivo(&self, nombre: &str) -> PathBuf { self.a.dir.join("jugadores").join(format!("j_{}.txt", nombre.to_lowercase())) }
    fn a_todos(&mut self, d: Dice) { let b = aviso(&d); for c in &mut self.gente { c.di(&b); } }
    fn avisa(&mut self, t: impl Into<String>) { let t = t.into(); self.anota(t.clone()); self.a_todos(Dice::Chat { t }); }
    fn lista(&mut self) { let v = self.gente.iter().map(|c| (c.id, c.nombre.clone())).collect(); self.a_todos(Dice::Gente { v }); self.estado.lock().unwrap().gente = self.gente.iter().map(|c| c.nombre.clone()).collect(); }
    fn guardar(&mut self) {
        for s in &mut self.salas {
            s.mundo.guardar(); let _ = escribir_seguro(&self.a.dir.join("bodega.txt"), s.mundo.bodega_a_texto().as_bytes());
            let d = s.mundo.dir.clone().unwrap();
            let cofres: String = s.mundo.cofres.iter().map(|(c, p)| cofre_a(c, p)).collect();
            for (a, t) in [("cofres.txt", cofres), ("animales.txt", s.fauna.a_texto()), ("pelotas.txt", s.fauna.pelotas.a_texto()), ("suelto.txt", s.objetos.a_texto()), ("saqueados.txt", s.mundo.saqueados_a()), ("circuitos.txt", s.mundo.cobre.a_texto()), ("maquetas.txt", s.mundo.maquetas_a_texto())] { if let Err(e) = escribir_seguro(&d.join(a), t.as_bytes()) { eprintln!("No se pudo guardar {a}: {e}"); } }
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
    fn correr(mut self, mut l: Puerta<Pide>, faro: Option<Faro>, parar: Arc<AtomicBool>, ordenes: Receiver<String>) {
        self.anota(format!("«{}» escuchando en el puerto {}", self.a.nombre, self.a.puerto));
        let (mut antes, mut guardado) = (Instant::now(), Instant::now());
        while !parar.load(Ordering::Relaxed) {
            let t0 = Instant::now();
            l.aceptar(self.gente.len() <= self.a.max + 8);
            if let Some(f) = &faro { f.contestar(|| { let nombre: String = self.a.nombre.chars().take(24).collect(); format!("{PROTOCOLO}|{}|{}|{}|{}|{}", self.gente.len(), self.a.max, !self.a.clave.is_empty() as u8, self.a.modo.clave(), nombre) }); }
            while let Some(e) = l.suceso() { match e {
                Suceso::Entra(c, Pide::Hola { protocolo, nombre, llave, clave }) => self.entra(c, nombre, llave, clave, protocolo),
                Suceso::Entra(..) => {}
                Suceso::Dice(id, m) => if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.oye(i, m); },
                Suceso::Sale(id) => if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.gente[i].fuera = true; },
            } }
            while let Ok(o) = ordenes.try_recv() { let r = self.orden(&o, None); for l in r.lines() { self.anota(l); } }
            let dt = antes.elapsed().as_secs_f32().min(0.2); antes = Instant::now();
            self.paso(dt);
            while let Some(i) = self.gente.iter().position(|c| c.fuera) { self.guardar_jugador(i); let c = self.gente.remove(i); c.cable.cerrar(); self.avisa(format!("{} se fue", c.nombre)); self.lista(); }
            if guardado.elapsed().as_secs() > 60 { guardado = Instant::now(); self.guardar(); }
            let ms = t0.elapsed().as_secs_f32() * 1000.0;
            { let mut e = self.estado.lock().unwrap(); e.ms += (ms - e.ms) * 0.1; e.columnas = self.salas.iter().map(|s| s.mundo.estado().0).sum(); }
            if let Some(d) = Duration::from_millis(50).checked_sub(t0.elapsed()) { std::thread::sleep(d); }
        }
        // dar un momento para que lleguen las últimas fichas
        self.a_todos(Dice::Adios { t: "El servidor se cerró".into() });
        let t = Instant::now();
        while t.elapsed().as_millis() < 300 && !self.gente.is_empty() { while let Some(e) = l.suceso() { if let Suceso::Dice(id, m @ Pide::Ficha { .. }) = e { if let Some(i) = self.gente.iter().position(|c| c.id == id) { self.oye(i, m); } } } std::thread::sleep(Duration::from_millis(20)); }
        self.guardar();
        self.anota("Servidor cerrado y mundo guardado");
        let mut e = self.estado.lock().unwrap(); e.andando = false; e.gente.clear();
    }
    fn entra(&mut self, cable: Enchufe, nombre: String, llave: u64, clave: String, protocolo: u32) {
        let echa = |t: String| { cable.mandar(&aviso(&Dice::Adios { t })); };
        let (id, ip) = (cable.id, cable.ip);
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
        let dim = f.num("dimension", 0u32); let dim = if (MINCHE..=CONFIN).contains(&dim) { dim } else { 0 };
        let _ = self.sala(dim);
        let admin = mio || self.a.admins.contains(&nombre.to_lowercase());
        let mut c = Cliente { id, nombre: nombre.clone(), llave, cable, dim, p: Vec3::CERO, v: Vec3::CERO, giro: 0.0, inc: 0.0, marcas: 0, mano: 0, salud: 20.0, ropa: 0, ubicado: false, ficha: String::new(), pide: VecDeque::new(), admin, clima: Clima::default(), cuenta: 0, golpe: Instant::now(), chat: 0.0, dormido: 0.0, fuera: false, sin_objetos: false, sin_pelotas: false, tam: 1.0 };
        c.dice(Dice::Bienvenido { id, semilla: self.semilla, version: self.version, modo: self.a.modo.clave().into(), radio: self.a.radio as u8, nombre: self.a.nombre.clone(), ficha, hora: self.hora, reloj: self.reloj, pvp: self.a.pvp, dif: self.a.dif as u8 });
        c.clima.fijo = self.clima; if self.clima != crate::clima::Pronostico::Auto { c.dice(Dice::Orden { t: format!("clima {}", match self.clima { crate::clima::Pronostico::Lluvia => "lluvia", crate::clima::Pronostico::Tormenta => "tormenta", _ => "despejado" }) }); }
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
            Pide::Yo { p, v, giro, inc, marcas, mano, salud, ropa, tam } => { if p.largo() > 3e7 || p.y.abs() > 2000.0 { return; } (c.p, c.v, c.giro, c.inc, c.marcas, c.mano, c.salud, c.ropa, c.ubicado) = (p, v, giro, inc, marcas, mano, salud, ropa, true); c.tam = tam.clamp(0.25, 4.0); }
            Pide::Columnas { v } => { let (x, z) = ((p.x / 16.0).floor() as i32, (p.z / 16.0).floor() as i32); let l = self.a.radio + 3; let u = c.ubicado; c.pide.extend(v.into_iter().take(200).filter(|q| !u || ((q.0 - x).abs() <= l && (q.1 - z).abs() <= l))); c.pide.truncate(600); }
            Pide::Pon { v } => {
                let s = &mut self.salas[k];
                let lejos = c.mano == PLANO; let (mut bien, mut mal) = (vec![], vec![]);
                for (q, b) in v.into_iter().take(256) { let centro = v3(q[0] as f32 + 0.5, q[1] as f32 + 0.5, q[2] as f32 + 0.5);
                    if muebles::existe(b) && cerca(centro, if lejos { 52.0 } else { 14.0 }) && s.mundo.cargada(q[0], q[2]) && (1..crate::genera::ALTO as i32 - 1).contains(&q[1]) { bien.push((q, b)); } else { mal.push((q, s.mundo.leer(q[0], q[1], q[2]))); } }
                if !mal.is_empty() { c.dice(Dice::Puso { v: mal }); }
                if bien.is_empty() { return; }
                // si otro tocó lo mismo recién, el resultado se le cuenta también a quien lo puso
                let t = self.reloj;
                let choque = bien.iter().any(|(q, _)| s.tocadas.get(q).is_some_and(|o| o.0 != id && t - o.1 < 1.5));
                // un baúl que nadie había abierto bota lo que traía
                for (q, b) in &bien { if *b == AIRE && s.mundo.surtir(*q) { if let Some(p) = s.mundo.cofres.remove(q) { for (b, n) in p.into_iter().flatten() { s.objetos.esparcir(b, n, v3(q[0] as f32 + 0.5, q[1] as f32 + 0.5, q[2] as f32 + 0.5), &mut self.z); } } } }
                for (q, _) in &bien { s.tocadas.insert(*q, (id, t)); }
                s.mundo.poner_de_red(&bien);
                let b = aviso(&Dice::Puso { v: bien });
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
            Pide::Cria { e, p: q } => if self.a.modo == Modo::Libre { if let (Some(e), true) = (TODAS.get(e as usize), cerca(q, 9.0)) { let s = &mut self.salas[k]; if s.fauna.seres.len() < 400 { let a = s.mundo.gen.aldea_cercana(q.x as i32, q.z as i32, 1); s.fauna.criar(*e, q, a.as_ref().map_or(crate::aldeas::Zona::Centro, |a| a.zona), a.is_some_and(|a| a.altiplano)); } } },
            Pide::Junta { id: ser } => { let f = &mut self.salas[k].fauna.pelotas; if let Some(j) = f.v.iter().position(|q| q.id == ser && (q.b.centro - p).largo() < 7.0) { f.quitar(j); c.dice(Dice::Trato { gasta: false, da: Some((PELOTA, 1)), t: "Recogiste la pelota".into() }); } }
            Pide::Tamano { id: ser, crece } => { let f = &mut self.salas[k].fauna; if let Some(s) = f.seres.iter_mut().find(|s| s.id == ser && (s.p - p).largo() < 10.0) { let t = crate::escala::otro_tamano(s.tam, crece); if t != s.tam { s.crecer(t); } } }
            Pide::Dato { p: q, n, m, t } => { let d = crate::cobre::Dato { n, m, t, e: String::new() }; if cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 52.0) && crate::ingenio::dato_vale(&d) { self.salas[k].mundo.cobre.ajustar(q, d); } }
            Pide::Maqueta { p: q, t } => if cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 52.0) && t.len() < 60_000 { let m = &mut self.salas[k].mundo; match crate::escala::Maqueta::leer(&t) { Some(x) => { m.cobre.maquetas.insert(q, x); let b = m.leer(q[0], q[1], q[2]); m.cablear(q, b, false); } None => { m.cobre.maquetas.remove(&q); } } m.cobre.maquetas_nuevas.insert(q); },
            Pide::Levanta { p: q } => if cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 14.0) { let s = &mut self.salas[k]; if s.mundo.bodega_llena() { return c.dice(Dice::Aviso { t: "Este mundo ya no puede guardar más maquetas distintas".into() }); } if let Some(m) = s.mundo.cobre.maquetas.remove(&q) { let (b, n) = s.mundo.a_objeto(&m); s.mundo.cobre.maquetas_nuevas.insert(q); s.mundo.poner(&[(q, AIRE)]); s.objetos.esparcir(b, n, v3(q[0] as f32 + 0.5, q[1] as f32 + 0.3, q[2] as f32 + 0.5), &mut self.z); } },
            Pide::Baja { p: q, b, n, g } => if cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 14.0) { let s = &mut self.salas[k]; if reemplazable(s.mundo.leer(q[0], q[1], q[2])) { if let Some(m) = s.mundo.de_objeto(b, n) { s.mundo.poner_maqueta(q, m.girada(g)); } } },
            Pide::Patea { id: ser, dir, fuerza } => { let f = &mut self.salas[k].fauna.pelotas; if let Some(j) = f.v.iter().position(|q| q.id == ser && (q.b.centro - p).largo() < 7.0) { f.patear(j, dir, fuerza); } }
            Pide::Pelota { p: q } => if cerca(q, 9.0) { self.salas[k].fauna.pelotas.poner(q, None); },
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
                    let r = if o.starts_with("ayuda") || o.starts_with("lista") || o.trim() == "donde" || admin { self.anota(format!("{nombre}: /{o}")); self.orden(o, Some(id)) } else { "Eso solo lo pueden hacer los administradores".into() };
                    if let Some(c) = self.gente.iter_mut().find(|c| c.id == id) { for l in r.lines() { c.dice(Dice::Chat { t: l.into() }); } }
                } else { let t = format!("<{}> {t}", c.nombre); self.avisa(t); }
            }
            Pide::Ficha { t } => if t.len() < 24 << 10 { c.ficha = t; },
            Pide::Cofre { c: q, t } => {
                if !cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 14.0) { return; }
                let s = &mut self.salas[k];
                let mut v = [None; COFRE]; pilas_de_texto(&t, &mut v);
                if v.iter().all(|p| p.is_none()) { s.mundo.cofres.remove(&q); } else { s.mundo.cofres.insert(q, v); }
                let b = aviso(&Dice::Cofre { c: q, t: pilas_a_texto(&v) });
                for o in &mut self.gente { if o.dim == dim && o.id != id { o.di(&b); } }
            }
            Pide::Viaja { dim } => {
                let dim = if (MINCHE..=CONFIN).contains(&dim) { dim } else { 0 };
                let version = if dim == 0 { self.version } else { dim };
                c.pide.clear(); c.dim = dim; c.ubicado = false; c.dice(Dice::Entra { dim, version });
                let _ = self.sala(dim);
            }
            // el servidor es dueño de lo que hay en el suelo: así nadie lo recoge dos veces
            Pide::Suelta { b, n, p: q, v } => if cerca(q, 14.0) && v.largo() < 30.0 && (1..=MAX).contains(&n) { self.salas[k].objetos.soltar(b, n, q, v, if v.largo() > 5.2 { 2.0 } else { 0.5 }); },
            Pide::Abre { c: q } => if cerca(v3(q[0] as f32, q[1] as f32, q[2] as f32), 10.0) && self.salas[k].mundo.surtir(q) { let t = pilas_a_texto(&self.salas[k].mundo.cofres[&q]); self.a_todos(Dice::Cofre { c: q, t }); },
            Pide::Recoge { id: o } => { let v = &mut self.salas[k].objetos.v; if let Some(j) = v.iter().position(|q| q.id == o && q.espera <= 0.0 && (q.s.caja.pies - p).largo() < 5.0) { let q = v.remove(j); c.dice(Dice::Toma { id: q.id, b: q.b, n: q.n }); } }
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
                c.dice(Dice::Botin { e: e as u8, p: q, v: vec![], muere: true });
                if let Some(s) = self.salas.iter_mut().find(|s| s.dim == dim) { for (b, n) in v { s.objetos.esparcir(b, n, q + v3(0.0, 0.5, 0.0), &mut self.z); } }
                let Some(j) = crate::aventura::JEFES.iter().find(|j| j.1 == e) else { return };
                self.jefes |= j.0;
                if let Some(s) = self.salas.iter_mut().find(|s| s.dim == dim) { s.fauna.jefe_vivo = false; s.fauna.tiros.clear(); }
                let b = aviso(&Dice::Jefe { e: e as u8 });
                for o in &mut self.gente { if o.dim == dim { o.di(&b); } }
                self.avisa(format!("{nombre} dio el último golpe a {}", e.nombre()));
            }
        }
    }
    /// Órdenes de los administradores y de la consola. Devuelve lo que se contesta.
    /// `quien` es el jugador que lo escribió; sin él, viene de la consola.
    fn orden(&mut self, o: &str, quien: Option<u32>) -> String {
        let o = o.trim().trim_start_matches('/');
        let (a, resto) = o.split_once(' ').unwrap_or((o, "")); let resto = resto.trim();
        let busca = |s: &Servidor, n: &str| s.gente.iter().position(|c| c.nombre.to_lowercase() == n.to_lowercase());
        match a {
            "ayuda" => crate::comandos::ayuda(resto),
            "lista" => if self.gente.is_empty() { "No hay nadie conectado".into() } else { format!("Conectados ({}/{}): {}", self.gente.len(), self.a.max, self.gente.iter().map(|c| c.nombre.as_str()).collect::<Vec<_>>().join(", ")) },
            "dia" | "noche" => { self.hora = if a == "dia" { 0.3 } else { 0.85 }; self.a_todos(Dice::Hora { hora: self.hora, reloj: self.reloj }); format!("Ahora es de {a}").replace("de dia", "de día") }
            "decir" => { self.avisa(format!("[Servidor] {resto}")); String::new() }
            "echar" | "vetar" => {
                if a == "vetar" && nombre_valido(resto) { self.vetados.insert(resto.to_lowercase()); let t: String = self.vetados.iter().map(|v| format!("{v}\n")).collect(); let _ = escribir_seguro(&self.a.dir.join("vetados.txt"), t.as_bytes()); }
                match busca(self, resto) { Some(i) => { self.gente[i].dice(Dice::Adios { t: if a == "vetar" { "Te vetaron de este servidor" } else { "Te echaron del servidor" }.into() }); self.gente[i].fuera = true; format!("{} fuera (venía de {})", self.gente[i].nombre, self.gente[i].cable.ip) } None => if a == "vetar" { format!("{resto} ya no podrá entrar") } else { format!("No hay nadie que se llame {resto}") } }
            }
            "perdonar" => { let q = self.vetados.remove(&resto.to_lowercase()); let t: String = self.vetados.iter().map(|v| format!("{v}\n")).collect(); let _ = escribir_seguro(&self.a.dir.join("vetados.txt"), t.as_bytes()); if q { format!("{resto} puede volver a entrar") } else { format!("{resto} no estaba vetado") } }
            "admin" => { if !nombre_valido(resto) { return "Falta el nombre".into(); } self.a.admins.push(resto.to_lowercase()); self.a.admins.sort(); self.a.admins.dedup(); if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } if let Some(i) = busca(self, resto) { self.gente[i].admin = true; self.gente[i].dice(Dice::Aviso { t: "Ahora eres administrador".into() }); } format!("{resto} es administrador") }
            "pvp" => { self.a.pvp = !resto.starts_with('n'); for s in &mut self.salas { s.fauna.pvp = self.a.pvp; } let t = if self.a.pvp { "Los jugadores ya pueden pegarse" } else { "Los jugadores ya no pueden pegarse" }; self.avisa(t); String::new() }
            "dificultad" => { let r = resto.to_lowercase().replace('á', "a").replace('í', "i"); let Some(d) = Dificultad::TODAS.iter().find(|d| r.len() > 2 && d.nombre().to_lowercase().replace('á', "a").replace('í', "i") == r) else { return format!("Ahora: {}. Usa /dificultad pacifico, facil, normal, dificil o hardcore", self.a.dif.nombre()) }; self.a.dif = *d; if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } else { self.ficha0.poner("dificultad", *d as u8); } self.a_todos(Dice::Dificultad { n: *d as u8 }); self.avisa(format!("Dificultad: {}", d.nombre())); String::new() }
            "guardar" => { self.guardar(); "Mundo guardado".into() }
            "quitaradmin" => { let q = resto.to_lowercase(); self.a.admins.retain(|a| *a != q); if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } if let Some(i) = busca(self, resto) { if self.a.anfitrion == Some(self.gente[i].llave) { return "Al dueño del mundo no se le puede quitar".into(); } self.gente[i].admin = false; self.gente[i].dice(Dice::Aviso { t: "Ya no eres administrador".into() }); } format!("{resto} ya no es administrador") }
            "comandos" => { if let Some(si) = match resto { "si" | "sí" => Some(true), "no" => Some(false), _ => None } { self.a.comandos = si; if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } } format!("Los comandos están {}", if self.a.comandos { "activados" } else { "desactivados" }) }
            _ => self.orden_mundo(a, resto, quien),
        }
    }
    /// Los comandos que cambian el mundo o a los jugadores.
    fn orden_mundo(&mut self, a: &str, resto: &str, quien: Option<u32>) -> String {
        use crate::comandos::{self, llano}; let a = llano(a); let Some(c) = comandos::LISTA.iter().find(|c| c.0 == a) else { return format!("No conozco /{a}. Prueba con /ayuda") };
        if c.3 && !self.a.comandos { return "Los comandos están desactivados en este mundo. Un administrador puede activarlos con /comandos si".into(); }
        let mut v: Vec<&str> = resto.split_whitespace().collect(); let quien = quien.and_then(|q| self.gente.iter().position(|c| c.id == q)); let halla = |s: &Self, n: &str| s.gente.iter().position(|c| c.nombre.eq_ignore_ascii_case(n));
        let manda = |s: &mut Self, i: usize, t: String| s.gente[i].dice(Dice::Orden { t });
        match a.as_str() {
            "hora" => return match comandos::hora(resto) { Some(h) => { self.hora = h; let (hora, reloj) = (h, self.reloj); self.a_todos(Dice::Hora { hora, reloj }); format!("Son las {:02}:{:02}", (h * 24.0) as i32, (h * 1440.0) as i32 % 60) } None => comandos::ayuda("hora") },
            "clima" => { use crate::clima::Pronostico as P; self.clima = match resto { "despejado" => P::Despejado, "lluvia" => P::Lluvia, "tormenta" => P::Tormenta, "normal" => P::Auto, _ => return comandos::ayuda("clima") }; let f = self.clima; for c in &mut self.gente { c.clima.fijo = f; } self.a_todos(Dice::Orden { t: format!("clima {resto}") }); return String::new(); }
            "regla" => return match (v.first(), v.get(1)) { (Some(&"fuego"), Some(s)) => { self.a.fuego = !s.starts_with('n'); let f = self.a.fuego; for s in &mut self.salas { s.mundo.propaga = f; } if self.a.anfitrion.is_none() { let _ = self.a.guardar(); } format!("El fuego {} esparce", if f { "se" } else { "no se" }) } (Some(&"pvp"), Some(s)) => { let t = format!("pvp {s}"); self.orden(&t, None) } (Some(&"bolsa"), Some(s)) => { self.a_todos(Dice::Orden { t: format!("bolsa {}", if s.starts_with('n') { "no" } else { "si" }) }); String::new() } _ => comandos::ayuda("regla") },
            _ => {}
        }
        if a == "matar" && v.first().is_some_and(|n| halla(self, n).is_some()) { let i = halla(self, v[0]).unwrap(); manda(self, i, "morir".into()); return format!("{} eliminado", self.gente[i].nombre); }
        if matches!(a.as_str(), "dar" | "quitar" | "tp" | "modo" | "curar" | "tamano" | "volar" | "inicio") {
            // el jugador puede ir primero o al final; sin nombre es quien lo escribe
            let mut a_quien = quien; if a != "tp" || v.len() != 1 { if let Some(i) = v.first().and_then(|n| halla(self, n)).filter(|_| v.len() > 1 || !matches!(a.as_str(), "dar" | "modo" | "tamano")) { a_quien = Some(i); v.remove(0); } else if let Some(i) = v.last().and_then(|n| halla(self, n)).filter(|_| matches!(a.as_str(), "modo" | "tamano" | "curar" | "volar")) { a_quien = Some(i); v.pop(); } }
            let Some(i) = a_quien else { return format!("Falta el jugador. {}", comandos::ayuda(&a)) };
            let t = match a.as_str() {
                "dar" => { let (q, n) = match v.last().and_then(|n| n.parse::<u16>().ok()) { Some(n) if v.len() > 1 => (v[..v.len() - 1].join(" "), n), _ => (v.join(" "), 1) }; if q.is_empty() { return comandos::ayuda("dar"); } match comandos::bloque(&q) { Some(b) if b != AIRE => format!("dar {b} {n}"), _ => return format!("No conozco «{q}»") } }
                "tp" => { let (p, dim) = if v.len() == 1 { match halla(self, v[0]) { Some(k) => (self.gente[k].p, self.gente[k].dim), None => return format!("No hay nadie que se llame {}", v[0]) } } else { match comandos::lugar(&v, self.gente[i].p) { Some(p) => (p, self.gente[i].dim), None => return comandos::ayuda("tp") } }; if dim != self.gente[i].dim { return "Está en otra dimensión: primero hay que cruzar su umbral".into(); } format!("tp {} {} {}", p.x, p.y, p.z) }
                "modo" => { if v.first().and_then(|k| Modo::de_clave(k)).is_none() { return comandos::ayuda("modo"); } format!("modo {}", v[0]) } "tamano" => { if v.first().and_then(|k| k.parse::<f32>().ok()).is_none() { return comandos::ayuda("tamano"); } format!("tamano {}", v[0]) }
                q => q.into() };
            manda(self, i, t); return if quien == Some(i) { String::new() } else { format!("Listo: /{a} para {}", self.gente[i].nombre) };
        }
        let (k, p) = quien.map_or((0, self.inicio_sala()), |i| (self.salas.iter().position(|s| s.dim == self.gente[i].dim).unwrap_or(0), self.gente[i].p)); let s = &mut self.salas[k];
        comandos::mundial(&a, &v, &mut s.mundo, &mut s.fauna, p).unwrap_or_else(|| comandos::ayuda(&a))
    }
    fn inicio_sala(&self) -> Vec3 { self.salas[0].mundo.gen.inicio() }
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
            s.objetos.actualizar(&s.mundo, dt, true);
            let truenos = std::mem::take(&mut s.mundo.mechas.estallidos);
            for (p, f) in &truenos { s.fauna.sacudir(&s.mundo, *p, *f, &aqui); }
            let truenos: Vec<Aviso> = truenos.into_iter().map(|(p, fuerza)| aviso(&Dice::Explota { p, fuerza })).collect();
            // a los muertos nadie los persigue
            let vivos: Vec<(u32, Vec3)> = self.gente.iter().filter(|c| c.dim == dim && c.ubicado).map(|c| (c.id, if c.salud > 0.0 { c.p } else { c.p - v3(0.0, 90.0, 0.0) })).collect();
            s.fauna.noche = !(0.24..0.79).contains(&self.hora) && dim == 0; s.fauna.peligro = self.a.modo == Modo::Supervivencia && self.a.dif != Dificultad::Pacifico; s.fauna.cuantos = self.a.dif.enemigos();
            s.fauna.trigo = self.gente.iter().filter(|c| c.dim == dim && c.mano == TRIGO).map(|c| c.p).collect();
            s.fauna.actualizar(&s.mundo, None, &vivos, dt, 18);
            for (p, m) in std::mem::take(&mut s.fauna.pelotas.goles) { for c in self.gente.iter_mut().filter(|c| c.dim == dim && (c.p - p).largo() < 34.0) { c.dice(Dice::Aviso { t: format!("¡GOOOOL!  {} – {}", m[0], m[1]) }); } }
            for c in std::mem::take(&mut s.fauna.huevos) { s.objetos.esparcir(HUEVO, 1, v3(c[0] as f32 + 0.5, c[1] as f32 + 0.2, c[2] as f32 + 0.5), &mut self.z); }
            for (_, p, v) in std::mem::take(&mut s.fauna.quemados) { for (b, n) in v { s.objetos.esparcir(b, n, p + v3(0.0, 0.5, 0.0), &mut self.z); } }
            { let e = &mut s.mundo.cobre.ent; e.hora = self.hora; e.gente = self.gente.iter().filter(|c| c.dim == dim && c.ubicado && c.salud > 0.0).map(|c| (c.p, true)).chain(s.fauna.seres.iter().filter(|x| !x.dentro).map(|x| (x.p, false))).collect(); for c in self.gente.iter().filter(|c| c.dim == dim && c.marcas & 0b101000 > 0) { e.ruidos.push((c.p, 0.3)); } e.lluvia = s.mundo.lluvia; }
            let sucesos: Vec<Aviso> = crate::ingenio::atender(&mut s.mundo, &mut s.objetos, &mut s.fauna, dt).iter().filter_map(crate::ingenio::empacar).take(120).map(|(k, p, a, b, t)| aviso(&Dice::Suceso { k, p, a, b, t })).collect();
            let mut nuevas: Vec<Aviso> = sucesos;
            for p in std::mem::take(&mut s.mundo.cofres_nuevos) { nuevas.push(aviso(&Dice::Cofre { c: p, t: pilas_a_texto(s.mundo.cofres.get(&p).unwrap_or(&[None; COFRE])) })); }
            if self.tic % 2 == 0 { for p in std::mem::take(&mut s.mundo.cobre.datos_nuevos) { nuevas.push(dato_de_red(&s.mundo, p)); } for p in std::mem::take(&mut s.mundo.cobre.maquetas_nuevas) { nuevas.push(aviso(&Dice::Maqueta { p, t: s.mundo.cobre.maquetas.get(&p).map_or(String::new(), |q| q.texto()) })); }
                let v: Vec<([i32; 3], Vec<i32>)> = std::mem::take(&mut s.mundo.cobre.salidas_nuevas).into_iter().filter_map(|p| s.mundo.cobre.c.salidas(p).map(|q| (p, q.to_vec()))).collect(); for v in v.chunks(400) { nuevas.push(aviso(&Dice::Corriente { v: v.to_vec() })); } }
            s.fauna.nacidos.clear(); s.fauna.humos.clear();
            if dim == 0 && !aqui.is_empty() { let q = aqui[self.tic as usize / 40 % aqui.len()]; if let Some(c) = self.gente.iter_mut().find(|c| c.id == q.0) { c.clima.solo_nieve(&mut s.mundo, q.1, self.reloj, dt * aqui.len() as f32, &mut self.z); s.mundo.lluvia = c.clima.fuerza > 0.25; } }
            let golpes = std::mem::take(&mut s.fauna.golpes);
            let flechados = std::mem::take(&mut s.fauna.flechados);
            // cambios que hizo el propio mundo: agua, lava, siembra, nieve
            let mut v = std::mem::take(s.mundo.cambios.as_mut().unwrap());
            if self.tic % 200 == 0 { let t = self.reloj; s.tocadas.retain(|_, o| t - o.1 < 3.0); }
            let b = (!v.is_empty()).then(|| { v.truncate(4096); aviso(&Dice::Puso { v }) });
            let otros: Vec<DOtro> = self.gente.iter().filter(|c| c.dim == dim && c.ubicado).map(|c| DOtro { id: c.id, p: c.p, v: c.v, giro: c.giro, inc: c.inc, marcas: c.marcas, mano: c.mano, salud: c.salud, ropa: c.ropa, tam: c.tam }).collect();
            for c in self.gente.iter_mut().filter(|c| c.dim == dim) {
                if let Some(b) = &b { c.di(b); }
                for t in &truenos { c.di(t); }
                for t in &nuevas { c.di(t); }
                for _ in 0..6 { // de a pocas columnas por vuelta, para no tapar lo demás
                    let Some(q) = c.pide.front().copied() else { break };
                    let Some(d) = s.mundo.empacada(q) else { let q = c.pide.pop_front().unwrap(); c.pide.push_back(q); if c.cuenta % 4 != 0 { break; } continue };
                    c.pide.pop_front();
                    c.dice(Dice::Columna { x: q.0, z: q.1, datos: d });
                    let esta = |p: &[i32; 3]| (p[0] >> 4, p[2] >> 4) == q;
                    for p in s.mundo.cobre.datos.keys().copied().filter(|p| esta(p)).collect::<Vec<_>>() { c.di(&dato_de_red(&s.mundo, p)); }
                    for (p, m) in s.mundo.cobre.maquetas.iter().filter(|m| esta(m.0)) { c.dice(Dice::Maqueta { p: *p, t: m.texto() }); }
                    let v: Vec<([i32; 3], Vec<i32>)> = s.mundo.cobre.c.posiciones().filter(|p| esta(p)).filter_map(|p| s.mundo.cobre.c.salidas(p).filter(|q| q.iter().any(|v| *v != 0)).map(|q| (p, q.to_vec()))).collect(); if !v.is_empty() { c.dice(Dice::Corriente { v }); }
                    for (k, p) in s.mundo.cofres.iter().filter(|(k, _)| (k[0] >> 4, k[2] >> 4) == q) { c.dice(Dice::Cofre { c: *k, t: pilas_a_texto(p) }); }
                }
                if !c.ubicado { continue; }
                if self.tic % 2 == 0 { c.dice(s.fauna.a_red(c.p)); let v = s.fauna.pelotas.a_red(c.p); if !(v.is_empty() && c.sin_pelotas) { c.sin_pelotas = v.is_empty(); c.dice(Dice::Pelotas { v }); } }
                if self.tic % 3 == 0 && !(s.objetos.v.is_empty() && c.sin_objetos) { let v: Vec<_> = s.objetos.v.iter().filter(|o| (o.s.caja.pies - c.p).largo() < 48.0).take(400).map(|o| DObjeto { id: o.id, b: o.b, n: o.n, p: o.s.caja.pies, v: o.s.v }).collect(); c.sin_objetos = v.is_empty(); c.dice(Dice::Objetos { v }); }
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
fn dato_de_red(m: &Mundo, p: [i32; 3]) -> Aviso { let d = m.cobre.datos.get(&p); aviso(&Dice::Dato { p, n: d.map_or(i32::MIN, |d| d.n), m: d.map_or(0, |d| d.m), t: d.map_or(String::new(), |d| d.t.clone()), e: d.map_or(String::new(), |d| d.e.clone()) }) }
pub fn cofre_a(c: &[i32; 3], p: &[Pila; COFRE]) -> String { format!("{} {} {}|{}\n", c[0], c[1], c[2], pilas_a_texto(p)) }
pub fn cofre_de(l: &str) -> Option<([i32; 3], [Pila; COFRE])> { let (c, t) = l.split_once('|')?; let v: Vec<i32> = c.split(' ').filter_map(|n| n.parse().ok()).collect(); let mut p = [None; COFRE]; pilas_de_texto(t, &mut p); Some((v.try_into().ok()?, p)) }
/// Para la app: modo de un mundo copiado, y partidas propias que se pueden hostear.
pub fn modo_de(d: &std::path::Path) -> Modo { Modo::de(&Ficha::leer(&d.join("mundo.txt"))) }
pub fn mundos_propios() -> Vec<(PathBuf, String)> { listar().into_iter().map(|(p, f)| { let n = f.texto("nombre").unwrap_or("Mundo").to_string(); (p, n) }).collect() }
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
    use std::io::Write;
    struct J { s: TcpStream, rx: Receiver<Dice>, id: u32, ficha: String }
    impl J {
        fn nuevo(puerto: u16, nombre: &str, llave: u64, clave: &str) -> Result<J, String> {
            let mut s = TcpStream::connect(("127.0.0.1", puerto)).unwrap();
            s.write_all(&Pide::Hola { protocolo: PROTOCOLO, nombre: nombre.into(), llave, clave: clave.into() }.bytes()).unwrap();
            let (id, ficha) = match Dice::leer(&recibir(&mut s, 1 << 20).map_err(|e| e.to_string())?) { Some(Dice::Bienvenido { id, ficha, .. }) => (id, ficha), Some(Dice::Adios { t }) => return Err(t), o => panic!("{o:?}") };
            let (tx, rx) = channel(); let mut r = s.try_clone().unwrap();
            std::thread::spawn(move || while let Ok(b) = recibir(&mut r, 1 << 20) { if tx.send(Dice::leer(&b).expect("mensaje ilegible")).is_err() { break; } });
            Ok(J { s, rx, id, ficha })
        }
        fn di(&mut self, m: Pide) { self.s.write_all(&m.bytes()).unwrap(); }
        fn yo(&mut self, p: Vec3, marcas: u8) { self.di(Pide::Yo { p, v: Vec3::CERO, giro: 0.0, inc: 0.0, marcas, mano: 0, salud: 20.0, ropa: 0, tam: 1.0 }); }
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
        let (b, _, _) = desempacar(&datos, crate::genera::ALTO).unwrap();
        println!("columna de {} bytes por la red", datos.len());
        // la columna es idéntica a la que generaría el mundo local
        let mut g = crate::genera::Generador::con_version(2026, VERSION).columna(c.0, c.1); crate::fluidos::afirmar(&mut g.b);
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
        // soltar algo: los dos lo ven y solo uno se lo lleva
        x.yo(p, 0); y.yo(p, 0); x.di(Pide::Suelta { b: CHORIPAN, n: 3, p: p + v3(0.0, 1.0, 0.0), v: Vec3::CERO });
        let o = y.espera(|d| if let Dice::Objetos { v } = d { v.iter().find(|o| o.b == CHORIPAN).map(|o| (o.id, o.n)) } else { None }).expect("no se ve en el suelo");
        assert_eq!(o.1, 3); std::thread::sleep(Duration::from_millis(900));
        y.di(Pide::Recoge { id: o.0 }); assert_eq!(y.espera(|d| if let Dice::Toma { b, n, .. } = d { Some((*b, *n)) } else { None }), Some((CHORIPAN, 3)));
        x.di(Pide::Recoge { id: o.0 }); std::thread::sleep(Duration::from_millis(300)); while let Ok(d) = x.rx.try_recv() { assert!(!matches!(d, Dice::Toma { .. }), "lo recogieron dos veces"); }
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
        let b = x.espera(|d| if let Dice::Columna { datos, .. } = d { desempacar(datos, crate::genera::ALTO) } else { None }).unwrap().0;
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
    /// Lo que pasa en un circuito lo ven todos; los comandos respetan los permisos y se pueden apagar.
    #[test]
    fn los_circuitos_y_comandos_llegan_a_todos() {
        use crate::muebles::{mueble, F};
        let d = std::env::temp_dir().join(format!("nalcaria-cob{}", std::process::id())); let _ = std::fs::remove_dir_all(&d);
        let mut s = iniciar(Ajustes { puerto: 0, semilla: 2026, radio: 4, solo_aqui: true, admins: vec!["ana".into()], ..Ajustes::en(d.clone()) }).unwrap();
        let mut x = J::nuevo(s.puerto, "Ana", 1, "").unwrap(); let mut y = J::nuevo(s.puerto, "Beto", 2, "").unwrap(); let g = crate::genera::Generador::con_version(2026, VERSION); let p = g.inicio() + v3(0.0, 20.0, 0.0);
        x.yo(p, 0); y.yo(p, 0); let q = [p.x.floor() as i32, p.y.floor() as i32 + 2, p.z.floor() as i32]; let en = |k: i32| [q[0] + k, q[1], q[2]];
        let col = (q[0] >> 4, q[2] >> 4); x.di(Pide::Columnas { v: vec![col, (col.0 + 1, col.1)] }); assert!(x.espera(|d| if let Dice::Columna { x, .. } = d { (*x == col.0 + 1).then_some(()) } else { None }).is_some());
        x.di(Pide::Pon { v: vec![(en(0), mueble(F::Bateria, 0)), (en(1), mueble(F::Cable, 0)), (en(2), mueble(F::Antena, 0)), (en(4), mueble(F::Antena, 1))] }); x.di(Pide::Dato { p: en(0), n: 9, m: 0, t: String::new() });
        assert!(y.espera(|d| if let Dice::Dato { p, n: 9, .. } = d { (*p == en(0)).then_some(()) } else { None }).is_some(), "no llega el ajuste");
        assert!(y.espera(|d| if let Dice::Corriente { v } = d { v.iter().any(|c| c.0 == en(4) && c.1.iter().any(|n| *n != 0)).then_some(()) } else { None }).is_some(), "no llega la corriente por antena");
        y.di(Pide::Chat { t: "/dar roca 5".into() }); assert!(y.espera(|d| if let Dice::Chat { t } = d { t.contains("administradores").then_some(()) } else { None }).is_some());
        x.di(Pide::Chat { t: "/dar Beto roca 5".into() }); assert!(y.espera(|d| if let Dice::Orden { t } = d { (*t == format!("dar {ROCA} 5")).then_some(()) } else { None }).is_some());
        x.di(Pide::Chat { t: "/tp Beto Ana".into() }); assert!(y.espera(|d| if let Dice::Orden { t } = d { t.starts_with("tp ").then_some(()) } else { None }).is_some());
        x.di(Pide::Chat { t: "/comandos no".into() }); std::thread::sleep(Duration::from_millis(1200)); x.di(Pide::Chat { t: "/dia".into() }); x.di(Pide::Chat { t: "/dar roca 1".into() });
        assert!(x.espera(|d| if let Dice::Chat { t } = d { t.contains("desactivados").then_some(()) } else { None }).is_some());
        s.parar(); assert!(std::fs::read_to_string(d.join("circuitos.txt")).unwrap().contains(" 9 0 ")); let _ = std::fs::remove_dir_all(&d);
    }
}
