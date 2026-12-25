//! Menús, inventario e indicadores en pantalla. Todas las pantallas comparten marco, medidas y lugar de «Volver».
use crate::{partida::Modo, bloques::*, guardado, inventario::*, muebles::F, partida::Partida, piel, tactil, texturas::T, utiles::{self, Receta, UTILES}, App, Opciones, Pantalla};
use puelche::{prelude::*, ui::Rodillo};

pub(crate) const ORO: Color = piel::AMARILLO;
pub(crate) const TIZA: Color = piel::TIZA;
const NOCHE: Color = Color::hex(0x101c18);
/// Tamaños de letra: título, subtítulo, cuerpo y dato.
const T1: f32 = 17.0; pub(crate) const T2: f32 = 12.0; pub(crate) const T3: f32 = 10.0; pub(crate) const T4: f32 = 9.0;

pub struct Formulario { pub nombre: String, pub semilla: String, pub modo: Modo, pub dif: crate::vida::Dificultad, pub busca: String, pub baja: f32, pub grupo: usize, pub mundos: Vec<(std::path::PathBuf, guardado::Ficha)>, pub borrar: Option<usize>, pub espera: u32, pub una: bool, pub posible: bool, pub pueblo: bool, pub comandos: Option<bool>, pub obra: crate::taller::Obra, /// Control que se está cambiando.
    pub espero: Option<usize>, pub dir: String, pub clave: String, pub charla: String, /// Servidor elegido que pide clave.
    pub pide_clave: Option<String>, /// Cuánto se han deslizado las listas, y para qué pantalla.
    pub rod: Rodillo, rod2: Rodillo, donde: Option<(Pantalla, usize)>, leidos: bool, pub pestana: usize, receta: Option<Bloque>, cerca: (u32, Vec<F>),
    paquetes: Option<Vec<(String, std::path::PathBuf)>>, enlace: String, bajando: Option<puelche::red::Espera<String>> }
impl Default for Formulario { fn default() -> Self { Formulario { nombre: "Mi mundo".into(), semilla: String::new(), modo: Modo::Supervivencia, dif: Default::default(), busca: String::new(), baja: 0.0, grupo: 0, mundos: vec![], borrar: None, espera: 0, una: false, posible: true, pueblo: true, comandos: None, obra: Default::default(), espero: None, dir: String::new(), clave: String::new(), charla: String::new(), pide_clave: None, rod: Default::default(), rod2: Default::default(), donde: None, leidos: false, pestana: 0, receta: None, cerca: (0, vec![]), paquetes: None, enlace: String::new(), bajando: None } } }

fn logo(p: &mut Pintor, c: Vec2, k: f32) {
    // cerros y sol dentro de un sello
    p.circulo(c, 34.0 * k, Color::hex(0x1b2f28));
    p.circulo(c + v2(9.0, -9.0) * k, 9.0 * k, ORO);
    p.triangulo(c + v2(-27.0, 14.0) * k, c + v2(-6.0, -17.0) * k, c + v2(15.0, 14.0) * k, Color::hex(0x5f9a86));
    p.triangulo(c + v2(-5.0, 14.0) * k, c + v2(11.0, -5.0) * k, c + v2(27.0, 14.0) * k, Color::hex(0xb5603c));
    p.triangulo(c + v2(-11.0, -9.6) * k, c + v2(-6.0, -17.0) * k, c + v2(-1.0, -9.6) * k, TIZA);
    p.anillo(c, 34.0 * k, 3.0 * k, TIZA);
}
/// Pantalla baja en unidades de interfaz (celular): se aprovecha entera.
pub(crate) fn baja(m: &Motor) -> bool { m.pintor.tamano().y < 640.0 }
pub(crate) fn velo(m: &mut Motor, a: f32) { let t = m.pintor.tamano(); m.pintor.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x0b1512).alfa(a)); }
/// Texto con sombra, para lo que va directo sobre el mundo.
fn sobre(g: &mut Pintor, s: &str, p: Vec2, tam: f32, c: Color, al: Alinear) { g.texto_peso(s, p + v2(1.2, 1.4), tam, 1.6, Color::rgba(0, 0, 0, 170).alfa(c.canales()[3] as f32 / 255.0 * 0.7), al); g.texto_peso(s, p, tam, 0.6, c, al); }
fn cartel(g: &mut Pintor, r: Rect, a: f32) { g.caja(r, NOCHE.alfa(0.72 * a)); g.caja(rect(r.x, r.abajo() - 2.0, r.w, 2.0), Color::hex(0x6b4629).alfa(a)); }
/// Corta un texto para que quepa.
pub(crate) fn cabe(g: &Pintor, s: &str, tam: f32, w: f32) -> String { if g.fuente.medir(s, tam) <= w { return s.into(); } let mut v: String = s.into(); while !v.is_empty() && g.fuente.medir(&v, tam) > w - 10.0 { v.pop(); } format!("{}…", v.trim_end()) }
pub(crate) fn simple(s: &str) -> String { s.to_lowercase().replace('á', "a").replace('é', "e").replace('í', "i").replace('ó', "o").replace('ú', "u") }

/// El marco de todas las pantallas: título al centro y «Volver» siempre arriba a la izquierda. Devuelve por dentro y si vuelven.
pub(crate) fn marco(m: &mut Motor, titulo: &str, w: f32, h: f32) -> (Rect, bool) {
    let t = m.pintor.tamano(); let b = baja(m); let tac = m.entrada.tactil;
    let (mx, my) = if b { (if tac { 48.0 } else { 20.0 }, 12.0) } else { (40.0, 40.0) };
    let (w, h) = (w.min(t.x - mx), if b { t.y - my } else { h.min(t.y - my) });
    let r = rect(((t.x - w) / 2.0).round(), ((t.y - h) / 2.0).round(), w, h);
    let esc = m.entrada.pulsada(Tecla::Escape); let mut u = m.ui(); u.panel(r);
    let vuelve = u.boton("Volver", rect(r.x + 24.0, r.y + 20.0, 104.0, 44.0), Estilo::Normal) || esc;
    u.titulo(titulo, v2(r.x + r.w / 2.0, r.y + 34.0), T1, Alinear::Centro);
    (rect(r.x + 24.0, r.y + 80.0, r.w - 48.0, r.h - 104.0), vuelve)
}
/// Al entrar a otra pantalla las listas parten desde arriba.
fn al_dia(a: &mut App, k: usize) { let q = Some((a.pantalla, k)); if a.form.donde != q { a.form.donde = q; a.form.rod = Default::default(); a.form.rod2 = Default::default(); a.form.baja = 0.0; } }
/// Dibuja `n` renglones dentro de `z`; cada uno recibe su rectángulo. Fuera del borde ni se ven ni se tocan.
pub(crate) fn renglones(m: &mut Motor, rod: &mut Rodillo, z: Rect, alto: f32, n: usize, mut f: impl FnMut(&mut Motor, usize, Rect)) {
    let y = m.rodar(rod, z, alto, n as f32 * (alto + 8.0) - 8.0);
    m.pintor.recortar(Some(z)); m.interfaz.corte = Some(z);
    for i in 0..n { let r = rect(z.x, z.y + i as f32 * (alto + 8.0) - y, z.w - 12.0, alto); if r.toca(&z) { f(m, i, r); } }
    m.interfaz.corte = None; m.pintor.recortar(None);
}
pub(crate) fn vacio(m: &mut Motor, z: Rect, s: &str) { m.ui().etiqueta(s, z.centro(), T3, Alinear::Centro); }

