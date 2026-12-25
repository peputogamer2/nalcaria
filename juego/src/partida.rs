//! Una partida en curso: mundo, jugador, bolsa, hora y lo que pasa al romper y colocar.
use crate::{bloques::*, dibujo::*, fauna::Fauna, genera::{Generador, MAR, VERSION}, guardado::*, inventario::*, jugador::*, muebles, mundo::Mundo, sonidos::Sonidos, tactil::Mando, vida::{self, Esfuerzo, Vida}, Opciones};
use puelche::prelude::*;
use std::path::PathBuf;

pub const DIA: f32 = 1200.0; // un día completo dura 20 minutos
/// Bloques a los que se llega: 4,5 como en Minecraft, y algo más construyendo en Libre.
fn alcance(libre: bool) -> f32 { if libre { 5.0 } else { 4.5 } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo { Libre, Exploracion, Supervivencia }
impl Modo {
    pub fn nombre(self) -> &'static str { match self { Modo::Libre => "Libre", Modo::Exploracion => "Exploración", Modo::Supervivencia => "Supervivencia" } }
    /// Las partidas de la 0.1 solo dicen si eran libres.
    pub fn de(f: &Ficha) -> Modo { match f.texto("modo") { Some("supervivencia") => Modo::Supervivencia, Some("exploracion") => Modo::Exploracion, Some("libre") => Modo::Libre, _ => if f.num("libre", true) { Modo::Libre } else { Modo::Exploracion } } }
    pub fn de_clave(c: &str) -> Option<Modo> { [Modo::Libre, Modo::Exploracion, Modo::Supervivencia].into_iter().find(|m| m.clave() == c) }
    pub fn clave(self) -> &'static str { match self { Modo::Libre => "libre", Modo::Exploracion => "exploracion", Modo::Supervivencia => "supervivencia" } }
}
pub struct Partida {
    pub modo: Modo, pub dif: vida::Dificultad, pub vida: Vida,
    pub mundo: Mundo, pub jug: Jugador, pub bolsa: Bolsa, pub hora: f32, pub libre: bool, pub nombre: String, pub semilla: u64, pub menu: bool, pub lista: bool,
    pub mira: Option<Impacto>, pub progreso: f32, picando: [i32; 3], pub espera: f32, pub chispas: Particulas, pub azar: Azar, pub golpe: f32, pub reloj: f32, guardado: f32, sol_directo: bool, mar: f32, reloj_mar: f32, pub cambio_mano: f32, pub dir: Option<PathBuf>, pub fov: f32, reloj_golpe: f32,
    pub fauna: Fauna, pub objetos: crate::objetos::Objetos, /// La mano, lo que muestra, su luz (cielo y faroles), y segundos que lleva comiendo.
    pub mano: Mano, mano_b: Bloque, luz_mano: (f32, f32, f32), pub comiendo: f32, come_b: Bloque, muerto: bool, conserva: bool, /// Lo que se muestra bajo la mira: nombre y dato de un animal o vecino.
    pub ficha: Option<(String, String)>, /// Segundos dentro de la lava.
    pub quema: f32, pub lugar: String, pub rumbo: Option<(Vec2, &'static str)>, reloj_lugar: f32, pub inicio: Vec3, punto: Option<Vec2>,
    /// Mensajes para mostrar, y mueble abierto para guardar cosas.
    /// Desde dónde se mira: 0 primera persona, 1 desde atrás, 2 de frente.
    pub vista: u8, pub charla: u32, pub clima: crate::clima::Clima,
    pub avisos: Vec<String>, pub cofre: Option<[i32; 3]>, /// Dónde se está sentado y a dónde se vuelve al pararse.
    pub asiento: Option<(Vec3, Vec3)>, /// Segundos desde que se acostó; 0 si está despierto.
    /// Versión del mapa de arriba, desde dónde se cruzó un umbral, jefes vencidos y avance del camino.
    pub version: u32, pub regreso: Vec3, pub jefes: u8, pub hitos: u32, pub reloj_camino: f32, fogata: f32, pub creditos: bool, pub taller: bool, vacio: f32, /// Segundos que te quedan ardiendo, y desde la última quemadura.
    arde: f32, ardor: f32, /// Si este mundo acepta comandos; reglas cambiadas con ellos; ventana de ajustes abierta y lo del plano.
    pub comandos: bool, pub regla_fuego: Option<bool>, pub conserva_siempre: bool, pub ajuste: Option<[i32; 3]>, pub abre_planos: bool, pub plano: crate::ingenio::Trazo, pub dichos: std::collections::VecDeque<(String, f32)>, /// Aparato de cocina desde el que se abrió el taller.
    pub estacion: Option<crate::muebles::F>,
    /// Segundos desde el último golpe dado, y gracia tras recibir uno.
    /// Fogonazo y temblor de una explosión, de 1 a 0.
    pub destello: f32, pub temblor: f32,
    pub tras_golpe: f32, pub inmune: f32, era_noche: bool, /// Solo para fotos: deja a todas las criaturas en fila.
    pub muestra: bool, pub remota: Option<Box<crate::enlace::Enlace>>,
    pub dormir: f32, pub apagar: Vec<([i32; 3], f32)>, pub radio: Option<(puelche::audio::Voces, [i32; 3])>, pub nota: usize,
}
impl Partida {
    pub fn nueva(dir: Option<PathBuf>, nombre: String, semilla: u64, modo: Modo) -> Partida { Self::con_version(dir, nombre, semilla, modo, VERSION) }
    pub fn con_version(dir: Option<PathBuf>, nombre: String, semilla: u64, modo: Modo, version: u32) -> Partida {
        let libre = modo == Modo::Libre;
        let mundo = Mundo::nuevo(semilla, version, dir.clone(), 8);
        let inicio = mundo.gen.inicio();
        let jug = Jugador::nuevo(inicio);
        Partida { modo, dif: Default::default(), vida: Vida::default(), mundo, jug, bolsa: if libre { Bolsa::libre() } else { Bolsa::vacia() }, hora: 0.36, libre, nombre, semilla, menu: false, lista: false, mira: None, progreso: 0.0, picando: [0; 3], espera: 0.0, chispas: Default::default(), azar: Azar::nuevo(semilla), golpe: 0.0, reloj: 0.0, guardado: 0.0, sol_directo: true, mar: 0.0, reloj_mar: 0.0, cambio_mano: 9.0, dir, fov: 75.0, reloj_golpe: 0.0, fauna: Fauna::nueva(semilla), objetos: Default::default(), mano: Mano::default(), mano_b: 0, luz_mano: (0.0, 1.0, 0.0), comiendo: 0.0, come_b: 0, muerto: false, conserva: false, ficha: None, quema: 0.0, lugar: String::new(), rumbo: None, reloj_lugar: 0.0, inicio, punto: None, vista: 0, charla: 0, clima: Default::default(), avisos: vec![], cofre: None, asiento: None, version, regreso: inicio, jefes: 0, hitos: 0, reloj_camino: 0.0, fogata: 0.0, creditos: false, vacio: 0.0, arde: 0.0, ardor: 0.0, comandos: libre, regla_fuego: None, conserva_siempre: false, ajuste: None, abre_planos: false, plano: Default::default(), dichos: Default::default(), estacion: None, taller: false, destello: 0.0, temblor: 0.0, tras_golpe: 9.0, inmune: 0.0, era_noche: false, muestra: false, remota: None, dormir: 0.0, apagar: vec![], radio: None, nota: 0 }
    }
    /// Paisaje vivo que se ve detrás del menú.
    pub fn de_menu() -> Partida {
        let mut p = Partida::nueva(None, String::new(), 2026, Modo::Libre);
        let g = Generador::nuevo(2026);
        // frente a las torres de granito
        let (x, z) = (560, -160); p.jug.caja.pies = v3(x as f32, g.punto(x, z).alto as f32 + 42.0, z as f32);
        p.menu = true; p.hora = 0.32;
        p
    }
    pub fn cargar(dir: PathBuf) -> Partida {
        let f = Ficha::leer(&dir.join("mundo.txt"));
        // las partidas anteriores a los pueblos no traen versión: siguen con su mapa de siempre
        let mut p = Partida::con_version(Some(dir), f.texto("nombre").unwrap_or("Mundo").into(), f.num("semilla", 1), Modo::de(&f), f.num("version", 1));
        p.jefes = f.num("jefes", 0); p.dif = vida::Dificultad::de(f.num("dificultad", 2)); p.hora = f.num("hora", 0.36f32); if !p.hora.is_finite() { p.hora = 0.36; } p.hora = p.hora.rem_euclid(1.0);
        p.reloj = f.num("jugado", 0.0f32).max(0.0);
        let dim: u32 = f.num("dimension", 0);
        if (crate::enemigos::MINCHE..=crate::enemigos::CONFIN).contains(&dim) { p.cambiar_mundo(dim); p.jug.caja.pies = p.mundo.gen.inicio(); }
        else if let Some(d) = p.dir.clone() { let l = |a: &str| std::fs::read_to_string(d.join(a)).unwrap_or_default(); p.cofres_de_texto(&l("cofres.txt")); p.fauna.de_texto(&l("animales.txt")); p.fauna.pelotas.de_texto(&l("pelotas.txt")); p.objetos.de_texto(&l("suelto.txt")); p.mundo.saqueados_de(&l("saqueados.txt")); p.mundo.cobre.de_texto(&l("circuitos.txt")); p.mundo.maquetas_de_texto(&l("maquetas.txt")); }
        if let Some(d) = &p.dir { *p.mundo.bodega.lock().unwrap() = std::fs::read_to_string(d.join("bodega.txt")).unwrap_or_default().lines().map(String::from).collect(); }
        p.comandos = f.num("comandos", p.libre); p.regla_fuego = f.texto("regla_fuego").map(|t| t == "true"); p.conserva_siempre = f.num("conserva_siempre", false);
        p.aplicar_ficha(&f);
        p
    }
    /// Lo que es del jugador y no del mundo: sirve para la partida propia y para la que guarda un servidor.
    pub fn aplicar_ficha(&mut self, f: &Ficha) {
        let n = |k: &str, d: f32| { let v: f32 = f.num(k, d); if v.is_finite() { v } else { d } };
        self.hitos = f.num("camino", 0);
        let q = self.jug.caja.pies;
        self.jug.caja.pies = v3(n("x", q.x), n("y", q.y), n("z", q.z));
        if let Some(t) = crate::escala::TAMANOS.iter().find(|t| (**t - n("tamano", 1.0)).abs() < 0.01) { self.jug.tam = *t; self.jug.cambiar_tamano(*t, &self.mundo); }
        self.jug.giro = n("giro", 0.0); self.jug.inc = n("inclinacion", 0.0); self.jug.vuela = f.num("vuela", false);
        self.vida.salud = n("salud", vida::MAX).clamp(1.0, vida::MAX); self.vida.hambre = n("hambre", vida::MAX).clamp(0.0, vida::MAX); self.vida.saciedad = n("saciedad", 5.0).clamp(0.0, self.vida.hambre);
        self.inicio = v3(n("cama_x", self.inicio.x), n("cama_y", self.inicio.y), n("cama_z", self.inicio.z));
        self.regreso = v3(n("regreso_x", self.inicio.x), n("regreso_y", self.inicio.y), n("regreso_z", self.inicio.z));
        if let Some(t) = f.texto("bolsa") { self.bolsa = Bolsa::de_texto(t); self.bolsa.mano = f.num("mano", 0usize).min(8); }
        if let Some(t) = f.texto("puesta") { let mut v = [None; 4]; pilas_de_texto(t, &mut v); for q in v.into_iter().flatten() { if let Some((k, _)) = crate::utiles::prenda(q.0) { self.bolsa.puesta[k] = Some(q); } } }
    }
    pub fn ficha_jugador(&self) -> Ficha {
        let mut f = Ficha::default();
        let j = &self.jug;
        let pies = self.asiento.map_or(j.caja.pies, |a| a.1);
        for (k, v) in [("salud", self.vida.salud), ("hambre", self.vida.hambre), ("saciedad", self.vida.saciedad), ("cama_x", self.inicio.x), ("cama_y", self.inicio.y), ("cama_z", self.inicio.z), ("x", pies.x), ("y", pies.y), ("z", pies.z), ("giro", j.giro), ("inclinacion", j.inc), ("regreso_x", self.regreso.x), ("regreso_y", self.regreso.y), ("regreso_z", self.regreso.z)] { f.poner(k, v); }
        f.poner("tamano", j.tam); f.poner("vuela", j.vuela); f.poner("dimension", self.dim()); f.poner("incendios", self.mundo.propaga); f.poner("camino", self.hitos); f.poner("puesta", pilas_a_texto(&self.bolsa.puesta)); f.poner("bolsa", self.bolsa.a_texto()); f.poner("mano", self.bolsa.mano);
        f
    }
    pub fn guardar(&mut self) {
        if self.remota.is_some() { if let Some((b, n)) = self.bolsa.cursor.take() { self.bolsa.agregar(b, n); } self.mandar_ficha(); return; }
        let Some(d) = self.dir.clone() else { return };
        // lo que esté en el cursor vuelve a la bolsa: no se pierde al cerrar con el inventario abierto
        if let Some((b, n)) = self.bolsa.cursor.take() { let r = self.bolsa.agregar(b, n); if r > 0 && !self.libre { self.bolsa.cursor = Some((b, r)); } }
        self.mundo.guardar();
        let mut f = self.ficha_jugador();
        f.poner("nombre", &self.nombre); f.poner("semilla", self.semilla); f.poner("libre", self.libre); f.poner("modo", self.modo.clave()); f.poner("dificultad", self.dif as u8); f.poner("version", self.version); f.poner("jefes", self.jefes); f.poner("hora", self.hora); f.poner("jugado", self.reloj);
        for (a, t) in [("cofres.txt", self.cofres_a_texto()), ("animales.txt", self.fauna.a_texto()), ("pelotas.txt", self.fauna.pelotas.a_texto()), ("suelto.txt", self.objetos.a_texto()), ("saqueados.txt", self.mundo.saqueados_a()), ("circuitos.txt", self.mundo.cobre.a_texto()), ("maquetas.txt", self.mundo.maquetas_a_texto())] { if let Err(e) = escribir_seguro(&self.mundo.dir.as_ref().unwrap_or(&d).join(a), t.as_bytes()) { eprintln!("No se pudo guardar {a}: {e}"); } }
        let _ = escribir_seguro(&d.join("bodega.txt"), self.mundo.bodega_a_texto().as_bytes()); f.poner("comandos", self.comandos); f.poner("conserva_siempre", self.conserva_siempre); if let Some(r) = self.regla_fuego { f.poner("regla_fuego", r); }
        if let Err(e) = f.guardar(&d.join("mundo.txt")) { eprintln!("No se pudo guardar la partida: {e}"); }
    }
    pub fn camara(&self, op: &Opciones) -> Camara {
        let mut c = Camara { ojo: self.jug.ojo(), giro: self.jug.giro, inclinacion: self.jug.inc, fov: self.fov.to_radians(), cerca: (0.07 * self.jug.tam).clamp(0.02, 0.07), lejos: 900.0 };
        if op.balanceo && !self.menu { let (a, k) = self.jug.vaiven(); c.ojo += c.derecha() * (a.sin() * k * -0.5) + v3(0.0, a.cos().abs() * k, 0.0); c.inclinacion -= (a - 0.2).cos().abs() * k * 0.0873; }
        if self.temblor > 0.0 { let t = self.reloj * 47.0; c.ojo += v3(t.sin(), (t * 1.3).cos(), (t * 0.8).sin()) * (self.temblor * self.temblor * 0.22); c.inclinacion += (t * 1.1).sin() * self.temblor * 0.012; }
        if self.vista > 0 && !self.menu {
            // la cámara se aleja hasta 4 bloques, o menos si hay un muro detrás
            let ojo = self.jug.ojo() + v3(0.0, 0.15, 0.0);
            let largo = 4.2 * self.jug.tam.clamp(0.35, 4.0);
            let atras = if self.vista == 1 { -self.jug.dir() } else { self.jug.dir() };
            let mut v = vec![];
            let fin = ojo + atras * (largo + 0.1);
            let (a, b) = (v3(ojo.x.min(fin.x), ojo.y.min(fin.y), ojo.z.min(fin.z)), v3(ojo.x.max(fin.x), ojo.y.max(fin.y), ojo.z.max(fin.z)));
            self.mundo.solidos(a - v3(0.3, 0.3, 0.3), b + v3(0.3, 0.3, 0.3), &mut v);
            let d = distancia_libre(ojo, atras, largo, 0.18 * self.jug.tam.min(1.0), &v).max(0.35 * self.jug.tam.min(1.0));
            c.ojo = ojo + atras * d;
            if self.vista == 2 { c.giro += std::f32::consts::PI; c.inclinacion = -c.inclinacion; }
        }
        c
    }
    pub fn sol(&self) -> bool { self.sol_directo }
    pub fn chispear(&mut self, dib: &Dibujante, c: [i32; 3], b: Bloque, n: usize) {
        let d = def(b);
        let col = [dib.medios[d.lado as usize], dib.medios[d.arriba as usize]].map(|q| if d.tinte { Color::de_vec3(q.vec3().por(v3(0.55, 0.78, 0.4))) } else { q });
        for _ in 0..n {
            let z = &mut self.azar;
            let r = v3(z.f32(), z.f32(), z.f32());
            let k = z.entre(0.8, 1.15);
            let c0 = Color::de_vec3(col[z.entero(0, 2) as usize].vec3() * k);
            self.chispas.agregar(Particula { p: v3(c[0] as f32, c[1] as f32, c[2] as f32) + r, v: (r - v3(0.5, 0.2, 0.5)) * 3.6 + v3(0.0, 1.4, 0.0), vida: z.entre(0.4, 0.9), tam: z.entre(0.03, 0.075), c: c0, ..Default::default() });
        }
    }
    pub fn actualizar(&mut self, m: &mut Motor, dib: &Dibujante, son: &mut Sonidos, op: &Opciones, c: Mando, activa: bool) {
        let dt = m.dt;
        self.red_entra(m, son, dt);
        self.mundo.actualizar(self.jug.caja.pies, dt, &dib.ind);
        self.red_sale(dt);
        if self.menu { self.lista = true; self.jug.giro = 0.16 + 0.42 * (m.tiempo as f32 * 0.045).sin(); self.jug.inc = -0.05; self.fov = 65.0; return; }
        if !self.lista {
            if self.mundo.avance(self.jug.caja.pies, 3) < 1.0 { return; }
            self.lista = true;
            // si el lugar quedó tapado (o es un mundo nuevo), subir hasta encontrar espacio
            while self.mundo.toca(&self.jug.caja) && self.jug.caja.pies.y < crate::genera::ALTO as f32 - 2.0 { self.jug.caja.pies.y = self.jug.caja.pies.y.floor() + 1.0; }
            m.rendimiento.reiniciar();
        }
        self.chispas.paso(dt, |x, y, z| solido(self.mundo.leer(x, y, z)));
        let cam = self.camara(op);
        m.audio.oyente(cam.ojo, cam.derecha());
        // conectado a un servidor el mundo no se detiene, aunque haya un menú abierto
        if !activa && self.remota.is_none() { son.callar(&m.audio); return; }
        self.reloj += dt;
        self.hora = (self.hora + dt / DIA).fract();
        self.guardado += dt;
        if self.guardado > 60.0 { self.guardado = 0.0; self.guardar(); }
        let e = &m.entrada;
        self.jug.auto_salto = op.auto_salto; self.jug.puede_volar = self.libre;
        self.conserva = op.conserva || self.conserva_siempre; if self.remota.is_none() { self.mundo.propaga = self.regla_fuego.unwrap_or(op.incendios); self.mundo.lluvia = self.clima.fuerza > 0.25 && !self.clima.nieve; }
        let o = Orden { lado: c.lado, frente: c.frente, salto: c.salto, salto_nuevo: c.salto_nuevo, abajo: c.abajo, correr: c.correr && !(self.modo == Modo::Supervivencia && self.vida.hambre <= 6.0), volar: c.volar, vuelo_libre: c.vuelo_libre, usa: self.comiendo > 0.0 };
        {
            self.jug.giro = (self.jug.giro + c.mira.x).rem_euclid(std::f32::consts::TAU);
            self.jug.inc = (self.jug.inc - c.mira.y).clamp(-1.55, 1.55);
            let antes = self.bolsa.mano;
            if e.rueda != 0.0 { self.bolsa.mano = (self.bolsa.mano as i32 - e.rueda.signum() as i32).rem_euclid(9) as usize; }
            if let Some(i) = c.casilla { self.bolsa.mano = i; }
            if self.bolsa.mano != antes { self.cambio_mano = 0.0; m.audio.tocar(&son.encima, Bus::Interfaz, 0.8, 1.0); }
        }
        let antes = self.jug.caja.pies;
        if self.asiento.is_some() && (o.salto_nuevo || o.abajo || o.lado.abs() + o.frente.abs() > 0.4) { self.parar(); self.espera = 0.3; }
        let s = if let Some((a, _)) = self.asiento { self.jug.caja.pies = a; self.jug.v = Vec3::CERO; self.jug.paso = 0.0; Suceso::default() } else if self.dormir > 0.0 { Suceso::default() } else { self.jug.mover(&self.mundo, o, dt) };
        if self.asiento.is_none() && self.dormir == 0.0 && !self.jug.vuela { let e = self.fauna.apreton(self.jug.caja.pies); self.jug.v += e * (22.0 * dt); }
        let p = self.jug.caja.pies;
        if self.modo == Modo::Supervivencia {
            let v = self.vida.salud;
            self.vida.pasar(dt, Esfuerzo { camina: v2(p.x - antes.x, p.z - antes.z).largo().min(2.0), corre: self.jug.corre, salta: s.salto, nada: self.jug.en_agua, caida: if self.jug.en_agua { 0.0 } else { s.cayo }, sin_aire: self.jug.ojos_en_agua, en_lava: self.jug.en_lava, dif: self.dif });
            if self.vida.salud < v && m.entrada.con_mando { m.vibrar(m.entrada.cual_mando(), 0.7, 0.4, 0.22); }
            if self.vida.salud < v { m.audio.tocar(&son.dolor, Bus::Efectos, 0.6, 1.0); }
        }
        let bajo = self.mundo.leer(p.x.floor() as i32, (p.y - 0.1).floor() as i32, p.z.floor() as i32);
        if (s.paso || s.aterriza > 0.0) && bajo != AIRE { son.pisar(&m.audio, def(bajo).mat, p, if s.aterriza > 0.0 { (s.aterriza * 0.05).min(0.8) } else if self.jug.agachado { 0.1 } else { 0.26 }); }
        if s.entra_agua { son.salpicar(&m.audio, s.aterriza > 4.0 || self.jug.v.y < -7.0, 0.6); self.chispear(dib, [p.x as i32, MAR + 1, p.z as i32], AGUA, 26); }
        let meta = op.fov * if self.jug.corre { 1.15 } else { 1.0 } * if self.jug.vuela { 1.1 } else { 1.0 } * if self.jug.ojos_en_agua { 0.857 } else { 1.0 };
        self.fov += (meta - self.fov) * (1.0 - (-13.86 * dt).exp());
        self.golpe = (self.golpe - dt * 4.5).max(0.0);
        self.cambio_mano += dt;
        self.punto = c.punto;
        if (c.soltar || c.soltar_todo) && self.dormir == 0.0 { self.soltar_mano(c.soltar_todo, m, son); }
        if self.dormir == 0.0 { self.apuntar(m, dib, son, c, dt); }
        self.muebles(m, son, dt);
        self.circuitos(m, son, dt); for c in &mut self.dichos { c.1 += dt; }
        self.explosiones(m, son, dt);
        self.aventura(m, son, dt);
        if self.fauna.noche && !self.era_noche && self.modo == Modo::Supervivencia { if let Some(t) = self.anochece() { self.avisos.push(t.into()); } }
        self.era_noche = self.fauna.noche;
        if self.remota.is_some() { self.fauna.suavizar(&m.audio, dt); self.fauna.pelotas.suavizar(dt); }
        else { self.fauna.trigo = if self.bolsa.actual() == Some(TRIGO) { vec![self.jug.caja.pies] } else { vec![] }; self.fauna.actualizar(&self.mundo, Some(&m.audio), &if self.vida.viva() { vec![(0, self.jug.caja.pies)] } else { vec![(0, self.jug.caja.pies - v3(0.0, 90.0, 0.0))] }, dt, if m.entrada.tactil { 14 } else { 24 }); }
        if self.muestra && self.reloj > 0.6 { self.fauna.seres.clear(); self.fauna.fila(self.jug.caja.pies, self.jug.giro); }
        self.lo_suelto(m, son, dt);
        if self.golpe >= 1.0 { self.mano.pegar(); }
        self.mover_mano(dt);
        self.ficha = self.fauna.mirado(self.jug.ojo(), self.jug.dir(), 9.0);
        for p in std::mem::take(&mut self.mundo.vapor) { let q = v3(p[0] as f32 + 0.5, p[1] as f32 + 0.8, p[2] as f32 + 0.5); m.audio.tocar_en(&son.vapor, Bus::Efectos, 0.5, 1.0, q, 30.0); self.humo(q, 6); }
        self.lava(m, son, dt);
        // el vacío: duele como en Minecraft, y fuera de la Supervivencia te devuelve arriba
        if self.jug.caja.pies.y < -16.0 {
            if self.modo == Modo::Supervivencia && self.vida.viva() { self.vacio += dt; if self.vacio > 0.5 { self.vacio = 0.0; self.vida.herir(4.0, "Te caíste al vacío"); m.audio.tocar(&son.dolor, Bus::Efectos, 0.6, 0.8); } }
            else if self.modo != Modo::Supervivencia && self.jug.caja.pies.y < -48.0 && !self.jug.vuela { let p = if self.dim() == 0 { self.inicio } else { self.mundo.gen.inicio() }; self.jug.caja.pies = p; self.jug.v = Vec3::CERO; self.avisos.push("Te tragó el vacío y volviste al comienzo".into()); }
        }
        for (p, k) in std::mem::take(&mut self.fauna.pelotas.goles) { if (p - self.jug.caja.pies).largo() < 34.0 { self.avisos.push(format!("¡GOOOOL!  {} – {}", k[0], k[1])); m.audio.tocar(&son.listo, Bus::Efectos, 0.9, 0.7); for _ in 0..40 { let z = &mut self.azar; self.chispas.agregar(Particula { p: p + v3(z.entre(-0.8, 0.8), 0.6, z.entre(-0.5, 0.5)), v: v3(z.entre(-3.0, 3.0), z.entre(5.0, 10.0), z.entre(-3.0, 3.0)), vida: z.entre(0.8, 1.6), tam: 0.07, c: Color::hex([0xd8302a, 0xf4f4f4, 0x2a50b8][z.entero(0, 3) as usize]), ..Default::default() }); } } }
        for q in &mut self.fauna.pelotas.v { if q.suena > 0.0 { m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, q.suena * 0.6, 0.55, q.b.centro, 26.0); q.suena = 0.0; } }
        let mut z = self.azar.clone();
        self.mundo.quieto = self.remota.is_some(); // la nieve la junta el servidor
        let truena = self.dim() == 0 && self.clima.pasar(&mut self.mundo, self.jug.ojo(), self.reloj, dt, &mut z);
        self.mundo.quieto = false;
        if truena { son.tronar(&m.audio, z.entre(0.5, 1.0) * if self.sol_directo { 1.0 } else { 0.45 }); }
        // salpicaduras de la lluvia cerca
        if self.clima.fuerza > 0.1 && !self.clima.nieve { for _ in 0..2 {
            let (x, y) = (p.x + z.entre(-9.0, 9.0), p.z + z.entre(-9.0, 9.0));
            let h = self.mundo.superficie(x.floor() as i32, y.floor() as i32) as f32;
            if (h - p.y).abs() < 9.0 { self.chispas.agregar(Particula { p: v3(x, h + 0.03, y), v: v3(z.entre(-0.7, 0.7), z.entre(1.2, 2.2), z.entre(-0.7, 0.7)), vida: 0.22, tam: 0.018, c: Color::hex(0xb9d4e4), ..Default::default() }); }
        } }
        self.azar = z;
        self.ubicar(dt);
        self.escuchar(m, son, dt);
    }
    /// Despertar en el pueblo de partida, con la bolsa intacta.
    /// Se acabó la única vida: el mundo queda para recorrerlo volando.
    pub fn fantasma(&mut self) { self.modo = Modo::Libre; self.libre = true; self.dif = vida::Dificultad::Normal; self.vida = Vida::default(); self.bolsa = Bolsa::libre(); self.muerto = false; self.jug.puede_volar = true; self.jug.vuela = true; self.jug.v = Vec3::CERO; self.quema = 0.0; self.guardar(); }
    pub fn revivir(&mut self) {
        let arriba = self.dim() == 0;
        self.inmune = 3.0; self.muerto = false; self.comiendo = 0.0; self.vida = Vida::default(); self.quema = 0.0; self.asiento = None; self.dormir = 0.0; self.jug.v = Vec3::CERO; if arriba { self.jug.caja.pies = self.inicio; self.lista = false; self.guardar(); } else { self.subir(self.inicio); } }
    pub fn humo(&mut self, q: Vec3, n: usize) { self.chispas.humo(q, 0.4, n, &mut self.azar); }
    fn lava(&mut self, m: &Motor, son: &Sonidos, dt: f32) {
        // los géiseres echan vapor, y de a ratos un chorro
        if matches!(self.mundo.bioma(self.jug.caja.pies.x as i32, self.jug.caja.pies.z as i32), crate::genera::Bioma::Geiseres | crate::genera::Bioma::Altiplano) { for _ in 0..5 {
            let z = &mut self.azar; let (x, zz) = ((self.jug.caja.pies.x + z.entre(-26.0, 26.0)).floor() as i32, (self.jug.caja.pies.z + z.entre(-26.0, 26.0)).floor() as i32); let y = self.mundo.superficie(x, zz);
            if self.mundo.leer(x, y - 1, zz) != FUMAROLA { continue; }
            let fuerte = ((self.reloj * 0.35 + (hash2(9, x, zz) % 100) as f32).sin()) > 0.8; let z = &mut self.azar;
            for _ in 0..if fuerte { 6 } else { 2 } { self.chispas.agregar(Particula { p: v3(x as f32 + 0.5, y as f32, zz as f32 + 0.5), v: v3(z.entre(-0.5, 0.5), z.entre(2.0, 4.0) * if fuerte { 2.6 } else { 1.0 }, z.entre(-0.5, 0.5)), vida: z.entre(1.2, 2.6), tam: z.entre(0.08, 0.2), c: Color::hex(if fuerte { 0xdcecf0 } else { 0xf0f0ee }).alfa(0.8), ..Default::default() }); }
        } }
        // humo y chispas de los incendios
        for _ in 0..70 {
            let z = &mut self.azar; let p = self.jug.caja.pies + v3(z.entre(-16.0, 16.0), z.entre(-4.0, 9.0), z.entre(-16.0, 16.0)); if !crate::fuego::es_fuego(self.mundo.leer(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32)) { continue; }
            if z.suerte(0.5) { self.humo(v3(p.x, p.y.floor() + 0.9, p.z), 1); } else { self.chispas.agregar(Particula { p, v: v3(z.entre(-0.5, 0.5), z.entre(1.5, 3.0), z.entre(-0.5, 0.5)), vida: z.entre(0.5, 1.0), tam: z.entre(0.03, 0.06), c: Color::hex(0xffa030), ..Default::default() }); }
        }
        // burbujas que saltan de la lava cercana
        for _ in 0..2 {
            let z = &mut self.azar;
            let p = self.jug.caja.pies + v3(z.entre(-14.0, 14.0), z.entre(-5.0, 4.0), z.entre(-14.0, 14.0));
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            if self.mundo.leer(c[0], c[1], c[2]) == LAVA && self.mundo.leer(c[0], c[1] + 1, c[2]) == AIRE && self.azar.suerte(0.5) {
                let z = &mut self.azar;
                self.chispas.agregar(Particula { p: v3(p.x, c[1] as f32 + 1.0, p.z), v: v3(z.entre(-0.8, 0.8), z.entre(2.5, 5.0), z.entre(-0.8, 0.8)), vida: z.entre(0.5, 1.0), tam: z.entre(0.03, 0.07), c: Color::hex(0xffb040), ..Default::default() });
                if self.azar.suerte(0.12) { m.audio.tocar_en(&son.burbuja, Bus::Ambiente, 0.5, self.azar.entre(0.7, 1.2), p, 18.0); }
            }
        }
        // en llamas: dura unos segundos y se apaga en el agua o bajo la lluvia
        let en = |h: f32| { let p = self.jug.caja.pies; self.mundo.leer(p.x.floor() as i32, (p.y + h).floor() as i32, p.z.floor() as i32) };
        let dentro = crate::fuego::es_fuego(en(0.1)) || crate::fuego::es_fuego(en(1.0));
        if self.jug.en_lava { self.arde = 15.0; } else if dentro { self.arde = self.arde.max(8.0); }
        if self.jug.en_agua || !self.vida.viva() || self.modo == Modo::Libre || (self.sol_directo && self.clima.fuerza > 0.25 && !self.clima.nieve) { self.arde = if dentro && !self.jug.en_agua && self.modo != Modo::Libre { 0.5 } else { 0.0 }; }
        if self.arde > 0.0 {
            self.arde -= dt; self.ardor += dt; if !self.jug.en_lava { self.quema = self.quema.max(0.35); }
            if self.ardor > if dentro { 0.5 } else { 1.0 } { self.ardor = 0.0; if !self.jug.en_lava && self.modo == Modo::Supervivencia { self.vida.herir(1.0, "Te quemaste"); m.audio.tocar(&son.dolor, Bus::Efectos, 0.4, 1.0); } }
        } else { self.ardor = 0.0; }
        if self.jug.en_lava {
            if self.quema == 0.0 { m.audio.tocar(&son.vapor, Bus::Efectos, 0.5, 0.8); }
            self.quema += dt;
            // en Exploración la lava te gana: vuelves al inicio con tu bolsa
            if self.modo == Modo::Exploracion && self.quema > 3.0 {
                if self.dim() != 0 { let p = self.inicio; self.quema = 0.0; self.subir(p); return; }
                self.jug.caja.pies = self.inicio; self.jug.v = Vec3::CERO; self.quema = 0.0; self.lista = false; }
        } else { self.quema = (self.quema - dt * 2.0).max(0.0); }
    }
    /// Nombre del lugar y dirección al pueblo más cercano, para la brújula.
    fn ubicar(&mut self, dt: f32) {
        self.reloj_lugar -= dt;
        if self.reloj_lugar > 0.0 { return; }
        self.reloj_lugar = 0.5;
        let p = self.jug.caja.pies;
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        let a = self.mundo.gen.aldea_cercana(x, z, 2);
        let sitio = self.mundo.gen.sitio_en(x, z); if let Some(q) = &sitio { if self.lugar != q.que.nombre() && self.reloj > 2.0 { self.avisos.push(format!("Encontraste: {}", q.que.nombre())); } }
        self.lugar = match &a { _ if sitio.is_some() => sitio.unwrap().que.nombre().into(), Some(a) if a.contiene(x, z) => match a.lugar(x, z) { Some(t) => format!("{} de {}", t.nombre(), a.nombre), None => a.nombre.into() }, _ => self.mundo.bioma(x, z).nombre().into() };
        self.rumbo = a.filter(|a| !a.contiene(x, z)).map(|a| (v2(a.x as f32 - p.x, a.z as f32 - p.z), a.nombre));
    }
    fn escuchar(&mut self, m: &Motor, son: &mut Sonidos, dt: f32) {
        self.reloj_mar -= dt;
        let p = self.jug.ojo();
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if self.reloj_mar < 0.0 {
            self.reloj_mar = 0.4;
            // hay cielo si alguna de varias columnas cercanas está despejada
            self.sol_directo = [(0, 0), (4, 0), (-4, 0), (0, 4), (0, -4)].iter().filter(|d| (y..y + 40).all(|k| { let b = self.mundo.leer(x + d.0, k, z + d.1); !opaco(b) })).count() >= 1 || y > 100;
            let mut f = 0f32;
            for a in -6..=6 { for b in -3..=3 { for c in -6..=6 { let q = self.mundo.leer(x + a, y + b, z + c); if crate::fuego::es_fuego(q) || crate::muebles::familia(q).is_some_and(|k| matches!(k.0, crate::muebles::F::Fogon | crate::muebles::F::Parrilla | crate::muebles::F::Bosca | crate::muebles::F::CocinaLena | crate::muebles::F::Horno)) && estado(q) & crate::muebles::ACTIVO > 0 { f = f.max(1.0 - v3(a as f32, b as f32, c as f32).largo() / 8.0); } } } }
            self.fogata = f.max(0.0);
            let n = (0..24).filter(|k| { let a = *k as f32 * 0.7854; let r = [8.0, 18.0, 30.0][k / 8]; self.mundo.leer(x + (a.cos() * r) as i32, MAR, z + (a.sin() * r) as i32) == AGUA }).count();
            self.mar = n as f32 / 24.0 * suave(40.0, 5.0, (p.y - MAR as f32).abs());
        }
        son.ambiente(&m.audio, p, self.sol_directo, self.jug.ojos_en_agua, self.mar.sqrt(), hora(self.hora).dia, self.mundo.bioma(x, z), if self.clima.nieve { 0.0 } else { self.clima.fuerza }, self.fogata, if self.jefe().is_some() { crate::musica::JEFE } else { match self.dim() { crate::enemigos::MINCHE => crate::musica::MINCHE, crate::enemigos::CESARES => crate::musica::CESARES, crate::enemigos::CONFIN => crate::musica::CUEVA, _ => 0 } }, dt);
    }
    fn apuntar(&mut self, m: &mut Motor, dib: &Dibujante, son: &mut Sonidos, c: Mando, dt: f32) {
        // con el dedo se apunta donde se toca, no al centro de la pantalla
        let dir = match self.punto { Some(q) => { let t = m.tamano(); let cam = Camara { ojo: Vec3::CERO, giro: self.jug.giro, inclinacion: self.jug.inc, fov: self.fov.to_radians(), ..Default::default() }; let k = (cam.fov * 0.5).tan(); let der = cam.derecha(); (cam.dir() + der * (q.x * k * t.0 as f32 / t.1.max(1) as f32) + der.cruz(cam.dir()) * (q.y * k)).unitario() } None => self.jug.dir() };
        let ojo = self.jug.ojo();
        let figura = |c: [i32; 3], b: Bloque| if muebles::es(b, muebles::F::Maqueta) { let o = v3(c[0] as f32, c[1] as f32, c[2] as f32); self.mundo.cobre.maquetas.get(&c).and_then(|m| m.cajas().into_iter().filter_map(|k| Solido { min: o + k.0, max: o + k.1 }.rayo(ojo, dir)).min_by(|a, b| a.0.total_cmp(&b.0))) } else { muebles::rayo_figura(b, c, ojo, dir, |dx, dz| self.mundo.leer(c[0] + dx, c[1], c[2] + dz)) };
        self.mira = rayo(ojo, dir, alcance(self.libre) * self.jug.tam.clamp(0.7, 2.0), |x, y, z| { let b = self.mundo.leer(x, y, z); if def(b).forma == Figura::Mueble { figura([x, y, z], b).is_some() } else { tocable(b) } });
        if let Some(i) = &mut self.mira { let b = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]); if def(b).forma == Figura::Mueble { if let Some((d, c)) = figura(i.celda, b) { i.distancia = d; if c != [0; 3] { i.cara = c; } } } }
        self.espera -= dt;
        if c.colocar_nuevo && (self.usar_plano(self.jug.agachado) || self.cambiar_tamano(m, son, dib, dir)) { return; }
        if c.romper_nuevo && self.bolsa.actual() == Some(PLANO) && (self.plano.a.is_some() || self.plano.elegido.is_some()) { self.plano = Default::default(); self.avisos.push("Plano guardado en la mano".into()); self.espera = 0.4; return; }
        // los animales van primero: pegar, dar de comer, esquilar u ordeñar
        if c.tratar { let d = self.jug.dir(); if self.con_pelota(m, son, d, 4.0, false) || self.animal(m, son, dib, d, 4.0, false, true) { return; } }
        if c.dedo && c.colocar_nuevo && self.asiento.is_none() { let tope = self.mira.map_or(9.0, |i| i.distancia); if self.tocar_ser(m, son, dib, dir, tope) { return; } }
        else if (c.romper_nuevo || c.colocar_nuevo) && self.asiento.is_none() { let tope = self.mira.map_or(9.0, |i| i.distancia); if self.con_pelota(m, son, dir, tope, c.colocar_nuevo) || self.animal(m, son, dib, dir, tope, c.romper_nuevo, c.colocar_nuevo) { return; } }
        // usar un mueble; agachado se construye encima en vez de usarlo
        if c.colocar_nuevo && !self.jug.agachado { if let Some(i) = self.mira { if self.usar(m, son, i.celda) { self.espera = 0.35; return; } } }
        if c.colocar_nuevo { if self.chispear_mecha() { m.audio.tocar(&son.perilla, Bus::Efectos, 0.8, 1.7); return; } if self.balde(dir) { son.salpicar(&m.audio, false, 0.4); return; } if self.lanzar() { m.audio.tocar(&son.golpe_animal, Bus::Efectos, 0.4, 1.8); return; } if self.vestir() { m.audio.tocar(&son.cajon, Bus::Efectos, 0.6, 1.4); return; } }
        if c.romper_nuevo && self.mira.is_none() { self.golpe = 1.0; self.tras_golpe = 0.0; }
        // en Supervivencia, usar comida con hambre es comérsela
        if self.comer(m, dib, son, c, dt) { return; }
        if c.colocar_nuevo && self.poner_chico(m, son, dir) { return; }
        let Some(i) = self.mira else { self.progreso = 0.0; return };
        if (c.romper_nuevo || (c.romper && self.espera <= 0.0)) && self.romper_chico(m, son, i.celda, dir) { return; }
        let [x, y, z] = i.celda;
        let b = self.mundo.leer(x, y, z);
        let centro = v3(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5);
        if c.tomar { if self.libre { self.bolsa.traer(muebles::cosecha(b).unwrap_or(tipo(b)), MAX); self.cambio_mano = 0.0; } else if let Some(k) = self.bolsa.p[..9].iter().position(|p| p.is_some_and(|q| q.0 == tipo(b))) { self.bolsa.mano = k; self.cambio_mano = 0.0; } }
        if (c.romper || c.romper_nuevo) && (def(b).dureza >= 0.0 || self.libre) {
            if self.picando != i.celda { self.picando = i.celda; self.progreso = 0.0; self.reloj_golpe = 0.0; }
            let nuevo = c.romper_nuevo;
            let rompe = if self.libre { nuevo || self.espera <= 0.0 } else {
                let t = if self.modo == Modo::Supervivencia { crate::utiles::romper(b, self.bolsa.actual()).0 } else { def(b).dureza };
                self.progreso += dt / (t * if self.jug.ojos_en_agua { 5.0 } else { 1.0 } * if self.jug.suelo || self.jug.vuela { 1.0 } else { 5.0 }).max(0.05);
                self.reloj_golpe -= dt;
                if self.reloj_golpe <= 0.0 { self.reloj_golpe = 0.24; self.golpe = 1.0; son.tocar(&m.audio, def(b).mat, centro, 0.3); self.chispear(dib, i.celda, b, 2); }
                self.progreso >= 1.0
            };
            if rompe {
                self.vaciar(i.celda);
                if m.entrada.con_mando { m.vibrar(m.entrada.cual_mando(), 0.0, 0.3, 0.05); }
                let mut v = vec![(i.celda, AIRE)]; // si hay agua o lava al lado, entra sola
                if let Some(d) = muebles::pareja(b) { let k = [x + d[0], y + d[1], z + d[2]]; if tipo(self.mundo.leer(k[0], k[1], k[2])) == tipo(b) { v.push((k, AIRE)); } }
                self.mundo.poner(&v);
                if self.asiento.is_some() { self.parar(); }
                self.chispear(dib, i.celda, b, 22);
                son.tocar(&m.audio, def(b).mat, centro, 0.85);
                let (da, k) = match muebles::cosecha(b) { Some(q) => (q, if muebles::etapa(b) == Some(3) { self.azar.entero(2, 4) as u16 } else { 1 }), None => (tipo(b), 1) };
                let v = if let Some(e) = muebles::etapa(b) { // maduro da cosecha y con qué replantar; verde, solo la semilla
                    let sem = if da == TRIGO { SEMILLAS } else { da };
                    if e == 3 { let n = self.azar.entero(0, 4) as u16; let mut v = if da == TRIGO { vec![(TRIGO, 1)] } else { vec![(da, k)] }; if n > 0 { v.push((sem, n)); } v } else { vec![(sem, 1)] }
                } else if self.modo == Modo::Supervivencia { if crate::utiles::romper(b, self.bolsa.actual()).1 { crate::utiles::suelta(b, &mut self.azar) } else { vec![] } } else { vec![(da, k)] };
                if self.modo == Modo::Supervivencia && def(b).dureza > 0.0 { self.desgastar(1.0); }
                if !self.libre { for (b, n) in v { self.esparcir(b, n, centro); } }
                if self.modo == Modo::Supervivencia { self.vida.cansar(0.005); }
                self.progreso = 0.0; self.golpe = 1.0; self.espera = 0.3;
            }
        } else { self.progreso = 0.0; }
        if c.colocar_nuevo || (c.colocar && self.espera <= 0.0) {
            let nuevo = c.colocar_nuevo;
            let Some(q) = self.bolsa.actual() else { return };
            if nuevo && crate::utiles::util(q).is_some_and(|u| u.0 == crate::utiles::Clase::Echona) && matches!(self.mundo.leer(x, y, z), PASTO | TIERRA) && self.mundo.leer(x, y + 1, z) == AIRE { self.mundo.poner(&[(i.celda, SURCO)]); son.tocar(&m.audio, Material::Tierra, centro, 0.8); self.golpe = 1.0; self.espera = 0.25; self.desgastar(1.0); return; }
            if nuevo && self.abonar(q, i.celda) { son.tocar(&m.audio, Material::Hojas, centro, 0.6); self.chispear(dib, i.celda, HOJAS_ULMO, 10); return; }
            if q == PELOTA {
                if !nuevo { return; }
                let p = v3((x + i.cara[0]) as f32 + 0.5, (y + i.cara[1]) as f32 + 0.02, (z + i.cara[2]) as f32 + 0.5);
                if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Pelota { p }); } else { self.fauna.pelotas.poner(p, None); }
                if !self.libre { self.bolsa.gastar(); } m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.4, 0.6, p, 20.0); self.golpe = 1.0; self.espera = 0.25; return;
            }
            if let Some(e) = huevo_de(q) { // aparece alguien donde se apunta
                if !nuevo { return; }
                let p = v3((x + i.cara[0]) as f32 + 0.5, (y + i.cara[1]) as f32 + 0.02, (z + i.cara[2]) as f32 + 0.5);
                if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Cria { e: e as u8, p }); } else { let a = self.mundo.gen.aldea_cercana(x, z, 1); self.fauna.criar(e, p, a.as_ref().map_or(crate::aldeas::Zona::Centro, |a| a.zona), a.is_some_and(|a| a.altiplano)); }
                if !self.libre { self.bolsa.gastar(); } son.tocar(&m.audio, Material::Hojas, p, 0.6); self.golpe = 1.0; self.espera = 0.25; return;
            }
            if def(q).grupo == Grupo::Herramientas { return; }
            let Some(v) = self.colocacion(q, &i, dir) else { return };
            if self.estorba(&v) { return; }
            let c = v[0].0;
            self.mundo.poner(&v);
            son.tocar(&m.audio, def(q).mat, v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), 0.7);
            if !self.libre { self.bolsa.gastar(); }
            self.golpe = 1.0; self.espera = 0.2;
        }
    }
    /// Pone algo en el suelo; en multijugador lo decide el servidor.
    pub fn echar(&mut self, b: Bloque, n: u16, p: Vec3, v: Vec3, espera: f32) { if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Suelta { b, n, p, v }); } else { self.objetos.soltar(b, n, p, v, espera); } }
    pub fn esparcir(&mut self, b: Bloque, n: u16, p: Vec3) { let z = &mut self.azar; let v = v3(z.entre(-2.0, 2.0), z.entre(3.0, 4.4), z.entre(-2.0, 2.0)); let q = p + v3(z.entre(-0.2, 0.2), -0.1, z.entre(-0.2, 0.2)); self.echar(b, n, q, v, 0.5); }
    /// Tira algo hacia adelante desde los ojos.
    pub fn tirar_adelante(&mut self, b: Bloque, n: u16) { let z = &mut self.azar; let v = self.jug.dir() * 6.0 + v3(z.entre(-0.3, 0.3), 2.0, z.entre(-0.3, 0.3)); let p = self.jug.ojo() - v3(0.0, 0.3, 0.0) + self.jug.dir() * 0.2; self.echar(b, n, p, v, 2.0); }
    fn soltar_mano(&mut self, todo: bool, m: &Motor, son: &Sonidos) {
        let i = self.bolsa.mano; let Some((b, n)) = self.bolsa.p[i] else { return };
        let k = if todo || crate::utiles::se_gasta(b) { n } else { 1 };
        if !self.libre { self.bolsa.p[i] = (n > k).then_some((b, n - k)); }
        self.tirar_adelante(b, if self.libre && !crate::utiles::se_gasta(b) { 1 } else { k }); self.mano.pegar(); m.audio.tocar(&son.soltar, Bus::Efectos, 0.4, 1.0);
    }
    /// Objetos del suelo: física, recogerlos al pasar por encima, y perder la bolsa al morir.
    fn lo_suelto(&mut self, m: &Motor, son: &Sonidos, dt: f32) {
        self.objetos.actualizar(&self.mundo, dt, self.remota.is_none());
        if self.modo == Modo::Supervivencia && !self.vida.viva() && !self.muerto {
            self.muerto = true;
            if !self.conserva {
                let v: Vec<_> = self.bolsa.p.iter_mut().map(|p| p.take()).chain(self.bolsa.puesta.iter_mut().map(|p| p.take())).chain([self.bolsa.cursor.take()]).flatten().collect();
                let c = self.jug.caja.pies + v3(0.0, 1.0, 0.0);
                for (b, n) in v { let z = &mut self.azar; let g = z.entre(0.0, std::f32::consts::TAU); let k = z.entre(0.5, 4.0); let v = v3(g.cos() * k, 4.0, g.sin() * k); self.echar(b, n, c, v, 2.0); }
            }
        }
        if !self.vida.viva() { return; }
        let v: Vec<usize> = self.objetos.al_alcance(self.jug.caja.pies).collect();
        let mut sono = false;
        for i in v {
            let o = &mut self.objetos.v[i];
            if !self.libre && !self.bolsa.cabe(o.b) { continue; }
            if let Some(r) = &self.remota { o.espera = 0.5; r.pide(crate::protocolo::Pide::Recoge { id: o.id }); continue; }
            let queda = if self.libre { 0 } else { self.bolsa.agregar(o.b, o.n) };
            if queda < o.n { self.objetos.vuelan.push((o.b, o.s.caja.pies + v3(0.0, 0.2, 0.0), 0.0)); sono = true; }
            o.n = queda;
        }
        if sono { self.objetos.v.retain(|o| o.n > 0); let t = self.azar.entre(0.9, 1.5); m.audio.tocar(&son.recoger, Bus::Efectos, 0.35, t); }
    }
    /// Mantener apretado para comer. Devuelve si se está comiendo.
    fn comer(&mut self, m: &Motor, dib: &Dibujante, son: &mut Sonidos, c: Mando, dt: f32) -> bool {
        let b = self.bolsa.actual().unwrap_or(0);
        if self.modo != Modo::Supervivencia { return false; }
        if self.comiendo == 0.0 { if (c.colocar_nuevo || (c.dedo && c.romper_nuevo)) && !self.jug.agachado && vida::comida(b) > 0.0 && self.vida.con_hambre() { self.comiendo = 0.001; self.come_b = b; } else { return false; } }
        // con el dedo basta un toque; con mouse o mando hay que mantener
        if b != self.come_b || !(c.colocar || c.colocar_nuevo || c.dedo) || (c.romper_nuevo && !c.dedo) { self.comiendo = 0.0; return false; }
        let antes = self.comiendo; self.comiendo += dt; self.progreso = 0.0;
        if (antes / 0.2) as i32 != (self.comiendo / 0.2) as i32 && self.comiendo < vida::COMER {
            son.morder(&m.audio, 0.5);
            let col = dib.medios[def(b).lado as usize].vec3(); let p = self.jug.ojo() + self.jug.dir() * 0.45 - v3(0.0, 0.18, 0.0); let d = self.jug.dir();
            self.chispas.estallar(4, &mut self.azar, |z| Particula { p: p + v3(z.entre(-0.08, 0.08), 0.0, z.entre(-0.08, 0.08)), v: d * 0.6 + v3(z.entre(-0.8, 0.8), z.entre(0.4, 1.6), z.entre(-0.8, 0.8)), vida: z.entre(0.3, 0.6), tam: z.entre(0.012, 0.028), c: Color::de_vec3(col * z.entre(0.75, 1.15)), ..Default::default() });
        }
        if self.comiendo >= vida::COMER {
            self.vida.comer(b); self.bolsa.gastar(); self.comiendo = 0.0; m.audio.tocar(&son.comer, Bus::Efectos, 0.5, 1.0);
            if b == CHORIPAN { self.vida.curar(4.0); m.audio.tocar(&son.listo, Bus::Efectos, 0.4, 1.3); self.avisos.push(["¡Quedó filete! Como en las fondas", "Con harto pebre, como corresponde", "Un choripán y se arregla el día"][self.azar.entero(0, 3) as usize].into()); }
        }
        true
    }
    fn mover_mano(&mut self, dt: f32) {
        let b = self.bolsa.actual().unwrap_or(0);
        if b != self.mano_b { if self.mano.abajo() { self.mano_b = b; } else { self.mano.cambiar(); } }
        let v = v2(self.jug.v.x, self.jug.v.z).largo().min(5.0) / 5.0;
        self.mano.mover(dt, self.jug.giro, self.jug.inc, self.jug.paso * 0.3, if self.jug.suelo && !self.jug.vuela && self.asiento.is_none() { v } else { 0.0 });
        self.mano.comer = self.comiendo / vida::COMER;
        self.luz_mano.0 -= dt;
        if self.luz_mano.0 <= 0.0 { let p = self.jug.ojo(); self.luz_mano = (0.3, if self.techado(p) { 0.6 } else { 1.0 }, crate::fauna::foco_en(&self.mundo, p)); for o in &mut self.objetos.v { if (o.s.caja.pies - p).largo() < 26.0 { let q = o.s.caja.pies + v3(0.0, 0.3, 0.0); o.luz = (if crate::objetos::techado(&self.mundo, q) { 0.6 } else { 1.0 }, crate::fauna::foco_en(&self.mundo, q)); } } }
    }
    fn techado(&self, p: Vec3) -> bool { crate::objetos::techado(&self.mundo, p) }
    /// Todo lo que se dibuja como miniatura: lo del suelo, lo que llevan los demás y la mano propia.
    fn miniaturas(&mut self, dib: &mut Dibujante, cam: &Camara) {
        dib.mano.clear();
        if self.menu { return; }
        self.objetos.dibujar(&mut dib.modelos, &mut self.fauna.v, cam, self.jug.caja.pies + v3(0.0, 1.0, 0.0));
        for (a, g, b, l, f) in std::mem::take(&mut self.fauna.manos) {
            let (mo, lam) = dib.modelos.de(b);
            let k = if lam { Mat4::trasladar(v3(0.0, 0.10, -0.16)) * Mat4::rotar_y(-std::f32::consts::FRAC_PI_2) * Mat4::rotar_z(if crate::utiles::util(b).is_some() { -0.15 } else { 0.3 }) } else { Mat4::trasladar(v3(0.0, -0.05, -0.16)) * Mat4::rotar_y(0.78) };
            let e = if lam { 0.62 } else { 0.3 };
            crate::objetos::poner(&mut self.fauna.v, &mo, &(a * k * Mat4::escalar(v3(e, e, e))), &(g * k), l, f);
        }
        if self.vista > 0 || self.dormir > 0.0 || !self.vida.viva() { return; }
        // la luz de la mano viene siempre de atrás, arriba y a la izquierda: así lo que se lleva nunca queda negro al mirar contra el sol
        let (_, l, f) = self.luz_mano;
        if self.mano_b == 0 {
            let a = Mat4::trasladar(v3(0.16, -0.13, -0.10)) * self.mano.brazo() * Mat4::escalar(v3(0.8, 0.9, 0.8)); let g = a;
            let g = quieto(g);
            crate::objetos::caja(&mut dib.mano, v3(0.0, 0.27, 0.0), v3(0.25, 0.22, 0.25), 0xb9805a, crate::fauna::pelo::PIEL, &a, &g, l, f);
            crate::objetos::caja(&mut dib.mano, v3(0.0, 0.13, 0.0), v3(0.27, 0.07, 0.27), 0xf3efe6, crate::fauna::pelo::TELA, &a, &g, l, f);
            crate::objetos::caja(&mut dib.mano, v3(0.0, -0.15, 0.0), v3(0.265, 0.5, 0.265), 0x2c2829, crate::fauna::pelo::TELA, &a, &g, l, f);
            return;
        }
        let (mo, lam) = dib.modelos.de(self.mano_b);
        let a = self.mano.objeto() * if lam { if crate::utiles::util(self.mano_b).is_some() { Mano::lamina() } else { Mano::cosa() } } else if def(self.mano_b).forma == Figura::Mueble || self.mano_b == PELOTA { Mano::cuerpo() } else { Mano::bloque() };
        crate::objetos::poner(&mut dib.mano, &mo, &a, &quieto(a), l, f);
    }
    pub fn dibujar(&mut self, m: &mut Motor, dib: &mut Dibujante, op: &Opciones, cal: Calidad) {
        let cam = self.camara(op);
        let t = m.tamano();
        let j = &self.jug;
        let sentado = self.asiento.is_some();
        self.fauna.verme((self.vista > 0 && !self.menu && self.dormir == 0.0).then(|| (j.a_la_vista() - v3(0.0, if sentado { 0.24 } else { 0.0 }, 0.0), j.giro, j.inc, j.v, j.paso * 1.7, sentado, if self.vida.golpe > 0.4 { 0.1 } else { 0.0 })), self.bolsa.actual().unwrap_or(0), self.mano.avance(), self.bolsa.ropa());
        if let Some(y) = &mut self.fauna.yo { if y.tam != self.jug.tam { y.crecer(self.jug.tam); } }
        self.fauna.armar(&self.mundo, &cam, t.0 as f32 / t.1.max(1) as f32, m.tiempo as f32);
        if let (Some(i), true) = (self.mira, self.progreso > 0.0) {
            let b = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]);
            let (lo, hi) = if def(b).forma == Figura::Mueble { muebles::contorno(muebles::visto(b, |dx, dz| self.mundo.leer(i.celda[0] + dx, i.celda[1], i.celda[2] + dz))) } else { (Vec3::CERO, v3(1.0, 1.0, 1.0)) };
            let o = v3(i.celda[0] as f32, i.celda[1] as f32, i.celda[2] as f32);
            self.fauna.grietas(cam.ojo, o + lo, o + hi, self.progreso);
        }
        self.miniaturas(dib, &cam);
        if !self.menu { let dia = hora(self.hora).dia; let Dibujante { cobre, modelos, ind, .. } = dib; cobre.actualizar(&self.mundo, cam.ojo, dia, self.hora, m.tiempo as f32, modelos, ind); self.plano.preparar(modelos);
            if let (Some(v), Some(c)) = (&self.plano.vista, self.esquina_plano().filter(|_| self.bolsa.actual() == Some(PLANO))) { let o = v3(c[0] as f32, c[1] as f32, c[2] as f32) - cam.ojo; self.fauna.v.extend(v.iter().map(|q| crate::fauna::VSer { p: q.p + o, ..*q })); } }
        dib.cuadro(m.tamano(), &self.mundo, &cam, &crate::dimension::cielo(self.mundo.gen.version, m.tiempo as f32).unwrap_or_else(|| hora(self.hora).nublar(&self.clima)), cal, m.tiempo as f32, self.jug.ojos_en_agua && !self.menu, self.sol_directo, &self.chispas, &self.fauna.v, &self.clima);
        if self.menu { return; }
        // Contorno del bloque apuntado: solo las aristas de las caras que miran a la cámara
        if let Some(i) = self.mira.filter(|_| self.vista < 2).filter(|_| !m.entrada.tactil || m.entrada.con_mando || self.punto.is_some() || !op.gestos) {
            let t = m.tamano();
            let vp = cam.matriz_local(t.0 as f32 / t.1 as f32);
            let s = m.pintor.tamano();
            let o0 = v3(i.celda[0] as f32, i.celda[1] as f32, i.celda[2] as f32) - cam.ojo;
            let b = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]);
            let e = if def(b).forma == Figura::Planta { 0.15 } else { -0.003 };
            let (lo, hi) = if def(b).forma == Figura::Mueble { muebles::contorno(muebles::visto(b, |dx, dz| self.mundo.leer(i.celda[0] + dx, i.celda[1], i.celda[2] + dz))) } else { (Vec3::CERO, v3(1.0, 1.0, 1.0)) };
            let (o, t3) = (o0 + lo, hi - lo);
            let pr = |p: Vec3| { let k = &vp.0; let w = k[3] * p.x + k[7] * p.y + k[11] * p.z + k[15]; let q = vp.punto(p); (w > 0.05).then(|| v2((q.x / w * 0.5 + 0.5) * s.x, (0.5 - q.y / w * 0.5) * s.y)) };
            let esq = |k: usize| o + v3(if k & 1 > 0 { t3.x - e } else { e }, if k & 2 > 0 { t3.y - e } else { e }, if k & 4 > 0 { t3.z - e } else { e });
            let ve = |eje: usize, lado: usize| { let v = [o.x, o.y, o.z][eje]; if lado == 1 { v + [t3.x, t3.y, t3.z][eje] < 0.0 } else { v > 0.0 } };
            for eje in 0..3 { for a in 0..4usize {
                let (u, w) = ((eje + 1) % 3, (eje + 2) % 3);
                let k = (a & 1) << u | (a >> 1) << w;
                if !(ve(u, a & 1) || ve(w, a >> 1)) { continue; }
                if let (Some(p), Some(q)) = (pr(esq(k)), pr(esq(k | 1 << eje))) { m.pintor.linea(p, q, 1.8, Color::rgba(255, 244, 224, 170)); }
            } }
        }
    }
}

