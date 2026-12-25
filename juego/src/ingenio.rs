//! Une los circuitos con el resto del juego: lo que las máquinas mueven, el encogedor, los planos y los comandos del jugador.
use crate::{bloques::*, clima::Pronostico, cobre::{self, Dato, Suceso}, comandos, escala::{mini, mueble_maqueta, otro_tamano}, fauna::Fauna, inventario::*, mundo::Mundo, muebles::{self, familia, ACTIVO, F}, objetos::Objetos, partida::{Modo, Partida}, planos::Plano, protocolo::Pide, sonidos::Sonidos};
use puelche::{circuito::{Pos, CARAS}, prelude::*};

fn centro(p: Pos) -> Vec3 { v3(p[0] as f32 + 0.5, p[1] as f32 + 0.5, p[2] as f32 + 0.5) }
impl Mundo {
    /// Hacia dónde lleva la correa que hay bajo unos pies, si está andando.
    pub fn correa(&self, p: Vec3) -> Option<Vec3> {
        let c = [p.x.floor() as i32, (p.y - 0.02).floor() as i32, p.z.floor() as i32]; let b = self.leer(c[0], c[1], c[2]); if !muebles::es(b, F::Correa) || p.y - c[1] as f32 > 0.5 { return None; }
        if self.cobre.c.conectada(c) && self.cobre.c.alrededor(c) == 0 { return None; } let d = muebles::frente(estado(b)); let d = v3(d[0] as f32, 0.0, d[2] as f32);
        // además centra, para que nada se caiga por los costados
        let q = centro(c) - p; let l = v3(d.z, 0.0, d.x); let l = l * q.punto(l); Some(d * 2.4 + l * 3.0)
    }
}
/// Lo que pidieron las máquinas y no es de la grilla. Devuelve lo que falta mostrar, sonar o mover: eso lo hace cada jugador.
pub fn atender(m: &mut Mundo, o: &mut Objetos, f: &mut Fauna, dt: f32) -> Vec<Suceso> {
    for q in &mut o.v { if let Some(d) = m.correa(q.s.caja.pies) { q.s.v.x += (d.x - q.s.v.x) * 0.5; q.s.v.z += (d.z - q.s.v.z) * 0.5; q.s.suelo = false; } }
    for s in &mut f.seres { if s.dentro { continue; } if let Some(d) = m.correa(s.p) { s.arrastrar(m, d * dt); } }
    for (c, fuerza) in std::mem::take(&mut f.dianas) { if let Some(d) = m.cobre.datos.get_mut(&c) { d.m = fuerza; } else { let mut d = cobre::de_fabrica(m.leer(c[0], c[1], c[2])); d.m = fuerza; m.cobre.datos.insert(c, d); } m.cobre.c.llamar(c, 1); }
    let mut r = vec![];
    for s in std::mem::take(&mut m.cobre.sucesos) { match s {
        Suceso::Suelta(b, n, p, v) => o.soltar(b, n, p, v, 0.6),
        Suceso::Aspira(p) => { let b = m.leer(p[0], p[1], p[2]); let c = centro(p); let embudo = muebles::es(b, F::Embudo); let mut hubo = false;
            let destinos: Vec<Pos> = if embudo { vec![p] } else { (0..6).map(|k| [p[0] + CARAS[k][0], p[1] + CARAS[k][1], p[2] + CARAS[k][2]]).filter(|q| cobre::guarda(m.leer(q[0], q[1], q[2]))).collect() };
            for q in &mut o.v { let d = q.s.caja.pies - c; let cerca = if embudo { d.x.abs() < 0.6 && d.z.abs() < 0.6 && d.y > 0.0 && d.y < 1.3 } else { d.largo() < 4.5 }; if !cerca || q.espera > 0.0 { continue; } for t in &destinos { if q.n > 0 { let antes = q.n; q.n = m.meter_en(*t, q.b, q.n); hubo |= q.n != antes; } } } o.v.retain(|q| q.n > 0); if hubo { r.push(Suceso::Polvo(p)); } }
        Suceso::Empuja(p, k) => { let d = CARAS[k]; let d = v3(d[0] as f32, d[1] as f32, d[2] as f32); let en = |q: Vec3| (q.x - p[0] as f32 - 0.5).abs() < 0.85 && (q.z - p[2] as f32 - 0.5).abs() < 0.85 && q.y > p[1] as f32 - 1.6 && q.y < p[1] as f32 + 1.05;
            for s in &mut f.seres { if en(s.p) { s.arrastrar(m, d * 1.02); if k == 2 { s.v.y = 9.0; } } } for q in &mut o.v { if en(q.s.caja.pies) { q.s.caja.pies += d; q.s.suelo = false; } } r.push(Suceso::Empuja(p, k)); }
        s => r.push(s),
    } } r
}
/// Los sucesos viajan como números y un texto.
pub fn empacar(s: &Suceso) -> Option<(u8, Pos, i32, i32, String)> { Some(match s { Suceso::Clic(p, b) => (0, *p, *b as i32, 0, String::new()), Suceso::Nota(p, a, b) => (1, *p, *a, *b, String::new()), Suceso::Empuja(p, k) => (2, *p, *k as i32, 0, String::new()), Suceso::Dice(p, t) => (3, *p, 0, 0, t.clone()), Suceso::Polvo(p) => (4, *p, 0, 0, String::new()), Suceso::Golpe(p) => (5, *p, 0, 0, String::new()), _ => return None }) }
pub fn desempacar(k: u8, p: Pos, a: i32, b: i32, t: String) -> Option<Suceso> { Some(match k { 0 => Suceso::Clic(p, a != 0), 1 => Suceso::Nota(p, a, b), 2 => Suceso::Empuja(p, a.clamp(0, 5) as usize), 3 => Suceso::Dice(p, t.chars().filter(|c| !c.is_control()).take(160).collect()), 4 => Suceso::Polvo(p), 5 => Suceso::Golpe(p), _ => return None }) }