pub fn inicio(a: &mut App, m: &mut Motor) {
    al_dia(a, 0);
    if !a.form.leidos { a.form.leidos = true; a.form.mundos = guardado::listar(); }
    match a.pantalla { Pantalla::Mundos => return mundos(a, m), Pantalla::Nuevo => return nuevo(a, m), Pantalla::Novedades => return novedades(a, m), Pantalla::Multi => return multi(a, m), _ => {} }
    let t = m.pintor.tamano(); let b = baja(m);
    let r = if b { rect(if m.entrada.tactil { 32.0 } else { 14.0 }, 10.0, 372.0, t.y - 20.0) } else { { let h = if a.form.mundos.is_empty() { 484.0 } else { 548.0 }; rect(48.0, (t.y - h) / 2.0, 400.0, h) } };
    m.ui().panel(r);
    let y = r.y + if b { 64.0 } else { 92.0 }; let k = if b { 0.92 } else { 1.2 };
    logo(&mut m.pintor, v2(r.x + 72.0, y), k);
    m.pintor.texto_peso("Nalcaria", v2(r.x + 72.0 + 48.0 * k, y - 20.0 * k), 25.0 * k, 1.0, TIZA, Alinear::Izquierda);
    m.pintor.texto("Un mundo de cubos del sur del mundo", v2(r.x + 73.0 + 48.0 * k, y + 16.0 * k), T4, Color::hex(0xc4d2c6), Alinear::Izquierda);
    let (x, w) = (r.x + 32.0, r.w - 64.0); let e = if b { 10.0 } else { 14.0 };
    let mut y = y + if b { 58.0 } else { 80.0 }; let mut fila = |h: f32| { let q = rect(x, y, w, h); y += h + e; q };
    let ultimo = a.form.mundos.first().map(|f| (f.0.clone(), f.1.texto("nombre").unwrap_or("Mundo").to_string()));
    let mut u = m.ui(); let mut va = None;
    if let Some((d, n)) = ultimo {
        let n = cabe(u.p, &n, 11.0, 200.0);
        if u.boton(&format!("Seguir en {n}"), fila(if b { 60.0 } else { 68.0 }), Estilo::Principal) { a.partida = Partida::cargar(d); a.pantalla = Pantalla::Jugando; return; }
        if u.boton("Mis mundos", fila(50.0), Estilo::Normal) { va = Some(Pantalla::Mundos); }
    } else if u.boton("Crear mi primer mundo", fila(68.0), Estilo::Principal) { va = Some(Pantalla::Nuevo); }
    if u.boton("Jugar con otros", fila(50.0), Estilo::Normal) { a.busca.seguir(&a.op.servidores); a.form.pide_clave = None; va = Some(Pantalla::Multi); }
    let q = fila(50.0); let medio = (q.w - e) / 2.0;
    if u.boton("Opciones", rect(q.x, q.y, medio, q.h), Estilo::Normal) { a.vuelve = Pantalla::Inicio; va = Some(Pantalla::Opciones); }
    if u.boton("Novedades", rect(q.x + medio + e, q.y, medio, q.h), Estilo::Normal) { va = Some(Pantalla::Novedades); }
    let q = fila(44.0); if u.boton("Salir", rect(q.x, q.y, medio, q.h), Estilo::Fantasma) { m.salir(); }
    m.pintor.texto(concat!("Versión ", env!("CARGO_PKG_VERSION")), v2(q.derecha() - 4.0, q.y + 17.0), T4, Color::hex(0xc4d2c6), Alinear::Derecha);
    if let Some(p) = va { a.pantalla = p; }
    actualizacion(a, m);
}
/// Buscar, guardar y entrar a servidores.
fn multi(a: &mut App, m: &mut Motor) {
    let (z, vuelve) = marco(m, "Jugar con otros", 980.0, 600.0);
    let espera = a.conecta.is_some(); let pide = a.form.pide_clave.is_some();
    if vuelve && !pide { a.op.guardar(); a.pantalla = Pantalla::Inicio; return; }
    let w = (z.w * 0.42).min(370.0); let x = z.x;
    let mut u = m.ui();
    u.etiqueta("Tu nombre", v2(x, z.y), T4, Alinear::Izquierda);
    u.campo("apodo", rect(x, z.y + 16.0, w, 46.0), &mut a.op.apodo, "Cómo te verán los demás", 16);
    u.etiqueta("Código o dirección del servidor", v2(x, z.y + 78.0), T4, Alinear::Izquierda);
    let e = u.campo("dir", rect(x, z.y + 94.0, w, 46.0), &mut a.form.dir, "K7MP-2QXA o mi-servidor.cl", 80);
    let dir: String = a.form.dir.trim().replace([',', '\n'], "");
    let entrar = u.boton(if espera { "Conectando…" } else { "Entrar" }, rect(x, z.y + 154.0, w * 0.58, 52.0), Estilo::Principal) || e;
    if u.boton("Guardar", rect(x + w * 0.58 + 12.0, z.y + 154.0, w * 0.42 - 12.0, 52.0), Estilo::Normal) && !dir.is_empty() && !a.op.servidores.contains(&dir) { a.op.servidores.push(dir.clone()); a.op.guardar(); a.busca.seguir(&a.op.servidores); }
    let col = u.e.tema.apagado;
    u.p.parrafo("Para jugar en la misma casa: uno entra a su mundo, aprieta Pausa y elige «Jugar con amigos». A los de la casa les aparece aquí al lado; a los de otras casas, mándales el código.", v2(x, z.y + 226.0), T3, w, col);
    if entrar && !dir.is_empty() && !pide { a.unirse(dir, String::new()); }
    let r = rect(x + w + 24.0, z.y, z.w - w - 24.0, z.h); m.ui().hueco(r); let r = r.crecer(-12.0);
    let mut v: Vec<crate::enlace::Visto> = a.op.servidores.iter().map(|d| a.busca.vistos.iter().find(|q| q.dir == *d).cloned().unwrap_or(crate::enlace::Visto { dir: d.clone(), nombre: d.clone(), hace: 99.0, ..Default::default() })).collect();
    v.extend(a.busca.vistos.iter().filter(|q| q.local && !a.op.servidores.contains(&q.dir)).cloned());
    if v.is_empty() { vacio(m, r, "Buscando partidas abiertas en tu casa…"); }
    let (mut va, mut fuera) = (None, None); let mut rod = a.form.rod;
    renglones(m, &mut rod, r, 66.0, v.len(), |m, i, q| {
        let s = &v[i]; let mut u = m.ui(); let vivo = s.hace < 7.0;
        let quita = rect(q.derecha() - 96.0, q.y + 11.0, 84.0, 44.0); let sobre_quita = !s.local && quita.contiene(u.mouse);
        let (_, c) = u.ficha(&format!("srv{i}"), if s.local { q } else { rect(q.x, q.y, q.w - 104.0, q.h) }, false);
        u.p.circulo(v2(q.x + 20.0, q.y + 24.0), 5.0, if vivo { Color::hex(0x7fd48a) } else { Color::hex(0x8a978e) });
        let n = cabe(u.p, &s.nombre, T2, q.w - 150.0); u.titulo(&n, v2(q.x + 36.0, q.y + 17.0), T2, Alinear::Izquierda);
        let modo = match s.modo.as_str() { "supervivencia" => "Supervivencia", "exploracion" => "Exploración", _ => "Libre" };
        u.etiqueta(&if vivo { format!("{}/{} · {modo}{}{}", s.hay, s.max, if s.clave { " · con clave" } else { "" }, if s.mismo { "" } else { " · otra versión" }) } else if puelche::red::juego::con_puerto(&s.dir, crate::protocolo::PUERTO).rsplit_once(':').and_then(|d| d.0.parse().ok()).is_some_and(puelche::red::juego::de_otra_casa) { "Es de adentro de otra casa: pide el código".into() } else { "Sin respuesta".into() }, v2(q.x + 36.0, q.y + 42.0), T4, Alinear::Izquierda);
        if !s.local && u.boton("Quitar", quita, Estilo::Fantasma) { fuera = Some(s.dir.clone()); }
        if c && !espera && !sobre_quita && !pide { va = Some(s.clone()); }
    });
    a.form.rod = rod;
    if let Some(d) = fuera { a.op.servidores.retain(|q| *q != d); a.op.guardar(); a.busca.seguir(&a.op.servidores); }
    if let Some(s) = va { if s.clave { a.form.clave.clear(); a.form.pide_clave = Some(s.dir); } else { a.unirse(s.dir, String::new()); } }
    if let Some(d) = a.form.pide_clave.clone() {
        velo(m, 0.6); let t = m.pintor.tamano(); let c = rect(t.x / 2.0 - 210.0, t.y * 0.34 - 100.0, 420.0, 210.0);
        let mut u = m.ui(); u.panel(c); u.titulo("Este servidor pide una clave", v2(t.x / 2.0, c.y + 30.0), T2, Alinear::Centro);
        let ok = u.campo("clave", rect(c.x + 32.0, c.y + 62.0, 356.0, 46.0), &mut a.form.clave, "Clave", 40);
        let si = u.boton("Entrar", rect(c.x + 32.0, c.y + 124.0, 220.0, 52.0), Estilo::Principal) || ok;
        if u.boton("Cancelar", rect(c.x + 264.0, c.y + 124.0, 124.0, 52.0), Estilo::Normal) || vuelve { a.form.pide_clave = None; }
        if si { a.form.pide_clave = None; let k = a.form.clave.clone(); a.unirse(d, k); }
    }
}
/// Caja para escribir en el chat, con lo último que se dijo.
pub fn escribir(a: &mut App, m: &mut Motor) {
    let t = m.pintor.tamano();
    let tac = m.entrada.tactil;
    let r = if tac { rect(t.x * 0.5 - 230.0, 74.0, 380.0, 42.0) } else { rect(20.0, t.y - 58.0, (t.x * 0.5).min(620.0), 42.0) };
    let ok = m.ui().campo("charla", r, &mut a.form.charla, "Escribe y aprieta Entrar · /ayuda muestra los comandos", 200);
    // lo que se puede escribir a continuación, para no aprenderse nada de memoria
    let gente: Vec<String> = a.partida.remota.as_ref().map_or(vec![], |r| r.gente.iter().map(|g| g.1.clone()).collect()); let su = crate::comandos::sugerir(&a.form.charla, &gente);
    if !su.is_empty() { let h = if tac { 40.0 } else { 26.0 }; let cols = if tac { 2 } else { 1 }; let an = if tac { r.w / 2.0 } else { r.w.min(420.0) }; for (i, s) in su.iter().take(if tac { 4 } else { 8 }).enumerate() { let q = if tac { rect(r.x + (i % cols) as f32 * an, r.abajo() + 6.0 + (i / cols) as f32 * h, an - 4.0, h - 3.0) } else { rect(r.x, r.y - 6.0 - (i + 1) as f32 * h, an, h - 2.0) }; let mut u = m.ui(); let (s1, c) = u.zona(&format!("sug{i}"), q); u.p.caja(q, NOCHE.alfa(if s1 { 0.96 } else { 0.84 })); let n = cabe(u.p, s, T3, q.w * 0.6); u.p.texto(&n, v2(q.x + 10.0, q.y + (q.h - 10.0) / 2.0), T3, if i == 0 { ORO } else { TIZA }, Alinear::Izquierda); if !tac { if let Some(k) = crate::comandos::LISTA.iter().find(|k| *s == format!("/{}", k.0)) { let n = cabe(u.p, k.2, T4, q.w * 0.5); u.p.texto(&n, v2(q.derecha() - 10.0, q.y + (q.h - 9.0) / 2.0), T4, Color::hex(0xc4d2c6), Alinear::Derecha); } } if c || (i == 0 && !ok && m.entrada.pulsada(Tecla::Tab)) { a.form.charla = format!("{s} "); m.interfaz.enfocar("charla"); } } }
    let manda = ok || (tac && m.ui().boton("Enviar", rect(r.derecha() + 8.0, r.y, 92.0, 42.0), Estilo::Principal));
    let cierra = m.entrada.pulsada(Tecla::Escape) || (tac && m.ui().boton("Cerrar", rect(r.derecha() + 8.0, r.y + 48.0, 92.0, 38.0), Estilo::Fantasma));
    if manda { let s = a.form.charla.trim().to_string(); if !s.is_empty() { if let Some(r) = &a.partida.remota { r.pide(crate::protocolo::Pide::Chat { t: s }); } else { a.partida.contar(format!("> {s}")); let r = if s.starts_with('/') { a.partida.mandar(&s) } else { "Estás en tu propio mundo. Los comandos parten con /".into() }; for l in r.lines().filter(|l| !l.is_empty()) { a.partida.contar(l.into()); } } } }
    if manda || cierra { m.interfaz.soltar_foco(); a.pantalla = Pantalla::Jugando; }
}
/// Lo último que se dijo, a un costado.
fn charla(a: &App, m: &mut Motor, chat: &std::collections::VecDeque<(String, f32)>) {
    let t = m.pintor.tamano();
    let abierto = a.pantalla == Pantalla::Chat;
    let tac = m.entrada.tactil;
    let g = &mut m.pintor;
    let (x, mut y) = if tac { (14.0, if abierto { t.y * 0.72 } else { t.y * 0.40 }) } else { (22.0, t.y - if abierto && !a.form.charla.starts_with('/') { 82.0 } else if abierto { 296.0 } else { 120.0 }) };
    for (s, edad) in chat.iter().rev().take(if abierto { 14 } else { 6 }) {
        let k = if abierto { 1.0 } else { (9.0 - edad).clamp(0.0, 1.0) };
        if k <= 0.0 { break; }
        let w = g.fuente.medir(s, 9.4).min(t.x * 0.6) + 16.0;
        g.caja_redonda(rect(x - 8.0, y - 5.0, w, 21.0), 5.0, NOCHE.alfa(0.55 * k)); g.texto(s, v2(x, y), 9.4, TIZA.alfa(k), Alinear::Izquierda);
        y -= 23.0;
    }
}
/// Nombres sobre los jugadores, mensajes del chat y lista de conectados.
fn compania(a: &App, m: &mut Motor) {
    let Some(r) = &a.partida.remota else { return charla(a, m, &a.partida.dichos) };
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
        g.caja_redonda(rect(c.x - an / 2.0, c.y - 20.0, an, 20.0), 6.0, NOCHE.alfa(0.55)); g.texto_peso(n, v2(c.x, c.y - 15.0), z, 0.5, TIZA, Alinear::Centro);
        if o.vida < 20.0 { g.caja_redonda(rect(c.x - 20.0, c.y + 2.0, 40.0, 3.0), 1.5, Color::hex(0x3a2a30)); g.caja_redonda(rect(c.x - 20.0, c.y + 2.0, (40.0 * o.vida / 20.0).max(3.0), 3.0), 1.5, Color::hex(0xd8405a)); }
    }
    charla(a, m, &r.chat); let g = &mut m.pintor;
    if m.entrada.baja(Tecla::Tab) { let h = 44.0 + r.gente.len() as f32 * 22.0; let c = rect(t.x / 2.0 - 150.0, 110.0, 300.0, h); g.caja_redonda(c, 12.0, NOCHE.alfa(0.86)); g.texto_peso(&r.servidor, v2(t.x / 2.0, c.y + 12.0), 10.0, 0.7, ORO, Alinear::Centro); for (i, (id, n)) in r.gente.iter().enumerate() { g.texto(n, v2(t.x / 2.0, c.y + 36.0 + i as f32 * 22.0), 9.6, if *id == r.id { ORO } else { TIZA }, Alinear::Centro); } }
}
fn mundos(a: &mut App, m: &mut Motor) {
    let (z, vuelve) = marco(m, "Mis mundos", 700.0, 640.0);
    if vuelve { a.pantalla = Pantalla::Inicio; a.form.borrar = None; return; }
    let lista = rect(z.x, z.y, z.w, z.h - 68.0); let f = a.form.mundos.clone(); let borrar = a.form.borrar;
    let (mut entrar, mut quita) = (None, None); let mut rod = a.form.rod;
    if f.is_empty() { vacio(m, lista, "Todavía no tienes mundos: crea el primero aquí abajo"); }
    renglones(m, &mut rod, lista, 68.0, f.len(), |m, i, r| {
        let mut u = m.ui(); let (d, f) = &f[i]; let borra = borrar == Some(i);
        let (_, c) = u.ficha(&format!("mundo{i}"), rect(r.x, r.y, r.w - 116.0, r.h), false);
        let n = cabe(u.p, f.texto("nombre").unwrap_or("Mundo"), 13.0, r.w - 160.0); u.titulo(&n, v2(r.x + 18.0, r.y + 17.0), 13.0, Alinear::Izquierda);
        let min = f.num("jugado", 0.0f32) as i32 / 60; u.etiqueta(&format!("{} · {} h {:02} min", Modo::de(f).nombre(), min / 60, min % 60), v2(r.x + 18.0, r.y + 43.0), T4, Alinear::Izquierda);
        if u.boton(if borra { "¿Seguro?" } else { "Borrar" }, rect(r.derecha() - 104.0, r.y + 12.0, 104.0, 44.0), if borra { Estilo::Peligro } else { Estilo::Fantasma }) { quita = Some(i); }
        if c { entrar = Some(d.clone()); }
    });
    a.form.rod = rod;
    if m.ui().boton("Crear un mundo nuevo", rect(z.x, z.abajo() - 54.0, z.w, 54.0), Estilo::Principal) { a.pantalla = Pantalla::Nuevo; a.form.borrar = None; }
    if let Some(i) = quita { if borrar == Some(i) { if let Err(e) = std::fs::remove_dir_all(&f[i].0) { a.avisar(format!("No se pudo borrar: {e}")); } a.form.mundos = guardado::listar(); a.form.borrar = None; } else { a.form.borrar = Some(i); } }
    if let Some(d) = entrar { a.partida = Partida::cargar(d); a.pantalla = Pantalla::Jugando; }
}
fn nuevo(a: &mut App, m: &mut Motor) {
    let (z, vuelve) = marco(m, "Mundo nuevo", 880.0, 460.0);
    if vuelve { m.interfaz.soltar_foco(); a.pantalla = if a.form.mundos.is_empty() { Pantalla::Inicio } else { Pantalla::Mundos }; return; }
    let w = (z.w - 32.0) / 2.0; let (x, x2) = (z.x, z.x + w + 32.0);
    let mut u = m.ui(); let col = u.e.tema.apagado;
    u.etiqueta("Nombre", v2(x, z.y), T4, Alinear::Izquierda);
    let e1 = u.campo("nombre", rect(x, z.y + 16.0, w, 46.0), &mut a.form.nombre, "Mi mundo", 24);
    u.etiqueta("Semilla", v2(x, z.y + 80.0), T4, Alinear::Izquierda);
    let e2 = u.campo("semilla", rect(x, z.y + 96.0, w, 46.0), &mut a.form.semilla, "Vacía: una al azar", 24);
    u.interruptor("Empezar en un pueblo", rect(x, z.y + 158.0, w, 44.0), &mut a.form.pueblo);
    u.p.parrafo(if a.form.pueblo { "Partes con vecinos, camas y baúles cerca." } else { "Partes en plena naturaleza, lejos de todo." }, v2(x, z.y + 206.0), T4, w, col);
    let mut com = a.form.comandos.unwrap_or(a.form.modo == Modo::Libre); if u.interruptor("Permitir comandos", rect(x, z.y + 234.0, w, 44.0), &mut com) { a.form.comandos = Some(com); }
    const M: [Modo; 3] = [Modo::Supervivencia, Modo::Exploracion, Modo::Libre]; let mut i = M.iter().position(|q| *q == a.form.modo).unwrap_or(0);
    u.etiqueta("Cómo quieres jugar", v2(x2, z.y), T4, Alinear::Izquierda);
    if u.opcion("Modo", rect(x2, z.y + 16.0, w, 46.0), &M.map(|q| q.nombre()), &mut i) { a.form.modo = M[i]; }
    let t = match a.form.modo { Modo::Libre => "Todos los bloques sin límite, y puedes volar. Para construir lo que quieras.", Modo::Exploracion => "Sin volar: juntas materiales y fabricas en el taller, pero nada te hace daño.", Modo::Supervivencia => "Hambre, noche y enemigos. Hay un camino hasta el final, con tres jefes." };
    let alto = u.p.parrafo(t, v2(x2, z.y + 76.0), T3, w, col);
    if a.form.modo == Modo::Supervivencia {
        let v = crate::vida::Dificultad::TODAS; let mut i = v.iter().position(|q| *q == a.form.dif).unwrap_or(0); let y = z.y + 76.0 + alto + 18.0;
        u.etiqueta("Dificultad", v2(x2, y), T4, Alinear::Izquierda);
        let n: Vec<&str> = v.iter().map(|d| d.nombre()).collect(); if u.opcion("Dificultad", rect(x2, y + 16.0, w, 46.0), &n, &mut i) { a.form.dif = v[i]; }
        u.p.parrafo(a.form.dif.dato(), v2(x2, y + 76.0), T3, w, col);
    }
    let crear = u.boton("Crear y jugar", rect(z.x, z.abajo() - 58.0, z.w, 58.0), Estilo::Principal) || e1 || e2;
    if crear {
        let s = a.form.semilla.trim();
        let ahora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.as_nanos() as u64);
        let semilla = if s.is_empty() { revolver(ahora) % 1_000_000_000 } else { s.parse::<u64>().unwrap_or_else(|_| s.bytes().fold(7, |h, b| revolver(h ^ b as u64)) % 1_000_000_000) };
        let nombre = if a.form.nombre.trim().is_empty() { "Mi mundo".to_string() } else { a.form.nombre.trim().to_string() };
        // la carpeta usa solo letras seguras; el nombre real va dentro de la ficha
        let base: String = nombre.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let mut d = guardado::partidas().join(&base); let mut n = 2;
        while d.exists() { d = guardado::partidas().join(format!("{base}-{n}")); n += 1; }
        a.partida = Partida::nueva(Some(d), nombre, semilla, a.form.modo); a.partida.dif = a.form.dif; a.partida.comandos = a.form.comandos.take().unwrap_or(a.form.modo == Modo::Libre);
        if !a.form.pueblo { let v = a.partida.mundo.gen.inicio_libre(); a.partida.jug.caja.pies = v; a.partida.inicio = v; }
        a.partida.guardar(); m.interfaz.soltar_foco();
        a.form.nombre = "Mi mundo".into(); a.form.semilla.clear(); a.form.leidos = false; a.pantalla = Pantalla::Jugando;
    }
}
/// Tarjeta con la versión nueva, abajo a la derecha del menú.
fn actualizacion(a: &mut App, m: &mut Motor) {
    let Some(v) = a.act.nuevas.first() else { return };
    let (n, t, tactil) = (v.numero().to_string(), m.pintor.tamano(), m.entrada.tactil);
    let r = rect(t.x - 412.0, t.y - 166.0, 380.0, 136.0); let mut u = m.ui(); u.panel(r);
    u.titulo(&format!("Salió la versión {n}"), v2(r.x + 26.0, r.y + 24.0), T2, Alinear::Izquierda);
    let abajo = rect(r.x + 24.0, r.y + 66.0, r.w - 48.0, 46.0);
    if !tactil { u.etiqueta("Ábrela desde el launcher", v2(r.x + 26.0, r.y + 46.0), T4, Alinear::Izquierda); }
    else if let Some(k) = a.act.avance() { u.etiqueta(&format!("Descargando {:.0} %", k * 100.0), v2(r.x + 26.0, r.y + 46.0), T4, Alinear::Izquierda); u.avance(rect(abajo.x, abajo.y + 12.0, abajo.w, 18.0), k); return; }
    else { if !a.act.aviso.is_empty() { u.etiqueta(&a.act.aviso.clone(), v2(r.x + 26.0, r.y + 46.0), T4, Alinear::Izquierda); } if u.boton(if a.act.lista() && a.act.directa() { "Reiniciar y listo" } else { "Actualizar" }, rect(abajo.x, abajo.y, 172.0, abajo.h), Estilo::Principal) { a.act.instalar(); } }
    if m.ui().boton("Qué trae", rect(abajo.x + 184.0, abajo.y, abajo.w - 184.0, abajo.h), Estilo::Normal) { a.pantalla = Pantalla::Novedades; }
}
/// Novedades de cada versión, tomadas de `NOVEDADES.md`.
fn novedades(a: &mut App, m: &mut Motor) {
    let (z, vuelve) = marco(m, "Novedades", 760.0, 660.0);
    if vuelve { a.pantalla = Pantalla::Inicio; return; }
    m.ui().hueco(z); let z = z.crecer(-14.0);
    let y0 = m.rodar(&mut a.form.rod, z, 0.0, a.form.baja.max(z.h));
    m.pintor.recortar(Some(z)); let (mut y, w) = (z.y + 4.0 - y0, z.w - 44.0);
    let nuevas: String = a.act.nuevas.iter().map(|v| format!("# {} · disponible\n{}\n\n", v.numero(), v.notas)).collect();
    for l in nuevas.lines().chain(include_str!("../../NOVEDADES.md").lines()) {
        if y > z.abajo() + 40.0 { // más abajo no se ve: basta con sumar su alto aproximado
            y += if l.starts_with("# ") { 34.0 } else if l.starts_with("- ") { (m.pintor.fuente.medir(l, T3) / w).ceil() * 17.0 + 8.0 } else { 12.0 }; continue; }
        if let Some(v) = l.strip_prefix("# ") { m.pintor.texto_peso(&format!("Versión {v}"), v2(z.x + 8.0, y + 6.0), 13.0, 0.6, ORO, Alinear::Izquierda); y += 34.0; }
        else if let Some(x) = l.strip_prefix("- ") { m.pintor.caja(rect(z.x + 10.0, y + 3.0, 5.0, 5.0), ORO); y += m.pintor.parrafo(x, v2(z.x + 26.0, y), T3, w, TIZA) + 8.0; }
        else { y += 12.0; }
    }
    m.pintor.recortar(None); a.form.baja = y + y0 - z.y;
}
pub fn muerte(a: &mut App, m: &mut Motor) {
    velo(m, 0.62); let c = m.pintor.tamano() / 2.0; let dura = a.partida.dif == crate::vida::Dificultad::Hardcore;
    sobre(&mut m.pintor, a.partida.vida.causa, c - v2(0.0, 110.0), 21.0, TIZA, Alinear::Centro);
    sobre(&mut m.pintor, if dura { "Era tu única vida en este mundo" } else if a.op.conserva { "Tu bolsa sigue contigo" } else { "Tus cosas quedaron donde caíste: tienes cinco minutos para ir a buscarlas" }, c - v2(0.0, 66.0), T3, if dura { ORO } else { TIZA }, Alinear::Centro);
    let (b1, b2) = (rect(c.x - 170.0, c.y - 24.0, 340.0, 58.0), rect(c.x - 170.0, c.y + 48.0, 340.0, 50.0));
    let seguir = m.ui().boton(if dura { "Recorrerlo volando" } else { "Volver a levantarse" }, b1, Estilo::Principal); let salir = m.ui().boton("Guardar y salir", b2, Estilo::Normal);
    if seguir || salir { if dura { a.partida.fantasma(); } else { a.partida.revivir(); } if salir { a.al_menu(m); } else { a.pantalla = Pantalla::Jugando; } }
}
/// Final del juego: aparece al vencer al Piuchén.
pub fn creditos(a: &mut App, m: &mut Motor) {
    velo(m, 0.88);
    let t = m.pintor.tamano();
    a.form.baja += m.dt * 26.0;
    let horas = a.partida.reloj / 3600.0;
    let l: Vec<(String, f32, Color)> = [("Se calló el silbido", 26.0, TIZA), ("", 14.0, TIZA), ("El Piuchén cayó más abajo de donde hay abajo,", 11.0, TIZA), ("y las islas del Confín quedaron quietas por primera vez.", 11.0, TIZA), ("Volviste a tu mundo con olor a azufre. Nadie supo qué decir.", 11.0, TIZA), ("Así que alguien puso la tetera.", 11.0, ORO), ("", 24.0, TIZA), ("NALCARIA", 22.0, ORO), ("Un juego de Mateo Zapata", 12.0, TIZA), ("Hecho con el motor Puelche", 11.0, TIZA), ("Sonidos y parte de la música: gente que los regaló en Freesound (CC0)", 9.5, TIZA), ("", 14.0, TIZA), ("Inspirado en relatos de los pueblos mapuche, huilliche,", 9.5, TIZA), ("aymara, lickanantay y aónikenk, y en la mitología de Chiloé", 9.5, TIZA), ("", 14.0, TIZA)].into_iter().map(|(s, k, c)| (s.to_string(), k, c)).chain([(format!("Jugaste {:.0} h {:.0} min en «{}»", horas.floor(), horas.fract() * 60.0, a.partida.nombre), 10.0, TIZA), (String::new(), 14.0, TIZA), ("El mundo sigue siendo tuyo".into(), 13.0, ORO)]).collect();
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
    velo(m, 1.0); let t = m.pintor.tamano(); let k = a.partida.mundo.avance(a.partida.jug.caja.pies, 3); let c = t / 2.0;
    logo(&mut m.pintor, c - v2(0.0, 74.0), 1.6);
    m.pintor.texto_peso(match a.partida.dim() { crate::enemigos::MINCHE => "Bajando a la Minche Mapu…", crate::enemigos::CESARES => "Buscando la ciudad en la niebla…", crate::enemigos::CONFIN => "Más allá no hay nada…", _ => "Levantando la cordillera…" }, c + v2(0.0, 16.0), 13.0, 0.6, TIZA, Alinear::Centro);
    m.ui().avance(rect(c.x - 170.0, c.y + 50.0, 340.0, 18.0), k);
}
fn casilla(a: &App, p: &mut Pintor, r: Rect, q: Pila, encima: bool, elegido: bool, cuenta: bool) {
    p.nueve(r, if elegido { T::UiElegida } else { T::UiCasilla } as u32, 6.0 / 32.0, 48.0, Color::BLANCO);
    if encima { p.caja(r.crecer(-3.0), Color::BLANCO.alfa(0.14)); }
    if let Some((b, n)) = q {
        a.dib.icono(p, b, r.centro() - v2(0.0, 1.0), r.w * 0.36, 1.0);
        if utiles::se_gasta(b) { if n < 99 { let k = n as f32 / 99.0; let q = rect(r.x + 7.0, r.abajo() - 9.0, r.w - 14.0, 4.0); p.caja(q, Color::hex(0x0c1512)); p.caja(rect(q.x, q.y, (q.w * k).max(2.0), q.h - 1.0), Color::de_vec3(v3(0.90, 0.22, 0.20).mezcla(v3(0.45, 0.86, 0.42), k))); } }
        else if cuenta && n > 1 { sobre(p, &n.to_string(), v2(r.derecha() - 5.0, r.abajo() - 15.0), T4 + 0.5, TIZA, Alinear::Derecha); }
    }
}
pub fn hud(a: &mut App, m: &mut Motor) {
    if matches!(a.pantalla, Pantalla::Jugando | Pantalla::Chat) { compania(a, m); }
    let t = m.pintor.tamano(); let c = t / 2.0; let p = &a.partida; let g = &mut m.pintor; let tac = m.entrada.tactil;
    if p.destello > 0.0 { g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0xfff4dc).alfa(p.destello.min(1.0))); }
    let jugando = a.pantalla == Pantalla::Jugando; let sup = p.modo == Modo::Supervivencia;
    if jugando {
        // tocando el mundo no hace falta mira: el avance sigue al dedo
        let gestos = tac && a.op.gestos && !m.entrada.con_mando;
        if gestos { a.tactil.cursor(g, 0.0); } else if p.vista < 2 { for (w, h, k) in [(18.0, 4.0, NOCHE.alfa(0.5)), (4.0, 18.0, NOCHE.alfa(0.5)), (16.0, 2.0, TIZA), (2.0, 16.0, TIZA)] { g.caja(Rect::centrado(c, w, h), k); } }
        if let Some((n, d)) = &p.ficha { let w = g.fuente.medir(n, T2).max(g.fuente.medir(d, T4)) + 32.0; let r = rect(c.x - w / 2.0, c.y + 34.0, w, if d.is_empty() { 32.0 } else { 52.0 }); cartel(g, r, 1.0); g.texto_peso(n, v2(c.x, r.y + 10.0), T2, 0.6, ORO, Alinear::Centro); g.texto(d, v2(c.x, r.y + 32.0), T4, TIZA, Alinear::Centro); }
        if p.quema > 0.0 { let k = (p.quema * 2.0).min(1.0); g.degradado(rect(0.0, 0.0, t.x, t.y), Color::hex(0xff6a1a).alfa(0.25 * k), Color::hex(0xff3a0a).alfa(0.6 * k)); }
    }
    let mut techo = if tac { 6.0 } else { 14.0 };
    if a.op.brujula { // rumbo, lugar y hora
        let r = rect(c.x - 136.0, techo, 272.0, 46.0); cartel(g, r, 1.0); techo += 54.0; let grados = p.jug.giro.to_degrees();
        for (i, n) in ["N", "NE", "E", "SE", "S", "SO", "O", "NO"].iter().enumerate() {
            let d = (i as f32 * 45.0 - grados + 540.0).rem_euclid(360.0) - 180.0;
            if d.abs() < 78.0 { let k = 1.0 - (d.abs() / 78.0).powi(2); g.texto_peso(n, v2(c.x + d * 1.5, r.y + 8.0), if n.len() == 1 { T3 } else { 7.6 }, 0.5, if *n == "N" { ORO } else { TIZA }.alfa(k), Alinear::Centro); }
        }
        let h = (p.hora * 24.0) as i32; let s = cabe(g, &p.lugar, T4, 200.0);
        g.texto(&if p.dim() == 0 { format!("{s} · {:02}:{:02}", h, (p.hora * 1440.0) as i32 % 60) } else { s }, v2(c.x, r.y + 27.0), T4, TIZA, Alinear::Centro);
        if let Some((v, n)) = p.rumbo.filter(|_| p.dim() == 0) { let d = (v.x.atan2(-v.y).to_degrees() - grados + 540.0).rem_euclid(360.0) - 180.0; let x = c.x + (d * 1.5).clamp(-124.0, 124.0); g.triangulo(v2(x - 6.0, r.y - 1.0), v2(x + 6.0, r.y - 1.0), v2(x, r.y + 7.0), ORO); if d.abs() < 25.0 && jugando { sobre(g, &format!("{n} · {:.0} m", v.largo()), v2(c.x, techo - 2.0), T4, ORO, Alinear::Centro); techo += 16.0; } }
    }
    if p.dormir > 0.0 { let k = (p.dormir / 1.2).min((3.0 - p.dormir) / 1.2).clamp(0.0, 1.0); g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0x05080c).alfa(k)); }
    if !jugando { return; }
    let cs = tactil::casillas(t, tac);
    for i in 0..9 { casilla(a, g, cs[i], p.bolsa.p[i], false, i == p.bolsa.mano, !p.libre); }
    // jefe a la vista, o el paso siguiente del camino
    if let Some((n, k)) = p.jefe() { let r = rect(c.x - 200.0, techo + 18.0, 400.0, 16.0); sobre(g, n, v2(c.x, techo), T2, TIZA, Alinear::Centro); g.nueve(r, T::UiBarra as u32, 6.0 / 32.0, 32.0, Color::BLANCO); g.caja(rect(r.x + 4.0, r.y + 4.0, (r.w - 8.0) * k, r.h - 8.0), Color::hex(0xc8303c)); }
    else if a.op.indicaciones && sup && !(p.hitos & 1 << 16 > 0 && p.reloj > 30.0) { let s = p.siguiente(); let w = g.fuente.medir(s, T4) + 42.0; let r = rect(c.x - w / 2.0, techo, w, 26.0); cartel(g, r, 0.8); g.caja(rect(r.x + 12.0, r.y + 9.0, 7.0, 7.0), ORO); g.texto(s, v2(r.x + 28.0, r.y + 8.0), T4, TIZA, Alinear::Izquierda); }
    if sup { let k = p.tras_golpe * utiles::golpe(p.bolsa.actual()).1; if k < 1.0 && p.bolsa.actual().is_some_and(|b| utiles::util(b).is_some()) { let r = rect(c.x - 16.0, c.y + 18.0, 32.0, 4.0); g.caja(r, NOCHE.alfa(0.7)); g.caja(rect(r.x, r.y, 32.0 * k, 4.0), TIZA); } }
    let sube = if sup && !tac { 28.0 } else { 0.0 };
    if let Some(b) = p.bolsa.actual() { let k = (2.4 - p.cambio_mano).clamp(0.0, 1.0); if k > 0.0 { sobre(g, def(b).nombre, v2(c.x, cs[0].y - 32.0 - sube), T2, TIZA.alfa(k), Alinear::Centro); } }
    if sup {
        let (x0, x1, y) = if tac { (18.0, 18.0 + 2.0 * (10.0 * 20.0 + 12.0), 24.0) } else { (cs[0].x, cs[8].derecha(), cs[0].y - 17.0) };
        let paso = ((x1 - x0) / 2.0 - 12.0) / 10.0; let (hx, hy) = if tac { (x0 + 10.0 * paso, y + 23.0) } else { (x1, y) };
        let def_ = p.bolsa.defensa().0; if tac { g.caja(rect(8.0, 8.0, 10.0 * paso + 20.0, if def_ > 0.0 { 78.0 } else { 56.0 }), NOCHE.alfa(0.45)); }
        let tiembla = |i: i32, v: f32| if v <= 5.0 { ((m.tiempo * 14.0) as f32 + i as f32 * 2.0).sin() * 1.3 } else { 0.0 };
        for i in 0..10 {
            let k = |v: f32| (v / 2.0 - i as f32).clamp(0.0, 1.0);
            corazon(g, v2(x0 + paso * (i as f32 + 0.5), y + tiembla(i, p.vida.salud)), 7.6, k(p.vida.salud));
            empanada(g, v2(if tac { x0 + paso * (i as f32 + 0.5) } else { hx - paso * (i as f32 + 0.5) }, hy + tiembla(i, p.vida.hambre)), 7.8, k(p.vida.hambre));
            if def_ > 0.0 { escudo(g, v2(x0 + paso * (i as f32 + 0.5), if tac { hy + 22.0 } else { y - 20.0 }), 6.6, k(def_)); }
        }
        if p.vida.aire < 11.9 { for i in 0..10 { if p.vida.aire / 1.2 > i as f32 { g.anillo(v2(hx - paso * (i as f32 + 0.5), if tac { hy + 46.0 } else { y - 20.0 }), 5.5, 1.6, Color::hex(0x9fe0ee)); } } }
        if p.vida.golpe > 0.0 { g.caja(rect(0.0, 0.0, t.x, t.y), Color::hex(0xc02030).alfa(0.32 * p.vida.golpe)); }
    }
    if p.jug.vuela && !tac { let r = rect(c.x + 148.0, 14.0, 78.0, 28.0); cartel(g, r, 1.0); g.texto("Volando", v2(r.centro().x, r.y + 9.0), T4, ORO, Alinear::Centro); }
    if p.reloj < 14.0 { let k = (14.0 - p.reloj).min(1.0); sobre(g, if m.entrada.con_mando { "R2 rompe  ·  L2 coloca o usa  ·  Y abre la bolsa y el taller" } else if tac { "Toca para poner, usar o pegar  ·  mantén apretado para romper" } else if p.libre { "Espacio dos veces para volar  ·  E abre los bloques" } else { "Clic izquierdo rompe, derecho coloca o usa  ·  E abre la bolsa y el taller" }, v2(c.x, cs[0].y - 62.0 - sube), T3, TIZA.alfa(k), Alinear::Centro); }
    if a.op.fps && !a.info { sobre(g, &format!("{:.0} fps", m.rendimiento.medida().fps), v2(t.x - 14.0, if tac { t.y * 0.36 } else { 14.0 }), T4, ORO, Alinear::Derecha); }
}
/// Media coraza por punto.
fn escudo(g: &mut Pintor, c: Vec2, r: f32, lleno: f32) { let f = |g: &mut Pintor, r: f32, k: Color| { g.caja(rect(c.x - r * 0.8, c.y - r * 0.9, r * 1.6, r), k); g.triangulo(c + v2(-r * 0.8, r * 0.08), c + v2(r * 0.8, r * 0.08), c + v2(0.0, r), k); }; f(g, r * 1.25, Color::hex(0x0c1512).alfa(0.8)); f(g, r, Color::hex(0x3a4240)); if lleno > 0.0 { f(g, r * if lleno < 1.0 { 0.62 } else { 1.0 }, Color::hex(0xc4ced2)); } }

