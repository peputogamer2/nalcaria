//! Comandos del chat. Los mismos sirven en un mundo propio y en un servidor; ahí mandan los administradores.
use crate::{aldeas::Zona, bloques::*, fauna::{clave, Especie, Fauna, TODAS}, mundo::Mundo, muebles};
use puelche::prelude::*;

/// (nombre, cómo se usa, qué hace, si cambia el mundo: esos se apagan cuando el mundo no permite comandos)
pub const LISTA: &[(&str, &str, &str, bool)] = &[
    ("ayuda", "/ayuda [comando]", "Muestra los comandos", false), ("lista", "/lista", "Quién está conectado", false),
    ("dar", "/dar [jugador] objeto [cantidad]", "Entrega un objeto", true), ("quitar", "/quitar [jugador]", "Vacía la bolsa", true), ("tp", "/tp [jugador] x y z · /tp jugador", "Lleva a un lugar o a otro jugador", true),
    ("modo", "/modo libre|supervivencia|exploracion [jugador]", "Cambia el modo de juego", true), ("hora", "/hora dia|noche|amanecer|atardecer|0-24", "Cambia la hora", true), ("dia", "/dia", "Se hace de día", true), ("noche", "/noche", "Se hace de noche", true),
    ("clima", "/clima despejado|lluvia|tormenta|normal", "Cambia el tiempo", true), ("curar", "/curar [jugador]", "Vida y hambre al máximo", true), ("matar", "/matar [especie|enemigos|todos|jugador]", "Elimina criaturas", true),
    ("invocar", "/invocar especie [cantidad]", "Hace aparecer animales o criaturas", true), ("tamano", "/tamano 0.25|0.5|1|2|4 [jugador]", "Cambia el tamaño", true), ("volar", "/volar [jugador]", "Permite o quita el vuelo", true),
    ("poner", "/poner x y z bloque", "Pone un bloque", true), ("llenar", "/llenar x y z x y z bloque", "Llena una zona (hasta 32768 bloques)", true), ("reemplazar", "/reemplazar x y z x y z viejo nuevo", "Cambia un bloque por otro en una zona", true),
    ("donde", "/donde", "Tus coordenadas", false), ("semilla", "/semilla", "La semilla del mundo", false), ("inicio", "/inicio", "Fija aquí donde reapareces", true), ("dificultad", "/dificultad pacifico|facil|normal|dificil|hardcore", "Cambia la dificultad", true),
    ("regla", "/regla fuego|pvp|bolsa si|no", "Cambia una regla del mundo", true), ("guardar", "/guardar", "Guarda el mundo", false), ("decir", "/decir texto", "Aviso para todos", false),
    ("echar", "/echar jugador", "Saca a alguien del servidor", false), ("vetar", "/vetar jugador", "Lo saca y no lo deja volver", false), ("perdonar", "/perdonar jugador", "Levanta el veto", false), ("admin", "/admin jugador", "Lo hace administrador", false), ("quitaradmin", "/quitaradmin jugador", "Deja de ser administrador", false), ("comandos", "/comandos si|no", "Activa o desactiva los comandos en este mundo", false),
];
/// Sin tildes ni mayúsculas, y con guion bajo en vez de espacios: como se escribe en un comando.
pub fn llano(s: &str) -> String { s.to_lowercase().chars().map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', 'ñ' => 'n', ' ' => '_', c => c }).collect() }
pub fn ayuda(que: &str) -> String { let q = que.trim_start_matches('/'); if let Some(c) = LISTA.iter().find(|c| c.0 == q) { return format!("{}: {}", c.1, c.2); } LISTA.chunks(8).map(|v| v.iter().map(|c| format!("/{}", c.0)).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n") + "\nEscribe /ayuda y el nombre de uno para ver cómo se usa" }
pub fn bloque(s: &str) -> Option<Bloque> { let s = llano(s); if let Ok(n) = s.parse::<Bloque>() { return muebles::existe(n).then_some(n); } if s == "aire" { return Some(AIRE); } let hay = || (1..TIPOS as Bloque).filter(|b| muebles::existe(*b)); hay().find(|b| llano(def(*b).nombre) == s).or_else(|| hay().find(|b| llano(def(*b).nombre).starts_with(&s))) }
pub fn especie(s: &str) -> Option<Especie> { let s = llano(s); let s = if s == "vecino" { "persona".into() } else { s }; TODAS.iter().copied().find(|e| clave(*e) == s || llano(e.nombre()) == s) }
/// Una coordenada: un número, o `~` y cuánto sumarle a donde uno está.
pub fn lugar(v: &[&str], p: Vec3) -> Option<Vec3> { if v.len() < 3 { return None; } let f = |s: &str, b: f32| match s.strip_prefix('~') { Some("") => Some(b), Some(r) => r.parse::<f32>().ok().map(|x| b + x), None => s.parse().ok() }; let q = v3(f(v[0], p.x)?, f(v[1], p.y)?, f(v[2], p.z)?); (q.largo() < 2.9e7).then_some(q) }
pub fn hora(s: &str) -> Option<f32> { Some(match s { "dia" => 0.3, "noche" => 0.85, "amanecer" => 0.25, "atardecer" => 0.74, "mediodia" => 0.5, n => { let (h, m) = n.split_once(':').unwrap_or((n, "0")); ((h.parse::<f32>().ok()? + m.parse::<f32>().ok()? / 60.0) / 24.0).rem_euclid(1.0) } }) }
/// Lo que se puede escribir a continuación.
pub fn sugerir(t: &str, gente: &[String]) -> Vec<String> {
    let Some(r) = t.strip_prefix('/') else { return vec![] }; let v: Vec<&str> = r.split(' ').collect(); let u = llano(v.last().unwrap_or(&""));
    if v.len() == 1 { return LISTA.iter().filter(|c| c.0.starts_with(&u)).map(|c| format!("/{}", c.0)).take(8).collect(); }
    let base = t[..t.len() - v.last().map_or(0, |u| u.len())].to_string(); let mut l: Vec<String> = match v[0] {
        "modo" => ["libre", "supervivencia", "exploracion"].map(String::from).into(), "hora" => ["dia", "noche", "amanecer", "atardecer", "mediodia"].map(String::from).into(), "clima" => ["despejado", "lluvia", "tormenta", "normal"].map(String::from).into(), "dificultad" => ["pacifico", "facil", "normal", "dificil", "hardcore"].map(String::from).into(),
        "tamano" => ["0.25", "0.5", "1", "2", "4"].map(String::from).into(), "regla" if v.len() == 2 => ["fuego", "pvp", "bolsa"].map(String::from).into(), "regla" | "comandos" => ["si", "no"].map(String::from).into(), "ayuda" => LISTA.iter().map(|c| c.0.into()).collect(),
        "invocar" | "matar" => TODAS.iter().map(|e| if *e == Especie::Persona { "vecino".into() } else { clave(*e) }).chain(["enemigos".into(), "todos".into()]).collect(), "dar" | "poner" | "llenar" | "reemplazar" => catalogo().map(|b| llano(def(b).nombre)).collect(), _ => vec![] };
    l.extend(gente.iter().cloned()); l.retain(|s| !u.is_empty() && llano(s).starts_with(&u) || u.is_empty() && !matches!(v[0], "dar" | "poner" | "llenar" | "reemplazar")); l.dedup(); l.truncate(8); l.into_iter().map(|s| format!("{base}{s}")).collect()
}
/// Los comandos que actúan sobre el mundo mismo. `None` si no es uno de esos.
pub fn mundial(a: &str, v: &[&str], m: &mut Mundo, f: &mut Fauna, p: Vec3) -> Option<String> {
    let celda = |q: Vec3| [q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32];
    Some(match a {
        "semilla" => format!("Semilla: {}", m.gen.semilla), "donde" => format!("Estás en {:.0} {:.0} {:.0}", p.x.floor(), p.y.floor(), p.z.floor()),
        "poner" => { let (Some(q), Some(b)) = (lugar(v, p), v.get(3..).map(|v| v.join(" ")).and_then(|s| bloque(&s))) else { return Some(ayuda("poner")) }; let c = celda(q); if !m.cargada(c[0], c[2]) { return Some("Ese lugar está muy lejos: no está cargado".into()); } if !se_puede(b) { return Some("Eso no es un bloque".into()); } m.poner(&[(c, muebles::nuevo(b, 0))]); format!("{} puesto", def(b).nombre) }
        "llenar" | "reemplazar" => {
            let (Some(x), Some(y)) = (lugar(v, p), v.get(3..).and_then(|v| lugar(v, p))) else { return Some(ayuda(a)) }; let (viejo, nuevo) = if a == "llenar" { (None, v.get(6..).map(|v| v.join(" ")).and_then(|s| bloque(&s))) } else { (v.get(6).and_then(|s| bloque(s)), v.get(7).and_then(|s| bloque(s))) };
            let Some(b) = nuevo.filter(|b| *b == AIRE || se_puede(*b)) else { return Some("No conozco ese bloque".into()) }; if a == "reemplazar" && viejo.is_none() { return Some("No conozco el bloque que quieres cambiar".into()); }
            let (x, y) = (celda(x), celda(y)); let (lo, hi): ([i32; 3], [i32; 3]) = (std::array::from_fn(|i| x[i].min(y[i])), std::array::from_fn(|i| x[i].max(y[i]))); let n: i64 = (0..3).map(|i| (hi[i] as i64 - lo[i] as i64) + 1).product(); if n > 32768 { return Some(format!("Son {n} bloques: el máximo es 32768")); }
            let mut w = vec![]; for y in lo[1].max(1)..=hi[1].min(crate::genera::ALTO as i32 - 2) { for z in lo[2]..=hi[2] { for x in lo[0]..=hi[0] { if !m.cargada(x, z) { continue; } let o = m.leer(x, y, z); if viejo.is_some_and(|q| q != tipo(o)) || o == b { continue; } w.push(([x, y, z], if b == AIRE { AIRE } else { muebles::nuevo(b, 0) })); } } } let n = w.len(); m.poner(&w); format!("{n} bloques cambiados")
        }
        "invocar" => { let Some(e) = v.first().and_then(|s| especie(s)) else { return Some("¿Qué especie? Por ejemplo: /invocar guanaco 3".into()) }; let n = v.get(1).and_then(|n| n.parse::<i32>().ok()).unwrap_or(1).clamp(1, 40); for i in 0..n { let a = i as f32 * 2.4; let r = 1.5 + i as f32 * 0.12; f.criar(e, p + v3(a.cos() * r, 0.3, a.sin() * r), Zona::Centro, false); } format!("{n} × {}", e.nombre()) }
        "matar" if v.first().is_some_and(|s| *s == "enemigos" || *s == "todos" || especie(s).is_some()) => { let que = v[0]; let e = especie(que); let antes = f.seres.len(); f.seres.retain(|s| (s.p - p).largo() > 128.0 || !(que == "todos" || (que == "enemigos" && s.e.fuerza().is_some()) || Some(s.e) == e)); format!("{} menos", antes - f.seres.len()) }
        _ => return None,
    })
}
fn se_puede(b: Bloque) -> bool { se_coloca(b) || matches!(b, AGUA | LAVA | FUEGO) }
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn entiende_nombres_lugares_y_sugiere() {
        assert_eq!(bloque("Tablas de ulmo").map(|b| def(b).nombre), Some(def(TABLAS_ULMO).nombre)); assert!(bloque("nada_de_eso").is_none() && especie("guanaco").is_some() && especie("Tue-tué").is_some());
        assert_eq!(lugar(&["~", "~2", "-5"], v3(1.0, 2.0, 3.0)), Some(v3(1.0, 4.0, -5.0))); assert!(hora("18:30").is_some_and(|h| (h - 0.7708).abs() < 0.01) && hora("x").is_none());
        assert_eq!(sugerir("/ho", &[]), vec!["/hora"]); assert!(sugerir("/hora no", &[]) == vec!["/hora noche"] && sugerir("/tp Ma", &["Mateo".into()]) == vec!["/tp Mateo"] && sugerir("hola", &[]).is_empty());
        let (mut m, c) = crate::mundo::pruebas::listo(); let mut f = Fauna::nueva(1); let p = v3(c[0] as f32, c[1] as f32, c[2] as f32);
        let r = mundial("llenar", &["~", "~", "~", "~2", "~2", "~2", "roca"], &mut m, &mut f, p).unwrap(); assert!(r.starts_with("27 "), "{r}"); assert!(mundial("reemplazar", &["~", "~", "~", "~2", "~2", "~2", "roca", "aire"], &mut m, &mut f, p).unwrap().starts_with("27 ")); assert!(mundial("llenar", &["0", "0", "0", "999", "200", "999", "roca"], &mut m, &mut f, p).unwrap().contains("máximo"));
        mundial("invocar", &["puma", "3"], &mut m, &mut f, p); assert_eq!(f.seres.len(), 3); mundial("matar", &["puma"], &mut m, &mut f, p); assert!(f.seres.is_empty());
    }
}
#[cfg(test)]
mod huevos {
    use super::*;
    /// En modo Libre no hay enemigos por su cuenta, pero los que alguien llama con un huevo se quedan.
    #[test]
    fn todos_los_huevos_dan_a_alguien_que_se_queda() {
        let (m, c) = crate::mundo::pruebas::listo(); let p = v3(c[0] as f32 + 0.5, m.superficie(c[0], c[2]) as f32 + 0.02, c[2] as f32 + 0.5);
        for e in TODAS { let mut f = Fauna::nueva(3); f.criar(*e, p, Zona::Centro, false); let id = f.seres[0].id; for _ in 0..90 { f.actualizar(&m, None, &[(0, p + v3(4.0, 0.0, 0.0))], 0.05, 0); } assert!(f.seres.iter().any(|s| s.id == id), "{} desaparece", e.nombre()); }
    }
}
#[cfg(test)]
mod nombres { use super::*; #[test] #[ignore] fn lamina_nombres() { let v: Vec<String> = (1..TIPOS as Bloque).filter(|b| muebles::existe(*b)).map(|b| format!("{:?}: {b}", llano(def(b).nombre))).collect(); std::fs::write("/tmp/n2.json", format!("{{{}}}", v.join(", "))).unwrap(); } }
