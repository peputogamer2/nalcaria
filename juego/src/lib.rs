//! Nalcaria: un mundo de cubos original inspirado en los paisajes de Chile, sobre el motor Puelche.
#![allow(clippy::too_many_arguments)]
mod aldeas; mod estructuras; mod paquetes; mod clima; mod vecinos; mod teclas; mod bloques; mod dibujo; mod fauna; mod pelotas; mod fuego; mod cobre; mod escala; mod luces; mod planos; mod comandos; mod ingenio; mod taller; mod laminas; pub mod invitar; pub mod anfitrion; mod genera; mod guardado; mod inventario; mod jugador; mod malla; mod mundo; mod partida; mod pantallas; pub mod piel; mod musica; mod sonidos; mod tactil; mod muebles; mod texturas; mod usar; mod actualiza; mod vida; mod utiles; mod enemigos; mod dimension; mod aventura; mod fluidos; mod tronadura; pub mod protocolo; pub mod servidor; mod enlace; mod objetos; mod botin;

use dibujo::*;
use guardado::Ficha;
use partida::Partida;
use puelche::{ejecutar, prelude::*};

puelche::entrada_android!(iniciar);

/// Ajustes del jugador, guardados en `opciones.txt`.
#[derive(Clone)]
pub struct Opciones { pub radio: f32, pub fov: f32, pub sens: f32, pub general: f32, pub musica: f32, pub efectos: f32, pub sombras: bool, pub auto: bool, pub completa: bool, pub suavizar: bool, /// Cuatro muestras por píxel: bordes limpios de lejos.
    pub fino: bool, /// Letras de bloques, o las lisas del motor.
    pub letra: bool, pub balanceo: bool, pub nivel: f32,
    /// Solo con pantalla táctil.
    pub botones: f32, pub zurdo: bool, pub gestos: bool, pub auto_salto: bool, /// Indicaciones del camino en Supervivencia, y si la bolsa se conserva al morir.
    pub indicaciones: bool, /// El fuego se contagia, como en Minecraft.
    pub incendios: bool, pub conserva: bool, pub vuelo_libre: bool, pub cruceta: bool, pub teclas: teclas::Teclas,
    pub brujula: bool, pub fps: bool, pub interfaz: f32, pub invertir: bool, pub rompe: f32, pub opaco: f32, pub brillo: f32, pub resplandor: f32, pub rayos: bool, pub nubes: bool, pub sincronia: bool, pub ambiente: f32, pub botonera: f32, /// Paquete de texturas elegido; vacío es el de fábrica.
    pub paquete: String,
    /// Multijugador: nombre, llave que prueba que ese nombre es tuyo, y servidores guardados.
    pub apodo: String, pub llave: u64, pub servidores: Vec<String>, /// Dirección propia para invitar: un dominio, un túnel o la de una red privada.
    pub direccion: String, pub conectado: bool, /// Mostrar el botón de escribir también en un mundo propio.
    pub charla: bool }