/// En qué pestaña del taller va cada receta.
fn clase(r: &Receta) -> usize {
    let d = def(r.da);
    if d.grupo == Grupo::Cobre { 6 }
    else if d.grupo == Grupo::Comida || matches!(r.junto, Some(F::CocinaLena | F::CocinaGas | F::Parrilla | F::Fogon)) { 3 }
    else if utiles::prenda(r.da).is_some() || matches!(utiles::util(r.da), Some((utiles::Clase::Corvo, _))) || r.da == BOLEADORAS { 2 }
    else if d.grupo == Grupo::Herramientas || r.junto == Some(F::Horno) || matches!(r.da, UMBRAL_MINCHE | UMBRAL_CESARES | UMBRAL_CONFIN) { 1 }
    else if r.da >= crate::muebles::PRIMERO { 4 } else { 5 }
}
const TALLER: [(&str, Bloque); 7] = [("Todo", BALDE), ("Útiles", PICOTA_HIERRO), ("Ropa y armas", CORAZA_HIERRO), ("Cocina", EMPANADA), ("Casa", 0), ("Bloques", LADRILLO), ("Cobre", 60001)];
const CATALOGO: [(&str, Bloque, Option<Grupo>); 10] = [("Todo", BALDE, None), ("Tierra", PASTO, Some(Grupo::Terreno)), ("Madera", TRONCO_ARAUCARIA, Some(Grupo::Madera)), ("Obra", LADRILLO, Some(Grupo::Construccion)), ("Verde", COPIHUE, Some(Grupo::Naturaleza)), ("Muebles", 0, Some(Grupo::Muebles)), ("Comida", EMPANADA, Some(Grupo::Comida)), ("Útiles", PICOTA_HIERRO, Some(Grupo::Herramientas)), ("Cobre", 60001, Some(Grupo::Cobre)), ("Seres", 60002, Some(Grupo::Seres))];

