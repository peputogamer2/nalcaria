//! Ventanas de los circuitos: ajustar una pieza, programar el chip, pintar una pantalla y manejar los planos.
use crate::{bloques::*, cobre::{self, color, Dato, Dibujo, COLORES}, luces::mural, muebles::{self, familia, F}, pantallas::{baja, cabe, marco, renglones, simple, vacio, velo, ORO, T2, T3, T4, TIZA}, planos::{self, Plano}, utiles::{self, UTILES}, App, Pantalla};
use puelche::{circuito::Pos, guion::Guion, prelude::*, ui::Rodillo};

const ROJO: Color = Color::hex(0xff9a8a); const GRIS: Color = Color::hex(0xc4d2c6);
/// Lo que se está editando y todavía no se guarda.
#[derive(Default)]
pub struct Obra { programa: Option<(Pos, String)>, dibujo: Option<(Pos, Dibujo)>, cuadro: usize, tinta: u8, balde: bool, ultimo: Option<(i32, i32)>, seguro: Option<usize>, busca: String, rod: Rodillo, lista: Option<Vec<String>>, mira: Option<Plano>, nombre: String, borra: Option<String> }

/// Para qué sirve cada pieza, en una frase.
fn explica(b: Bloque) -> &'static str {
    match familia(b) {
        Some((F::Modulo, m)) => match m { 0 => "Repite lo que recibe por atrás, un rato después. Puestos en fila, los tiempos se suman.", 1 => "Recuerda un número. Por atrás se prende y se apaga, por la izquierda guarda, por la derecha borra.", 2 => "Suma uno con cada pulso de atrás y resta uno con cada pulso de la izquierda. Por la derecha vuelve a cero.", 3 => "Prende y apaga sin parar. Se detiene mientras recibe corriente por atrás.", 4 => "Compara lo de la izquierda (o atrás) con lo de la derecha. Si no hay nada a la derecha, usa este número.", 5 => "Hace una cuenta con lo de la izquierda (o atrás) y lo de la derecha. Si no hay nada a la derecha, usa este número.", 6 => "Con cada pulso entrega un número distinto, como un dado.", 7 => "Escribe qué tiene que hacer. A es la izquierda, B atrás y C la derecha. Lo que pongas en S sale por adelante, y en ARRIBA, por arriba.", 8 => "Dentro de una maqueta: trae hacia adentro lo que le llega por ese lado.", _ => "Dentro de una maqueta: saca hacia afuera lo que recibe, por el lado al que apunta." },
        Some((F::Sensor, m)) => match m { 0 => "Entrega de 0 a 15 según la luz del sol.", 1 => "Entrega cuántos hay cerca.", 5 => "Un rayo rojo. Entrega a cuántos bloques lo cortaron, o 0 si nadie pasa.", _ => "Entrega qué tan fuerte fue el ruido: pasos, golpes o explosiones." },
        Some((F::Antena, 0)) => "Manda lo que recibe a todas las antenas receptoras del mismo canal, estén donde estén.", Some((F::Antena, _)) => "Entrega lo que mande cualquier emisora del mismo canal.", Some((F::Bateria, _)) => "Da corriente siempre, por todos sus lados.", Some((F::Parlante, _)) => "Toca una nota cuando cambia lo que recibe: el número es la altura, de 1 a 37.",
        Some((F::Led, _)) => "Se enciende con el número que recibe: cada uno del 1 al 15 es un color. El chip puede mandarle cualquier otro con rgb(rojo, verde, azul).",
        Some((F::Maquina, m)) => match m { 0 => "Rompe el bloque que tiene al frente y lo guarda en el baúl que tenga pegado.", 1 => "Pone al frente bloques sacados del baúl que tenga pegado.", 2 => "Lanza lo que haya en el baúl que tenga pegado. Con más corriente, más lejos.", 3 => "Recoge lo que está en el suelo cerca y lo guarda en el baúl que tenga pegado.", 4 => "Desarma cosas y devuelve sus materiales. Toma lo del baúl que tenga pegado, o lo que tengas en la mano.", 5 => "Con un pulso convierte en maqueta todo lo que hay al frente, y con otro la devuelve a su tamaño. El circuito sigue funcionando adentro.", _ => "Fabrica sola lo que elijas, con los materiales del baúl que tenga pegado." }, _ => "" }
}
/// Pinta un mural en un rectángulo, juntando los puntos iguales de cada fila.
fn pintar_mural(p: &mut Pintor, r: Rect, m: &Mural) { let k = (r.w / m.ancho as f32).min(r.h / m.alto as f32); let o = v2(r.x + (r.w - k * m.ancho as f32) / 2.0, r.y + (r.h - k * m.alto as f32) / 2.0); p.caja(rect(o.x, o.y, k * m.ancho as f32, k * m.alto as f32), color(0)); for y in 0..m.alto { let f = &m.p[(y * m.ancho) as usize..((y + 1) * m.ancho) as usize]; let mut x = 0; for g in f.chunk_by(|a, b| a.canales() == b.canales()) { if g[0].canales() != color(0).canales() { p.caja(rect(o.x + x as f32 * k, o.y + y as f32 * k, g.len() as f32 * k + 0.4, k + 0.4), g[0]); } x += g.len(); } } }
fn turnos(v: f32) -> String { if v < 20.0 { format!("{} turnos · {:.2} s", v as i32, v / 20.0) } else { format!("{:.1} segundos", v / 20.0) } }

