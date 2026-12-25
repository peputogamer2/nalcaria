//! Menús, inventario e indicadores en pantalla.
use crate::{partida::Modo, bloques::*, guardado, inventario::*, partida::Partida, tactil, App, Pantalla};
use puelche::prelude::*;

const COBRE: Color = Color::hex(0xe08a4c);
const CREMA: Color = Color::hex(0xf4ecdc);

pub struct Formulario { pub nombre: String, pub semilla: String, pub modo: Modo, pub dif: crate::vida::Dificultad, pub busca: String, pub baja: f32, pub grupo: usize, pub mundos: Vec<(std::path::PathBuf, guardado::Ficha)>, pub borrar: Option<usize>, pub espera: u32, pub una: bool, pub posible: bool, pub pueblo: bool, /// Control que se está cambiando.
    pub espero: Option<usize>, pub dir: String, pub clave: String, pub charla: String, /// Servidor elegido que pide clave.
    pub pide_clave: Option<String> }
impl Default for Formulario { fn default() -> Self { Formulario { nombre: "Mi mundo".into(), semilla: String::new(), modo: Modo::Libre, dif: Default::default(), busca: String::new(), baja: 0.0, grupo: 0, mundos: vec![], borrar: None, espera: 0, una: false, posible: true, pueblo: false, espero: None, dir: String::new(), clave: String::new(), charla: String::new(), pide_clave: None } } }

fn logo(p: &mut Pintor, c: Vec2, k: f32) {
    // cerros y sol dentro de un sello
    p.circulo(c, 34.0 * k, Color::hex(0x17303a));
    p.circulo(c + v2(9.0, -9.0) * k, 9.0 * k, Color::hex(0xf2c063));
    p.triangulo(c + v2(-27.0, 14.0) * k, c + v2(-6.0, -17.0) * k, c + v2(15.0, 14.0) * k, Color::hex(0x4c8f86));
    p.triangulo(c + v2(-5.0, 14.0) * k, c + v2(11.0, -5.0) * k, c + v2(27.0, 14.0) * k, COBRE);
    p.triangulo(c + v2(-11.0, -9.6) * k, c + v2(-6.0, -17.0) * k, c + v2(-1.0, -9.6) * k, CREMA);
    p.anillo(c, 34.0 * k, 3.0 * k, CREMA);
}
/// Pantalla baja en unidades de interfaz (celular): los menús se aprietan.
fn baja(m: &Motor) -> bool { m.pintor.tamano().y < 640.0 }
/// Cuánto deslizar una lista: rueda del mouse o dedo arrastrando dentro de `z`.
fn desliza(m: &Motor, z: Rect) -> f32 {
    let e = m.escala();
    let rueda = if z.contiene(m.mouse()) { m.entrada.rueda * 52.0 } else { 0.0 };
    rueda + if m.entrada.tactil { m.entrada.deslizar(|p| z.contiene(p / e)).y / e } else { 0.0 }
}
/// Mueve una lista con la rueda, el dedo o la palanca derecha. Con el mando además baja sola para que siempre asome
/// el renglón que sigue. `alto` es el de un renglón, o cero si no hay nada que elegir.
fn lista(m: &mut Motor, baja: &mut f32, z: Rect, alto: f32, tope: f32) {
    let tope = tope.max(0.0);
    let mut d = -desliza(m, z);
    if m.entrada.con_mando { d -= m.entrada.mando().der.y * m.dt * 900.0; }
    *baja = (*baja + d).clamp(0.0, tope);
    let (p, medio) = (m.mouse(), alto / 2.0);
    if !m.entrada.con_mando || alto <= 0.0 || p.x < z.x || p.x > z.derecha() || p.y < z.y - medio + 2.0 || p.y > z.abajo() + medio - 2.0 { return; }
    let (arriba, abajo) = (z.y + medio + 14.0, z.abajo() - medio - 14.0);
    let antes = *baja;
    *baja = (antes + if p.y > abajo { p.y - abajo } else { (p.y - arriba).min(0.0) }).clamp(0.0, tope);
    m.entrada.mouse.y -= (*baja - antes) * m.escala();
}
fn velo(m: &mut Motor, a: f32) { let t = m.pintor.tamano(); m.pintor.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x0a1418).alfa(a)); }