impl Partida {
    /// Lo de los circuitos en cada cuadro.
    pub fn circuitos(&mut self, m: &mut Motor, son: &Sonidos, dt: f32) {
        let pies = self.jug.caja.pies;
        if let Some(d) = self.mundo.correa(pies).filter(|_| self.jug.suelo && !self.jug.vuela) { self.jug.caja.mover_entre(d * dt, 0.6, true, &mut vec![], |a, b, v| self.mundo.solidos(a, b, v)); }
        if self.remota.is_none() {
            let gente = std::iter::once((pies, true)).filter(|_| self.vida.viva()).chain(self.fauna.seres.iter().filter(|s| !s.dentro).map(|s| (s.p, false))).collect(); let e = &mut self.mundo.cobre.ent; e.hora = self.hora; e.lluvia = self.clima.fuerza > 0.2; e.gente = gente;
            if self.jug.corre && self.jug.suelo { e.ruidos.push((pies, 0.35)); } if self.golpe >= 1.0 { e.ruidos.push((pies, 0.25)); }
            let v = atender(&mut self.mundo, &mut self.objetos, &mut self.fauna, dt); for s in v { self.suceso(m, son, s); }
            self.mundo.cobre.datos_nuevos.clear(); self.mundo.cobre.maquetas_nuevas.clear(); self.mundo.cobre.salidas_nuevas.clear(); self.mundo.cofres_nuevos.clear();
        }
    }
    pub fn suceso(&mut self, m: &mut Motor, son: &Sonidos, s: Suceso) {
        let sonar = |x: &Sonido, p: Pos, v: f32, t: f32, d: f32| m.audio.tocar_en(x, Bus::Efectos, v, t, centro(p), d);
        match s {
            Suceso::Clic(p, si) => { let b = self.mundo.leer(p[0], p[1], p[2]); match familia(b) { Some((F::Piston, _)) => { sonar(&son.puerta, p, 0.7, if si { 0.7 } else { 0.55 }, 26.0); } Some((F::Puerta | F::Porton | F::Trampilla | F::Ventanal, _)) => { sonar(if si { &son.puerta } else { &son.cierra }, p, 0.6, 1.0, 22.0); } _ => { sonar(&son.perilla, p, 0.5, if si { 1.15 } else { 0.9 }, 16.0); } } }
            Suceso::Nota(p, v, que) => { let t = 2f32.powf((v.clamp(1, 37) - 13) as f32 / 12.0); sonar(match que { 1 => &son.cuerda, 2 => &son.bombo, 3 => &son.campana, 4 => &son.listo, _ => &son.tecla }, p, 0.95, t, 48.0); self.chispas.agregar(Particula { p: centro(p) + v3(0.0, 0.7, 0.0), v: v3(0.0, 1.2, 0.0), vida: 0.8, tam: 0.07, c: cobre::color((v - 1) % 11 + 1), ..Default::default() }); }
            Suceso::Golpe(p) => { let b = self.mundo.leer(p[0], p[1], p[2]); if muebles::es(b, F::Bombo) { sonar(&son.bombo, p, 1.0, 1.0, 40.0); } else { sonar(&son.campana, p, 1.0, 1.0, 90.0); } }
            Suceso::Polvo(p) => { sonar(&son.golpe_animal, p, 0.4, 1.5, 20.0); self.humo(centro(p), 8); }
            Suceso::Dice(p, t) => { if t.is_empty() { sonar(&son.listo, p, 0.6, 0.6, 30.0); } else if (centro(p) - self.jug.caja.pies).largo() < 24.0 { self.avisos.push(t); } }
            Suceso::Empuja(p, k) => { let q = self.jug.caja.pies; if (q.x - p[0] as f32 - 0.5).abs() < 0.8 && (q.z - p[2] as f32 - 0.5).abs() < 0.8 && q.y > p[1] as f32 - 1.75 && q.y < p[1] as f32 + 1.05 { let d = CARAS[k]; let d = v3(d[0] as f32, d[1] as f32, d[2] as f32); if k == 2 { self.jug.caja.pies.y += 1.02; self.jug.v.y = 9.0; } else { self.jug.caja.pies += d * 1.02; } } }
            _ => {}
        }
    }
    /// Mover una palanca, apretar un botón o girar una perilla.
    pub fn accionar(&mut self, c: Pos, m: &Motor, son: &Sonidos) {
        let b = self.mundo.leer(c[0], c[1], c[2]); let Some((_, k)) = familia(b) else { return }; let on = estado(b) & ACTIVO > 0;
        if k == 4 { let mut d = self.mundo.cobre.dato(c, b); d.m = if self.jug.agachado { (d.m + 15) % 16 } else { (d.m + 1) % 16 }; let t = format!("Perilla: {}", d.m); self.mundo.cobre.ajustar(c, d); self.decir_aviso(t); }
        else if k == 0 || k == 5 { self.mundo.poner(&[(c, con_estado(b, estado(b) ^ ACTIVO))]); } else if !on { self.mundo.poner(&[(c, con_estado(b, estado(b) | ACTIVO))]); }
        m.audio.tocar_en(&son.perilla, Bus::Efectos, 0.7, if on { 0.85 } else { 1.2 }, centro(c), 18.0);
    }
    pub fn contar(&mut self, t: String) { self.dichos.push_back((t, 0.0)); if self.dichos.len() > 60 { self.dichos.pop_front(); } }
    pub fn decir_aviso(&mut self, t: impl Into<String>) { let t = t.into(); if t.starts_with("Perilla") { self.avisos.retain(|a| !a.starts_with("Perilla")); } self.avisos.push(t); }
    /// Usar el encogedor o el agrandador: a quien se tenga delante, a un bloque o, apuntando al aire, a uno mismo.
    pub fn cambiar_tamano(&mut self, m: &Motor, son: &Sonidos, dib: &crate::dibujo::Dibujante, dir: Vec3) -> bool {
        let Some(q) = self.bolsa.actual().filter(|q| matches!(*q, ENCOGEDOR | AGRANDADOR)) else { return false }; let crece = (q == AGRANDADOR) != self.jug.agachado; self.golpe = 1.0; self.espera = 0.45;
        let tope = self.mira.map_or(9.0, |i| i.distancia).min(9.0); let mut donde = self.jug.caja.pies + v3(0.0, 1.0, 0.0);
        let r: Result<(), String> = if let Some((i, _)) = self.fauna.en_mira(self.jug.ojo(), dir, tope) {
            let s = &mut self.fauna.seres[i]; donde = s.p + v3(0.0, s.alto * 0.5, 0.0); if let Some(r) = &self.remota { r.pide(Pide::Tamano { id: s.id, crece }); Ok(()) } else { let t = otro_tamano(s.tam, crece); if t == s.tam { Err(format!("Ya está lo más {} posible", if crece { "grande" } else { "chico" })) } else { s.crecer(t); Ok(()) } }
        } else if let Some(i) = self.mira { let ojo = self.jug.ojo(); donde = centro(i.celda); let sub = self.sub_en(i.celda, ojo, dir); self.mundo.cambiar_tamano(i.celda, sub.unwrap_or(0), ojo + dir * i.distancia, crece).map_err(String::from) }
        else { let t = otro_tamano(self.jug.tam, crece); if t == self.jug.tam { Err(format!("Ya estás lo más {} posible", if crece { "grande" } else { "chico" })) } else if self.jug.cambiar_tamano(t, &self.mundo) { Ok(()) } else { Err("Aquí no cabes de ese tamaño".into()) } };
        match r { Ok(()) => { m.audio.tocar_en(&son.listo, Bus::Efectos, 0.7, if crece { 0.6 } else { 1.8 }, donde, 26.0); let c = [donde.x.floor() as i32, donde.y.floor() as i32, donde.z.floor() as i32]; self.chispear(dib, c, CRISTAL, 18); self.desgastar(1.0); } Err(t) => self.avisos.push(t) }
        true
    }
    /// La celda chica de una maqueta a la que se apunta.
    pub fn sub_en(&self, p: Pos, ojo: Vec3, dir: Vec3) -> Option<usize> { let m = self.mundo.cobre.maquetas.get(&p)?; let o = v3(p[0] as f32, p[1] as f32, p[2] as f32); m.cajas().into_iter().filter_map(|c| Solido { min: o + c.0, max: o + c.1 }.rayo(ojo, dir).map(|r| (r.0, c.2))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1).filter(|i| *i != usize::MAX) }
    /// Poner algo encogido, o una maqueta que se llevaba en la bolsa.
    pub fn poner_chico(&mut self, m: &Motor, son: &mut Sonidos, dir: Vec3) -> bool {
        let Some((q, n)) = self.bolsa.p[self.bolsa.mano] else { return false }; let Some(i) = self.mira else { return false }; let ojo = self.jug.ojo(); let punto = ojo + dir * i.distancia + v3(i.cara[0] as f32, i.cara[1] as f32, i.cara[2] as f32) * 0.02;
        let si = if mini(q).is_some() { let si = self.mundo.poner_mini(punto, q); if si && !self.libre { self.bolsa.gastar(); } si }
        else if tipo(q) == mueble_maqueta() {
            let c = [punto.x.floor() as i32, punto.y.floor() as i32, punto.z.floor() as i32]; if !reemplazable(self.mundo.leer(c[0], c[1], c[2])) { return true; } let g = ((self.jug.giro / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as u16;
            if let Some(r) = &self.remota { r.pide(Pide::Baja { p: c, b: q, n, g }); } else if let Some(k) = self.mundo.de_objeto(q, n) { self.mundo.poner_maqueta(c, k.girada(g)); } else { self.avisos.push("Esta maqueta está vacía".into()); return true; }
            if !self.libre { self.bolsa.p[self.bolsa.mano] = None; } true } else { return false };
        self.golpe = 1.0; self.espera = 0.25; if si { son.tocar(&m.audio, def(q).mat, punto, 0.6); } true
    }
    /// Romper dentro de una maqueta: saca el bloquecito apuntado, o levanta la maqueta entera. Devuelve si era una.
    pub fn romper_chico(&mut self, m: &Motor, son: &mut Sonidos, c: Pos, dir: Vec3) -> bool {
        if !muebles::es(self.mundo.leer(c[0], c[1], c[2]), F::Maqueta) { return false; } self.golpe = 1.0; self.espera = 0.3; self.progreso = 0.0; let p = centro(c);
        let Some(k) = self.mundo.cobre.maquetas.get(&c) else { self.mundo.poner(&[(c, AIRE)]); return true };
        if k.forro != AIRE { let b = k.forro; let mut k = k.clone(); k.forro = AIRE; self.mundo.poner_maqueta(c, k); if !self.libre { self.esparcir(b, 1, p); } }
        else if k.n == 4 { let s = self.sub_en(c, self.jug.ojo(), dir); if let Some(b) = s.and_then(|i| self.mundo.quitar_mini(c, i)) { if !self.libre { self.esparcir(b, 1, p); } son.tocar(&m.audio, def(b).mat, p, 0.7); } return true; }
        else if let Some(r) = &self.remota { r.pide(Pide::Levanta { p: c }); }
        else if self.mundo.bodega_llena() { self.avisos.push("Este mundo ya no puede guardar más maquetas distintas: déjala puesta".into()); return true; }
        else { let k = k.clone(); let (b, n) = self.mundo.a_objeto(&k); self.mundo.cobre.maquetas.remove(&c); self.mundo.poner(&[(c, AIRE)]); if !(self.libre && self.bolsa.p.iter().flatten().any(|q| *q == (b, n))) { self.esparcir(b, n, p); } }
        son.tocar(&m.audio, Material::Metal, p, 0.7); true
    }
    /// Tapar una maqueta con el bloque que se lleva en la mano.
    pub fn forrar(&mut self, c: Pos) -> bool { let Some(b) = self.bolsa.actual().filter(|b| estado(*b) == 0 && matches!(def(*b).forma, Figura::Cubo | Figura::Vidrio | Figura::Hoja)) else { return false }; let Some(k) = self.mundo.cobre.maquetas.get(&c).filter(|k| k.n > 4 && k.forro == AIRE) else { return false }; let mut k = k.clone(); k.forro = b; self.mundo.poner_maqueta(c, k); if !self.libre { self.bolsa.gastar(); } true }
    /// El plano en la mano: marca esquinas, o construye el que esté elegido. `gira` lo da vuelta.
    pub fn usar_plano(&mut self, gira: bool) -> bool {
        if self.bolsa.actual() != Some(PLANO) { return false; } self.golpe = 1.0; self.espera = 0.35;
        if let Some(p) = &mut self.plano.elegido {
            if gira { p.girar(); self.plano.vista = None; return true; } let Some(o) = self.esquina_plano() else { return true };
            let p = self.plano.elegido.clone().unwrap(); let falta = if self.libre { vec![] } else { p.falta(&self.bolsa) };
            if !falta.is_empty() { let t: Vec<String> = falta.iter().take(4).map(|(b, n)| format!("{n} {}", def(*b).nombre.to_lowercase())).collect(); self.avisos.push(format!("Te falta: {}{}", t.join(", "), if falta.len() > 4 { "…" } else { "" })); return true; }
            let libre = self.libre; let mut bolsa = self.bolsa.clone(); let (n, mal) = p.poner(&mut self.mundo, o, |b| libre || bolsa.quitar_uno(b)); self.bolsa = bolsa; self.avisos.push(if mal > 0 { format!("{n} bloques puestos; {mal} no cupieron") } else { format!("«{}» listo: {n} bloques", p.nombre) }); return true;
        }
        let Some(i) = self.mira else { self.abre_planos = true; return true };
        match (self.plano.a, self.plano.b) { (Some(_), None) => { self.plano.b = Some(i.celda); self.abre_planos = true; } _ => { self.plano.a = Some(i.celda); self.plano.b = None; self.avisos.push("Primera esquina marcada. Ahora marca la esquina opuesta".into()); } } true
    }
    pub fn esquina_plano(&self) -> Option<Pos> { let p = self.plano.elegido.as_ref()?; let i = self.mira?; let c = if reemplazable(self.mundo.leer(i.celda[0], i.celda[1], i.celda[2])) { i.celda } else { [i.celda[0] + i.cara[0], i.celda[1] + i.cara[1], i.celda[2] + i.cara[2]] }; Some([c[0] - p.t[0] / 2, c[1], c[2] - p.t[2] / 2]) }
    /// Lo que un comando le hace a este jugador.
    pub fn cumplir(&mut self, o: &str) -> Option<String> {
        let v: Vec<&str> = o.split(' ').collect();
        Some(match v[0] {
            "dar" => { let (b, n) = (v.get(1)?.parse::<Bloque>().ok().filter(|b| muebles::existe(*b))?, v.get(2).and_then(|n| n.parse::<u16>().ok()).unwrap_or(1).clamp(1, 36 * 99)); let n = if crate::utiles::se_gasta(b) { 99 } else { n }; let r = self.bolsa.agregar(b, n); if r > 0 { self.tirar_adelante(b, r.min(99)); } format!("Recibiste {}", def(b).nombre.to_lowercase()) }
            "quitar" => { self.bolsa = Bolsa::vacia(); "Tu bolsa quedó vacía".into() }
            "tp" => { let p = comandos::lugar(&v[1..], self.jug.caja.pies)?; self.parar(); self.subir(p); "Listo".into() }
            "curar" => { self.vida = Default::default(); "Como nuevo".into() } "morir" => { self.vida.herir(999.0, "Te eliminó un comando"); String::new() }
            "modo" => { let k = Modo::de_clave(v.get(1)?)?; self.modo = k; self.libre = k == Modo::Libre; self.jug.puede_volar = self.libre; if !self.libre { self.jug.vuela = false; } format!("Ahora estás en modo {}", k.nombre()) }
            "volar" => { self.jug.puede_volar = !self.jug.puede_volar; if !self.jug.puede_volar { self.jug.vuela = false; } if self.jug.puede_volar { "Puedes volar: salta dos veces" } else { "Ya no puedes volar" }.into() }
            "tamano" => { let t: f32 = v.get(1)?.parse().ok()?; let t = crate::escala::TAMANOS.iter().copied().min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))?; if self.jug.cambiar_tamano(t, &self.mundo) { format!("Tamaño: {t}") } else { "Aquí no cabes de ese tamaño".into() } }
            "clima" => { self.clima.fijo = match *v.get(1)? { "despejado" => Pronostico::Despejado, "lluvia" => Pronostico::Lluvia, "tormenta" => Pronostico::Tormenta, _ => Pronostico::Auto }; "El tiempo está cambiando".into() }
            "bolsa" => { self.conserva_siempre = v.get(1) == Some(&"si"); if self.conserva_siempre { "Ahora la bolsa se conserva al morir" } else { "Al morir, tus cosas quedan donde caíste" }.into() }
            "inicio" => { self.inicio = self.jug.caja.pies; "Aquí vas a reaparecer".into() }
            _ => return None,
        })
    }
    /// Un comando escrito en un mundo propio.
    pub fn mandar(&mut self, t: &str) -> String {
        let v: Vec<&str> = t.trim_start_matches('/').split_whitespace().collect(); let Some(a) = v.first().map(|a| comandos::llano(a)) else { return comandos::ayuda("") }; let v = &v[1..];
        if a == "ayuda" { return comandos::ayuda(v.first().unwrap_or(&"")); }
        let Some(c) = comandos::LISTA.iter().find(|c| c.0 == a) else { return format!("No conozco /{a}. Prueba con /ayuda") };
        if a == "comandos" { return match v.first() { Some(&"si" | &"sí") => { self.comandos = true; "Comandos activados en este mundo".into() } Some(&"no") => { self.comandos = false; "Comandos desactivados en este mundo".into() } _ => format!("Los comandos están {}", if self.comandos { "activados" } else { "desactivados" }) }; }
        if c.3 && !self.comandos { return "En este mundo los comandos están desactivados. Actívalos con /comandos si".into(); }
        let p = self.jug.caja.pies; if let Some(r) = comandos::mundial(&a, v, &mut self.mundo, &mut self.fauna, p) { return r; }
        match a.as_str() {
            "dar" => { let (q, n) = match v.last().and_then(|n| n.parse::<u16>().ok()) { Some(n) if v.len() > 1 => (v[..v.len() - 1].join(" "), n), _ => (v.join(" "), 1) }; if q.is_empty() { return comandos::ayuda("dar"); } match comandos::bloque(&q) { Some(b) if b != AIRE => self.cumplir(&format!("dar {b} {n}")).unwrap_or_default(), _ => format!("No conozco «{q}»") } }
            "hora" | "dia" | "noche" => { let k = if a == "hora" { v.first().copied().unwrap_or("") } else { a.as_str() }; match comandos::hora(k) { Some(h) => { self.hora = h; format!("Son las {:02}:{:02}", (h * 24.0) as i32, (h * 1440.0) as i32 % 60) } None => comandos::ayuda("hora") } }
            "dificultad" => { let r = v.join(" "); match crate::vida::Dificultad::TODAS.iter().find(|d| comandos::llano(d.nombre()) == comandos::llano(&r)) { Some(d) => { self.dif = *d; format!("Dificultad: {}", d.nombre()) } None => comandos::ayuda("dificultad") } }
            "matar" => self.cumplir("morir").unwrap_or_default(), "guardar" => { self.guardar(); "Mundo guardado".into() }
            "regla" => match (v.first(), v.get(1)) { (Some(&"fuego"), Some(s)) => { self.regla_fuego = Some(!s.starts_with('n')); format!("El fuego {} esparce", if s.starts_with('n') { "no se" } else { "se" }) } (Some(&"bolsa"), Some(s)) => { self.conserva_siempre = !s.starts_with('n'); format!("Al morir {} la bolsa", if s.starts_with('n') { "se pierde" } else { "se conserva" }) } _ => comandos::ayuda("regla") },
            "lista" => "Estás en tu propio mundo".into(), "decir" => v.join(" "), "echar" | "vetar" | "perdonar" | "admin" | "quitaradmin" => "Ese comando es para servidores".into(),
            _ => self.cumplir(&format!("{a} {}", v.join(" "))).unwrap_or_else(|| comandos::ayuda(&a)),
        }
    }
}
/// Lo que se está haciendo con el plano en la mano.
#[derive(Default)]
pub struct Trazo { pub a: Option<Pos>, pub b: Option<Pos>, pub elegido: Option<Plano>, /// Vista previa ya armada, con la esquina en el origen.
    pub vista: Option<Vec<crate::fauna::VSer>> }