impl Opciones {
    pub fn de_fabrica(movil: bool) -> Opciones {
        Opciones { radio: if movil { 7.0 } else { 12.0 }, fov: if movil { 70.0 } else { 75.0 }, sens: 1.0, general: 0.8, musica: 0.55, efectos: 0.9, sombras: true, auto: true, completa: false, suavizar: true, fino: !movil, letra: true, balanceo: true, nivel: if movil { 0.35 } else { 0.6 }, botones: 1.0, indicaciones: true, incendios: true, conserva: false, zurdo: false, gestos: movil, auto_salto: movil, vuelo_libre: movil, cruceta: false, brujula: true, fps: false, interfaz: 1.0, invertir: false, rompe: 0.27, opaco: 0.8, brillo: 1.0, resplandor: if movil { 0.35 } else { 0.5 }, rayos: true, nubes: true, sincronia: true, ambiente: 0.9, botonera: 0.8, paquete: String::new(), teclas: Default::default(), apodo: String::new(), llave: 0, servidores: vec![], conectado: false, charla: false, direccion: String::new() }
    }
    fn leer(movil: bool) -> Opciones {
        let d = Self::de_fabrica(movil);
        let f = Ficha::leer(&guardado::raiz().join("opciones.txt"));
        let n = |k: &str, d: f32, a: f32, b: f32| { let v: f32 = f.num(k, d); if v.is_finite() { v.clamp(a, b) } else { d } };
        Opciones { radio: n("radio", d.radio, 4.0, 24.0), fov: n("fov", d.fov, 50.0, 110.0), sens: n("sensibilidad", 1.0, 0.1, 3.0), general: n("general", 0.8, 0.0, 1.0), musica: n("musica", 0.55, 0.0, 1.0), efectos: n("efectos", 0.9, 0.0, 1.0),
            sombras: f.num("sombras", true), auto: f.num("automatico", true), completa: f.num("completa", false), suavizar: f.num("suavizar", true), fino: f.num("bordes_finos", d.fino), letra: f.num("letra_bloques", true), balanceo: f.num("balanceo", true), nivel: n("nivel", d.nivel, 0.0, 1.0),
            botones: n("botones", 1.0, 0.8, 1.3), indicaciones: f.num("indicaciones", true), incendios: f.num("incendios", true), conserva: f.num("conservar_bolsa", false), zurdo: f.num("zurdo", false), gestos: f.num("tocar_mundo", d.gestos), cruceta: f.num("cruceta", false), vuelo_libre: f.num("vuelo_libre", d.vuelo_libre), auto_salto: f.num("salto_automatico", d.auto_salto), teclas: f.texto("teclas").map(teclas::Teclas::de_texto).unwrap_or_default(),
            brujula: f.num("brujula", true), fps: f.num("fps", false), interfaz: n("interfaz", 1.0, 0.8, 1.25), invertir: f.num("invertir", false), rompe: n("rompe", 0.27, 0.15, 0.5), opaco: n("opaco", 0.8, 0.3, 1.0), brillo: n("brillo", 1.0, 0.7, 1.5), resplandor: n("resplandor", d.resplandor, 0.0, 1.0), rayos: f.num("rayos", true), nubes: f.num("nubes", true), sincronia: f.num("sincronia", true), ambiente: n("ambiente", 0.9, 0.0, 1.0), botonera: n("botonera", 0.8, 0.0, 1.0), paquete: f.texto("paquete").unwrap_or("").into(),
            apodo: f.texto("apodo").unwrap_or("").into(), servidores: f.texto("servidores").unwrap_or("").split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect(), conectado: false, charla: false, direccion: f.texto("direccion").unwrap_or("").into(),
            llave: match f.num("llave", 0u64) { 0 => { use std::hash::{BuildHasher, Hasher}; std::collections::hash_map::RandomState::new().build_hasher().finish() | 1 } k => k } }
    }
    pub fn guardar(&self) {
        let mut f = Ficha::default();
        for (k, v) in [("radio", self.radio), ("fov", self.fov), ("sensibilidad", self.sens), ("general", self.general), ("musica", self.musica), ("efectos", self.efectos), ("nivel", self.nivel), ("botones", self.botones), ("interfaz", self.interfaz), ("rompe", self.rompe), ("opaco", self.opaco), ("brillo", self.brillo), ("resplandor", self.resplandor), ("ambiente", self.ambiente), ("botonera", self.botonera)] { f.poner(k, v); }
        for (k, v) in [("indicaciones", self.indicaciones), ("incendios", self.incendios), ("conservar_bolsa", self.conserva), ("sombras", self.sombras), ("automatico", self.auto), ("completa", self.completa), ("suavizar", self.suavizar), ("bordes_finos", self.fino), ("letra_bloques", self.letra), ("balanceo", self.balanceo), ("zurdo", self.zurdo), ("tocar_mundo", self.gestos), ("cruceta", self.cruceta), ("vuelo_libre", self.vuelo_libre), ("salto_automatico", self.auto_salto), ("brujula", self.brujula), ("fps", self.fps), ("invertir", self.invertir), ("rayos", self.rayos), ("nubes", self.nubes), ("sincronia", self.sincronia)] { f.poner(k, v); }
        f.poner("teclas", self.teclas.a_texto()); f.poner("apodo", &self.apodo); f.poner("paquete", &self.paquete); f.poner("llave", self.llave); f.poner("servidores", self.servidores.join(",")); f.poner("direccion", self.direccion.trim());
        if let Err(e) = f.guardar(&guardado::raiz().join("opciones.txt")) { eprintln!("No se pudieron guardar las opciones: {e}"); }
    }
    pub fn aplicar(&self, m: &mut Motor) {
        m.audio.volumen_general(self.general);
        m.audio.volumen(Bus::Musica, self.musica);
        for (b, v) in [(Bus::Efectos, self.efectos), (Bus::Ambiente, self.ambiente), (Bus::Interfaz, self.botonera)] { m.audio.volumen(b, v); }
        m.alto_ui = if m.entrada.tactil { 500.0 } else { 720.0 } / self.interfaz; m.ventana.sincronia(self.sincronia);
        if m.ventana.es_completa() != self.completa { m.ventana.pantalla_completa(self.completa); }
        m.rendimiento.automatico = self.auto;
        if !self.auto { m.rendimiento.escala = if m.entrada.tactil { 0.8 } else { 1.0 }; }
    }
    /// Pone la letra elegida: la del paquete de texturas si trae una, la de bloques, o la lisa del motor.
    pub fn poner_letra(&self, m: &mut Motor) -> Result<(), String> {
        if !self.letra { return m.pintor.cambiar_letra(None); }
        let propia = paquetes::abrir(&self.paquete).and_then(|p| p.ok()).and_then(|p| p.buscar("letra.ttf").map(|d| d.to_vec()));
        let Some(d) = propia else { return m.pintor.cambiar_letra(Some(piel::LETRA)) };
        m.pintor.cambiar_letra(Some(&d)).or_else(|e| { m.pintor.cambiar_letra(Some(piel::LETRA))?; Err(e) })
    }
    pub fn calidad(&self, m: &Motor) -> (i32, Calidad) {
        let n = m.rendimiento.nivel;
        if m.entrada.tactil {
            // Celular: horizonte más corto, y la imagen 3D nunca pasa de 1080 líneas aunque la pantalla sea 2K
            let tope = (1080.0 / m.tamano().1.max(1) as f32).min(1.0);
            let r = if self.auto { (4.0 + n * 9.0) as i32 } else { self.radio as i32 };
            return (r, Calidad { escala: m.rendimiento.escala * tope, sombras: self.sombras && (!self.auto || n > 0.4), lado_sombra: if n > 0.75 { 2048 } else { 1024 }, bordes: if !self.suavizar || (self.auto && n <= 0.15) { 0 } else if self.fino { 2 } else { 1 }, nubes: self.nubes && (!self.auto || n > 0.05), rayos: self.rayos && self.resplandor > 0.0, resplandor: if !self.auto || n > 0.3 { self.resplandor } else { 0.0 }, brillo: self.brillo, mano: 0.0 });
        }
        let r = if self.auto { (6.0 + n * 14.0) as i32 } else { self.radio as i32 };
        let s = self.sombras && (!self.auto || n > 0.15);
        (r, Calidad { escala: if self.auto { m.rendimiento.escala } else { 1.0 }, sombras: s, lado_sombra: if self.auto && n < 0.45 { 1024 } else { 2048 }, bordes: if !self.suavizar { 0 } else if self.fino && (!self.auto || n > 0.25) { 2 } else { 1 }, nubes: self.nubes, rayos: self.rayos && self.resplandor > 0.0, resplandor: if !self.auto || n > 0.12 { self.resplandor } else { 0.0 }, brillo: self.brillo, mano: 0.0 })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pantalla { Cofre, Muerte, Novedades, Inicio, Mundos, Nuevo, Opciones, Jugando, Pausa, Inventario, Controles, Creditos, Multi, Chat, Ajuste, Planos, Invitar }

pub struct Vista { semilla: u64, x: f32, z: f32, hora: f32, giro: f32, inc: f32, alto: f32, archivo: String }
pub struct App { pub dib: Dibujante, pub son: sonidos::Sonidos, pub op: Opciones, pub pantalla: Pantalla, pub vuelve: Pantalla, pub partida: Partida, pub form: pantallas::Formulario, pub info: bool, pub aviso: (String, f32), vista: Option<Vista>, pub medir: Option<(f32, u32)>, pub tactil: tactil::Tactil, reloj: Option<std::time::Instant>, pub act: actualiza::Actualizador, pub busca: enlace::Buscador, pub conecta: Option<puelche::red::Espera<(enlace::Enlace, enlace::Bienvenida)>>, /// Servidor propio, abierto desde la pausa.
    pub servidor: Option<servidor::Mango>, /// Invitar a otras casas, mientras la partida esté abierta.
    pub casas: Option<invitar::Casas>, corre: bool, /// Doble toque a «adelante» para correr: hora del último y si sigue corriendo.
    trote: (f32, bool), palanca: Option<usize>, /// Milisegundos de los últimos cuadros, para el gráfico de rendimiento.
    pub cuadros: std::collections::VecDeque<f32> }

impl App {
    pub fn avisar(&mut self, s: impl Into<String>) { self.aviso = (s.into(), 2.6); }
    fn cambiar_vista(&mut self) { if self.pantalla == Pantalla::Jugando { let p = &mut self.partida; p.vista = (p.vista + 1) % 3; self.avisar(["Primera persona", "Tercera persona", "Vista de frente"][self.partida.vista as usize]); } }
    /// Con `VOLCADO=archivo`, deja anotados los controles de la pantalla, para revisar medidas y contraste.
    fn volcar(&mut self, m: &mut Motor) {
        let Some(f) = std::env::var_os("VOLCADO") else { return }; let v = m.interfaz.volcado.replace(vec![]).unwrap_or_default(); let t = m.pintor.tamano();
        if !v.is_empty() && m.cuadros % 20 == 0 { let _ = std::fs::write(f, format!("{{\"pantalla\":[{:.0},{:.0}],\"controles\":[{}]}}", t.x, t.y, v.iter().map(|c| c.json()).collect::<Vec<_>>().join(",\n"))); }
    }
    fn atajos(&mut self, m: &mut Motor) {
        if m.entrada.tactil { return; }
        if self.pantalla == Pantalla::Controles || m.interfaz.escribiendo() { return; }
        let q = |a| self.op.teclas.pulsada(&m.entrada, a);
        let (completa, vista, rend, foto) = (q(teclas::Accion::Completa), q(teclas::Accion::Vista), q(teclas::Accion::Rendimiento), q(teclas::Accion::Captura));
        if completa { self.op.completa = !self.op.completa; self.op.aplicar(m); self.op.guardar(); }
        if vista { self.cambiar_vista(); }
        if rend { self.info = !self.info; }
        if foto {
            let d = guardado::raiz().join("capturas");
            let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            if std::fs::create_dir_all(&d).is_ok() { m.capturar(d.join(format!("nalcaria-{n}.png"))); self.avisar("Captura guardada en la carpeta «capturas»"); }
        }
    }
    /// Va al menú principal guardando lo que haya abierto.
    pub fn al_menu(&mut self, m: &mut Motor) {
        self.partida.guardar();
        if let Some((v, _)) = self.partida.radio.take() { m.audio.detener(v); }
        self.son.callar(&m.audio);
        self.partida = Partida::de_menu(); // al soltarla se despide del servidor
        self.op.conectado = false;
        self.casas = None; if let Some(mut s) = self.servidor.take() { std::thread::sleep(std::time::Duration::from_millis(120)); s.parar(); }
        self.form.mundos = guardado::listar(); self.pantalla = Pantalla::Inicio;
    }
    /// Se une a un servidor. La respuesta llega en `cuadro`.
    pub fn unirse(&mut self, dir: String, clave: String) {
        if self.conecta.is_some() { return; }
        let (n, k) = (self.op.apodo.trim().to_string(), self.op.llave);
        if !protocolo::nombre_valido(&n) { self.avisar("Elige un nombre de 2 a 16 letras o números, sin espacios"); return; }
        self.op.guardar();
        self.conecta = Some(puelche::red::Espera::nueva(move || enlace::conectar(&dir, &n, k, &clave)));
    }
    /// Abre la partida actual para que entren otros, y entra como dueño.
    pub fn abrir_red(&mut self) {
        let Some(d) = self.partida.dir.clone() else { return };
        if !protocolo::nombre_valido(self.op.apodo.trim()) { self.avisar("Primero elige tu nombre en Multijugador, en el menú de inicio"); return; }
        self.partida.guardar();
        let mut a = servidor::Ajustes::en(d);
        a.nombre = self.partida.nombre.clone(); a.modo = self.partida.modo; a.comandos = self.partida.comandos; a.anfitrion = Some(self.op.llave); a.radio = (self.partida.mundo.radio).clamp(6, 10);
        let s = servidor::iniciar(a.clone()).or_else(|_| servidor::iniciar(servidor::Ajustes { puerto: 0, ..a }));
        match s { Err(e) => self.avisar(e), Ok(s) => { let p = s.puerto; self.casas = Some(invitar::Casas::nueva(p, &self.op.direccion)); self.servidor = Some(s); self.unirse(format!("127.0.0.1:{p}"), String::new()); } }
    }
    fn red(&mut self, m: &Motor) {
        if self.pantalla == Pantalla::Multi { self.busca.mirar(m.dt); }
        if let Some(r) = self.conecta.as_ref().and_then(|c| c.lista()) {
            self.conecta = None;
            match r {
                Err(e) => { self.avisar(e); self.aviso.1 = 5.0; if self.partida.dir.is_some() { self.servidor = None; } }
                Ok((e, b)) => { if let Some((v, _)) = self.partida.radio.take() { m.audio.detener(v); } self.partida = Partida::conectada(e, b); self.op.conectado = true; self.pantalla = Pantalla::Jugando; }
            }
        }
        let corte = self.partida.remota.as_ref().and_then(|r| r.cortado.clone());
        if let Some(t) = corte { self.op.conectado = false; self.son.callar(&m.audio); self.partida = Partida::de_menu(); self.servidor = None; self.pantalla = Pantalla::Multi; self.avisar(t); self.aviso.1 = 6.0; }
    }
}

impl Juego for App {
    fn cuadro(&mut self, m: &mut Motor) {
        self.atajos(m);
        self.act.actualizar(m.entrada.tactil, m.entrada.foco, m.dt);
        self.red(m); if let Some(c) = &mut self.casas { c.andar(m.dt); }
        self.cuadros.push_back(m.dt * 1000.0); if self.cuadros.len() > 180 { self.cuadros.pop_front(); }
        self.op.charla = self.partida.comandos && !self.partida.menu;
        let jugando = self.pantalla == Pantalla::Jugando;
        // si al mando se le acaba la pila, el juego espera
        if jugando && self.palanca.is_some_and(|i| !m.entrada.mandos[i].conectado) { self.pantalla = Pantalla::Pausa; self.partida.guardar(); self.avisar("Se desconectó el mando"); }
        self.palanca = m.entrada.con_mando.then(|| m.entrada.cual_mando());
        // perder el foco pausa el juego, para no volver con el personaje en el fondo del mar
        if jugando && !m.entrada.foco && self.vista.is_none() && self.medir.is_none() { self.pantalla = Pantalla::Pausa; }
        let lista = self.partida.lista;
        m.ventana.capturar_mouse(self.pantalla == Pantalla::Jugando && lista && self.vista.is_none() && !m.entrada.tactil);
        let (mut radio, mut cal) = self.op.calidad(m); if !self.partida.menu { cal.mano = self.partida.bolsa.actual().map_or(0.0, |b| bloques::luz(b) as f32 / 15.0); }
        if let Some(r) = &self.partida.remota { radio = radio.min(r.radio); }
        self.partida.mundo.cambiar_radio(if self.partida.menu { radio.min(12) } else { radio });
        if lista && jugando && m.rendimiento.cuadro(m.dt) { self.op.nivel = m.rendimiento.nivel; }
        let activa = self.pantalla == Pantalla::Jugando || self.pantalla == Pantalla::Inventario || matches!(self.pantalla, Pantalla::Cofre | Pantalla::Ajuste | Pantalla::Planos | Pantalla::Chat);
        let mando = if self.pantalla == Pantalla::Jugando && lista { self.mando(m) } else { self.tactil.soltar(); Default::default() };
        self.partida.actualizar(m, &self.dib, &mut self.son, &self.op, mando, activa);
        if self.pantalla == Pantalla::Jugando && self.partida.lista && !self.partida.vida.viva() { self.pantalla = Pantalla::Muerte; }
        for t in std::mem::take(&mut self.partida.avisos) { self.avisar(t); }
        if self.partida.cofre.is_some() && self.pantalla == Pantalla::Jugando { self.pantalla = Pantalla::Cofre; self.form.una = false; }
        if self.pantalla == Pantalla::Jugando && self.partida.ajuste.is_some() { self.pantalla = Pantalla::Ajuste; self.form.obra = Default::default(); }
        if std::mem::take(&mut self.partida.abre_planos) && self.pantalla == Pantalla::Jugando { self.pantalla = Pantalla::Planos; self.form.obra = Default::default(); }
        if std::mem::take(&mut self.partida.taller) && self.pantalla == Pantalla::Jugando { self.abrir_inventario(); }
        if self.partida.creditos && self.pantalla == Pantalla::Jugando { self.partida.creditos = false; self.form.baja = 0.0; self.pantalla = Pantalla::Creditos; }
        if mando.pausa { self.pantalla = Pantalla::Pausa; self.partida.guardar(); }
        if self.pantalla == Pantalla::Jugando && (mando.chat || (!m.entrada.tactil && self.op.teclas.pulsada(&m.entrada, teclas::Accion::Chat))) { self.form.charla.clear(); self.pantalla = Pantalla::Chat; m.interfaz.enfocar("charla"); m.entrada.texto.clear(); }
        if mando.vista { self.cambiar_vista(); }
        if mando.inventario { self.abrir_inventario(); }
        if let Some(v) = &self.vista { let p = &mut self.partida; p.hora = v.hora; let y = p.mundo.superficie(v.x as i32, v.z as i32).max(65) as f32; p.jug.caja.pies = v3(v.x + 0.5, y + v.alto, v.z + 0.5); p.jug.vuela = true; p.jug.v = Vec3::CERO; p.jug.giro = v.giro.to_radians(); p.jug.inc = v.inc.to_radians(); }
        self.partida.dibujar(m, &mut self.dib, &self.op, cal);
        match self.pantalla {
            Pantalla::Jugando if !lista => pantallas::cargando(self, m),
            Pantalla::Jugando => { if self.vista.is_none() { pantallas::hud(self, m); if m.entrada.tactil && !m.entrada.con_mando { self.tactil.dibujar(&mut m.pintor, &self.op, self.partida.jug.vuela, self.partida.libre); } } self.controles(m); }
            Pantalla::Inventario => { pantallas::hud(self, m); pantallas::inventario(self, m); }
            Pantalla::Cofre => { pantallas::hud(self, m); pantallas::inventario(self, m); }
            Pantalla::Ajuste => { pantallas::hud(self, m); taller::ajuste(self, m); }
            Pantalla::Planos => { pantallas::hud(self, m); taller::planos(self, m); }
            Pantalla::Pausa => pantallas::pausa(self, m),
            Pantalla::Invitar => pantallas::invitar(self, m),
            Pantalla::Chat => { pantallas::hud(self, m); pantallas::escribir(self, m); }
            Pantalla::Muerte => pantallas::muerte(self, m),
            Pantalla::Creditos => pantallas::creditos(self, m),
            Pantalla::Opciones => pantallas::opciones(self, m),
            Pantalla::Controles => pantallas::controles(self, m),
            _ => pantallas::inicio(self, m),
        }
        m.interfaz.mando = self.pantalla != Pantalla::Jugando;
        self.volcar(m);
        if self.info { pantallas::info(self, m); }
        pantallas::aviso(self, m);
        if let Some(v) = &self.vista { if lista && self.partida.mundo.estado().1 == 0 { self.form.espera += 1; if self.form.espera == 40 { m.capturar(v.archivo.clone()); } if self.form.espera > 41 { m.salir(); } } }
        if let Some((t, n)) = &mut self.medir { if lista { if *n == 0 { self.reloj = Some(std::time::Instant::now()); } *t = self.reloj.unwrap().elapsed().as_secs_f32(); *n += 1; self.partida.jug.giro += m.dt * 0.3; self.partida.jug.caja.pies.z -= m.dt * 14.0; if *t > 12.0 { let (c, _, b) = self.partida.mundo.estado(); println!("{:.2} fps promedio · {c} columnas · {:.0} MB de mallas · {} triángulos en {} llamadas · {}", *n as f32 / *t, b as f32 / 1e6, self.dib.cuenta.0, self.dib.cuenta.1, m.video); m.salir(); } } }
    }
    fn pausa(&mut self, _m: &mut Motor) { if self.vista.is_none() && self.medir.is_none() { self.partida.guardar(); self.op.guardar(); } }
    fn cerrar(&mut self, _m: &mut Motor) { if self.vista.is_none() && self.medir.is_none() { self.partida.guardar(); self.op.guardar(); } }
}
impl App {
    fn controles(&mut self, m: &mut Motor) {
        if m.entrada.pulsada(Tecla::Escape) || m.entrada.mando().pulsado(BotonMando::Inicio) { self.pantalla = Pantalla::Pausa; self.partida.guardar(); }
        if self.op.teclas.pulsada(&m.entrada, teclas::Accion::Inventario) || m.entrada.mando().pulsado(BotonMando::Y) { self.abrir_inventario(); }
    }
    fn abrir_inventario(&mut self) { self.pantalla = Pantalla::Inventario; self.form.busca.clear(); self.form.una = false; }
    /// Junta teclado, mouse, dedos y mando en una sola orden para el juego.
    fn mando(&mut self, m: &Motor) -> tactil::Mando {
        let p = tactil::de_mando(m.entrada.mando(), &mut self.corre, self.op.sens, m.dt, self.partida.bolsa.mano);
        let mut q = self.sin_mando(m).mas(p); if self.op.invertir { q.mira.y = -q.mira.y; } q
    }
    fn sin_mando(&mut self, m: &Motor) -> tactil::Mando {
        let e = &m.entrada;
        if e.tactil { self.tactil.trato = self.partida.trato(); return self.tactil.leer(e, m.escala(), m.pintor.tamano(), &self.op, self.partida.jug.vuela, self.partida.libre); }
        let s = 0.00262 * self.op.sens;
        use teclas::Accion::*;
        let (baja, nueva) = (|a| self.op.teclas.baja(e, a), |a| self.op.teclas.pulsada(e, a));
        if nueva(Adelante) { self.trote = (self.partida.reloj, self.partida.reloj - self.trote.0 < 0.3); } else if !baja(Adelante) { self.trote.1 = false; }
        let eje = |a, b| baja(b) as i32 as f32 - baja(a) as i32 as f32;
        tactil::Mando { chat: false, punto: None, dedo: false, tratar: false, vuelo_libre: self.op.vuelo_libre, lado: eje(Izquierda, Derecha), frente: eje(Atras, Adelante), salto: baja(Saltar), salto_nuevo: nueva(Saltar), abajo: baja(Agacharse), correr: baja(Correr) || self.trote.1, volar: nueva(Volar),
            mira: e.mov * s, romper: baja(Romper), romper_nuevo: nueva(Romper), colocar: baja(Colocar), colocar_nuevo: nueva(Colocar), tomar: nueva(Tomar), soltar: nueva(Soltar) && !e.baja(Tecla::Control), soltar_todo: nueva(Soltar) && e.baja(Tecla::Control),
            casilla: (0..9).find(|i| e.pulsada(Tecla::TODAS[Tecla::N1 as usize + i])), inventario: false, pausa: false, vista: false }
    }
}

pub fn iniciar() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize| a.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    // nalcaria --vista SEMILLA X Z HORA GIRO INCLINACION ALTO archivo.png   (imagen de un lugar)
    let vista = (a.get(1).map(String::as_str) == Some("--vista") && a.len() >= 10).then(|| Vista { semilla: a[2].parse().unwrap_or(1), x: num(3), z: num(4), hora: num(5), giro: num(6), inc: num(7), alto: num(8), archivo: a[9].clone() });
    let medir = a.get(1).map(String::as_str) == Some("--medir");
    // nalcaria --servidor CARPETA   (sin ventana: para un equipo arrendado)
    if a.get(1).map(String::as_str) == Some("--servidor") { servidor::consola(a.get(2).map_or_else(|| std::path::PathBuf::from("servidor"), std::path::PathBuf::from)); return; }
    let c = Config { titulo: "Nalcaria".into(), sonido: vista.is_none() && !medir, sincronia: !medir && vista.is_none(), ..Default::default() };
    ejecutar(c, |m| {
        let mut op = Opciones::leer(m.entrada.tactil || std::env::var_os("PUELCHE_TACTIL").is_some());
        if std::env::var_os("PUELCHE_TACTIL").is_some() { m.entrada.tactil = true; }
        if m.entrada.tactil { m.alto_ui = 500.0; m.rendimiento.fps_meta = 50.0; m.rendimiento.escala = 0.8; m.rendimiento.escala_min = 0.55; } else { m.rendimiento.escala_min = 0.8; }
        if vista.is_some() { op.auto = false; op.radio = std::env::var("RADIO").ok().and_then(|r| r.parse().ok()).unwrap_or(12.0); op.sombras = true; op.completa = false; }
        if medir { op.auto = false; op.radio = if a.len() > 2 { num(2) } else { 12.0 }; }
        let son = sonidos::Sonidos::nuevos();
        m.interfaz.sonido_clic = Some(son.clic.clone());
        m.interfaz.sonido_encima = Some(son.encima.clone());
        m.audio.musica(Some(son.musica()));
        m.rendimiento.nivel = op.nivel;
        op.aplicar(m); let _ = op.poner_letra(m);
        let mut app = App { dib: { m.interfaz.tema = piel::tema(texturas::T::UiPanel as u32); Dibujante::nuevo(&op.paquete)? }, son, op, pantalla: Pantalla::Inicio, vuelve: Pantalla::Inicio, partida: Partida::de_menu(), form: Default::default(), info: false, aviso: (String::new(), 0.0), vista, medir: medir.then_some((0.0, 0)), tactil: Default::default(), reloj: None, act: Default::default(), busca: Default::default(), conecta: None, servidor: None, casas: None, corre: false, trote: (-9.0, false), palanca: None, cuadros: Default::default() };
        if app.vista.is_none() && !medir { app.act.revisar(); }
        if let Some(v) = &app.vista { app.partida = Partida::nueva(None, "Vista".into(), v.semilla, partida::Modo::Libre); app.partida.clima.fijo = match std::env::var("TIEMPO").as_deref() { Ok("tormenta") => clima::Pronostico::Tormenta, Ok("lluvia") => clima::Pronostico::Lluvia, _ => clima::Pronostico::Despejado }; if let Some(d) = std::env::var("DIM").ok().and_then(|d| d.parse().ok()) { app.partida.cambiar_mundo(d); } app.partida.muestra = std::env::var_os("MUESTRA").is_some(); app.partida.jug.caja.pies = v3(v.x, 100.0, v.z); app.pantalla = Pantalla::Jugando; }
        if medir { app.partida = Partida::nueva(None, "Medir".into(), 11, partida::Modo::Libre); app.partida.jug.caja.pies.y += 25.0; app.partida.jug.vuela = true; app.pantalla = Pantalla::Jugando; }
        Ok(app)
    });
}