pub fn inicio(a: &mut App, m: &mut Motor) {
    let t = m.pintor.tamano();
    m.pintor.caja(rect(0.0, 0.0, 430.0, t.y), Color::hex(0x0e1c22).alfa(0.80));
    m.pintor.caja(rect(430.0, 0.0, 2.0, t.y), COBRE.alfa(0.9));
    let k = if baja(m) { 44.0 } else { 0.0 };
    logo(&mut m.pintor, v2(88.0, 104.0 - k), 1.0);
    m.pintor.texto_peso("Nalcaria", v2(136.0, 84.0 - k), 30.0, 1.0, CREMA, Alinear::Izquierda);
    m.pintor.texto("Un mundo de cubos del sur del mundo", v2(138.0, 126.0 - k), 8.6, CREMA.alfa(0.7), Alinear::Izquierda);
    let esc = m.entrada.pulsada(Tecla::Escape);
    match a.pantalla {
        Pantalla::Mundos => mundos(a, m),
        Pantalla::Nuevo => nuevo(a, m),
        Pantalla::Novedades => novedades(a, m),
        Pantalla::Multi => multi(a, m),
        _ => {
            let mut u = m.ui();
            if u.boton("Jugar", rect(54.0, 200.0 - k, 322.0, 54.0 + k * 0.2), Estilo::Principal) { a.form.mundos = guardado::listar(); a.pantalla = if a.form.mundos.is_empty() { Pantalla::Nuevo } else { Pantalla::Mundos }; }
            if u.boton("Multijugador", rect(54.0, 266.0 - k * 0.6, 322.0, 48.0), Estilo::Normal) { a.busca.seguir(&a.op.servidores); a.form.baja = 0.0; a.form.pide_clave = None; a.pantalla = Pantalla::Multi; }
            if u.boton("Opciones", rect(54.0, 324.0 - k * 0.6, 156.0, 48.0), Estilo::Normal) { a.vuelve = Pantalla::Inicio; a.pantalla = Pantalla::Opciones; }
            if u.boton("Novedades", rect(220.0, 324.0 - k * 0.6, 156.0, 48.0), Estilo::Normal) { a.form.baja = 0.0; a.pantalla = Pantalla::Novedades; }
            if u.boton("Salir", rect(54.0, 382.0 - k * 0.6, 322.0, 40.0), Estilo::Fantasma) { m.salir(); }
            let teclas: &[(&str, &str)] = if m.entrada.con_mando { &[("Palancas", "caminar y mirar · L3 corre"), ("A · B", "saltar · agacharse"), ("R2 · L2", "romper · colocar o usar"), ("L1 · R1", "cambiar de bloque"), ("Y · X", "inventario · tomar bloque"), ("R3", "cambiar la vista"), ("Arriba", "volar (Libre)")] } else { &[("WASD", "caminar"), ("Espacio", "saltar · dos veces: volar (Libre)"), ("Mayús", "bajar · agacharse"), ("Control", "correr"), ("Clic", "izquierdo rompe, derecho coloca"), ("E", "inventario"), ("F5 · F3", "vista · rendimiento")] };
            // en el celular solo hace falta la del mando, y va a la derecha porque abajo no cabe
            let (x, y0) = if baja(m) { (478.0, 52.0) } else { (58.0, 438.0) };
            if baja(m) && m.entrada.con_mando { m.ui().panel(rect(x - 22.0, y0 - 20.0, 330.0, 206.0)); }
            if !baja(m) || m.entrada.con_mando { for (i, (k, v)) in teclas.iter().enumerate() {
                let y = y0 + i as f32 * 24.0;
                m.pintor.texto_peso(k, v2(x, y), 9.0, 0.5, COBRE, Alinear::Izquierda);
                m.pintor.texto(v, v2(x + 80.0, y), 9.0, CREMA.alfa(0.8), Alinear::Izquierda);
            } }
            m.pintor.texto(concat!("Versión ", env!("CARGO_PKG_VERSION"), " · motor Puelche"), v2(58.0, t.y - 36.0), 8.0, CREMA.alfa(0.45), Alinear::Izquierda);
        }
    }
    if a.pantalla == Pantalla::Inicio { actualizacion(a, m); }
    if esc && a.pantalla != Pantalla::Jugando { a.pantalla = Pantalla::Inicio; a.form.borrar = None; }
}
/// Buscar, guardar y entrar a servidores.
fn multi(a: &mut App, m: &mut Motor) {
    let t = m.pintor.tamano();
    let b = baja(m);
    let (x, w) = (40.0, 350.0);
    let k = if b { 70.0 } else { 0.0 };
    let espera = a.conecta.is_some();
    let mut u = m.ui();
    u.titulo("Multijugador", v2(x, 176.0 - k), 14.0, Alinear::Izquierda);
    u.etiqueta("Tu nombre", v2(x, 208.0 - k), 9.0, Alinear::Izquierda);
    u.campo("apodo", rect(x, 224.0 - k, w, 42.0), &mut a.op.apodo, "Cómo te verán los demás", 16);
    u.etiqueta("Dirección del servidor", v2(x, 280.0 - k), 9.0, Alinear::Izquierda);
    let e = u.campo("dir", rect(x, 296.0 - k, w, 42.0), &mut a.form.dir, "mi-servidor.cl  o  190.20.1.5:25700", 80);
    let dir: String = a.form.dir.trim().replace([',', '\n'], "");
    let entrar = u.boton(if espera { "Conectando…" } else { "Entrar" }, rect(x, 350.0 - k, 200.0, 48.0), Estilo::Principal) || e;
    if u.boton("Guardar", rect(x + 210.0, 350.0 - k, 140.0, 48.0), Estilo::Normal) && !dir.is_empty() && !a.op.servidores.contains(&dir) { a.op.servidores.push(dir.clone()); a.op.guardar(); a.busca.seguir(&a.op.servidores); }
    let col = u.e.tema.apagado;
    u.p.parrafo("¿Arrendaste un servidor? Escribe aquí la dirección que te dieron. Para jugar en la misma casa, abre tu mundo y elige «Abrir a la red» en la pausa: aparecerá al lado.", v2(x, 412.0 - k), 8.8, w, col);
    if u.boton("Volver", rect(x, t.y - 58.0, w, 40.0), Estilo::Fantasma) { a.op.guardar(); a.pantalla = Pantalla::Inicio; }
    if entrar && !dir.is_empty() { a.unirse(dir, String::new()); }
    // lista: los guardados y los de la red de la casa
    let r = rect(462.0, 34.0, (t.x - 496.0).min(620.0), t.y - 68.0);
    let mut u = m.ui();
    u.panel(r);
    u.titulo("Servidores", v2(r.x + 22.0, r.y + 22.0), 13.0, Alinear::Izquierda);
    let mut v: Vec<crate::enlace::Visto> = a.op.servidores.iter().map(|d| a.busca.vistos.iter().find(|q| q.dir == *d).cloned().unwrap_or(crate::enlace::Visto { dir: d.clone(), nombre: d.clone(), hace: 99.0, ..Default::default() })).collect();
    v.extend(a.busca.vistos.iter().filter(|q| q.local && !a.op.servidores.contains(&q.dir)).cloned());
    let zona = rect(r.x + 14.0, r.y + 56.0, r.w - 28.0, r.h - 70.0);
    if v.is_empty() { u.etiqueta("Buscando en la red de tu casa…", zona.centro(), 10.0, Alinear::Centro); }
    lista(m, &mut a.form.baja, zona, 62.0, v.len() as f32 * 70.0 - zona.h);
    m.pintor.recortar(Some(zona));
    let mut va = None;
    for (i, s) in v.iter().enumerate() {
        let q = rect(zona.x, zona.y + i as f32 * 70.0 - a.form.baja, zona.w, 62.0);
        if !q.toca(&zona) { continue; }
        let mut u = m.ui();
        let vale = zona.contiene(u.mouse) || u.en.con_mando;
        let quita = rect(q.derecha() - 88.0, q.y + 16.0, 76.0, 30.0);
        let (enc, c) = if vale && !(s.local) && quita.contiene(u.mouse) { (false, false) } else if vale { u.zona(&format!("srv{i}"), q) } else { (false, false) };
        u.p.caja_redonda(q, 9.0, Color::hex(if enc { 0x2f444f } else { 0x203038 }).alfa(0.95));
        let vivo = s.hace < 7.0;
        u.p.circulo(v2(q.x + 18.0, q.y + 22.0), 5.0, if vivo { Color::hex(0x5fd08a) } else { Color::hex(0x5a666c) });
        u.titulo(&s.nombre, v2(q.x + 34.0, q.y + 14.0), 11.0, Alinear::Izquierda);
        let modo = match s.modo.as_str() { "supervivencia" => "Supervivencia", "exploracion" => "Exploración", _ => "Libre" };
        u.etiqueta(&if vivo { format!("{}/{} jugando · {modo} · {:.0} ms{}{}", s.hay, s.max, s.ms, if s.clave { " · con clave" } else { "" }, if s.mismo { "" } else { " · otra versión" }) } else { "Sin respuesta (igual puedes intentar entrar)".into() }, v2(q.x + 34.0, q.y + 38.0), 8.4, Alinear::Izquierda);
        if !s.local && vale && u.boton("Quitar", quita, Estilo::Fantasma) { a.op.servidores.retain(|d| *d != s.dir); a.op.guardar(); a.busca.seguir(&a.op.servidores); break; }
        if c && !espera { va = Some(s.clone()); }
    }
    m.pintor.recortar(None);
    if let Some(s) = va { if s.clave { a.form.clave.clear(); a.form.pide_clave = Some(s.dir); } else { a.unirse(s.dir, String::new()); } }
    if let Some(d) = a.form.pide_clave.clone() {
        velo(m, 0.6);
        let c = rect(t.x / 2.0 - 190.0, t.y * 0.36 - 90.0, 380.0, 190.0);
        let mut u = m.ui();
        u.panel(c); u.titulo("Este servidor pide una clave", v2(t.x / 2.0, c.y + 26.0), 12.0, Alinear::Centro);
        let ok = u.campo("clave", rect(c.x + 30.0, c.y + 60.0, 320.0, 42.0), &mut a.form.clave, "Clave", 40);
        let si = u.boton("Entrar", rect(c.x + 30.0, c.y + 122.0, 200.0, 46.0), Estilo::Principal) || ok;
        if u.boton("Cancelar", rect(c.x + 240.0, c.y + 122.0, 110.0, 46.0), Estilo::Fantasma) { a.form.pide_clave = None; }
        if si { a.form.pide_clave = None; let k = a.form.clave.clone(); a.unirse(d, k); }
    }
}
/// Caja para escribir en el chat, con lo último que se dijo.
pub fn escribir(a: &mut App, m: &mut Motor) {
    let t = m.pintor.tamano();
    let tac = m.entrada.tactil;
    let r = if tac { rect(t.x * 0.5 - 230.0, 74.0, 380.0, 42.0) } else { rect(20.0, t.y - 58.0, (t.x * 0.5).min(620.0), 42.0) };
    let ok = m.ui().campo("charla", r, &mut a.form.charla, "Escribe y aprieta Entrar · /ayuda muestra las órdenes", 200);
    let manda = ok || (tac && m.ui().boton("Enviar", rect(r.derecha() + 8.0, r.y, 92.0, 42.0), Estilo::Principal));
    let cierra = m.entrada.pulsada(Tecla::Escape) || (tac && m.ui().boton("Cerrar", rect(r.derecha() + 8.0, r.y + 48.0, 92.0, 38.0), Estilo::Fantasma));
    if manda { let s = a.form.charla.trim().to_string(); if !s.is_empty() { if let Some(r) = &a.partida.remota { r.pide(crate::protocolo::Pide::Chat { t: s }); } } }
    if manda || cierra || a.partida.remota.is_none() { m.interfaz.soltar_foco(); a.pantalla = Pantalla::Jugando; }
}
/// Nombres sobre los jugadores, mensajes del chat y lista de conectados.
fn compania(a: &App, m: &mut Motor) {
    let Some(r) = &a.partida.remota else { return };
    let t = m.pintor.tamano();
    let cam = a.partida.camara(&a.op);
    let vp = cam.matriz_local(t.x / t.y);
    let g = &mut m.pintor;
    for o in &a.partida.fauna.otros {
        if o.dentro { continue; }
        let p = o.p + v3(0.0, if o.agachado() { 1.75 } else { 2.05 }, 0.0) - cam.ojo;
        let d = p.largo();
        // agachado, el nombre se ve solo de cerca
        if d > if o.agachado() { 10.0 } else { 56.0 } { continue; }
        let k = &vp.0; let w = k[3] * p.x + k[7] * p.y + k[11] * p.z + k[15];
        if w < 0.1 { continue; }
        let q = vp.punto(p); let c = v2((q.x / w * 0.5 + 0.5) * t.x, (0.5 - q.y / w * 0.5) * t.y);
        let n = r.nombre(o.id & !(1 << 31));
        let z = (13.0 - d * 0.12).clamp(8.0, 12.0);
        let an = g.fuente.medir(n, z) + 16.0;
        g.caja_redonda(rect(c.x - an / 2.0, c.y - 20.0, an, 20.0), 6.0, Color::hex(0x101d23).alfa(0.55)); g.texto_peso(n, v2(c.x, c.y - 15.0), z, 0.5, CREMA, Alinear::Centro);
        if o.vida < 20.0 { g.caja_redonda(rect(c.x - 20.0, c.y + 2.0, 40.0, 3.0), 1.5, Color::hex(0x3a2a30)); g.caja_redonda(rect(c.x - 20.0, c.y + 2.0, (40.0 * o.vida / 20.0).max(3.0), 3.0), 1.5, Color::hex(0xd8405a)); }
    }
    let abierto = a.pantalla == Pantalla::Chat;
    let tac = m.entrada.tactil;
    let g = &mut m.pintor;
    let (x, mut y) = if tac { (14.0, t.y * 0.40) } else { (22.0, t.y - if abierto { 82.0 } else { 120.0 }) };
    for (s, edad) in r.chat.iter().rev().take(if abierto { 14 } else { 6 }) {
        let k = if abierto { 1.0 } else { (9.0 - edad).clamp(0.0, 1.0) };
        if k <= 0.0 { break; }
        let w = g.fuente.medir(s, 9.4).min(t.x * 0.6) + 16.0;
        g.caja_redonda(rect(x - 8.0, y - 5.0, w, 21.0), 5.0, Color::hex(0x101d23).alfa(0.55 * k)); g.texto(s, v2(x, y), 9.4, CREMA.alfa(k), Alinear::Izquierda);
        y -= 23.0;
    }
    if m.entrada.baja(Tecla::Tab) { let h = 44.0 + r.gente.len() as f32 * 22.0; let c = rect(t.x / 2.0 - 150.0, 110.0, 300.0, h); g.caja_redonda(c, 12.0, Color::hex(0x101d23).alfa(0.86)); g.texto_peso(&r.servidor, v2(t.x / 2.0, c.y + 12.0), 10.0, 0.7, COBRE, Alinear::Centro); for (i, (id, n)) in r.gente.iter().enumerate() { g.texto(n, v2(t.x / 2.0, c.y + 36.0 + i as f32 * 22.0), 9.6, if *id == r.id { COBRE } else { CREMA }, Alinear::Centro); } }
}
fn mundos(a: &mut App, m: &mut Motor) {
    let alto = m.pintor.tamano().y;
    let (x, w) = (40.0, 350.0);
    let k = if baja(m) { 68.0 } else { 0.0 };
    m.ui().titulo("Tus mundos", v2(x, 176.0 - k), 14.0, Alinear::Izquierda);
    let zona = rect(x - 8.0, 204.0 - k, w + 16.0, alto - 204.0 + k - if k > 0.0 { 76.0 } else { 140.0 });
    let n = a.form.mundos.len() as f32;
    lista(m, &mut a.form.baja, zona, 68.0, n * 78.0 - zona.h);
    m.pintor.recortar(Some(zona));
    let mut entrar = None;
    for i in 0..a.form.mundos.len() {
        let r = rect(x, zona.y + 4.0 + i as f32 * 78.0 - a.form.baja, w, 68.0);
        if !r.toca(&zona) { continue; }
        let f = a.form.mundos[i].1.clone();
        let mut u = m.ui();
        let vale = zona.contiene(u.mouse) || u.en.con_mando;
        let borra = a.form.borrar == Some(i);
        let quita = rect(r.derecha() - 92.0, r.y + 19.0, 80.0, 30.0);
        let (s, c) = if vale && !quita.contiene(u.mouse) { u.zona(&format!("mundo{i}"), r) } else { if vale { u.parada(r); } (false, false) };
        u.p.caja_redonda(r, 9.0, Color::hex(if s { 0x2f444f } else { 0x203038 }).alfa(0.95));
        u.titulo(f.texto("nombre").unwrap_or("Mundo"), v2(r.x + 16.0, r.y + 16.0), 11.5, Alinear::Izquierda);
        let min = f.num("jugado", 0.0f32) as i32 / 60;
        u.etiqueta(&format!("{} · {} h {:02} min", Modo::de(&f).nombre(), min / 60, min % 60), v2(r.x + 16.0, r.y + 42.0), 8.4, Alinear::Izquierda);
        if vale && u.boton(if borra { "¿Seguro?" } else { "Borrar" }, quita, if borra { Estilo::Peligro } else { Estilo::Fantasma }) {
            if borra { let p = a.form.mundos[i].0.clone(); if let Err(e) = std::fs::remove_dir_all(&p) { a.avisar(format!("No se pudo borrar: {e}")); } a.form.mundos = guardado::listar(); a.form.borrar = None; break; }
            a.form.borrar = Some(i);
        }
        if c { entrar = Some(a.form.mundos[i].0.clone()); }
    }
    m.pintor.recortar(None);
    let mut u = m.ui();
    let (r1, r2) = if k > 0.0 { (rect(x, alto - 64.0, 236.0, 48.0), rect(x + 246.0, alto - 64.0, 104.0, 48.0)) } else { (rect(x, alto - 122.0, w, 46.0), rect(x, alto - 68.0, w, 40.0)) };
    if u.boton("Crear un mundo nuevo", r1, Estilo::Principal) { a.pantalla = Pantalla::Nuevo; a.form.borrar = None; }
    if u.boton("Volver", r2, Estilo::Fantasma) { a.pantalla = Pantalla::Inicio; a.form.borrar = None; }
    if let Some(d) = entrar { a.partida = Partida::cargar(d); a.pantalla = Pantalla::Jugando; }
}
fn nuevo(a: &mut App, m: &mut Motor) {
    let (x, w) = (40.0, 350.0);
    let b = baja(m);
    let y = |alto: f32, bajo: f32| if b { bajo } else { alto };
    let mut u = m.ui();
    u.titulo("Mundo nuevo", v2(x, y(176.0, 104.0)), 14.0, Alinear::Izquierda);
    u.etiqueta("Nombre", v2(x, y(212.0, 130.0)), 9.0, Alinear::Izquierda);
    let e1 = u.campo("nombre", rect(x, y(230.0, 144.0), w, 42.0), &mut a.form.nombre, "Mi mundo", 24);
    u.etiqueta("Semilla (opcional)", v2(x, y(290.0, 196.0)), 9.0, Alinear::Izquierda);
    let e2 = u.campo("semilla", rect(x, y(308.0, 210.0), w, 42.0), &mut a.form.semilla, "Vacía = al azar", 24);
    // tres modos lado a lado, con su explicación abajo; en Supervivencia, además la dificultad
    let sup = a.form.modo == Modo::Supervivencia;
    let ficha = |u: &mut Ui, n: &str, r: Rect, si: bool, tam: f32| { let (s, c) = u.zona(n, r); u.p.caja_redonda(r, 9.0, Color::hex(if s { 0x2f444f } else { 0x203038 }).alfa(0.95)); if si { u.p.borde(r, 9.0, 2.0, COBRE); } u.titulo(n, v2(r.x + r.w / 2.0, r.y + r.h / 2.0 - tam * 0.5), tam, Alinear::Centro); c };
    for (i, l) in [Modo::Libre, Modo::Exploracion, Modo::Supervivencia].into_iter().enumerate() { let si = a.form.modo == l; if ficha(&mut u, l.nombre(), rect(x + i as f32 * 118.6, y(364.0, 260.0), 112.8, y(46.0, 36.0)), si, 9.0) { a.form.modo = l; } }
    if sup { for (i, d) in crate::vida::Dificultad::TODAS.into_iter().enumerate() { let si = a.form.dif == d; if ficha(&mut u, d.nombre(), rect(x + i as f32 * 71.0, y(418.0, 302.0), 66.0, y(34.0, 32.0)), si, 7.2) { a.form.dif = d; } } }
    let t = match a.form.modo { Modo::Libre => "Todos los bloques sin límite, y puedes volar. Para construir lo que quieras.", Modo::Exploracion => "Sin volar: junta materiales y fabrica en el taller. Nada te hace daño.", Modo::Supervivencia => a.form.dif.dato() };
    let col = u.e.tema.apagado;
    u.p.parrafo(t, v2(x, if sup { y(460.0, 340.0) } else { y(424.0, 308.0) }), 8.6, w, col);
    u.interruptor("Empezar en un pueblo", rect(x, y(490.0, 374.0), w, 28.0), &mut a.form.pueblo);
    let crear = u.boton("Crear y jugar", if b { rect(x, 414.0, 236.0, 50.0) } else { rect(x, 526.0, w, 50.0) }, Estilo::Principal) || e1 || e2;
    if u.boton("Volver", if b { rect(x + 246.0, 414.0, 104.0, 50.0) } else { rect(x, 586.0, w, 40.0) }, Estilo::Fantasma) { a.pantalla = if a.form.mundos.is_empty() { Pantalla::Inicio } else { Pantalla::Mundos }; }
    if crear {
        let s = a.form.semilla.trim();
        let ahora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        let semilla = if s.is_empty() { revolver(ahora) % 1_000_000_000 } else { s.parse::<u64>().unwrap_or_else(|_| s.bytes().fold(7, |h, b| revolver(h ^ b as u64)) % 1_000_000_000) };
        let nombre = if a.form.nombre.trim().is_empty() { "Mi mundo".to_string() } else { a.form.nombre.trim().to_string() };
        // la carpeta usa solo letras seguras; el nombre real va dentro de la ficha
        let base: String = nombre.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let mut d = guardado::partidas().join(&base);
        let mut n = 2;
        while d.exists() { d = guardado::partidas().join(format!("{base}-{n}")); n += 1; }
        a.partida = Partida::nueva(Some(d), nombre, semilla, a.form.modo); a.partida.dif = a.form.dif;
        if !a.form.pueblo { let v = a.partida.mundo.gen.inicio_libre(); a.partida.jug.caja.pies = v; a.partida.inicio = v; }
        a.partida.guardar();
        m.interfaz.soltar_foco();
        a.form.nombre = "Mi mundo".into(); a.form.semilla.clear();
        a.pantalla = Pantalla::Jugando;
    }
}
/// Tarjeta con la versión nueva, abajo a la derecha del menú.
fn actualizacion(a: &mut App, m: &mut Motor) {
    let Some(v) = a.act.nuevas.first() else { return };
    let (n, t, tactil) = (v.numero().to_string(), m.pintor.tamano(), m.entrada.tactil);
    let r = rect(t.x - 390.0, t.y - 142.0, 362.0, 114.0);
    m.ui().panel(r);
    m.pintor.texto_peso(&format!("Hay una versión nueva: {n}"), v2(r.x + 20.0, r.y + 20.0), 11.5, 0.6, CREMA, Alinear::Izquierda);
    if !tactil { m.pintor.texto("Abre el launcher para actualizar", v2(r.x + 20.0, r.y + 48.0), 9.0, CREMA.alfa(0.7), Alinear::Izquierda); }
    else if let Some(k) = a.act.avance() { let b = rect(r.x + 20.0, r.y + 62.0, r.w - 40.0, 10.0); m.pintor.caja_redonda(b, 5.0, CREMA.alfa(0.15)); m.pintor.caja_redonda(rect(b.x, b.y, (b.w * k).max(10.0), b.h), 5.0, COBRE); m.pintor.texto(&format!("Descargando {:.0} %", k * 100.0), v2(b.x, b.y + 18.0), 8.4, CREMA.alfa(0.7), Alinear::Izquierda); }
    else { let y = if a.act.aviso.is_empty() { 50.0 } else { m.pintor.texto(&a.act.aviso, v2(r.x + 20.0, r.y + 40.0), 8.2, COBRE, Alinear::Izquierda); 60.0 }; if m.ui().boton(if a.act.lista() && a.act.directa() { "Reiniciar y listo" } else { "Actualizar" }, rect(r.x + 20.0, r.y + y, 158.0, 44.0), Estilo::Principal) { a.act.instalar(); } }
    if (!tactil || a.act.avance().is_none()) && m.ui().boton("Ver novedades", if tactil { rect(r.x + 188.0, r.y + if a.act.aviso.is_empty() { 50.0 } else { 60.0 }, 154.0, 44.0) } else { rect(r.x + 20.0, r.y + 68.0, 160.0, 34.0) }, Estilo::Normal) { a.form.baja = 0.0; a.pantalla = Pantalla::Novedades; }
}
/// Novedades de cada versión, tomadas de `NOVEDADES.md`.
fn novedades(a: &mut App, m: &mut Motor) {
    let t = m.pintor.tamano();
    let r = rect(460.0, 24.0, (t.x - 490.0).min(620.0), t.y - 48.0);
    m.ui().panel(r);
    m.ui().titulo("Novedades", v2(r.x + 28.0, r.y + 24.0), 16.0, Alinear::Izquierda);
    let z = rect(r.x + 20.0, r.y + 58.0, r.w - 40.0, r.h - 78.0);
    if m.entrada.con_mando { a.form.baja -= m.entrada.mando().der.y * m.dt * 900.0; }
    a.form.baja -= desliza(m, z);
    m.pintor.recortar(Some(z));
    let (mut y, w) = (z.y + 4.0 - a.form.baja, z.w - 34.0);
    let nuevas: String = a.act.nuevas.iter().map(|v| format!("# {} · disponible\n{}\n\n", v.numero(), v.notas)).collect();
    for l in nuevas.lines().chain(include_str!("../../NOVEDADES.md").lines()) {
        if let Some(v) = l.strip_prefix("# ") { m.pintor.texto_peso(&format!("Versión {v}"), v2(z.x + 8.0, y + 6.0), 12.5, 0.6, COBRE, Alinear::Izquierda); y += 32.0; }
        else if let Some(x) = l.strip_prefix("- ") { m.pintor.circulo(v2(z.x + 13.0, y + 5.0), 2.4, COBRE); y += m.pintor.parrafo(x, v2(z.x + 26.0, y), 9.4, w, CREMA) + 7.0; }
        else { y += 12.0; }
    }
    m.pintor.recortar(None);
    a.form.baja = a.form.baja.clamp(0.0, (y + a.form.baja - z.y - z.h).max(0.0));
    if m.ui().boton("Volver", rect(54.0, 170.0, 322.0, 50.0), Estilo::Principal) { a.pantalla = Pantalla::Inicio; }
}
pub fn muerte(a: &mut App, m: &mut Motor) {
    velo(m, 0.62);
    let c = m.pintor.tamano() / 2.0;
    m.pintor.texto_peso(a.partida.vida.causa, c - v2(0.0, 96.0), 22.0, 0.8, CREMA, Alinear::Centro);
    m.pintor.texto(if a.op.conserva { "Tu bolsa sigue contigo" } else { "Tus cosas quedaron donde caíste: tienes cinco minutos para ir a buscarlas" }, c - v2(0.0, 52.0), 10.0, CREMA.alfa(0.75), Alinear::Centro);
    if a.partida.dif == crate::vida::Dificultad::Hardcore {
        m.pintor.texto("Era tu única vida en este mundo", c - v2(0.0, 32.0), 10.0, COBRE, Alinear::Centro);
        if m.ui().boton("Recorrerlo volando", rect(c.x - 150.0, c.y - 6.0, 300.0, 52.0), Estilo::Principal) { a.partida.fantasma(); a.pantalla = Pantalla::Jugando; }
        if m.ui().boton("Salir al inicio", rect(c.x - 150.0, c.y + 58.0, 300.0, 44.0), Estilo::Normal) { a.partida.fantasma(); a.al_menu(m); }
        return;
    }
    if m.ui().boton("Volver al pueblo", rect(c.x - 150.0, c.y - 18.0, 300.0, 52.0), Estilo::Principal) { a.partida.revivir(); a.pantalla = Pantalla::Jugando; }
    if m.ui().boton("Guardar y salir al inicio", rect(c.x - 150.0, c.y + 46.0, 300.0, 44.0), Estilo::Normal) { a.partida.revivir(); a.al_menu(m); }
}
/// Final del juego: aparece al vencer a Cai Cai Vilú.
pub fn creditos(a: &mut App, m: &mut Motor) {
    velo(m, 0.88);
    let t = m.pintor.tamano();
    a.form.baja += m.dt * 26.0;
    let horas = a.partida.reloj / 3600.0;
    let l: Vec<(String, f32, Color)> = [("Las aguas bajaron", 26.0, CREMA), ("", 14.0, CREMA), ("Cai Cai Vilú volvió a dormir al fondo del mar,", 11.0, CREMA), ("y por primera vez en siglos la niebla dejó ver la ciudad.", 11.0, CREMA), ("Los guardias soltaron las lanzas. Nadie supo qué decir.", 11.0, CREMA), ("Así que alguien puso la tetera.", 11.0, COBRE), ("", 24.0, CREMA), ("NALCARIA", 22.0, COBRE), ("Un juego de Mateo Zapata", 12.0, CREMA), ("Hecho con el motor Puelche", 11.0, CREMA), ("Sonidos y parte de la música: gente que los regaló en Freesound (CC0)", 9.5, CREMA), ("", 14.0, CREMA), ("Inspirado en relatos de los pueblos mapuche, huilliche,", 9.5, CREMA), ("aymara, lickanantay y aónikenk, y en la mitología de Chiloé", 9.5, CREMA), ("", 14.0, CREMA)].into_iter().map(|(s, k, c)| (s.to_string(), k, c)).chain([(format!("Jugaste {:.0} h {:.0} min en «{}»", horas.floor(), horas.fract() * 60.0, a.partida.nombre), 10.0, CREMA), (String::new(), 14.0, CREMA), ("El mundo sigue siendo tuyo".into(), 13.0, COBRE)]).collect();
    let alto: f32 = l.iter().map(|q| q.1 * 2.3).sum();
    let mut y = (t.y * 0.8 - a.form.baja).max(t.y * 0.46 - alto / 2.0);
    for (s, k, c) in &l { if y > -40.0 && y < t.y { let f = ((t.y - y) / 90.0).clamp(0.0, 1.0); m.pintor.texto_peso(s, v2(t.x / 2.0, y), *k, if *k > 12.0 { 0.8 } else { 0.3 }, c.alfa(f), Alinear::Centro); } y += k * 2.3; }
    if m.ui().boton("Seguir jugando", rect(t.x / 2.0 - 110.0, t.y - 62.0, 220.0, 44.0), Estilo::Principal) || m.entrada.pulsada(Tecla::Escape) { a.pantalla = Pantalla::Jugando; }
}
/// Corazón propio: dos lóbulos y punta, con brillo. `lleno` de 0 a 1.
fn corazon(g: &mut Pintor, c: Vec2, r: f32, lleno: f32) {
    let f = |g: &mut Pintor, r: f32, k: Color| { g.circulo(c + v2(-r * 0.42, -r * 0.22), r * 0.52, k); g.circulo(c + v2(r * 0.42, -r * 0.22), r * 0.52, k); g.triangulo(c + v2(-r * 0.89, 0.02 * r), c + v2(r * 0.89, 0.02 * r), c + v2(0.0, r * 0.95), k); };
    f(g, r * 1.18, Color::hex(0x0c1519).alfa(0.75));
    f(g, r, Color::hex(0x3a2a30));
    if lleno > 0.0 { f(g, r * if lleno < 1.0 { 0.66 } else { 1.0 }, Color::hex(0xd8405a)); g.circulo(c + v2(-r * 0.45, -r * 0.35), r * 0.16, Color::hex(0xffb8c0)); }
}
/// Empanada: media luna dorada con su repulgue.
fn empanada(g: &mut Pintor, c: Vec2, r: f32, lleno: f32) {
    let f = |g: &mut Pintor, r: f32, k: Color, b: Color| { let n = 9; let p = |i: i32| { let a = std::f32::consts::PI * i as f32 / n as f32; c + v2(a.cos() * r, r * 0.45 - a.sin() * r * 1.05) }; for i in 0..n { g.triangulo(c + v2(0.0, r * 0.45), p(i + 1), p(i), k); } for i in 0..=n { g.circulo(p(i), r * 0.17, b); } };
    f(g, r * 1.12, Color::hex(0x0c1519).alfa(0.75), Color::hex(0x0c1519).alfa(0.75));
    f(g, r, Color::hex(0x3a3128), Color::hex(0x3a3128));
    if lleno > 0.0 { let k = if lleno < 1.0 { 0.62 } else { 1.0 }; f(g, r * k, Color::hex(0xeebb6a), Color::hex(0xc98438)); }
}
pub fn cargando(a: &mut App, m: &mut Motor) {
    velo(m, 1.0);
    let t = m.pintor.tamano();
    let k = a.partida.mundo.avance(a.partida.jug.caja.pies, 3);
    let c = v2(t.x / 2.0, t.y / 2.0);
    logo(&mut m.pintor, c - v2(0.0, 70.0), 1.6);
    m.pintor.texto_peso("Levantando la cordillera…", c + v2(0.0, 18.0), 13.0, 0.6, CREMA, Alinear::Centro);
    m.pintor.caja_redonda(rect(c.x - 160.0, c.y + 52.0, 320.0, 8.0), 4.0, Color::hex(0x2a3a44));
    m.pintor.caja_redonda(rect(c.x - 160.0, c.y + 52.0, (320.0 * k).max(8.0), 8.0), 4.0, COBRE);
}
fn casilla(a: &App, p: &mut Pintor, r: Rect, q: Pila, encima: bool, elegido: bool, cuenta: bool) {
    p.caja_redonda(r, 8.0, Color::hex(if encima { 0x3b515d } else { 0x1d2b32 }).alfa(if encima { 0.95 } else { 0.78 }));
    if let Some((b, n)) = q {
        a.dib.icono(p, b, r.centro() - v2(0.0, 1.0), r.w * 0.36, 1.0);
        if crate::utiles::se_gasta(b) { if n < 99 { let k = n as f32 / 99.0; let q = rect(r.x + 7.0, r.abajo() - 8.0, r.w - 14.0, 3.6); p.caja_redonda(q, 1.8, Color::hex(0x0c1519)); p.caja_redonda(rect(q.x, q.y, (q.w * k).max(3.6), q.h), 1.8, Color::de_vec3(v3(0.90, 0.22, 0.20).mezcla(v3(0.36, 0.82, 0.42), k))); } }
        else if cuenta && n > 1 { let s = n.to_string(); p.texto_peso(&s, v2(r.derecha() - 4.2, r.abajo() - 12.8), 8.2, 1.6, Color::hex(0x0c1519), Alinear::Derecha); p.texto_peso(&s, v2(r.derecha() - 5.0, r.abajo() - 13.6), 8.2, 0.7, CREMA, Alinear::Derecha); }
    }
    if elegido { p.borde(r.crecer(2.5), 10.0, 2.5, COBRE); }
}
pub fn hud(a: &mut App, m: &mut Motor) {
    if matches!(a.pantalla, Pantalla::Jugando | Pantalla::Chat) { compania(a, m); }
    let t = m.pintor.tamano();
    let p = &a.partida;
    let g = &mut m.pintor;
    let c = t / 2.0;
    if p.destello > 0.0 { g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0xfff4dc).alfa(p.destello.min(1.0))); }
    if a.pantalla == Pantalla::Jugando {
        // tocando el mundo no hace falta mira: el avance sigue al dedo
        let gestos = m.entrada.tactil && a.op.gestos && !m.entrada.con_mando;
        if gestos { a.tactil.cursor(g, 0.0); }
        let c0 = c;
        if !gestos && p.vista < 2 { g.anillo(c, 6.5, 3.0, Color::rgba(0, 0, 0, 70)); g.anillo(c, 5.5, 1.4, CREMA.alfa(0.85)); g.circulo(c, 1.4, CREMA); }
        let c = c0;
        if let Some((n, d)) = &p.ficha { let w = g.fuente.medir(n, 11.0).max(g.fuente.medir(d, 8.6)) + 28.0; let r = rect(c.x - w / 2.0, c.y + 34.0, w, if d.is_empty() { 28.0 } else { 46.0 }); g.caja_redonda(r, 9.0, Color::hex(0x101d23).alfa(0.72)); g.texto_peso(n, v2(c.x, r.y + 9.0), 11.0, 0.6, COBRE, Alinear::Centro); g.texto(d, v2(c.x, r.y + 28.0), 8.6, CREMA.alfa(0.9), Alinear::Centro); }
        if p.quema > 0.0 { let k = (p.quema * 2.0).min(1.0); g.degradado(rect(0.0, 0.0, t.x, t.y), Color::hex(0xff6a1a).alfa(0.25 * k), Color::hex(0xff3a0a).alfa(0.6 * k)); }
    }
    // Brújula con el bioma
    let r = rect(c.x - 130.0, if m.entrada.tactil { 6.0 } else { 14.0 }, 260.0, 44.0);
    g.caja_redonda(r, 12.0, Color::hex(0x101d23).alfa(0.62));
    let grados = p.jug.giro.to_degrees();
    for (i, n) in ["N", "NE", "E", "SE", "S", "SO", "O", "NO"].iter().enumerate() {
        let d = (i as f32 * 45.0 - grados + 540.0).rem_euclid(360.0) - 180.0;
        if d.abs() < 78.0 { let k = 1.0 - (d.abs() / 78.0).powi(2); g.texto_peso(n, v2(c.x + d * 1.5, r.y + 9.0), if n.len() == 1 { 9.5 } else { 7.0 }, 0.5, if *n == "N" { COBRE } else { CREMA }.alfa(k), Alinear::Centro); }
    }
    // marca hacia el pueblo más cercano
    if let Some((v, n)) = p.rumbo { let d = (v.x.atan2(-v.y).to_degrees() - grados + 540.0).rem_euclid(360.0) - 180.0; let x = c.x + (d * 1.5).clamp(-118.0, 118.0); g.triangulo(v2(x - 6.0, r.y - 1.0), v2(x + 6.0, r.y - 1.0), v2(x, r.y + 7.0), COBRE); if d.abs() < 25.0 { g.texto(&format!("{n} · {:.0} m", v.largo()), v2(c.x, r.abajo() + 7.0), 8.2, COBRE, Alinear::Centro); } }
    let h = (p.hora * 24.0) as i32;
    g.texto(&format!("{} · {:02}:{:02}", p.lugar, h, (p.hora * 1440.0) as i32 % 60), v2(c.x, r.y + 27.0), 8.2, CREMA.alfa(0.85), Alinear::Centro);
    if p.dormir > 0.0 { let k = (p.dormir / 1.2).min((3.0 - p.dormir) / 1.2).clamp(0.0, 1.0); g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x05080c).alfa(k)); }
    // Bloques a mano
    if a.pantalla == Pantalla::Jugando {
        let tac = m.entrada.tactil;
        let cs = tactil::casillas(t, tac);
        for i in 0..9 {
            let si = i == p.bolsa.mano;
            let mut r = cs[i];
            if si && !tac { r.y -= 7.0; }
            casilla(a, g, r, p.bolsa.p[i], false, si, !p.libre);
        }
        // jefe a la vista, y paso siguiente del camino
        if let Some((n, k)) = p.jefe() { let r = rect(c.x - 190.0, if tac { 62.0 } else { 78.0 }, 380.0, 12.0); g.texto_peso(n, v2(c.x, r.y - 17.0), 11.0, 0.7, CREMA, Alinear::Centro); g.caja_redonda(r.crecer(2.5), 8.0, Color::hex(0x0c1519).alfa(0.8)); g.caja_redonda(rect(r.x, r.y, (r.w * k).max(12.0), r.h), 6.0, Color::hex(0xc8303c)); }
        else if a.op.indicaciones && p.modo == Modo::Supervivencia && !(p.hitos & 1 << 14 > 0 && p.reloj > 30.0) { let s = p.siguiente(); let w = g.fuente.medir(s, 8.6) + 40.0; let r = rect(c.x - w / 2.0, if tac { 54.0 } else { 78.0 } , w, 22.0); g.caja_redonda(r, 9.0, Color::hex(0x101d23).alfa(0.5)); g.circulo(v2(r.x + 14.0, r.y + 11.0), 3.6, COBRE); g.texto(s, v2(r.x + 26.0, r.y + 6.0), 8.6, CREMA.alfa(0.92), Alinear::Izquierda); }
        // carga del golpe
        if p.modo == Modo::Supervivencia { let k = p.tras_golpe * crate::utiles::golpe(p.bolsa.actual()).1; if k < 1.0 && p.bolsa.actual().is_some_and(|b| crate::utiles::util(b).is_some()) { let r = rect(c.x - 16.0, c.y + 18.0, 32.0, 4.0); g.caja_redonda(r, 2.0, Color::rgba(0, 0, 0, 120)); g.caja_redonda(rect(r.x, r.y, (32.0 * k).max(4.0), 4.0), 2.0, CREMA); } }
        if let Some(b) = p.bolsa.actual() { let k = (2.4 - p.cambio_mano).clamp(0.0, 1.0); if k > 0.0 { let s = def(b).nombre; g.texto_peso(s, v2(c.x + 1.0, cs[0].y - 34.0 - if p.modo == Modo::Supervivencia && !tac { 24.0 } else { 0.0 }), 11.0, 1.6, Color::rgba(0, 0, 0, 150).alfa(k * 0.6), Alinear::Centro); g.texto_peso(s, v2(c.x, cs[0].y - 35.0 - if p.modo == Modo::Supervivencia && !tac { 24.0 } else { 0.0 }), 11.0, 0.6, CREMA.alfa(k), Alinear::Centro); } }
        if p.modo == Modo::Supervivencia {
            let (x0, x1, y) = if tac { (14.0, 14.0 + 2.0 * (10.0 * 20.0 + 12.0), 24.0) } else { (cs[0].x, cs[8].derecha(), cs[0].y - 16.0) };
            let paso = ((x1 - x0) / 2.0 - 12.0) / 10.0;
            // en el celular van arriba a la izquierda, una fila sobre otra
            let (hx, hy) = if tac { (x0 + 10.0 * paso, y + 23.0) } else { (x1, y) };
            if tac { g.caja_redonda(rect(6.0, 8.0, 10.0 * paso + 16.0, 56.0), 10.0, Color::hex(0x101d23).alfa(0.4)); }
            let tiembla = |i: i32, v: f32| if v <= 5.0 { ((m.tiempo * 14.0) as f32 + i as f32 * 2.0).sin() * 1.3 } else { 0.0 };
            for i in 0..10 {
                let k = |v: f32| (v / 2.0 - i as f32).clamp(0.0, 1.0);
                corazon(g, v2(x0 + paso * (i as f32 + 0.5), y + tiembla(i, p.vida.salud)), 7.6, k(p.vida.salud));
                empanada(g, v2(if tac { x0 + paso * (i as f32 + 0.5) } else { hx - paso * (i as f32 + 0.5) }, hy + tiembla(i, p.vida.hambre)), 7.8, k(p.vida.hambre));
            }
            if p.vida.aire < 11.9 { for i in 0..10 { if p.vida.aire / 1.2 > i as f32 { g.anillo(v2(hx - paso * (i as f32 + 0.5), if tac { hy + 26.0 } else { y - 20.0 }), 5.5, 1.6, Color::hex(0x9fe0ee)); } } }
            if p.vida.golpe > 0.0 { g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0xc02030).alfa(0.32 * p.vida.golpe)); }
        }
        let sube = if p.modo == Modo::Supervivencia && !tac { 26.0 } else { 0.0 };
        if p.jug.vuela && !tac { g.caja_redonda(rect(c.x + 142.0, 14.0, 66.0, 26.0), 9.0, Color::hex(0x101d23).alfa(0.62)); g.texto("Volando", v2(c.x + 175.0, 23.0), 8.2, COBRE, Alinear::Centro); }
        if p.reloj < 14.0 { let k = (14.0 - p.reloj).min(1.0); g.texto(if m.entrada.con_mando { if p.libre { "R2 rompe  ·  L2 coloca o usa  ·  Y abre el inventario  ·  A dos veces para volar" } else { "R2 rompe  ·  L2 coloca o usa  ·  Y abre el inventario y el taller" } } else if tac { if a.op.gestos { "Toca para poner un bloque  ·  mantén apretado para romper" } else { "Desliza a la derecha para mirar  ·  empuja la palanca a fondo para correr" } } else { if p.libre { "Espacio dos veces para volar  ·  E abre el inventario" } else { "Junta materiales  ·  E abre el inventario y el taller" } }, v2(c.x, cs[0].y - 62.0 - sube), 9.5, CREMA.alfa(k), Alinear::Centro); }
    }
}
pub fn inventario(a: &mut App, m: &mut Motor) {
    velo(m, 0.45);
    let t = m.pintor.tamano();
    let tac = m.entrada.tactil;
    // en el celular ocupa toda la pantalla, con casillas del porte de un dedo
    let (w, h) = if tac { (t.x - 12.0, t.y - 12.0) } else { (880.0f32.min(t.x - 12.0), 520.0f32.min(t.y - 12.0)) };
    let o = v2((t.x - w) / 2.0, (t.y - h) / 2.0 + if tac { 0.0 } else { 14.0 });
    m.ui().panel(rect(o.x, o.y, w, h));
    #[allow(non_snake_case)]
    let LB = if tac { ((w * 0.5 - 40.0) / 9.0 - 4.0).clamp(38.0, 54.0) } else { 46.0 }; // casillas de la bolsa
    #[allow(non_snake_case)]
    let L = if tac { 56.0 } else { 46.0 };
    let xb = o.x + w - 20.0 - 9.0 * LB - 32.0;
    let x0 = o.x + 20.0 + if tac && a.partida.cofre.is_none() && a.partida.libre { 66.0 } else { 0.0 };
    let arriba = if tac { 58.0 } else { 108.0 };
    let ancho = if tac { xb - 22.0 - x0 } else { 384.0 };
    let cols = (((ancho + 6.0) / (L + 6.0)) as usize).max(3);
    const E: f32 = 6.0;
    let libre = a.partida.libre;
    let cofre = a.partida.cofre;
    let mut globo: Option<String> = None;
    let con = m.entrada.con_mando;
    let der = m.entrada.boton_pulsado(Boton::Derecho) || m.entrada.mando().pulsado(BotonMando::X);
    let rapido = m.entrada.mando().pulsado(BotonMando::Y);
    let mayus = m.entrada.baja(Tecla::Mayus) || rapido;
    // Izquierda: catálogo (Libre) o taller (Exploración)
    let zona = rect(x0, o.y + arriba, ancho, h - arriba - 20.0);
    let titulo = cofre.map(|c| def(a.partida.mundo.leer(c[0], c[1], c[2])).nombre).unwrap_or(if libre { "Bloques" } else { "Taller" });
    m.ui().titulo(titulo, o + v2(22.0, 22.0), 14.0, Alinear::Izquierda);
    if let Some(c) = cofre {
        let bota = crate::muebles::es(a.partida.mundo.leer(c[0], c[1], c[2]), crate::muebles::F::Basurero);
        m.ui().etiqueta(if bota { "Lo que dejes aquí se bota al cerrar" } else { "Lo que guardes queda aquí" }, o + v2(22.0, 52.0), 9.0, Alinear::Izquierda);
        for i in 0..COFRE {
            let r = rect(x0 + (i % cols) as f32 * (L + E), o.y + if tac { 76.0 } else { 108.0 } + (i / cols) as f32 * (L + E), L, L);
            let u = &mut m.ui();
            let (s, k) = u.zona(&format!("cofre{i}"), r);
            let q = a.partida.mundo.cofres.get(&c).and_then(|p| p[i]);
            casilla(a, u.p, r, q, s, false, true);
            if s { if let Some(q) = q { globo = Some(def(q.0).nombre.into()); } }
            let k = k || s && rapido;
            if s && (k || der) {
                let p = &mut a.partida;
                let casa = p.mundo.cofres.entry(c).or_insert([None; COFRE]);
                if k && mayus { if let Some((b, n)) = casa[i].take() { let r = p.bolsa.agregar(b, n); if r > 0 { casa[i] = Some((b, r)); } } }
                else { Bolsa::clic_en(&mut p.bolsa.cursor, &mut casa[i], if k { a.form.una } else { true }); }
            }
        }
    } else if libre {
        m.ui().campo("buscar", if tac { rect(x0 + 90.0, o.y + 12.0, ancho - 94.0, 38.0) } else { rect(o.x + 204.0, o.y + 14.0, 200.0, 34.0) }, &mut a.form.busca, "Buscar…", 20);
        if tac { // pestañas con ícono al costado, para el pulgar izquierdo
            for (i, b) in [PASTO, ROCA, TRONCO_ARAUCARIA, LADRILLO, HOJAS_ULMO, crate::muebles::mueble(crate::muebles::F::Silla, 0), EMPANADA, PICOTA_HIERRO].into_iter().enumerate() {
                let k = (h - 70.0) / 8.0;
                let r = rect(o.x + 14.0, o.y + 58.0 + i as f32 * k, 58.0, k - 5.0);
                let u = &mut m.ui();
                let (_, c) = u.zona(&format!("pest{i}"), r);
                u.p.caja_redonda(r, 9.0, if a.form.grupo == i { COBRE.alfa(0.85) } else { Color::hex(0x1d2b32) });
                a.dib.icono(u.p, b, r.centro(), (r.h * 0.38).min(20.0), 1.0);
                if c { a.form.grupo = i; a.form.baja = 0.0; }
            }
        } else { for (i, n) in ["Todo", "Tierra", "Madera", "Obra", "Verde", "Muebles", "Comida", "Útiles"].iter().enumerate() {
            let si = a.form.grupo == i;
            if m.ui().boton(n, rect(o.x + 20.0 + i as f32 * 48.5, o.y + 62.0, 46.6, 30.0), if si { Estilo::Principal } else { Estilo::Normal }) { a.form.grupo = i; a.form.baja = 0.0; }
        } }
        let sin = |s: &str| s.to_lowercase().replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u");
        let f = sin(&a.form.busca);
        let salto = m.entrada.mando().pulsado(BotonMando::R1) as usize + 7 * m.entrada.mando().pulsado(BotonMando::L1) as usize;
        if salto > 0 { a.form.grupo = (a.form.grupo + salto) % 8; a.form.baja = 0.0; }
        let g = [None, Some(Grupo::Terreno), Some(Grupo::Madera), Some(Grupo::Construccion), Some(Grupo::Naturaleza), Some(Grupo::Muebles), Some(Grupo::Comida), Some(Grupo::Herramientas)][a.form.grupo];
        let v: Vec<Bloque> = catalogo().filter(|b| { let d = def(*b); g.is_none_or(|g| g == d.grupo) && sin(d.nombre).contains(&f) }).collect();
        let filas = v.len().div_ceil(cols) as f32;
        lista(m, &mut a.form.baja, zona, L, filas * (L + E) - zona.h);
        m.pintor.recortar(Some(zona));
        for (i, b) in v.iter().enumerate() {
            let r = rect(zona.x + (i % cols) as f32 * (L + E), zona.y + (i / cols) as f32 * (L + E) - a.form.baja, L, L);
            if !r.toca(&zona) { continue; }
            let u = &mut m.ui();
            let (s, c) = if zona.contiene(u.mouse) || u.en.con_mando { u.zona(&format!("cat{b}"), r) } else { (false, false) };
            let c = c || s && rapido;
            casilla(a, u.p, r, Some((*b, 1)), s, false, false);
            if s { globo = Some(def(*b).nombre.into()); }
            // con el dedo, tocar un bloque lo deja directo en la mano
            if c && tac { a.partida.bolsa.traer(*b, MAX); a.partida.cambio_mano = 0.0; a.avisar(format!("{}: listo en tu mano", def(*b).nombre)); }
            else if c { if mayus { a.partida.bolsa.traer(*b, MAX); } else if a.partida.bolsa.cursor.is_some() { a.partida.bolsa.cursor = None; } else { a.partida.bolsa.cursor = Some((*b, MAX)); } }
        }
        m.pintor.recortar(None);
        if v.is_empty() { m.ui().etiqueta("Ningún bloque se llama así", zona.centro(), 10.0, Alinear::Centro); }
        let total = filas * (L + E);
        if total > zona.h { m.pintor.caja_redonda(rect(zona.derecha() - 5.0, zona.y + zona.h * a.form.baja / total, 4.0, zona.h * zona.h / total), 2.0, CREMA.alfa(0.3)); }
    } else {
        m.ui().campo("buscar", rect(x0 + ancho - 200.0, o.y + 14.0, 200.0, 34.0), &mut a.form.busca, "Buscar…", 20);
        m.ui().interruptor("Solo lo que puedo hacer", rect(o.x + 22.0, o.y + 58.0, ancho - 4.0, 26.0), &mut a.form.posible);
        let sin = |s: &str| s.to_lowercase().replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u");
        let f = sin(&a.form.busca);
        let horno = a.partida.cerca(crate::muebles::F::Horno);
        let mut lista: Vec<_> = crate::utiles::UTILES.iter().filter(|r| (!a.form.posible || (a.partida.bolsa.alcanza(r) && (r.junto.is_none() || horno))) && sin(def(r.da).nombre).contains(&f)).collect();
        // junto al horno, primero lo que se funde
        if horno { lista.sort_by_key(|r| r.junto.is_none()); }
        let zona = rect(zona.x, o.y + 96.0, zona.w, h - 116.0);
        if lista.is_empty() { m.ui().etiqueta(if a.form.posible { "Junta materiales para fabricar cosas" } else { "Nada se llama así" }, zona.centro(), 10.0, Alinear::Centro); }
        self::lista(m, &mut a.form.baja, zona, 46.0, lista.len() as f32 * 52.0 - zona.h);
        m.pintor.recortar(Some(zona));
        for (i, q) in lista.iter().enumerate() {
            let r = rect(zona.x, zona.y + i as f32 * 52.0 - a.form.baja, zona.w - 10.0, 46.0);
            if !r.toca(&zona) { continue; }
            let sitio = q.junto.is_none() || horno;
            let hay = sitio && a.partida.bolsa.alcanza(q);
            let u = &mut m.ui();
            let (s, c) = if zona.contiene(u.mouse) || u.en.con_mando { u.zona(&format!("rec{i}"), r) } else { (false, false) };
            u.p.caja_redonda(r, 8.0, Color::hex(if s && hay { 0x3b515d } else { 0x1d2b32 }).alfa(0.9));
            let al: f32 = if hay { 1.0 } else { 0.35 };
            let mut x = r.x + 22.0;
            for (de, n) in &q.de {
                let ya: f32 = if a.partida.bolsa.sirven(*de) >= *n as u32 { al } else { 0.35 };
                a.dib.icono(u.p, *de, v2(x, r.y + 23.0), 14.0, ya.max(al * 0.5)); u.p.texto(&format!("×{n}"), v2(x + 15.0, r.y + 21.0), 8.0, CREMA.alfa(ya), Alinear::Izquierda); x += 48.0;
            }
            let x = x.max(r.x + 118.0);
            u.p.texto("→", v2(x - 12.0, r.y + 19.0), 9.0, COBRE.alfa(al), Alinear::Centro);
            a.dib.icono(u.p, q.da, v2(x + 16.0, r.y + 23.0), 15.0, al);
            let nombre = def(q.da).nombre;
            u.p.texto(&if q.n > 1 && !crate::utiles::se_gasta(q.da) { format!("×{}  {nombre}", q.n) } else { nombre.to_string() }, v2(x + 36.0, r.y + if q.junto.is_some() { 12.0 } else { 19.0 }), 9.0, CREMA.alfa(al), Alinear::Izquierda);
            if q.junto.is_some() { u.p.texto(if horno { "en el horno" } else { "necesitas un horno de barro cerca" }, v2(x + 36.0, r.y + 28.0), 7.6, COBRE.alfa(al.max(0.6)), Alinear::Izquierda); }
            if s { globo = Some(q.de.iter().map(|(de, n)| format!("{n} de {} (tienes {})", if *de == TABLAS_LENGA { "cualquier tabla" } else { def(*de).nombre }, a.partida.bolsa.sirven(*de))).collect::<Vec<_>>().join(" + ")); }
            // solo se fabrica si el resultado cabe completo
            if c && hay && !a.partida.bolsa.fabricar(q) { a.avisar("No te queda espacio en la bolsa"); }
        }
        m.pintor.recortar(None);
    }
    // Derecha: bolsa
    let b = v2(xb, o.y + if tac { 82.0 } else { 108.0 });
    #[allow(non_snake_case)]
    let L = LB;
    m.ui().titulo("Tu bolsa", v2(b.x, o.y + 22.0), 14.0, Alinear::Izquierda);
    // manta o coraza puesta
    if !libre {
        let r = rect(b.x + 8.0 * (L + E - 2.0), o.y + 12.0, L, L.min(46.0));
        let u = &mut m.ui();
        let (s, c) = u.zona("puesta", r);
        casilla(a, u.p, r, a.partida.bolsa.puesta, s, false, true);
        if a.partida.bolsa.puesta.is_none() { u.p.texto("coraza", r.centro() - v2(0.0, 4.0), 7.0, CREMA.alfa(0.45), Alinear::Centro); }
        if s { globo = Some(a.partida.bolsa.puesta.map_or("Aquí va tu manta o coraza".into(), |q| format!("{}: {:.0} % menos daño", def(q.0).nombre, crate::utiles::coraza(q.0) * 4.0))); }
        let bo = &mut a.partida.bolsa;
        if c && bo.cursor.is_none_or(|q| crate::utiles::coraza(q.0) > 0.0) { std::mem::swap(&mut bo.cursor, &mut bo.puesta); }
    }
    m.ui().etiqueta(if con { "A mueve la pila · X deja de a uno" } else if tac { "Toca una pila y después dónde dejarla" } else { "Clic mueve la pila · clic derecho deja de a uno" }, v2(b.x, o.y + 52.0), 8.6, Alinear::Izquierda);
    if !tac { m.ui().etiqueta(if con { "Y la cambia de lugar rápido · B cierra" } else { "Mayús + clic la cambia de lugar rápido" }, v2(b.x, o.y + 70.0), 8.6, Alinear::Izquierda); }
    let fila2 = b.y + 3.0 * (L + E) + if tac { 34.0 } else { 46.0 };
    m.ui().etiqueta("A mano", v2(b.x, fila2 - 20.0), 9.0, Alinear::Izquierda);
    for i in 0..36 {
        let (col, y) = if i < 9 { (i, fila2) } else { ((i - 9) % 9, b.y + ((i - 9) / 9) as f32 * (L + E)) };
        let r = rect(b.x + col as f32 * (L + E - 2.0), y, L, L);
        let u = &mut m.ui();
        let (s, c) = u.zona(&format!("bolsa{i}"), r);
        let c = c || s && rapido;
        casilla(a, u.p, r, a.partida.bolsa.p[i], s, i == a.partida.bolsa.mano, !libre);
        if s {
            if let Some(q) = a.partida.bolsa.p[i] { globo = Some(def(q.0).nombre.into()); }
            let bo = &mut a.partida.bolsa;
            if c && mayus && cofre.is_some() { if let Some((q, n)) = bo.p[i].take() { let mut n = n; let casa = a.partida.mundo.cofres.entry(cofre.unwrap()).or_insert([None; COFRE]); for p in casa.iter_mut().flatten() { if p.0 == q { let k = n.min(MAX - p.1.min(MAX)); p.1 += k; n -= k; } } if n > 0 { if let Some(p) = casa.iter_mut().find(|p| p.is_none()) { *p = Some((q, n)); n = 0; } } if n > 0 { bo.p[i] = Some((q, n)); } } }
            else if c && mayus { if let Some(q) = bo.p[i].take() { let d = if i < 9 { 9..36 } else { 0..9 }; match d.clone().find(|k| bo.p[*k].is_none()) { Some(k) => bo.p[k] = Some(q), None => bo.p[i] = Some(q) } } }
            else if c { if tac && i < 9 { bo.mano = i; } bo.clic(i, a.form.una); } else if der { bo.clic(i, true); }
        }
    }
    if m.ui().boton("Vaciar el cursor", rect(b.x, o.y + h - 60.0, 190.0, 38.0), Estilo::Normal) { if let Some((q, n)) = a.partida.bolsa.cursor.take() { if !libre { let r = a.partida.bolsa.agregar(q, n); if r > 0 { a.partida.bolsa.cursor = Some((q, r)); a.avisar("No te queda espacio en la bolsa"); } } } }
    let cerrar = m.ui().boton("Seguir jugando", rect(o.x + w - 210.0, o.y + h - 60.0, 190.0, 38.0 + if tac { 6.0 } else { 0.0 }), Estilo::Principal);
    if tac {
        m.ui().interruptor("De a poco", rect(xb + 9.0 * (L + 4.0) - 146.0, fila2 - 30.0, 142.0, 26.0), &mut a.form.una);
        // lo que llevas "en el dedo" se muestra arriba, donde la mano no lo tapa
        if let Some((q, n)) = a.partida.bolsa.cursor { let c = v2(o.x + w - 44.0, o.y + 34.0); m.pintor.circulo(c, 26.0, COBRE.alfa(0.35)); a.dib.icono(&mut m.pintor, q, c, 19.0, 1.0); if !libre { m.pintor.texto_peso(&n.to_string(), c + v2(22.0, 10.0), 9.0, 0.7, CREMA, Alinear::Derecha); } }
        a.form.espera = 0;
    }
    let mo = m.mouse();
    if tac { if let (Some(g), true) = (globo, a.partida.bolsa.cursor.is_none()) { m.ui().globo(&g); } }
    else if let Some((q, n)) = a.partida.bolsa.cursor { a.dib.icono(&mut m.pintor, q, mo, 19.0, 1.0); if !libre && n > 1 { m.pintor.texto_peso(&n.to_string(), mo + v2(20.0, 8.0), 9.0, 0.7, CREMA, Alinear::Derecha); } } else if let Some(g) = globo { m.ui().globo(&g); }
    let fuera = !rect(o.x, o.y, w, h).contiene(mo) && !tac;
    if fuera && (m.entrada.boton_pulsado(Boton::Izquierdo) || m.entrada.boton_pulsado(Boton::Derecho)) { if let Some((q, n)) = a.partida.bolsa.cursor.take() { let k = if m.entrada.boton_pulsado(Boton::Derecho) { 1 } else { n }; if n > k { a.partida.bolsa.cursor = Some((q, n - k)); } a.partida.tirar_adelante(q, k); m.audio.tocar(&a.son.soltar, Bus::Interfaz, 0.5, 1.0); } }
    let escribe = m.interfaz.escribiendo();
    if cerrar || m.entrada.pulsada(Tecla::Escape) || (!escribe && a.op.teclas.pulsada(&m.entrada, crate::teclas::Accion::Inventario)) {
        if let Some((q, n)) = a.partida.bolsa.cursor.take() { if !libre { let r = a.partida.bolsa.agregar(q, n); if r > 0 { a.partida.tirar_adelante(q, r); } } }
        m.interfaz.soltar_foco();
        a.partida.cerrar_cofre();
        a.pantalla = Pantalla::Jugando;
    }
}
pub fn pausa(a: &mut App, m: &mut Motor) {
    velo(m, 0.5);
    let t = m.pintor.tamano();
    let sup = a.partida.modo == Modo::Supervivencia;
    let alto = if a.partida.libre { 432.0 } else if sup { 386.0 } else { 340.0 };
    let r = rect(t.x / 2.0 - 180.0, t.y / 2.0 - alto / 2.0, 360.0, alto);
    let esc = m.entrada.pulsada(Tecla::Escape) || m.entrada.mando().pulsado(BotonMando::Inicio);
    let mut u = m.ui();
    u.panel(r);
    u.titulo("Pausa", v2(t.x / 2.0, r.y + 28.0), 18.0, Alinear::Centro);
    u.etiqueta(&format!("{} · semilla {}", a.partida.nombre, a.partida.semilla), v2(t.x / 2.0, r.y + 62.0), 8.8, Alinear::Centro);
    if u.boton("Seguir jugando", rect(r.x + 30.0, r.y + 90.0, 300.0, 50.0), Estilo::Principal) || esc { a.pantalla = Pantalla::Jugando; }
    if u.boton("Opciones", rect(r.x + 30.0, r.y + 150.0, 300.0, 44.0), Estilo::Normal) { a.vuelve = Pantalla::Pausa; a.pantalla = Pantalla::Opciones; }
    let conectado = a.partida.remota.is_some();
    let salir = u.boton(if a.servidor.is_some() { "Cerrar y volver al inicio" } else if conectado { "Desconectarse" } else { "Guardar y volver al inicio" }, rect(r.x + 30.0, r.y + 204.0, 300.0, 44.0), Estilo::Normal);
    if a.partida.libre && !conectado { let mut h = a.partida.hora * 24.0; if u.deslizador("Hora del día", rect(r.x + 30.0, r.y + 282.0, 300.0, 36.0), &mut h, 0.0, 23.9, 0.1, |v| format!("{:02}:{:02}", v as i32, (v.fract() * 60.0) as i32)) { a.partida.hora = h / 24.0; }
        use crate::clima::Pronostico as P;
        let f = a.partida.clima.fijo;
        if u.boton(&format!("Tiempo: {}", match f { P::Auto => "cambia solo", P::Despejado => "despejado", P::Lluvia => "lluvia o nieve", P::Tormenta => "tormenta" }), rect(r.x + 30.0, r.y + 330.0, 300.0, 38.0), Estilo::Normal) { a.partida.clima.fijo = match f { P::Auto => P::Despejado, P::Despejado => P::Lluvia, P::Lluvia => P::Tormenta, P::Tormenta => P::Auto }; } }
    let mut abre = false;
    if sup {
        use crate::vida::Dificultad as D; let d = a.partida.dif;
        // en Hardcore no hay vuelta atrás, y en un servidor la elige quien administra
        if d == D::Hardcore || conectado { u.etiqueta(&format!("Dificultad: {}", d.nombre()), v2(t.x / 2.0, r.y + 344.0), 9.4, Alinear::Centro); }
        else if u.boton(&format!("Dificultad: {}", d.nombre()), rect(r.x + 30.0, r.y + 330.0, 300.0, 38.0), Estilo::Normal) { a.partida.dif = match d { D::Pacifico => D::Facil, D::Facil => D::Normal, D::Normal => D::Dificil, _ => D::Pacifico }; }
    }
    if conectado {
        u.etiqueta(&match &a.servidor { Some(s) => format!("Abierto en {}:{}", crate::servidor::mi_ip().map_or("esta red".into(), |i| i.to_string()), s.puerto), None => format!("Conectado a {}", a.partida.nombre) }, v2(t.x / 2.0, r.y + 296.0), 9.4, Alinear::Centro);
    } else if !a.partida.libre { u.etiqueta("La partida se guarda sola cada minuto", v2(t.x / 2.0, r.y + 312.0), 8.8, Alinear::Centro); }
    if !conectado { abre = u.boton(if a.conecta.is_some() { "Abriendo…" } else { "Abrir a la red" }, if a.partida.libre { rect(r.x + 30.0, r.y + 378.0, 300.0, 40.0) } else { rect(r.x + 30.0, r.y + 258.0, 300.0, 44.0) }, Estilo::Normal) && a.conecta.is_none(); }
    if abre { a.abrir_red(); return; }
    if salir { a.al_menu(m); }
}
pub fn opciones(a: &mut App, m: &mut Motor) {
    velo(m, 0.5);
    let t = m.pintor.tamano();
    let r = rect(t.x / 2.0 - 350.0, t.y / 2.0 - 247.0, 700.0, 494.0);
    let esc = m.entrada.pulsada(Tecla::Escape);
    let nivel = m.rendimiento.nivel;
    let mut o = a.op.clone();
    let mut ir = false;
    let tac = m.entrada.tactil;
    let dist = o.calidad(m).0 * 16;
    let mut u = m.ui();
    u.panel(r);
    u.titulo("Opciones", v2(r.x + 32.0, r.y + 28.0), 17.0, Alinear::Izquierda);
    let (x1, x2, w) = (r.x + 32.0, r.x + 370.0, 298.0);
    let mut c = false;
    let pc = |v: f32| format!("{:.0} %", v * 100.0);
    u.etiqueta("Imagen", v2(x1, r.y + 76.0), 9.0, Alinear::Izquierda);
    c |= u.interruptor("Calidad automática", rect(x1, r.y + 98.0, w, 28.0), &mut o.auto);
    if o.auto { u.etiqueta(&format!("Ajustada a tu equipo: nivel {:.0} de 10,", nivel * 10.0), v2(x1, r.y + 142.0), 8.8, Alinear::Izquierda); u.etiqueta(&format!("distancia {dist} bloques"), v2(x1, r.y + 160.0), 8.8, Alinear::Izquierda); }
    else { c |= u.deslizador("Distancia de visión", rect(x1, r.y + 138.0, w, 36.0), &mut o.radio, 4.0, 24.0, 1.0, |v| format!("{:.0} bloques", v * 16.0)); }
    c |= u.deslizador("Campo de visión", rect(x1, r.y + 190.0, w, 36.0), &mut o.fov, 50.0, 110.0, 1.0, |v| format!("{v:.0}°"));
    c |= u.interruptor("Sombras del sol", rect(x1, r.y + 244.0, w, 28.0), &mut o.sombras);
    if tac { c |= u.interruptor("Volar hacia donde miro", rect(x1, r.y + 280.0, w, 28.0), &mut o.vuelo_libre); } else { c |= u.interruptor("Suavizar bordes", rect(x1, r.y + 280.0, w, 28.0), &mut o.suavizar); }
    if tac { c |= u.interruptor("Salto automático", rect(x1, r.y + 316.0, w, 28.0), &mut o.auto_salto); let modo = match (o.gestos, o.cruceta) { (true, false) => "Palanca y tocar", (true, true) => "Cruceta y tocar", (false, _) => "Palanca y mira al centro" };
        if u.boton(&format!("Control: {modo}"), rect(x1, r.y + 350.0, w, 34.0), Estilo::Normal) { (o.gestos, o.cruceta) = match (o.gestos, o.cruceta) { (true, false) => (true, true), (true, true) => (false, false), _ => (true, false) }; c = true; } } else { c |= u.interruptor("Pantalla completa", rect(x1, r.y + 316.0, w, 28.0), &mut o.completa); if u.boton("Cambiar los controles", rect(x1, r.y + 350.0, w, 34.0), Estilo::Normal) { ir = true; } }
    u.etiqueta("Sonido y control", v2(x2, r.y + 76.0), 9.0, Alinear::Izquierda);
    c |= u.deslizador("Volumen general", rect(x2, r.y + 98.0, w, 36.0), &mut o.general, 0.0, 1.0, 0.05, pc);
    c |= u.deslizador("Música", rect(x2, r.y + 146.0, w, 36.0), &mut o.musica, 0.0, 1.0, 0.05, pc);
    c |= u.deslizador("Efectos y ambiente", rect(x2, r.y + 194.0, w, 36.0), &mut o.efectos, 0.0, 1.0, 0.05, pc);
    c |= u.deslizador("Sensibilidad al mirar", rect(x2, r.y + 242.0, w, 36.0), &mut o.sens, 0.1, 3.0, 0.05, pc);
    if tac { c |= u.deslizador("Tamaño de los botones", rect(x2, r.y + 290.0, w, 36.0), &mut o.botones, 0.8, 1.3, 0.05, pc); c |= u.interruptor("Modo zurdo", rect(x2, r.y + 352.0, w, 28.0), &mut o.zurdo); } else { c |= u.interruptor("Balanceo al caminar", rect(x2, r.y + 298.0, w, 28.0), &mut o.balanceo); }
    u.etiqueta("Supervivencia", v2(x1, r.y + 398.0), 9.0, Alinear::Izquierda);
    c |= u.interruptor("Indicaciones del camino", rect(x1 + 112.0, r.y + 389.0, 214.0, 28.0), &mut o.indicaciones);
    c |= u.interruptor("Conservar la bolsa al morir", rect(x2, r.y + 389.0, w, 28.0), &mut o.conserva);
    let listo = u.boton("Listo", rect(r.x + 32.0, r.abajo() - 62.0, 636.0, 42.0), Estilo::Principal) || esc;
    a.op = o;
    if c { let op = a.op.clone(); op.aplicar(m); }
    if ir { a.form.espero = None; a.pantalla = Pantalla::Controles; }
    if listo { a.op.guardar(); a.pantalla = a.vuelve; }
}
/// Cambiar teclas y clics: se elige una acción y se aprieta el control nuevo.
pub fn controles(a: &mut App, m: &mut Motor) {
    use crate::teclas::{Accion, Teclas, ACCIONES};
    velo(m, 0.5);
    let t = m.pintor.tamano();
    let r = rect(t.x / 2.0 - 370.0, t.y / 2.0 - 262.0, 740.0, 524.0);
    let nuevo = a.form.espero.and_then(|i| Teclas::apretado(&m.entrada).map(|e| (i, e)));
    let esc = m.entrada.pulsada(Tecla::Escape);
    if let Some((i, e)) = nuevo { a.op.teclas.poner(ACCIONES[i].0, e); a.form.espero = None; a.op.guardar(); m.entrada.tragar_clics(); }
    let mut u = m.ui();
    u.panel(r);
    u.titulo("Controles", v2(r.x + 32.0, r.y + 28.0), 17.0, Alinear::Izquierda);
    u.etiqueta("Toca una acción y aprieta la tecla o el clic que quieras", v2(r.x + 32.0, r.y + 60.0), 9.0, Alinear::Izquierda);
    for (i, (acc, _, nombre, _)) in ACCIONES.iter().enumerate() {
        let c = rect(r.x + 32.0 + (i / 8) as f32 * 345.0, r.y + 86.0 + (i % 8) as f32 * 42.0, 331.0, 36.0);
        let (s, k) = u.zona(&format!("acc{i}"), c);
        let si = a.form.espero == Some(i);
        u.p.caja_redonda(c, 8.0, Color::hex(if si { 0x4a3324 } else if s { 0x2f444f } else { 0x203038 }).alfa(0.95));
        if si { u.p.borde(c, 8.0, 2.0, COBRE); }
        u.p.texto(nombre, v2(c.x + 14.0, c.y + 13.0), 9.2, CREMA, Alinear::Izquierda);
        u.p.texto_peso(&if si { "Aprieta algo…".into() } else { a.op.teclas.de(*acc).nombre() }, v2(c.derecha() - 14.0, c.y + 13.0), 9.2, 0.5, COBRE, Alinear::Derecha);
        if k && nuevo.is_none() { a.form.espero = Some(i); }
    }
    let y = r.abajo() - 66.0;
    if u.boton("Invertir clics", rect(r.x + 32.0, y, 160.0, 42.0), Estilo::Normal) { let e = a.op.teclas.de(Accion::Colocar); a.op.teclas.poner(Accion::Romper, e); a.op.guardar(); }
    if u.boton("Como vienen", rect(r.x + 202.0, y, 160.0, 42.0), Estilo::Normal) { a.op.teclas = Teclas::default(); a.form.espero = None; a.op.guardar(); }
    let listo = u.boton("Listo", rect(r.x + 377.0, y, 331.0, 42.0), Estilo::Principal);
    if esc && a.form.espero.is_some() { a.form.espero = None; } else if listo || esc { a.form.espero = None; a.pantalla = Pantalla::Opciones; }
}
/// Todo lo que sirve para saber cómo va el juego (F3).
pub fn info(a: &App, m: &mut Motor) {
    let d = m.rendimiento.medida();
    let p = &a.partida;
    let (c, pend, b) = p.mundo.estado();
    let q = p.jug.caja.pies;
    let (x, y, z) = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
    // el 1 % más lento es lo que se siente como tirones
    let mut o: Vec<f32> = a.cuadros.iter().copied().collect();
    o.sort_by(f32::total_cmp);
    let peor = o.get(o.len().saturating_sub(1 + o.len() / 100)).copied().unwrap_or(1.0).max(0.1);
    let (w, h) = m.tamano();
    let grados = p.jug.giro.to_degrees();
    let rumbo = ["norte (-Z)", "este (+X)", "sur (+Z)", "oeste (-X)"][((grados + 45.0).rem_euclid(360.0) / 90.0) as usize % 4];
    let v = p.jug.v;
    let mira = p.mira.map_or("nada".into(), |i| format!("{} ({}, {}, {}) a {:.1}", def(p.mundo.leer(i.celda[0], i.celda[1], i.celda[2])).nombre, i.celda[0], i.celda[1], i.celda[2], i.distancia));
    let (personas, bichos) = p.fauna.seres.iter().fold((0, 0), |(a, b), s| if s.vecino.is_some() { (a + 1, b) } else { (a, b + 1) });
    let izq = [
        concat!("Nalcaria ", env!("CARGO_PKG_VERSION"), " · motor Puelche").to_string(),
        format!("{:.0} fps · {:.1} ms · 1 % más lento: {:.0} fps", d.fps, d.ms, 1000.0 / peor),
        format!("Posición {:.2} / {:.2} / {:.2}", q.x, q.y, q.z),
        format!("Columna {} {} · dentro {} {} {}", x >> 4, z >> 4, x & 15, y & 15, z & 15),
        format!("Miras al {rumbo} · {:.0}° / {:.0}°", grados.rem_euclid(360.0), p.jug.inc.to_degrees()),
        format!("Velocidad {:.2} m/s · vertical {:.2}", v2(v.x, v.z).largo(), v.y),
        format!("{} · {}", p.mundo.bioma(x, z).nombre(), if p.sol() { "a cielo abierto" } else { "bajo techo" }),
        format!("Apuntas a: {mira}"),
        format!("Tiempo: {} {:.0} % · nubes {:.0} %", if p.clima.nieve { "nieve" } else { "lluvia" }, p.clima.fuerza * 100.0, p.clima.nubes * 100.0),
        format!("Semilla {} · {}", p.semilla, p.modo.nombre()),
    ];
    let der = [
        m.video.clone(),
        format!("Pantalla {w}×{h} · imagen 3D al {:.0} %", m.rendimiento.escala * 100.0),
        format!("{:.0}k triángulos · {} llamadas de dibujo", a.dib.cuenta.0 as f32 / 1000.0, a.dib.cuenta.1),
        format!("{c} columnas cargadas · radio {}", p.mundo.radio),
        format!("{:.0} MB en mallas · {pend} tareas en espera", b as f32 / 1e6),
        format!("{personas} vecinos · {bichos} animales · {} chispas", p.chispas.v.len()),
        format!("Calidad {} · nivel {:.1} de 10", if a.op.auto { "automática" } else { "manual" }, m.rendimiento.nivel * 10.0),
        format!("Sombras {} · suavizado {}", if a.op.sombras { "sí" } else { "no" }, if a.op.suavizar { "sí" } else { "no" }),
        format!("{} núcleos · {}", std::thread::available_parallelism().map_or(1, |n| n.get()), std::env::consts::OS),
    ];
    let t = m.pintor.tamano();
    for (l, dcha) in [(&izq[..], false), (&der[..], true)] { for (i, s) in l.iter().enumerate() {
        let w = m.pintor.fuente.medir(s, 8.6);
        let (px, py) = (if dcha { t.x - w - 22.0 } else { 12.0 }, 10.0 + i as f32 * 19.0);
        m.pintor.caja(rect(px, py, w + 10.0, 18.0), Color::hex(0x101d23).alfa(0.62));
        m.pintor.texto(s, v2(px + 5.0, py + 5.0), 8.6, CREMA, Alinear::Izquierda);
    } }
    // gráfico de los últimos cuadros: verde fluido, amarillo regular, rojo tirón
    let g = rect(12.0, t.y - 76.0, 184.0, 62.0);
    m.pintor.caja(g, Color::hex(0x101d23).alfa(0.62));
    for (i, ms) in a.cuadros.iter().enumerate() { let h = (ms * 1.2).min(58.0); m.pintor.caja(rect(g.x + 2.0 + i as f32, g.abajo() - 2.0 - h, 1.0, h), Color::hex(if *ms < 18.0 { 0x6cc37a } else if *ms < 34.0 { 0xe8c04a } else { 0xd8503f })); }
    m.pintor.caja(rect(g.x, g.abajo() - 2.0 - 16.7 * 1.2, g.w, 1.0), CREMA.alfa(0.5));
    m.pintor.texto("60 fps", v2(g.derecha() + 5.0, g.abajo() - 26.0), 7.4, CREMA.alfa(0.8), Alinear::Izquierda);
}
pub fn aviso(a: &mut App, m: &mut Motor) {
    if a.aviso.1 <= 0.0 { return; }
    a.aviso.1 -= m.dt;
    let t = m.pintor.tamano();
    let k = a.aviso.1.min(0.4) / 0.4;
    let w = m.pintor.fuente.medir(&a.aviso.0, 10.0) + 36.0;
    let y = if m.entrada.tactil { 58.0 } else { 74.0 } + if a.pantalla == Pantalla::Jugando && a.partida.modo == Modo::Supervivencia { 28.0 } else { 0.0 };
    m.pintor.caja_redonda(rect((t.x - w) / 2.0, y, w, 34.0), 10.0, Color::hex(0x101d23).alfa(0.88 * k));
    m.pintor.texto(&a.aviso.0, v2(t.x / 2.0, y + 12.0), 10.0, CREMA.alfa(k), Alinear::Centro);
}