impl Trazo {
    /// Arma la vista previa: solo lo que se ve desde afuera.
    pub fn preparar(&mut self, mo: &mut crate::objetos::Modelos) {
        let Some(p) = &self.elegido else { self.vista = None; return }; if self.vista.is_some() { return; } let mut s = vec![];
        for (i, b) in p.v.iter().enumerate() { if *b == AIRE || s.len() > 240_000 { continue; } let q = p.donde(i); if CARAS.iter().all(|d| opaco(p.en([q[0] + d[0], q[1] + d[1], q[2] + d[2]]))) { continue; } let o = v3(q[0] as f32, q[1] as f32, q[2] as f32);
            if muebles::es(*b, F::Maqueta) { if let Some(m) = p.maquetas.get(&q) { m.dibujar(mo, &mut s, o, 1.0, 0.8); } } else if muebles::es(*b, F::Cable) { let une = (0..6).filter(|k| { let d = CARAS[*k]; muebles::cable_une(*b, p.en([q[0] + d[0], q[1] + d[1], q[2] + d[2]]), *k) }).fold(0u8, |a, k| a | 1 << k); crate::escala::piezas(&mut s, muebles::cableado(*b, une), 0, o, 1.0, 1.0, 0.8, None); }
            else if def(*b).forma == Figura::Mueble { let (ps, g) = muebles::piezas(muebles::visto(*b, |dx, dz| p.en([q[0] + dx, q[1], q[2] + dz]))); crate::escala::piezas(&mut s, ps, g, o, 1.0, 1.0, 0.8, None); } else { let (m, _) = mo.de(*b); crate::objetos::poner(&mut s, &m, &(Mat4::trasladar(o + v3(0.5, 0.5, 0.5)) * Mat4::escalar(v3(0.94, 0.94, 0.94))), &Mat4::IDENTIDAD, 1.0, 0.8); } }
        // un tono azul de papel de plano, para que no se confunda con lo construido
        for v in &mut s { let c = v.c.vec3(); v.c = Color::de_vec3(v3(c.x * 0.55, c.y * 0.8, c.z * 1.25)).alfa(0.8); } self.vista = Some(s);
    }
}
/// Si una pieza se puede ajustar en una ventana, y cómo se llama su número.
pub fn ajuste_de(b: Bloque) -> Option<(&'static str, i32, i32)> {
    Some(match familia(b)? { (F::Modulo, 0) => ("Retardo", 1, 200), (F::Modulo, 1) => return None, (F::Modulo, 2) => ("Vuelve a cero al llegar a", 0, 100), (F::Modulo, 3) => ("Cada cuánto cambia", 1, 200), (F::Modulo, 4) => ("Comparar con", -50, 50), (F::Modulo, 5) => ("Segundo número", -50, 50), (F::Modulo, 6) => ("Al azar entre 1 y", 2, 100), (F::Modulo, 7) => ("Se repite cada", 1, 100), (F::Modulo, _) => return None,
        (F::Sensor, 0) => ("Mide", 0, 1), (F::Sensor, 1 | 6) => ("Alcance", 1, 24), (F::Sensor, 5) => ("Alcance", 1, 32), (F::Sensor, _) => return None, (F::Antena, _) => ("Canal", 1, 99), (F::Bateria, _) => ("Entrega", 1, 15), (F::Maquina, 5) => ("Tamaño de la zona", 8, 16), (F::Maquina, _) => ("Se repite cada", 2, 100), (F::Parlante, _) => ("Instrumento", 0, 4), (F::Pantalla, _) => ("Color", 1, 15), _ => return None })
}
pub fn dato_vale(d: &Dato) -> bool { d.t.len() <= 16_000 && d.n.abs() <= 1_000_000_000 }