pub fn inventario(a: &mut App, m: &mut Motor) {
    velo(m, 0.45);
    if let Some(f) = a.partida.estacion.take() { a.form.grupo = if f == F::Horno { 1 } else { 3 }; a.form.posible = true; }
    let t = m.pintor.tamano(); let tac = m.entrada.tactil; let con = m.entrada.con_mando;
    let (w, h) = if baja(m) { (t.x - if tac { 40.0 } else { 14.0 }, t.y - 10.0) } else { (1010.0f32.min(t.x - 12.0), 512.0f32.min(t.y - 12.0)) };
    let o = v2(((t.x - w) / 2.0).round(), ((t.y - h) / 2.0).round()); m.ui().panel(rect(o.x, o.y, w, h));
    const E: f32 = 4.0; let borde = 20.0;
    let lb = ((w * 0.48 - borde) / 9.0 - E).clamp(38.0, 50.0).floor(); let anb = 9.0 * (lb + E) - E; let xb = o.x + w - borde - anb;
    let (libre, cofre) = (a.partida.libre, a.partida.cofre); let mut globo: Option<String> = None;
    let der = m.entrada.boton_pulsado(Boton::Derecho) || m.entrada.mando().pulsado(BotonMando::X); let rapido = m.entrada.mando().pulsado(BotonMando::Y); let mayus = m.entrada.baja(Tecla::Mayus) || rapido;
    let izq = rect(o.x + borde, o.y + borde, xb - o.x - borde - 24.0, h - 2.0 * borde);
    al_dia(a, a.form.grupo + if cofre.is_some() { 50 } else { 0 });
    // ---- izquierda: baúl, catálogo o taller
    if let Some(c) = cofre {
        let q = a.partida.mundo.leer(c[0], c[1], c[2]); let bota = crate::muebles::es(q, F::Basurero);
        m.ui().titulo(def(q).nombre, v2(izq.x + 4.0, izq.y + 8.0), T2 + 2.0, Alinear::Izquierda); m.ui().etiqueta(if bota { "Lo que dejes aquí se bota al cerrar" } else { "Lo que guardes queda aquí" }, v2(izq.x + 4.0, izq.y + 34.0), T4, Alinear::Izquierda);
        let cols = (((izq.w + E) / (lb + E)) as usize).clamp(3, 9);
        if m.ui().boton("Sacar todo", rect(izq.derecha() - 120.0, izq.y, 120.0, 44.0), Estilo::Normal) { if let Some(casa) = a.partida.mundo.cofres.get_mut(&c) { for q in casa.iter_mut() { if let Some((b, n)) = q.take() { let r = a.partida.bolsa.agregar(b, n); if r > 0 { *q = Some((b, r)); } } } } }
        for i in 0..COFRE {
            let r = rect(izq.x + (i % cols) as f32 * (lb + E), izq.y + 62.0 + (i / cols) as f32 * (lb + E), lb, lb); let u = &mut m.ui(); let (s, k) = u.zona(&format!("cofre{i}"), r);
            let q = a.partida.mundo.cofres.get(&c).and_then(|p| p[i]); casilla(a, u.p, r, q, s, false, true); if s { if let Some(q) = q { globo = Some(def(q.0).nombre.into()); } }
            let k = k || s && rapido;
            if s && (k || der) { let p = &mut a.partida; let casa = p.mundo.cofres.entry(c).or_insert([None; COFRE]);
                if k && mayus { if let Some((b, n)) = casa[i].take() { let r = p.bolsa.agregar(b, n); if r > 0 { casa[i] = Some((b, r)); } } } else { Bolsa::clic_en(&mut p.bolsa.cursor, &mut casa[i], if k { a.form.una } else { true }); } }
        }
    } else {
        // pestañas con dibujo al costado: caben al pulgar y se reconocen sin leer
        let n = if libre { CATALOGO.len() } else { TALLER.len() }; if a.form.grupo >= n { a.form.grupo = 0; }
        let k = ((izq.h + 6.0) / n as f32).min(66.0); let an = if tac { 56.0 } else { 92.0 };
        for i in 0..n {
            let (nom, ico) = if libre { (CATALOGO[i].0, CATALOGO[i].1) } else { TALLER[i] }; let ico = match ico { 0 => crate::muebles::mueble(F::Silla, 0), 60001 => crate::muebles::mueble(F::Modulo, 7), 60002 => HUEVOS + crate::fauna::TODAS.iter().position(|e| *e == crate::fauna::Especie::Puma).unwrap() as Bloque, b => b };
            let r = rect(izq.x, izq.y + i as f32 * k, an, k - 6.0); let u = &mut m.ui(); let (s, c) = u.ficha(nom, r, a.form.grupo == i); let alto = if tac { 0.0 } else { 7.0 };
            a.dib.icono(u.p, ico, r.centro() - v2(0.0, alto), (r.h * 0.30).min(17.0), 1.0); if !tac { u.etiqueta(nom, v2(r.centro().x, r.abajo() - 16.0), 8.2, Alinear::Centro); } else if s { globo = Some(nom.into()); }
            if c { a.form.grupo = i; }
        }
        let salto = m.entrada.mando().pulsado(BotonMando::R1) as usize + (n - 1) * m.entrada.mando().pulsado(BotonMando::L1) as usize; if salto > 0 { a.form.grupo = (a.form.grupo + salto) % n; }
        let z = rect(izq.x + an + 12.0, izq.y, izq.w - an - 12.0, izq.h);
        let ab = if libre { z.w } else { z.w - 172.0 }; m.ui().campo("buscar", rect(z.x, z.y, ab, 44.0), &mut a.form.busca, "Buscar…", 20);
        if !libre { m.ui().interruptor("Lo que puedo", rect(z.derecha() - 160.0, z.y, 156.0, 44.0), &mut a.form.posible); }
        let f = simple(&a.form.busca); let detalle = if libre { 0.0 } else { 104.0 };
        let zona = rect(z.x, z.y + 54.0, z.w, z.h - 54.0 - detalle - if libre { 0.0 } else { 10.0 }); m.ui().hueco(zona); let zona = zona.crecer(-6.0);
        let l = if tac { 52.0 } else { 46.0 }; let cols = (((zona.w - 10.0 + E) / (l + E)) as usize).max(3); let l = ((zona.w - 10.0 + E) / cols as f32 - E).floor();
        // en el taller, las recetas que dan lo mismo se muestran juntas y se usa la que alcance
        a.form.cerca.0 = a.form.cerca.0.wrapping_add(1);
        if !libre && a.form.cerca.0 % 20 == 1 { a.form.cerca.1 = [F::Horno, F::CocinaLena, F::CocinaGas, F::Parrilla, F::Fogon, F::Bosca, F::Tostador, F::Microondas, F::Hervidor, F::Tetera, F::Juguera, F::Telar, F::Lavadora].into_iter().filter(|f| a.partida.cerca(*f)).collect(); }
        let sitio = |a: &App, r: &Receta| r.junto.is_none_or(|f| a.form.cerca.1.contains(&f)); let va = |a: &App, r: &Receta| sitio(a, r) && a.partida.bolsa.alcanza(r);
        let mut v: Vec<(Bloque, bool)> = vec![];
        if libre { let g = CATALOGO[a.form.grupo].2; v = catalogo().filter(|b| { let d = def(*b); g.is_none_or(|g| g == d.grupo) && simple(d.nombre).contains(&f) }).map(|b| (b, true)).collect(); }
        else { for r in UTILES.iter() { if (a.form.grupo > 0 && clase(r) != a.form.grupo) || !simple(def(r.da).nombre).contains(&f) { continue; } let si = va(a, r); match v.iter_mut().find(|q| q.0 == r.da) { Some(q) => q.1 |= si, None => v.push((r.da, si)) } } if a.form.posible { v.retain(|q| q.1); } }
        if v.is_empty() { vacio(m, zona, if libre || !f.is_empty() { "Nada se llama así" } else if a.form.grupo == 3 { "Acércate a una cocina o fogón con algo crudo" } else { "Junta materiales para fabricar" }); }
        let filas = v.len().div_ceil(cols) as f32; let y = m.rodar(&mut a.form.rod, zona, l, filas * (l + E));
        m.pintor.recortar(Some(zona)); m.interfaz.corte = Some(zona); let mut hacer: Option<Bloque> = None;
        for (i, (b, si)) in v.iter().enumerate() {
            let r = rect(zona.x + (i % cols) as f32 * (l + E), zona.y + (i / cols) as f32 * (l + E) - y, l, l); if !r.toca(&zona) { continue; }
            let u = &mut m.ui(); let (s, c) = u.zona(&format!("cat{b}"), r); let c = c || s && rapido;
            casilla(a, u.p, r, Some((*b, if utiles::se_gasta(*b) { 99 } else { 1 })), s, !libre && a.form.receta == Some(*b), false);
            if !si { u.p.caja(r.crecer(-2.0), Color::hex(0x14231e).alfa(0.62)); } if s { globo = Some(def(*b).nombre.into()); }
            if !c { continue; }
            if !libre { if a.form.receta == Some(*b) && *si { hacer = Some(*b); } a.form.receta = Some(*b); }
            else if tac { a.partida.bolsa.traer(*b, MAX); a.partida.cambio_mano = 0.0; a.avisar(format!("{}: listo en tu mano", def(*b).nombre)); }
            else if mayus { a.partida.bolsa.traer(*b, MAX); } else if a.partida.bolsa.cursor.is_some() { a.partida.bolsa.cursor = None; } else { a.partida.bolsa.cursor = Some((*b, if utiles::se_gasta(*b) { 99 } else { MAX })); }
        }
        m.interfaz.corte = None; m.pintor.recortar(None);
        // qué lleva lo elegido, y el botón para hacerlo
        if !libre {
            let q = rect(z.x, z.abajo() - detalle, z.w, detalle); m.ui().hueco(q);
            let elegida = a.form.receta.and_then(|b| { let v: Vec<&Receta> = UTILES.iter().filter(|r| r.da == b).collect(); v.iter().find(|r| va(a, r)).or(v.iter().find(|r| sitio(a, r))).or(v.first()).copied() });
            if let Some(r) = elegida {
                let (si, lugar) = (va(a, r), sitio(a, r)); let d = def(r.da); a.dib.icono(&mut m.pintor, r.da, v2(q.x + 34.0, q.y + 34.0), 20.0, 1.0);
                let ancho = q.w - 128.0 - 64.0; let n = cabe(&m.pintor, &if r.n > 1 && !utiles::se_gasta(r.da) { format!("{} ×{}", d.nombre, r.n) } else { d.nombre.into() }, T2, ancho); m.ui().titulo(&n, v2(q.x + 64.0, q.y + 14.0), T2, Alinear::Izquierda);
                let dato = match (r.junto, utiles::prenda(r.da), utiles::util(r.da)) { (Some(f), _, _) => (if lugar { format!("Junto a: {}", crate::muebles::nombre(f)) } else { format!("Acércate a: {}", crate::muebles::nombre(f)) }, !lugar), (_, Some(_), _) => (format!("Defensa {:.0}", utiles::coraza(r.da)), false), (_, _, Some(_)) => (format!("Daño {:.0}", utiles::golpe(Some(r.da)).0), false), _ => (String::new(), false) };
                let k = if dato.1 { ORO } else { Color::hex(0xc4d2c6) }; m.pintor.texto(&dato.0, v2(q.x + 64.0, q.y + 36.0), T4, k, Alinear::Izquierda);
                let mut x = q.x + 14.0; let y = q.y + 76.0;
                for (de, n) in &r.de { let ya = a.partida.bolsa.sirven(*de); let ok = ya >= *n as u32; let s = format!("{}/{n}", ya.min(999)); let an = 34.0 + m.pintor.fuente.medir(&s, T4) + 12.0; let c = rect(x, y - 16.0, an, 34.0); if x + an > q.derecha() - 10.0 { break; }
                    let (enc, _) = m.ui().zona(&format!("ing{de}"), c); if enc { globo = Some(if *de == TABLAS_LENGA { "Cualquier tabla".into() } else { def(*de).nombre.into() }); }
                    a.dib.icono(&mut m.pintor, *de, v2(x + 14.0, y), 12.0, 1.0); m.pintor.texto_peso(&s, v2(x + 30.0, y - 4.0), T4, 0.4, if ok { TIZA } else { Color::hex(0xff9a8a) }, Alinear::Izquierda); x += an; }
                if m.ui().boton("Hacer", rect(q.derecha() - 122.0, q.y + 12.0, 110.0, 44.0), if si { Estilo::Principal } else { Estilo::Normal }) && si { hacer = Some(r.da); }
                if let Some(b) = hacer { if let Some(r) = UTILES.iter().find(|r| r.da == b && va(a, r)) { let veces = if mayus { 99 } else { 1 }; let mut n = 0; while n < veces && a.partida.bolsa.alcanza(r) && a.partida.bolsa.fabricar(r) { n += 1; } if n == 0 { a.avisar("No te queda espacio en la bolsa"); } else { m.audio.tocar(&a.son.tomar, Bus::Efectos, 0.4, 1.1); } } }
            } else { m.ui().etiqueta(if tac { "Toca algo para ver qué necesitas" } else { "Elige algo para ver qué necesitas" }, q.centro() - v2(0.0, 5.0), T3, Alinear::Centro); }
        }
    }
    // ---- derecha: lo puesto y la bolsa
    let y0 = o.y + borde; let cerrar = m.ui().boton("Cerrar", rect(o.x + w - borde - 104.0, y0, 104.0, 44.0), Estilo::Normal);
    if !libre {
        for i in 0..4 {
            let r = rect(xb + i as f32 * (lb + E), y0, lb, lb.min(46.0)); let u = &mut m.ui(); let (s, c) = u.zona(&format!("puesta{i}"), r); let q = a.partida.bolsa.puesta[i]; casilla(a, u.p, r, q, s, false, true);
            if q.is_none() { a.dib.icono(u.p, [SOMBRERO_HIERRO, CORAZA_HIERRO, PANTALON_HIERRO, ZAPATILLAS_HIERRO][i], r.centro(), r.w * 0.3, 0.22); }
            if s { globo = Some(q.map_or(["Sombrero", "Manta o coraza", "Pantalón", "Zapatillas"][i].into(), |q| format!("{}: {:.0} de defensa", def(q.0).nombre, utiles::coraza(q.0)))); }
            let bo = &mut a.partida.bolsa; if c && bo.cursor.is_none_or(|q| utiles::prenda(q.0).is_some_and(|p| p.0 == i)) { std::mem::swap(&mut bo.cursor, &mut bo.puesta[i]); }
        }
        let x = xb + 4.0 * (lb + E) + 8.0; m.ui().etiqueta("Defensa", v2(x, y0 + 8.0), T4, Alinear::Izquierda); let d = a.partida.bolsa.defensa().0; m.ui().titulo(&format!("{d:.0} de 20"), v2(x, y0 + 24.0), T2, Alinear::Izquierda);
    } else { m.ui().titulo("Tu bolsa", v2(xb, y0 + 14.0), T2 + 2.0, Alinear::Izquierda); }
    let y1 = y0 + if baja(m) { 60.0 } else { 78.0 }; let y2 = y1 + 3.0 * (lb + E) + 14.0;
    for i in 0..36 {
        let (col, y) = if i < 9 { (i, y2) } else { ((i - 9) % 9, y1 + ((i - 9) / 9) as f32 * (lb + E)) }; let r = rect(xb + col as f32 * (lb + E), y, lb, lb);
        let u = &mut m.ui(); let (s, c) = u.zona(&format!("bolsa{i}"), r); let c = c || s && rapido; casilla(a, u.p, r, a.partida.bolsa.p[i], s, i == a.partida.bolsa.mano, !libre);
        if !s { continue; } if let Some(q) = a.partida.bolsa.p[i] { globo = Some(def(q.0).nombre.into()); }
        let bo = &mut a.partida.bolsa;
        if c && mayus && cofre.is_some() { if let Some((q, n)) = bo.p[i].take() { let mut n = n; let casa = a.partida.mundo.cofres.entry(cofre.unwrap()).or_insert([None; COFRE]); if !utiles::se_gasta(q) { for p in casa.iter_mut().flatten() { if p.0 == q { let k = n.min(MAX - p.1.min(MAX)); p.1 += k; n -= k; } } } if n > 0 { match casa.iter_mut().find(|p| p.is_none()) { Some(p) => *p = Some((q, n)), None => bo.p[i] = Some((q, n)) } } } }
        else if c && mayus && bo.p[i].is_some_and(|q| utiles::prenda(q.0).is_some()) { bo.vestir(i); }
        else if c && mayus { if let Some(q) = bo.p[i].take() { let d = if i < 9 { 9..36 } else { 0..9 }; match d.clone().find(|k| bo.p[*k].is_none()) { Some(k) => bo.p[k] = Some(q), None => bo.p[i] = Some(q) } } }
        else if c { if tac && i < 9 { bo.mano = i; } bo.clic(i, a.form.una); } else if der { bo.clic(i, true); }
    }
    let y3 = y2 + lb + 14.0;
    if tac {
        m.ui().interruptor("Mover de a uno", rect(xb, y3, 190.0, 44.0), &mut a.form.una);
        if let Some((q, n)) = a.partida.bolsa.cursor { let r = rect(xb + anb - 178.0, y3 - 2.0, 178.0, 48.0); m.ui().hueco(r); a.dib.icono(&mut m.pintor, q, v2(r.x + 26.0, r.y + 23.0), 16.0, 1.0); if !libre { sobre(&mut m.pintor, &n.to_string(), v2(r.x + 46.0, r.y + 28.0), T4, TIZA, Alinear::Derecha); }
            if m.ui().boton("Botar", rect(r.x + 64.0, r.y + 4.0, 108.0, 40.0), Estilo::Normal) { a.partida.bolsa.cursor = None; if !libre { a.partida.tirar_adelante(q, n); } } }
        else { m.ui().etiqueta("Toca una pila y luego dónde va", v2(xb + anb, y3 + 17.0), T4, Alinear::Derecha); }
    } else if y3 + 40.0 < o.y + h { m.ui().etiqueta(if con { "A toma o deja · X de a uno · Y la cambia de lado · L1 y R1 pestañas" } else { "Clic toma o deja · clic derecho de a uno · Mayús la cambia de lado" }, v2(xb, y3 + 4.0), T4, Alinear::Izquierda); if !con { m.ui().etiqueta("Suéltala fuera del cuadro para botarla", v2(xb, y3 + 22.0), T4, Alinear::Izquierda); } }
    let mo = m.mouse();
    if tac { if let (Some(g), true) = (globo, a.partida.bolsa.cursor.is_none()) { m.ui().globo(&g); } }
    else if let Some((q, n)) = a.partida.bolsa.cursor { a.dib.icono(&mut m.pintor, q, mo, 19.0, 1.0); if !libre && n > 1 && !utiles::se_gasta(q) { sobre(&mut m.pintor, &n.to_string(), mo + v2(20.0, 8.0), T4, TIZA, Alinear::Derecha); } } else if let Some(g) = globo { m.ui().globo(&g); }
    let fuera = !rect(o.x, o.y, w, h).contiene(mo) && !tac;
    if fuera && (m.entrada.boton_pulsado(Boton::Izquierdo) || m.entrada.boton_pulsado(Boton::Derecho)) { if let Some((q, n)) = a.partida.bolsa.cursor.take() { let k = if m.entrada.boton_pulsado(Boton::Derecho) { 1 } else { n }; let k = if utiles::se_gasta(q) { n } else { k }; if n > k { a.partida.bolsa.cursor = Some((q, n - k)); } a.partida.tirar_adelante(q, k); m.audio.tocar(&a.son.tomar, Bus::Efectos, 0.3, 0.7); } }
    let escribe = m.interfaz.escribiendo();
    if cerrar || m.entrada.pulsada(Tecla::Escape) || (!escribe && a.op.teclas.pulsada(&m.entrada, crate::teclas::Accion::Inventario)) {
        if let Some((q, n)) = a.partida.bolsa.cursor.take() { if !libre { let r = a.partida.bolsa.agregar(q, n); if r > 0 { a.partida.tirar_adelante(q, r); } } }
        m.interfaz.soltar_foco(); a.partida.cerrar_cofre(); a.pantalla = Pantalla::Jugando;
    }
}
pub fn pausa(a: &mut App, m: &mut Motor) {
    velo(m, 0.5); let t = m.pintor.tamano(); let (sup, libre, conectado) = (a.partida.modo == Modo::Supervivencia, a.partida.libre, a.partida.remota.is_some());
    let doble = baja(m) && (libre || sup) && !conectado; // en el celular lo del mundo va al lado, no debajo
    let extra = if conectado { 0.0 } else { 50.0 + if libre { 128.0 } else if sup { 72.0 } else { 0.0 } };
    let (w, h) = if doble { (760.0, 372.0) } else { (400.0, if conectado && a.casas.is_none() { 310.0 } else { 372.0 } + extra) };
    let r = rect((t.x - w) / 2.0, ((t.y - h) / 2.0).max(8.0), w, h); let esc = m.entrada.pulsada(Tecla::Escape) || m.entrada.mando().pulsado(BotonMando::Inicio);
    let mut u = m.ui(); u.panel(r); let x = r.x + 32.0; let bw = 336.0;
    let n = cabe(u.p, &a.partida.nombre, T1, bw); u.titulo(&n, v2(x + bw / 2.0, r.y + 28.0), T1, Alinear::Centro);
    u.etiqueta(&match &a.servidor { Some(s) => format!("Abierto en {}:{}", crate::servidor::mi_ip().map_or("esta red".into(), |i| i.to_string()), s.puerto), None if conectado => "Conectado a un servidor".into(), None => format!("Semilla {} · se guarda solo", a.partida.semilla) }, v2(x + bw / 2.0, r.y + 58.0), T4, Alinear::Centro);
    let mut y = r.y + 82.0; let mut fila = |h: f32| { let q = rect(x, y, bw, h); y += h + 12.0; q };
    if u.boton("Seguir jugando", fila(60.0), Estilo::Principal) || esc { a.pantalla = Pantalla::Jugando; }
    if u.boton("Opciones", fila(50.0), Estilo::Normal) { a.vuelve = Pantalla::Pausa; a.pantalla = Pantalla::Opciones; }
    let abre = !conectado && u.boton(if a.conecta.is_some() { "Abriendo…" } else { "Jugar con amigos" }, fila(50.0), Estilo::Normal) && a.conecta.is_none();
    if a.casas.is_some() && u.boton("Invitar amigos", fila(50.0), Estilo::Normal) { a.pantalla = Pantalla::Invitar; }
    let salir = u.boton(if a.servidor.is_some() { "Cerrar y volver al inicio" } else if conectado { "Desconectarse" } else { "Guardar y volver al inicio" }, fila(50.0), Estilo::Normal);
    if !conectado {
        let (x, mut y) = if doble { (r.x + w - bw - 32.0, r.y + 82.0) } else { (x, r.abajo() - extra - 20.0) };
        if libre {
            let mut h = a.partida.hora * 24.0; if u.deslizador("Hora del día", rect(x, y + 6.0, bw, 40.0), &mut h, 0.0, 23.9, 0.1, |v| format!("{:02}:{:02}", v as i32, (v.fract() * 60.0) as i32)) { a.partida.hora = h / 24.0; } y += 60.0;
            use crate::clima::Pronostico as P; const V: [P; 4] = [P::Auto, P::Despejado, P::Lluvia, P::Tormenta]; let mut i = V.iter().position(|q| *q == a.partida.clima.fijo).unwrap_or(0);
            u.etiqueta("Tiempo", v2(x, y), T4, Alinear::Izquierda); if u.opcion("Tiempo", rect(x, y + 14.0, bw, 46.0), &["Cambia", "Despejado", "Lluvia", "Tormenta"], &mut i) { a.partida.clima.fijo = V[i]; }
        } else if sup {
            use crate::vida::Dificultad as D; let d = a.partida.dif;
            if d == D::Hardcore { u.etiqueta("Dificultad: Hardcore, sin vuelta atrás", v2(x + bw / 2.0, y + 26.0), T3, Alinear::Centro); }
            else { const V: [D; 4] = [D::Pacifico, D::Facil, D::Normal, D::Dificil]; let mut i = V.iter().position(|q| *q == d).unwrap_or(2); u.etiqueta("Dificultad", v2(x, y), T4, Alinear::Izquierda); if u.opcion("Dificultad", rect(x, y + 14.0, bw, 46.0), &V.map(|d| d.nombre()), &mut i) { a.partida.dif = V[i]; } if doble { let c = u.e.tema.apagado; u.p.parrafo(a.partida.dif.dato(), v2(x, y + 128.0), T3, bw, c); } } y += 72.0;
        }
        if libre { y += 68.0; } u.interruptor("Permitir comandos", rect(x, y, bw, 44.0), &mut a.partida.comandos);
    }
    if abre { a.abrir_red(); return; }
    if salir { a.al_menu(m); }
}