pub fn ajuste(a: &mut App, m: &mut Motor) {
    velo(m, 0.45); let Some(p) = a.partida.ajuste else { a.pantalla = Pantalla::Jugando; return };
    let b = a.partida.mundo.leer(p[0], p[1], p[2]); let q = v3(p[0] as f32, p[1] as f32, p[2] as f32) - a.partida.jug.caja.pies;
    let lejos = q.largo() > 12.0 * a.partida.jug.tam.max(1.0); let cierra = |a: &mut App, m: &mut Motor| { m.interfaz.soltar_foco(); a.partida.ajuste = None; a.form.obra = Default::default(); a.pantalla = Pantalla::Jugando; };
    let Some((f, k)) = familia(b).filter(|_| cobre::es_circuito(b) && !lejos) else { return cierra(a, m) };
    let grupo = a.partida.mundo.grupo_de(p); let jefe = grupo.as_ref().map_or(p, |g| g.jefe);
    let viejo = a.partida.mundo.cobre.dato(jefe, b); let mut d = viejo.clone();
    let chip = f == F::Modulo && k == 7; let ancha = chip || f == F::Pantalla; let fabrica = f == F::Maquina && k == 6;
    let (z, vuelve) = marco(m, def(b).nombre, if ancha { 980.0 } else if fabrica { 640.0 } else { 560.0 }, if ancha { 620.0 } else if fabrica { 560.0 } else { 440.0 });
    if chip { programa(a, m, z, p, &mut d, vuelve); }
    else if let Some(g) = grupo { pantalla(a, m, z, &g, &mut d); }
    else {
        let alto = m.pintor.parrafo(explica(b), v2(z.x, z.y), T3, z.w, TIZA); let mut y = z.y + alto + 20.0; let fila = |y: &mut f32, h: f32| { let r = rect(z.x, *y, z.w, h); *y += h + 14.0; r };
        if f == F::Modulo && k == 4 { const O: [&str; 6] = [">", "<", "=", "≠", "≥", "≤"]; let mut i = O.iter().position(|o| *o == d.t).unwrap_or(0); let r = fila(&mut y, 46.0); if m.ui().opcion("Es", r, &O, &mut i) { d.t = O[i].into(); } }
        if f == F::Modulo && k == 5 { const O: [&str; 7] = ["+", "-", "×", "÷", "resto", "menor", "mayor"]; let mut i = O.iter().position(|o| *o == d.t).unwrap_or(0); let r = fila(&mut y, 46.0); if m.ui().opcion("Cuenta", r, &O, &mut i) { d.t = O[i].into(); } }
        match (f, k) {
            (F::Sensor, 0) => { let mut i = (d.n == 1) as usize; let r = fila(&mut y, 46.0); if m.ui().opcion("Mide", r, &["La luz", "La oscuridad"], &mut i) { d.n = i as i32; } }
            (F::Maquina, 5) => { let mut i = (d.n > 8) as usize; let r = fila(&mut y, 46.0); if m.ui().opcion("Zona", r, &["8 × 8 × 8", "16 × 16 × 16"], &mut i) { d.n = [8, 16][i]; } }
            (F::Parlante, _) => { let mut i = d.n.clamp(0, 4) as usize; let r = fila(&mut y, 46.0); if m.ui().opcion("Suena como", r, &["Piano", "Guitarra", "Bombo", "Campana", "Timbre"], &mut i) { d.n = i as i32; a.partida.mundo.cobre.sucesos.push(cobre::Suceso::Nota(p, 13, d.n)); } }
            _ => if let Some((nom, lo, hi)) = crate::ingenio::ajuste_de(b) {
                let tiempo = matches!((f, k), (F::Modulo, 0 | 3)) || f == F::Maquina; let mut v = d.n as f32; let r = fila(&mut y, 46.0); let mut u = m.ui();
                if u.boton("−", rect(r.x, r.y, 46.0, 46.0), Estilo::Normal) { v -= 1.0; } if u.boton("+", rect(r.derecha() - 46.0, r.y, 46.0, 46.0), Estilo::Normal) { v += 1.0; }
                u.deslizador(nom, rect(r.x + 62.0, r.y + 2.0, r.w - 124.0, 40.0), &mut v, lo as f32, hi as f32, 1.0, |v| if tiempo { turnos(v) } else { format!("{}", v as i32) }); d.n = (v.round() as i32).clamp(lo, hi); }
        }
        if f == F::Sensor && k == 1 { let mut i = d.m.clamp(0, 2) as usize; let r = fila(&mut y, 46.0); if m.ui().opcion("Cuenta a", r, &["Todos", "Solo jugadores", "Animales y vecinos"], &mut i) { d.m = i as i32; } }
        if f == F::Maquina && k == 4 { let q = a.partida.bolsa.p[a.partida.bolsa.mano]; let r = fila(&mut y, 50.0);
            match q.and_then(|q| utiles::desarmar(q.0, q.1).map(|v| (q, v))) {
                Some(((b, n), (usa, l))) => { let t = l.iter().map(|(b, n)| format!("{n} {}", def(*b).nombre.to_lowercase())).collect::<Vec<_>>().join(", "); let s = if usa > 1 && !utiles::se_gasta(b) { format!("Desarmar {usa} {}", def(b).nombre.to_lowercase()) } else { format!("Desarmar {}", def(b).nombre.to_lowercase()) }; let s = cabe(&m.pintor, &s, 11.0, r.w - 40.0);
                    if m.ui().boton(&s, r, Estilo::Principal) { let bo = &mut a.partida.bolsa; bo.p[bo.mano] = (n > usa).then_some((b, n - usa)); for (b, n) in l { let r = a.partida.bolsa.agregar(b, n); if r > 0 { a.partida.tirar_adelante(b, r); } } m.audio.tocar(&a.son.tomar, Bus::Efectos, 0.5, 0.8); }
                    m.ui().etiqueta(&format!("Devuelve {t}"), v2(z.x, y), T4, Alinear::Izquierda); }
                None => { m.ui().hueco(r); m.ui().etiqueta("Lleva en la mano algo que se pueda desarmar", r.centro() - v2(0.0, 5.0), T3, Alinear::Centro); } } }
        if fabrica { fabricar(a, m, rect(z.x, y, z.w, z.abajo() - y), &mut d); }
        else { // qué está pasando ahora, para entender el circuito sin adivinar
            let c = &a.partida.mundo.cobre.c; let sale = c.salidas(p).map_or(0, |s| s.iter().copied().max_by_key(|v| v.abs()).unwrap_or(0)); let entra = c.alrededor(p);
            let s = match f { F::Bateria => String::new(), F::Sensor => format!("Ahora entrega {sale}"), F::Antena if k == 1 => format!("Ahora entrega {sale}"), F::Modulo => format!("Ahora recibe {entra} y entrega {sale}"), _ => format!("Ahora recibe {entra}") }; m.pintor.texto(&s, v2(z.x, z.abajo() - 14.0), T3, ORO, Alinear::Izquierda); }
    }
    if d != viejo { if crate::ingenio::dato_vale(&d) { a.partida.mundo.cobre.ajustar(jefe, d); } else { a.avisar("Es demasiado largo para guardarlo"); } }
    if vuelve { cierra(a, m); }
}
/// Elegir qué hace la fabricadora.
fn fabricar(a: &mut App, m: &mut Motor, z: Rect, d: &mut Dato) {
    m.ui().campo("busca-fab", rect(z.x, z.y, z.w, 44.0), &mut a.form.obra.busca, "Buscar…", 20); let f = simple(&a.form.obra.busca);
    let mut v: Vec<Bloque> = UTILES.iter().filter(|r| r.junto.is_none() && simple(def(r.da).nombre).contains(&f)).map(|r| r.da).collect(); let mut ya = std::collections::HashSet::new(); v.retain(|b| ya.insert(*b));
    let g = rect(z.x, z.y + 54.0, z.w, z.h - 54.0 - 34.0); m.ui().hueco(g); let g = g.crecer(-6.0); let l = 48.0; let cols = ((g.w - 10.0) / l) as usize; let filas = v.len().div_ceil(cols.max(1)); let y = m.rodar(&mut a.form.obra.rod, g, l, filas as f32 * l);
    let elegido = d.t.parse::<Bloque>().ok(); let mut globo = None; m.pintor.recortar(Some(g)); m.interfaz.corte = Some(g);
    for (i, b) in v.iter().enumerate() { let r = rect(g.x + (i % cols) as f32 * l, g.y + (i / cols) as f32 * l - y, l - 4.0, l - 4.0); if !r.toca(&g) { continue; } let (s, c) = m.ui().ficha(&format!("fab{b}"), r, elegido == Some(*b)); a.dib.icono(&mut m.pintor, *b, r.centro(), 15.0, 1.0); if s { globo = Some(*b); } if c { d.t = b.to_string(); } }
    m.interfaz.corte = None; m.pintor.recortar(None);
    let s = match elegido.and_then(|b| UTILES.iter().find(|r| r.da == b && r.junto.is_none())) { Some(r) => format!("{}: usa {}", def(r.da).nombre, r.de.iter().map(|(b, n)| format!("{n} {}", def(*b).nombre.to_lowercase())).collect::<Vec<_>>().join(", ")), None => "Elige qué fabricar".into() }; let s = cabe(&m.pintor, &s, T3, z.w); m.pintor.texto(&s, v2(z.x, z.abajo() - 20.0), T3, ORO, Alinear::Izquierda);
    if let Some(b) = globo { m.ui().globo(def(b).nombre); }
}
const EJEMPLOS: &[(&str, &str)] = &[
    ("Semáforo", "# Verde, amarillo y rojo en un bloque LED\npaso = (paso + 1) % 14\nsi paso < 6 entonces S = 5\nsino si paso < 8 entonces S = 3\nsino S = 1 fin"),
    ("Clave", "# Entra por A el número y por C se confirma\nsi C > 0 y antes == 0 entonces\n  si A == 7 entonces S = 1\n  sino S = 0 fin\nfin\nantes = C"),
    ("Marcador", "# Suma un gol con cada pulso y lo muestra\nsi B > 0 y antes == 0 entonces goles = goles + 1 fin\nantes = B\ntexto(\"Goles \", goles)"),
    ("Arcoíris", "# Cambia de color de a poco\nk = (k + 6) % 768\nsi k < 256 entonces S = rgb(255 - k, k, 0)\nsino si k < 512 entonces S = rgb(0, 511 - k, k - 256)\nsino S = rgb(k - 512, 0, 767 - k) fin"),
    ("Melodía", "# Una nota por vuelta: pon la velocidad en 6\npaso = paso % 8 + 1\nn = 13\nsi paso == 2 o paso == 6 entonces n = 17 fin\nsi paso == 3 o paso == 5 entonces n = 20 fin\nsi paso == 4 entonces n = 25 fin\nnota(n, 0)"),
];
fn programa(a: &mut App, m: &mut Motor, z: Rect, p: Pos, d: &mut Dato, vuelve: bool) {
    let b = baja(m); if a.form.obra.programa.as_ref().is_none_or(|q| q.0 != p) { a.form.obra.programa = Some((p, d.t.clone())); }
    let lado = if b { 236.0 } else { 296.0 }; let w = z.w - lado - 20.0; let mut t = a.form.obra.programa.take().unwrap().1; let escribiendo = m.interfaz.escribiendo() && m.entrada.tactil;
    let area = rect(z.x, z.y, w, if escribiendo { (m.pintor.tamano().y * 0.52 - z.y - 8.0).max(70.0) } else { z.h - 82.0 });
    m.ui().area("programa", area, &mut t, 4000, |l| { let l = l.trim_start(); if l.starts_with('#') { Some(Color::hex(0x9db8a4)) } else if ["si ", "sino", "fin", "para ", "mientras "].iter().any(|k| l.starts_with(k)) { Some(ORO) } else { None } });
    if !escribiendo {
        let mal = Guion::leer(&t).err().or_else(|| (!d.e.is_empty() && d.t == t).then(|| d.e.clone())); let (s, c) = match &mal { Some(e) => (format!("Error: {e}"), ROJO), None if t != d.t => ("Sin errores. Falta cargarlo".into(), ORO), None => { let c = &a.partida.mundo.cobre.c; let s = c.salidas(p).unwrap_or([0; 6]); let f = muebles::cara_frente(a.partida.mundo.leer(p[0], p[1], p[2])); (format!("Funcionando. S = {}   ARRIBA = {}", s[f], s[2]), GRIS) } };
        let s = cabe(&m.pintor, &s, T3, w); m.pintor.texto(&s, v2(z.x, area.abajo() + 10.0), T3, c, Alinear::Izquierda); let y = z.abajo() - 46.0; let mut u = m.ui();
        if u.boton("Cargar programa", rect(z.x, y, 180.0, 46.0), if t != d.t { Estilo::Principal } else { Estilo::Normal }) { d.t = t.clone(); d.e.clear(); }
        let mut v = d.n as f32; u.deslizador("Se repite cada", rect(z.x + 200.0, y + 2.0, w - 200.0, 40.0), &mut v, 1.0, 40.0, 1.0, turnos); d.n = v as i32;
    }
    let x = z.x + w + 20.0; let mut u = m.ui(); u.etiqueta("Ejemplos", v2(x, z.y), T4, Alinear::Izquierda); let c = (lado - 8.0) / 2.0;
    for (i, (n, e)) in EJEMPLOS.iter().enumerate() { let r = rect(x + (i % 2) as f32 * (c + 8.0), z.y + 16.0 + (i / 2) as f32 * 48.0, c, 44.0); let segura = t == d.t && (t.is_empty() || EJEMPLOS.iter().any(|q| q.1 == t) || t == cobre::de_fabrica(muebles::mueble(F::Modulo, 7)).t) || a.form.obra.seguro == Some(i);
        if u.boton(if a.form.obra.seguro == Some(i) { "¿Cambiar?" } else { n }, r, Estilo::Normal) { if segura { t = e.to_string(); a.form.obra.seguro = None; u.e.soltar_foco(); } else { a.form.obra.seguro = Some(i); } } }
    let y = z.y + 170.0; m.pintor.recortar(Some(rect(x, y, lado, z.abajo() - y))); let mut yy = y;
    for (t, c) in [("A, B y C son las entradas; S y ARRIBA, las salidas. Cualquier otro nombre es una variable que se recuerda.", TIZA), ("si … entonces … sino … fin", ORO), ("para i de 1 hasta 8 … fin", ORO), ("azar(6)  hora()  lluvia()  gente(10)", GRIS), ("emitir(canal, valor)  canal(3)", GRIS), ("nota(13, 0)  decir(\"hola\")", GRIS), ("En la pantalla que toque:", TIZA), ("texto(\"Van \", n)  letrero(\"…\")", GRIS), ("pixel(x, y, color)  borrar()", GRIS), ("Para un LED: rgb(255, 80, 0)", GRIS)] { yy += m.pintor.parrafo(t, v2(x, yy), T4 + 0.4, lado, c) + 7.0; }
    m.pintor.recortar(None);
    if vuelve && t != d.t { d.t = t.clone(); d.e.clear(); } a.form.obra.programa = Some((p, t));
}
fn pantalla(a: &mut App, m: &mut Motor, z: Rect, g: &cobre::Grupo, d: &mut Dato) {
    const M: [(&str, &str); 7] = [("Número", "numero"), ("Texto", "texto"), ("Letrero", "letrero"), ("Barra", "barra"), ("Reloj", "reloj"), ("Color", "color"), ("Dibujo", "dibujo")];
    let (modo, resto) = { let (m, r) = d.t.split_once(':').unwrap_or((&d.t, "")); (m.to_string(), r.to_string()) }; let mut i = M.iter().position(|q| q.1 == modo).unwrap_or(0);
    if m.ui().opcion("Muestra", rect(z.x, z.y, z.w, 46.0), &M.map(|q| q.0), &mut i) { m.interfaz.soltar_foco(); a.form.obra.dibujo = None; d.t = match M[i].1 { "texto" | "letrero" => format!("{}:{}", M[i].1, if matches!(modo.as_str(), "texto" | "letrero") { &resto } else { "Hola" }), "dibujo" => Dibujo::nuevo((g.w * 16).min(128), (g.h * 16).min(128)).texto(), q => q.into() }; return; }
    if modo == "dibujo" { return dibujar(a, m, rect(z.x, z.y + 60.0, z.w, z.h - 60.0), g, d); }
    let v = a.partida.mundo.valor_de(g); let c = rect(z.x, z.y + 62.0, z.w * 0.5 - 12.0, z.h - 62.0); let e = m.entrada.tactil && m.interfaz.escribiendo();
    if !e { m.ui().hueco(c); let (gr, ch) = a.dib.cobre.letras(); let (mu, _) = mural((g.w, g.h), d, v, a.partida.hora, m.tiempo as f32, true, gr, ch); pintar_mural(&mut m.pintor, c.crecer(-14.0), &mu); }
    let (x, w) = if e { (z.x, z.w) } else { (z.x + z.w * 0.5 + 12.0, z.w * 0.5 - 12.0) }; let mut y = z.y + 62.0;
    if matches!(modo.as_str(), "texto" | "letrero") {
        let mut t = resto.replace("\\n", "\n"); m.ui().etiqueta("Qué dice", v2(x, y), T4, Alinear::Izquierda); if m.ui().area("letrero", rect(x, y + 16.0, w, 92.0), &mut t, 200, |_| None) { d.t = format!("{modo}:{t}"); } y += 120.0;
        y += m.pintor.parrafo(if modo == "letrero" { "Pasa de derecha a izquierda, como en las micros. Donde escribas {} aparece el número que recibe." } else { "Usa la letra más grande que quepa. Donde escribas {} aparece el número que recibe." }, v2(x, y), T4, w, GRIS) + 18.0;
    } else { y += m.pintor.parrafo(match modo.as_str() { "barra" => "Se llena según lo que recibe, de 0 a 15.", "reloj" => "Muestra la hora del mundo.", "color" => "Se pone entera del color que recibe: del 1 al 15, o cualquiera con rgb() desde el chip.", _ => "Muestra el número que recibe." }, v2(x, y), T3, w, TIZA) + 18.0; }
    if !matches!(modo.as_str(), "barra" | "color") && !e { m.ui().etiqueta("Color", v2(x, y), T4, Alinear::Izquierda); d.n = paleta(m, rect(x, y + 16.0, w, 0.0), d.n.clamp(1, 15) as u8, 1) as i32; y += 16.0 + if w > 420.0 { 60.0 } else { 104.0 }; }
    if !e { m.pintor.parrafo(&format!("{} × {} bloques, {} × {} puntos. Recibe {v}. Pega más pantallas al lado y funcionan como una sola.", g.w, g.h, g.w * 16, g.h * 16), v2(x, y.max(z.abajo() - 46.0)), T4, w, GRIS); }
}
/// Fila de colores. `de` es el primero que se puede elegir.
fn paleta(m: &mut Motor, r: Rect, mut t: u8, de: u8) -> u8 { let n = 16 - de as usize; let cols = if r.w > 420.0 { n } else { 8 }; let l = (r.w / cols as f32).min(46.0); for i in 0..n { let k = i as u8 + de; let q = rect(r.x + (i % cols) as f32 * l, r.y + (i / cols) as f32 * l, l - 4.0, l - 4.0); let mut u = m.ui(); let (s, c) = u.ficha(&format!("color {}", COLORES[k as usize]), q, t == k); u.p.caja(q.crecer(-7.0), color(k as i32)); if s { u.p.borde(q.crecer(-6.0), 2.0, 1.5, TIZA); } if c { t = k; } } t }
fn dibujar(a: &mut App, m: &mut Motor, z: Rect, g: &cobre::Grupo, d: &mut Dato) {
    let (w, h) = ((g.w * 16).min(128), (g.h * 16).min(128)); let ob = &mut a.form.obra;
    if ob.dibujo.as_ref().is_none_or(|q| q.0 != g.jefe) { ob.dibujo = Some((g.jefe, Dibujo::leer(&d.t, w, h))); ob.cuadro = 0; ob.tinta = 1; }
    let (jefe, mut q) = ob.dibujo.take().unwrap(); let mut listo = false;
    // si la pantalla creció o se achicó, el dibujo se acomoda sin perder lo pintado
    if q.w != w || q.h != h { let mut n = Dibujo::nuevo(w, h); n.cuadros = q.cuadros.iter().map(|c| { let mut v = vec![0; (w * h) as usize]; for y in 0..h.min(q.h) { for x in 0..w.min(q.w) { v[(y * w + x) as usize] = c[(y * q.w + x) as usize]; } } v }).collect(); q = n; listo = true; }
    ob.cuadro = ob.cuadro.min(q.cuadros.len() - 1); let lado = if m.entrada.tactil { 312.0 } else { 236.0 }; let hoja = rect(z.x, z.y, z.w - lado - 18.0, z.h); m.ui().hueco(hoja); let r = hoja.crecer(-10.0);
    let mu = Mural { ancho: w, alto: h, p: q.cuadros[ob.cuadro].iter().map(|c| color(*c as i32)).collect() }; pintar_mural(&mut m.pintor, r, &mu);
    let k = (r.w / w as f32).min(r.h / h as f32); let o = v2(r.x + (r.w - k * w as f32) / 2.0, r.y + (r.h - k * h as f32) / 2.0); m.ui().parada(rect(o.x, o.y, k * w as f32, k * h as f32));
    if k > 5.0 { let l = Color::rgba(255, 255, 255, 26); for x in 1..w { m.pintor.caja(rect(o.x + x as f32 * k, o.y, 1.0, k * h as f32), l); } for y in 1..h { m.pintor.caja(rect(o.x, o.y + y as f32 * k, k * w as f32, 1.0), l); } }
    let mo = m.mouse(); let c = (((mo.x - o.x) / k).floor() as i32, ((mo.y - o.y) / k).floor() as i32); let dentro = (0..w).contains(&c.0) && (0..h).contains(&c.1);
    if dentro { m.pintor.borde(rect(o.x + c.0 as f32 * k, o.y + c.1 as f32 * k, k, k), 0.0, 1.5, TIZA); }
    let (pinta, borra) = (m.entrada.boton(Boton::Izquierdo), m.entrada.boton(Boton::Derecho)); let tinta = if borra { 0 } else { ob.tinta };
    if (pinta || borra) && dentro && (ob.ultimo.is_some() || m.entrada.boton_pulsado(Boton::Izquierdo) || m.entrada.boton_pulsado(Boton::Derecho)) {
        let f = &mut q.cuadros[ob.cuadro];
        if ob.balde && !borra { if ob.ultimo.is_none() { let viejo = f[(c.1 * w + c.0) as usize]; if viejo != tinta { let mut p = vec![c]; while let Some((x, y)) = p.pop() { if !(0..w).contains(&x) || !(0..h).contains(&y) || f[(y * w + x) as usize] != viejo { continue; } f[(y * w + x) as usize] = tinta; p.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]); } } } }
        else { let de = ob.ultimo.unwrap_or(c); let n = (c.0 - de.0).abs().max((c.1 - de.1).abs()).max(1); for i in 0..=n { let (x, y) = (de.0 + (c.0 - de.0) * i / n, de.1 + (c.1 - de.1) * i / n); f[(y * w + x) as usize] = tinta; } }
        ob.ultimo = Some(c);
    } else if !pinta && !borra && ob.ultimo.take().is_some() { listo = true; }
    let x = hoja.derecha() + 18.0; ob.tinta = paleta(m, rect(x, z.y, lado, 0.0), ob.tinta, 0); let mut i = ob.balde as usize; let mut u = m.ui(); let alto = if z.h < 330.0 { 38.0 } else { 44.0 }; let mut y = z.y + lado / 4.0 + 8.0;
    if u.opcion("Herramienta", rect(x, y, lado, alto), &["Lápiz", "Llenar"], &mut i) { ob.balde = i == 1; } y += alto + 8.0; let c2 = (lado - 8.0) / 2.0; let n = q.cuadros.len();
    if u.boton("Borrar todo", rect(x, y, lado, alto), Estilo::Normal) { q.cuadros[ob.cuadro].fill(0); listo = true; } y += alto + 12.0;
    u.p.texto_peso(&format!("Cuadro {} de {n}", ob.cuadro + 1), v2(x + lado / 2.0, y + 14.0), T3, 0.5, TIZA, Alinear::Centro); if u.boton("<", rect(x, y, 44.0, alto), Estilo::Normal) { ob.cuadro = (ob.cuadro + n - 1) % n; } if u.boton(">", rect(x + lado - 44.0, y, 44.0, alto), Estilo::Normal) { ob.cuadro = (ob.cuadro + 1) % n; } y += alto + 8.0;
    if u.boton("Copiar", rect(x, y, c2, alto), Estilo::Normal) && n < 16 { let c = q.cuadros[ob.cuadro].clone(); ob.cuadro += 1; q.cuadros.insert(ob.cuadro, c); listo = true; } if u.boton("Quitar", rect(x + c2 + 8.0, y, c2, alto), Estilo::Normal) && n > 1 { q.cuadros.remove(ob.cuadro); ob.cuadro = ob.cuadro.min(n - 2); listo = true; } y += alto + 10.0;
    if y + 40.0 < z.abajo() { m.pintor.parrafo("Con varios cuadros se anima sola. Si recibe corriente, el número elige cuál mostrar.", v2(x, y), T4, lado, GRIS); }
    if listo { d.t = q.texto(); } ob.dibujo = Some((jefe, q));
}
/// Guardar lo marcado, elegir un plano y ver qué materiales pide.
pub fn planos(a: &mut App, m: &mut Motor) {
    velo(m, 0.45); let (z, vuelve) = marco(m, "Planos", 900.0, 600.0); if a.form.obra.lista.is_none() { a.form.obra.lista = Some(planos::listar()); }
    let marcado = a.partida.plano.a.zip(a.partida.plano.b); let mut y = z.y; let w = (z.w * 0.46).floor();
    if let Some((p, q)) = marcado {
        let t: [i32; 3] = std::array::from_fn(|i| (p[i] - q[i]).abs() + 1); let r = rect(z.x, y, z.w, 74.0); m.ui().hueco(r); m.ui().etiqueta(&format!("Lo que marcaste mide {} × {} × {}", t[0], t[1], t[2]), v2(r.x + 14.0, r.y + 9.0), T4, Alinear::Izquierda);
        let e = m.ui().campo("nombre-plano", rect(r.x + 10.0, r.y + 24.0, r.w - 340.0, 44.0), &mut a.form.obra.nombre, "Nombre del plano", 32);
        if m.ui().boton("Guardar plano", rect(r.derecha() - 318.0, r.y + 24.0, 170.0, 44.0), Estilo::Principal) || e { match Plano::tomar(&a.partida.mundo, p, q).and_then(|k| k.guardar(&a.form.obra.nombre)) { Ok(n) => { a.partida.plano.a = None; a.partida.plano.b = None; a.form.obra.mira = Plano::abrir(&n).ok(); a.form.obra.lista = None; a.form.obra.nombre.clear(); m.interfaz.soltar_foco(); a.avisar(format!("Plano «{n}» guardado")); return; } Err(e) => a.avisar(e) } }
        if m.ui().boton("Descartar", rect(r.derecha() - 138.0, r.y + 24.0, 128.0, 44.0), Estilo::Normal) { a.partida.plano.a = None; a.partida.plano.b = None; m.interfaz.soltar_foco(); } y += 86.0;
    }
    let l = rect(z.x, y, w, z.abajo() - y); m.ui().hueco(l); let l = l.crecer(-10.0); let v = a.form.obra.lista.clone().unwrap_or_default();
    if v.is_empty() { m.pintor.parrafo("Todavía no tienes planos. Con el plano en la mano, marca dos esquinas opuestas de algo que hayas construido y vuelve aquí.", v2(l.x + 14.0, l.y + 14.0), T3, l.w - 28.0, GRIS); }
    let mut rod = a.form.obra.rod; let (mut abre, mut quita) = (None, None); let mira = a.form.obra.mira.as_ref().map(|p| p.nombre.clone()); let borra = a.form.obra.borra.clone();
    renglones(m, &mut rod, l, 46.0, v.len(), |m, i, r| { let mut u = m.ui(); let n = &v[i]; let si = mira.as_ref() == Some(n); let (_, c) = u.ficha(&format!("plano{i}"), rect(r.x, r.y, r.w - if si { 100.0 } else { 0.0 }, r.h), si); let s = cabe(u.p, n, 11.0, r.w - 130.0); u.titulo(&s, v2(r.x + 14.0, r.y + 17.0), 11.0, Alinear::Izquierda); if c { abre = Some(n.clone()); } if si && u.boton(if borra.as_ref() == Some(n) { "¿Seguro?" } else { "Borrar" }, rect(r.derecha() - 92.0, r.y, 92.0, 46.0), if borra.as_ref() == Some(n) { Estilo::Peligro } else { Estilo::Fantasma }) { quita = Some(n.clone()); } }); a.form.obra.rod = rod;
    if let Some(n) = abre { a.form.obra.borra = None; match Plano::abrir(&n) { Ok(p) => a.form.obra.mira = Some(p), Err(e) => a.avisar(e) } }
    if let Some(n) = quita { if borra.as_ref() == Some(&n) { planos::borrar(&n); a.form.obra.lista = None; a.form.obra.mira = None; a.form.obra.borra = None; } else { a.form.obra.borra = Some(n); } }
    let r = rect(z.x + w + 18.0, y, z.w - w - 18.0, z.abajo() - y); let mut sale = vuelve;
    if let Some(p) = &a.form.obra.mira {
        let n = cabe(&m.pintor, &p.nombre, T2, r.w); m.ui().titulo(&n, v2(r.x, r.y + 6.0), T2, Alinear::Izquierda); m.ui().etiqueta(&format!("{} × {} × {}", p.t[0], p.t[1], p.t[2]), v2(r.x, r.y + 28.0), T4, Alinear::Izquierda);
        let libre = a.partida.libre; let mats = p.materiales(); let cuad = rect(r.x, r.y + 48.0, r.w, r.h - 48.0 - 82.0); m.ui().hueco(cuad); let cu = cuad.crecer(-10.0); let cols = ((cu.w / 104.0) as usize).max(2); let l = cu.w / cols as f32; let mut globo = None; let mut falta = 0; let caben = (cu.h / 38.0) as usize * cols;
        for (i, (b, n)) in mats.iter().enumerate() { let hay = a.partida.bolsa.sirven(*b); let ok = libre || hay >= *n; falta += !ok as usize; if i >= caben { continue; } let q = rect(cu.x + (i % cols) as f32 * l, cu.y + (i / cols) as f32 * 38.0, l - 4.0, 36.0); let (s, _) = m.ui().zona(&format!("mat{b}"), q); if s { globo = Some(*b); } a.dib.icono(&mut m.pintor, *b, v2(q.x + 16.0, q.y + 18.0), 12.0, 1.0); m.pintor.texto_peso(&if libre { n.to_string() } else { format!("{}/{n}", hay.min(9999)) }, v2(q.x + 34.0, q.y + 13.0), T4, 0.4, if ok { TIZA } else { ROJO }, Alinear::Izquierda); }
        m.ui().etiqueta(&if libre { "En modo Libre no gasta materiales".into() } else if falta == 0 { "Tienes todo lo necesario".into() } else { format!("Te faltan {falta} materiales") }, v2(r.x, cuad.abajo() + 9.0), T4, Alinear::Izquierda);
        if m.ui().boton("Usar este plano", rect(r.x, r.abajo() - 50.0, r.w, 50.0), Estilo::Principal) { let p = p.clone(); a.partida.plano = Default::default(); a.partida.plano.elegido = Some(p); if a.partida.bolsa.actual() != Some(PLANO) { if libre { a.partida.bolsa.traer(PLANO, 1); } else if let Some(i) = (0..9).find(|i| a.partida.bolsa.p[*i].is_some_and(|q| q.0 == PLANO)) { a.partida.bolsa.mano = i; } } a.avisar(if m.entrada.tactil { "Toca donde lo quieras. Agachado, lo gira" } else { "Clic derecho lo construye; agachado, lo gira; izquierdo lo guarda" }); a.aviso.1 = 5.0; sale = true; }
        if let Some(b) = globo { m.ui().globo(def(b).nombre); }
    } else if !v.is_empty() { vacio(m, r, "Elige un plano para ver qué necesita"); }
    if sale { m.interfaz.soltar_foco(); a.form.obra = Default::default(); a.pantalla = Pantalla::Jugando; }
}