/// Saca el corrimiento de una matriz: deja solo lo que gira.
fn quieto(mut m: Mat4) -> Mat4 { m.0[12] = 0.0; m.0[13] = 0.0; m.0[14] = 0.0; m }
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn cargar_respeta_posicion_y_version() {
        let d = std::env::temp_dir().join(format!("nalcaria-p{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("mundo.txt"), "nombre=P\nsemilla=2026\nversion=2\nx=-1345.5\ny=105.5\nz=590.5\n").unwrap();
        let p = Partida::cargar(d.clone());
        assert_eq!((p.jug.caja.pies, p.mundo.gen.version), (v3(-1345.5, 105.5, 590.5), 2));
        let a = p.mundo.gen.aldea_cercana(-1346, 590, 1).unwrap();
        println!("ALDEA {:?} {} {}", a.zona, a.x, a.z);
        assert!(a.contiene(-1346, 590));
        std::fs::write(d.join("mundo.txt"), "nombre=P\nsemilla=2026\n").unwrap();
        assert_eq!(Partida::cargar(d.clone()).mundo.gen.version, 1);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
#[cfg(test)]
mod muestra {
    /// Galería de los circuitos, para mirarlos funcionando: queda guardada en /tmp/dco.
    #[test] #[ignore]
    fn exhibir_cobre() {
        use crate::{bloques::*, escala::Maqueta, genera::*, muebles::{*, F}};
        let r = std::path::PathBuf::from("/tmp/dco/Nalcaria/partidas/mi-mundo"); let _ = std::fs::remove_dir_all(&r); std::fs::create_dir_all(&r).unwrap(); let g = Generador::con_version(2026, 4); let d = r.clone();
        let mut cols: std::collections::HashMap<(i32, i32), Vec<Bloque>> = Default::default(); let mut datos = String::new(); let mut maq = String::new(); let y = 151;
        let mut pon = |x: i32, y: i32, z: i32, b: Bloque| { let c = (x >> 4, z >> 4); let v = cols.entry(c).or_insert_with(|| g.columna(c.0, c.1).b); v[indice((x & 15) as usize, y as usize, (z & 15) as usize)] = b; };
        for x in -4..40 { for z in -14..16 { pon(x, y - 1, z, BALDOSA); } } let sur = (0..4u16).find(|g| frente(*g) == [0, 0, 1]).unwrap(); let este = (0..4u16).find(|g| frente(*g) == [1, 0, 0]).unwrap();
        let mut ajusta = |p: [i32; 3], n: i32, t: &str| datos += &format!("{} {} {} {n} 0 {}\n", p[0], p[1], p[2], t.replace('\n', "\\n"));
        let mut k = 0; for f in [F::Mando, F::Placa, F::Sensor, F::Compuerta, F::Modulo, F::Antena, F::Piston, F::Maquina, F::Parlante, F::Correa, F::Embudo, F::Bateria] { for m in 0..FAMILIAS[f as usize].mats.len() { let (x, z) = ((k % 14) * 2, 8 - k / 14 * 3); k += 1; pon(x, y, z, con_estado(mueble(f, m as u16), sur | if f == F::Mando { OTRA } else { 0 })); } }
        // cables de todos los colores: la mitad con corriente
        for c in 0..7 { for x in 0..5 { pon(30 + x, y, 8 - c * 2, mueble(F::Cable, c as u16)); } if c % 2 == 0 { pon(29, y, 8 - c * 2, mueble(F::Bateria, 0)); } } for h in 1..4 { pon(34, y + h, 9, LADRILLO); pon(34, y + h - 1, 8, mueble(F::Cable, 0)); } pon(34, y, 9, LADRILLO);
        // muro de luces y pantallas
        for x in 0..15 { pon(x, y + 3, -8, mueble(F::Led, 0)); pon(x, y + 4, -8, mueble(F::Bateria, 0)); ajusta([x, y + 4, -8], x + 1, ""); }
        for x in 0..5 { for h in 0..2 { pon(x, y + h, -8, con_estado(mueble(F::Pantalla, 0), sur)); } } ajusta([0, y + 1, -8], 3, "texto:NALCARIA");
        for x in 6..8 { pon(x, y + 1, -8, con_estado(mueble(F::Pantalla, 0), sur)); } ajusta([6, y + 1, -8], 7, "reloj"); for h in 0..2 { pon(9, y + h, -8, con_estado(mueble(F::Pantalla, 0), sur)); } pon(9, y - 1, -8, mueble(F::Bateria, 0)); ajusta([9, y - 1, -8], 11, ""); ajusta([9, y + 1, -8], 1, "barra");
        let mut q = crate::cobre::Dibujo::nuevo(32, 32); for a in 0..32i32 { for b in 0..32i32 { let (u, v) = (a as f32 - 15.5, b as f32 - 15.5); let r = (u * u + v * v).sqrt(); q.cuadros[0][(b * 32 + a) as usize] = if r < 14.0 { if (u.abs() - 5.0).abs() < 2.0 && (v + 4.0).abs() < 3.0 { 8 } else if r > 7.0 && r < 9.5 && v > 2.0 { 1 } else { 3 } } else { 0 }; } } for x in 11..13 { for h in 0..2 { pon(x, y + h, -8, con_estado(mueble(F::Pantalla, 0), sur)); } } ajusta([11, y + 1, -8], 1, &q.texto());
        // maqueta con un circuito andando, y otra con una casita
        let mut v = vec![AIRE; 512]; let mut p = |x: usize, y: usize, z: usize, b: Bloque| v[(y * 8 + z) * 8 + x] = b; for x in 0..8 { for z in 0..8 { p(x, 0, z, TABLAS_ALERCE); } } p(0, 1, 3, mueble(F::Bateria, 0)); for x in 1..4 { p(x, 1, 3, mueble(F::Cable, 1)); } p(4, 1, 3, con_estado(mueble(F::Modulo, 7), este)); for x in 5..7 { p(x, 1, 3, mueble(F::Cable, 2)); } p(7, 1, 3, mueble(F::Led, 0)); p(3, 1, 4, mueble(F::Cable, 1)); p(3, 1, 5, con_estado(mueble(F::Compuerta, 0), sur)); p(3, 1, 6, mueble(F::Led, 0)); p(6, 1, 6, ANTORCHA_O());
        let m = Maqueta::nueva(8, v, Default::default()); maq += &format!("16 {y} 5 {}\n", m.texto()); pon(16, y, 5, crate::escala::mueble_maqueta()); pon(16, y - 1, 5, LADRILLO);
        let mut v = vec![AIRE; 4096]; let mut p = |x: usize, y: usize, z: usize, b: Bloque| v[(y * 16 + z) * 16 + x] = b; for x in 0..16 { for z in 0..16 { p(x, 0, z, PASTO); } } for h in 1..6 { for x in 3..13 { for z in 4..12 { if (x == 3 || x == 12 || z == 4 || z == 11) && !(z == 11 && (7..9).contains(&x) && h < 4) { p(x, h, z, if h == 3 && x % 3 == 2 { VIDRIO } else { ADOBE }); } } } } for k in 0..5 { for x in 2..14 { for z in 3 + k..13 - k { p(x, 6 + k, z, TEJA); } } } let m = Maqueta::nueva(16, v, Default::default()); maq += &format!("19 {y} 5 {}\n", m.texto()); pon(19, y, 5, crate::escala::mueble_maqueta());
        for (c, b) in cols { crate::guardado::guardar_columna(&d, c, &b).unwrap(); } std::fs::write(d.join("circuitos.txt"), datos).unwrap(); std::fs::write(d.join("maquetas.txt"), maq).unwrap();
    }
    #[allow(non_snake_case)] fn ANTORCHA_O() -> crate::bloques::Bloque { crate::muebles::mueble(crate::muebles::F::Aplique, 2) }
    /// Mundo de exhibición para mirar todos los muebles: `cargo test muestra -- --ignored`.
    #[test] #[ignore]
    fn exhibir() {
        use crate::{bloques::*, genera::*, muebles::*};
        let d = std::path::PathBuf::from("/tmp/dch/Nalcaria/partidas/a");
        let g = Generador::con_version(2026, 2);
        let mut cols: std::collections::HashMap<(i32, i32), Vec<Bloque>> = Default::default();
        let (ox, oy, oz) = (0, 150, 0);
        let mut pon = |x: i32, y: i32, z: i32, b: Bloque| { let c = (x >> 4, z >> 4); let v = cols.entry(c).or_insert_with(|| g.columna(c.0, c.1).b); v[indice((x & 15) as usize, y as usize, (z & 15) as usize)] = b; };
        for x in -2..42 { for z in -2..34 { pon(ox + x, oy, oz + z, BALDOSA); } }
        for (i, f) in TODAS.iter().enumerate() {
            let (cx, cz) = ((i % 12) as i32 * 3 + 1, (i / 12) as i32 * 5 + 2);
            let on = i % 2 == 0;
            let b = nuevo(mueble(*f, (i % FAMILIAS[*f as usize].mats.len()) as u16), 0);
            let b = if on && modo(b) != Modo::Conecta { con_estado(b, estado(b) | ACTIVO) } else { b };
            pon(ox + cx, oy + 1, oz + cz, b);
            if let Some(d) = pareja(b) { pon(ox + cx + d[0], oy + 1 + d[1], oz + cz + d[2], con_estado(b, estado(b) | OTRA)); }
            if modo(b) == Modo::Conecta { pon(ox + cx + 1, oy + 1, oz + cz, b); }
            if de_pared(b) { pon(ox + cx, oy + 1, oz + cz + 1, ENCALADO); }
        }
        for (c, b) in cols { crate::guardado::guardar_columna(&d, c, &b).unwrap(); let l = crate::guardado::leer_columna(&d, c); println!("COL {c:?} {:?} {}", l.as_ref().map(|l| l.len()), l.map_or(0, |l| l.iter().filter(|q| def(**q).forma == Figura::Mueble).count())); }
    }
}