/// Cómo invitar a la partida abierta: en la casa y desde otras.
pub fn invitar(a: &mut App, m: &mut Motor) {
    velo(m, 0.5); let (z, vuelve) = marco(m, "Invitar amigos", 620.0, 560.0); let Some(c) = &mut a.casas else { a.pantalla = Pantalla::Pausa; return };
    let alto = c.panel(m, z.x, z.y, z.w); let y = z.y + alto + 12.0; if y + 62.0 < z.abajo() + 8.0 { m.ui().etiqueta("Dirección propia: un dominio, un túnel o una VPN (opcional)", v2(z.x, y), T4, Alinear::Izquierda); m.ui().campo("propia", rect(z.x, y + 16.0, z.w, 46.0), &mut c.propia, "mi-servidor.cl", 80); a.op.direccion = c.propia.clone(); }
    if vuelve { m.interfaz.soltar_foco(); a.op.guardar(); a.pantalla = Pantalla::Pausa; }
}
/// Renglones de ajustes: cada uno con su control y, debajo, qué cambia.
struct Filas<'a> { m: &'a mut Motor, x: f32, w: f32, y: f32, cambio: bool }
impl Filas<'_> {
    fn nota(&mut self, d: &str) { let u = self.m.ui(); let c = u.e.tema.apagado; let h = if d.is_empty() { 0.0 } else { u.p.parrafo(d, v2(self.x, self.y), T4, self.w - 60.0, c) + 2.0 }; self.y += h + 16.0; }
    fn grupo(&mut self, s: &str) { let u = self.m.ui(); u.p.texto_peso(s, v2(self.x, self.y + 4.0), T2, 0.7, ORO, Alinear::Izquierda); u.p.caja(rect(self.x, self.y + 24.0, self.w, 2.0), Color::hex(0x6b4629)); self.y += 40.0; }
    fn va(&mut self, s: &str, d: &str, v: &mut f32, min: f32, max: f32, paso: f32, f: impl Fn(f32) -> String) { self.cambio |= self.m.ui().deslizador(s, rect(self.x, self.y, self.w, 40.0), v, min, max, paso, f); self.y += 46.0; self.nota(d); }
    fn si(&mut self, s: &str, d: &str, v: &mut bool) { self.cambio |= self.m.ui().interruptor(s, rect(self.x, self.y - 8.0, self.w, 44.0), v); self.y += 28.0; self.nota(d); }
    fn una(&mut self, s: &str, d: &str, v: &[&str], i: &mut usize) { self.m.ui().p.texto(s, v2(self.x, self.y), T3, TIZA, Alinear::Izquierda); self.cambio |= self.m.ui().opcion(s, rect(self.x, self.y + 18.0, self.w, 44.0), v, i); self.y += 70.0; self.nota(d); }
    fn boton(&mut self, s: &str, d: &str) -> bool { let c = self.m.ui().boton(s, rect(self.x, self.y, self.w.min(320.0), 46.0), Estilo::Normal); self.y += 54.0; self.nota(d); c }
}
pub fn opciones(a: &mut App, m: &mut Motor) {
    velo(m, 0.5); al_dia(a, a.form.pestana);
    let (z, vuelve) = marco(m, "Opciones", 860.0, 640.0); let tac = m.entrada.tactil;
    const P: [&str; 5] = ["Juego", "Controles", "Imagen", "Sonido", "Texturas"]; let an = 148.0;
    for (i, s) in P.iter().enumerate() { let r = rect(z.x, z.y + i as f32 * 58.0, an, 50.0); let mut u = m.ui(); let (_, c) = u.ficha(s, r, a.form.pestana == i); u.titulo(s, v2(r.x + 18.0, r.y + 19.0), 11.0, Alinear::Izquierda); if c { a.form.pestana = i; m.interfaz.soltar_foco(); } }
    let caja = rect(z.x + an + 16.0, z.y, z.w - an - 16.0, z.h); m.ui().hueco(caja); let c = caja.crecer(-12.0);
    let alto = a.form.baja.max(c.h); let y = m.rodar(&mut a.form.rod, c, if m.entrada.con_mando { 44.0 } else { 0.0 }, alto);
    m.pintor.recortar(Some(c)); m.interfaz.corte = Some(c);
    let mut o = a.op.clone(); let pc = |v: f32| format!("{:.0} %", v * 100.0); let nivel = m.rendimiento.nivel; let dist = o.calidad(m).0 * 16; let mut ir = false; let mut paq = None;
    let mut f = Filas { m, x: c.x + 8.0, w: c.w - 28.0, y: c.y + 8.0 - y, cambio: false };
    match a.form.pestana {
        0 => {
            f.grupo("En pantalla");
            f.si("Brújula, lugar y hora", "El cartel de arriba al centro.", &mut o.brujula); f.si("Indicaciones del camino", "En Supervivencia, te dice qué viene después.", &mut o.indicaciones); f.si("Mostrar los cuadros por segundo", "Para saber si va fluido.", &mut o.fps);
            f.va("Tamaño de la interfaz", "Agranda o achica menús, letras y casillas.", &mut o.interfaz, 0.8, 1.25, 0.05, pc);
            f.si("Letra de bloques", "Apágala para usar una letra lisa.", &mut o.letra);
            f.grupo("Al jugar");
            f.si("Salto automático", "Subes los escalones de un bloque sin apretar saltar.", &mut o.auto_salto); f.si("El fuego se esparce", "Apágalo si no quieres que se queme el pueblo.", &mut o.incendios); f.si("Conservar la bolsa al morir", "Si lo apagas, tus cosas quedan donde caíste.", &mut o.conserva); f.si("Balanceo al caminar", "Apágalo si te marea.", &mut o.balanceo);
        }
        1 => {
            f.grupo("Mirar"); f.va("Sensibilidad", "Qué tan rápido gira la cámara.", &mut o.sens, 0.1, 3.0, 0.05, pc); f.si("Invertir arriba y abajo", "Como en un avión: mover hacia arriba mira hacia abajo.", &mut o.invertir);
            if tac {
                f.grupo("Con los dedos"); let mut i = match (o.gestos, o.cruceta) { (true, false) => 0, (true, true) => 1, _ => 2 };
                f.una("Manera de jugar", "Con «mira al centro» se apunta con el punto del medio; con las otras, donde tocas.", &["Palanca", "Cruceta", "Mira al centro"], &mut i); (o.gestos, o.cruceta) = match i { 0 => (true, false), 1 => (true, true), _ => (false, false) };
                let mut k = if o.rompe < 0.24 { 0 } else if o.rompe > 0.32 { 2 } else { 1 }; f.una("Cuánto mantener para romper", "Más corto parte antes; más largo evita romper sin querer.", &["Corto", "Normal", "Largo"], &mut k); o.rompe = [0.18, 0.27, 0.40][k];
                f.va("Tamaño de los botones", "", &mut o.botones, 0.8, 1.3, 0.05, pc); f.va("Transparencia de los botones", "Más transparentes tapan menos el mundo.", &mut o.opaco, 0.3, 1.0, 0.05, pc);
                f.si("Modo zurdo", "La palanca pasa a la derecha.", &mut o.zurdo); f.si("Volar hacia donde miro", "Subes mirando arriba, sin botones aparte.", &mut o.vuelo_libre);
            } else { f.grupo("Teclado y mouse"); ir = f.boton("Cambiar teclas y clics", "Izquierdo rompe y derecho coloca, a menos que digas otra cosa."); f.si("Volar hacia donde miro", "Subes mirando arriba, sin mantener Espacio.", &mut o.vuelo_libre); }
        }
        2 => {
            f.grupo("Rendimiento"); f.si("Calidad automática", &if o.auto { format!("Ajustada a tu equipo: nivel {:.0} de 10, se ve hasta {dist} bloques.", nivel * 10.0) } else { "El juego sube o baja la calidad solo para ir fluido.".into() }, &mut o.auto);
            if !o.auto { f.va("Distancia de visión", "Lo que más pesa. Bájala primero si va lento.", &mut o.radio, 4.0, 24.0, 1.0, |v| format!("{:.0} bloques", v * 16.0)); }
            f.grupo("Cómo se ve"); f.va("Campo de visión", "Más grande muestra más a los lados.", &mut o.fov, 50.0, 110.0, 1.0, |v| format!("{v:.0}°")); f.va("Brillo", "Súbelo si las cuevas se ven muy negras.", &mut o.brillo, 0.7, 1.5, 0.05, pc);
            f.si("Sombras del sol", "", &mut o.sombras); f.va("Resplandor", "Lo que brilla se derrama un poco: faroles, lava, nieve al sol.", &mut o.resplandor, 0.0, 1.0, 0.05, pc); f.si("Rayos de sol", "Al mirar hacia el sol entre los árboles.", &mut o.rayos); f.si("Nubes", "", &mut o.nubes); f.si("Suavizar bordes", "Quita los dientes de sierra.", &mut o.suavizar); if o.suavizar { f.si("Bordes finos", "También lo que está lejos: ramas, rejas y techos. Pide más a la tarjeta.", &mut o.fino); }
            if !tac { f.si("Pantalla completa", "También con F11.", &mut o.completa); } f.si("Esperar a la pantalla", "Sincronización vertical: sin cortes en la imagen. Apagada da más cuadros.", &mut o.sincronia);
        }
        3 => { f.grupo("Volumen"); f.va("General", "", &mut o.general, 0.0, 1.0, 0.05, pc); f.va("Música", "", &mut o.musica, 0.0, 1.0, 0.05, pc); f.va("Efectos", "Pasos, golpes, bloques y animales.", &mut o.efectos, 0.0, 1.0, 0.05, pc); f.va("Ambiente", "Viento, lluvia, mar y pájaros.", &mut o.ambiente, 0.0, 1.0, 0.05, pc); f.va("Botones", "Los toques de los menús.", &mut o.botonera, 0.0, 1.0, 0.05, pc); }
        _ => {
            f.grupo("Paquetes de texturas"); f.nota("Cambian bloques, objetos, animales, personas y también estos menús. Se aplican al momento.");
            if a.form.paquetes.is_none() { a.form.paquetes = Some(crate::paquetes::listar()); }
            for n in std::iter::once("").chain(a.form.paquetes.as_ref().unwrap().iter().map(|p| p.0.as_str())) { let r = rect(f.x, f.y, f.w, 50.0); let mut u = f.m.ui(); let (_, c) = u.ficha(&format!("paq{n}"), r, o.paquete == n); u.titulo(if n.is_empty() { "Nalcaria (el de siempre)" } else { n }, v2(r.x + 18.0, r.y + 19.0), 11.0, Alinear::Izquierda); if c && o.paquete != n { paq = Some(n.to_string()); } f.y += 58.0; }
            f.y += 10.0; f.grupo("Agregar uno");
            f.m.ui().campo("enlace", rect(f.x, f.y, f.w - 132.0, 46.0), &mut a.form.enlace, "Pega un enlace https a un .zip", 300);
            if f.m.ui().boton(if a.form.bajando.is_some() { "Bajando…" } else { "Bajar" }, rect(f.x + f.w - 120.0, f.y, 120.0, 46.0), Estilo::Normal) && a.form.bajando.is_none() && !a.form.enlace.trim().is_empty() { a.form.bajando = Some(crate::paquetes::bajar(a.form.enlace.trim().into())); }
            f.y += 54.0; f.nota(&format!("O deja la carpeta o el .zip en {}", crate::paquetes::carpetas().last().unwrap().display()));
            if f.boton("Volver a buscar", "") { a.form.paquetes = None; }
            f.grupo("Hacer el tuyo"); if f.boton("Sacar las texturas del juego", "Crea «Mi paquete» con todos los dibujos en PNG, para pintarles encima.") { match crate::paquetes::exportar() { Ok(d) => { a.avisar(format!("Listo: quedó en {}", d.display())); a.aviso.1 = 7.0; a.form.paquetes = None; } Err(e) => a.avisar(format!("No se pudo: {e}")) } }
        }
    }
    let (fin, mut cambio) = (f.y + y - c.y, f.cambio); a.form.baja = fin;
    if a.form.pestana != 4 { let r = rect(c.x + 8.0, fin - y + c.y, 220.0, 44.0); if m.ui().boton("Volver a lo de fábrica", r, Estilo::Normal) { let n = Opciones::de_fabrica(tac); let q = o.clone(); match a.form.pestana { 0 => { o = Opciones { brujula: n.brujula, indicaciones: n.indicaciones, fps: n.fps, interfaz: n.interfaz, letra: n.letra, auto_salto: n.auto_salto, conserva: n.conserva, incendios: n.incendios, balanceo: n.balanceo, ..q } } 1 => { o = Opciones { sens: n.sens, invertir: n.invertir, gestos: n.gestos, cruceta: n.cruceta, rompe: n.rompe, botones: n.botones, opaco: n.opaco, zurdo: n.zurdo, vuelo_libre: n.vuelo_libre, teclas: n.teclas, ..q } } 2 => { o = Opciones { auto: n.auto, radio: n.radio, fov: n.fov, brillo: n.brillo, sombras: n.sombras, resplandor: n.resplandor, rayos: n.rayos, nubes: n.nubes, suavizar: n.suavizar, fino: n.fino, sincronia: n.sincronia, ..q } } _ => { o = Opciones { general: n.general, musica: n.musica, efectos: n.efectos, ambiente: n.ambiente, botonera: n.botonera, ..q } } } cambio = true; } a.form.baja += 56.0; }
    m.interfaz.corte = None; m.pintor.recortar(None);
    if let Some(r) = a.form.bajando.as_ref().and_then(|b| b.lista()) { a.form.bajando = None; match r { Ok(n) => { a.form.enlace.clear(); a.form.paquetes = None; paq = Some(n); } Err(e) => { a.avisar(e); a.aviso.1 = 5.0; } } }
    let letra = o.letra != a.op.letra || paq.is_some();
    if let Some(n) = paq { match a.dib.vestir(&n) { Ok(()) => o.paquete = n, Err(e) => { a.avisar(format!("Ese paquete no sirve: {e}")); a.aviso.1 = 5.0; } } a.op.paquete = o.paquete.clone(); a.op.guardar(); }
    a.op = o; if cambio { let op = a.op.clone(); op.aplicar(m); }
    if letra { let op = a.op.clone(); if let Err(e) = op.poner_letra(m) { a.avisar(format!("La letra del paquete no sirve: {e}")); a.aviso.1 = 5.0; } }
    if ir { a.form.espero = None; a.pantalla = Pantalla::Controles; }
    if vuelve { m.interfaz.soltar_foco(); a.op.guardar(); a.pantalla = a.vuelve; }
}
/// Cambiar teclas y clics: se elige una acción y se aprieta el control nuevo.
pub fn controles(a: &mut App, m: &mut Motor) {
    use crate::teclas::{Accion, Teclas, ACCIONES};
    velo(m, 0.5);
    let nuevo = a.form.espero.and_then(|i| Teclas::apretado(&m.entrada).map(|e| (i, e)));
    if let Some((i, e)) = nuevo { a.op.teclas.poner(ACCIONES[i].0, e); a.form.espero = None; a.op.guardar(); m.entrada.tragar_clics(); }
    let esperaba = a.form.espero.is_some(); let (z, vuelve) = marco(m, "Teclas y clics", 800.0, 600.0);
    let mut u = m.ui(); u.etiqueta("Elige una acción y aprieta la tecla o el clic que quieras", v2(z.x + z.w / 2.0, z.y - 8.0), T3, Alinear::Centro);
    let n = ACCIONES.len().div_ceil(2); let w = (z.w - 16.0) / 2.0; let paso = ((z.h - 78.0) / n as f32).min(54.0);
    for (i, (acc, _, nombre, _)) in ACCIONES.iter().enumerate() {
        let c = rect(z.x + (i / n) as f32 * (w + 16.0), z.y + 14.0 + (i % n) as f32 * paso, w, paso - 8.0); let si = a.form.espero == Some(i); let (_, k) = u.ficha(nombre, c, si);
        u.p.texto(nombre, v2(c.x + 16.0, c.y + c.h / 2.0 - 5.0), T3, TIZA, Alinear::Izquierda); u.p.texto_peso(&if si { "Aprieta algo…".into() } else { a.op.teclas.de(*acc).nombre() }, v2(c.derecha() - 16.0, c.y + c.h / 2.0 - 5.0), T3, 0.5, ORO, Alinear::Derecha);
        if k && nuevo.is_none() { a.form.espero = Some(i); }
    }
    let y = z.abajo() - 46.0;
    if u.boton("Invertir los clics", rect(z.x, y, w, 46.0), Estilo::Normal) { let e = a.op.teclas.de(Accion::Colocar); a.op.teclas.poner(Accion::Romper, e); a.op.guardar(); }
    if u.boton("Volver a lo de fábrica", rect(z.x + w + 16.0, y, w, 46.0), Estilo::Normal) { a.op.teclas = Teclas::default(); a.form.espero = None; a.op.guardar(); }
    if vuelve { if esperaba { a.form.espero = None; } else { a.form.espero = None; a.pantalla = Pantalla::Opciones; } }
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
        m.pintor.caja(rect(px, py, w + 10.0, 18.0), NOCHE.alfa(0.62));
        m.pintor.texto(s, v2(px + 5.0, py + 5.0), 8.6, TIZA, Alinear::Izquierda);
    } }
    // gráfico de los últimos cuadros: verde fluido, amarillo regular, rojo tirón
    let g = rect(12.0, t.y - 76.0, 184.0, 62.0);
    m.pintor.caja(g, NOCHE.alfa(0.62));
    for (i, ms) in a.cuadros.iter().enumerate() { let h = (ms * 1.2).min(58.0); m.pintor.caja(rect(g.x + 2.0 + i as f32, g.abajo() - 2.0 - h, 1.0, h), Color::hex(if *ms < 18.0 { 0x6cc37a } else if *ms < 34.0 { 0xe8c04a } else { 0xd8503f })); }
    m.pintor.caja(rect(g.x, g.abajo() - 2.0 - 16.7 * 1.2, g.w, 1.0), TIZA.alfa(0.5));
    m.pintor.texto("60 fps", v2(g.derecha() + 5.0, g.abajo() - 26.0), 7.4, TIZA.alfa(0.8), Alinear::Izquierda);
}
pub fn aviso(a: &mut App, m: &mut Motor) {
    if a.aviso.1 <= 0.0 { return; }
    a.aviso.1 -= m.dt; let t = m.pintor.tamano(); let k = a.aviso.1.min(0.4) / 0.4;
    let s = cabe(&m.pintor, &a.aviso.0, T3, t.x - 80.0); let w = m.pintor.fuente.medir(&s, T3) + 40.0;
    let y = if a.pantalla == Pantalla::Jugando { (if m.entrada.tactil { 96.0 } else { 112.0 }) + if a.op.brujula { 0.0 } else { -40.0 } } else { t.y - 60.0 }; let r = rect((t.x - w) / 2.0, y, w, 36.0);
    m.pintor.caja(r, NOCHE.alfa(0.92 * k)); m.pintor.caja(rect(r.x, r.y, 4.0, r.h), ORO.alfa(k)); m.pintor.texto(&s, v2(t.x / 2.0, y + 13.0), T3, TIZA.alfa(k), Alinear::Centro);
}
