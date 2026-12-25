//! Lo que pasa al usar un mueble o tratar con un animal.
use crate::{bloques::*, dibujo::Dibujante, inventario::*, muebles::*, partida::{self, Partida}, sonidos::Sonidos};
use puelche::prelude::*;

const DATOS: &[&str] = &["La araucaria puede vivir más de mil años", "El pudú pesa menos que muchos perros", "El desierto de Atacama es el más seco del mundo", "El alerce es uno de los árboles más longevos del planeta", "«Biobío» viene del mapudungun", "La nalca se come con sal", "El cobre chileno brilla rojo recién pulido", "Los palafitos de Chiloé se construyen sobre pilotes", "En mapudungun, «lafken» es mar y «mawida» es montaña", "La cueca se baila con pañuelo", "El copihue es la flor nacional", "La marraqueta se parte con las manos"];
/// Cuánto funcionan los aparatos que se apagan solos.
fn tanda(f: F) -> Option<f32> { match f { F::Tostador => Some(4.0), F::Microondas | F::Hervidor | F::Juguera => Some(5.0), F::Lavadora => Some(12.0), F::Lavaplatos | F::Lavamanos | F::Ducha => Some(8.0), _ => None } }

impl Partida {
    fn decir(&mut self, s: impl Into<String>) { self.avisos.push(s.into()); }
    fn b(&self, c: [i32; 3]) -> Bloque { self.mundo.leer(c[0], c[1], c[2]) }
    /// Cambia el estado de un mueble y de su otra mitad.
    fn estado_de(&mut self, c: [i32; 3], f: impl Fn(u16) -> u16) {
        let b = self.b(c);
        let mut v = vec![(c, con_estado(b, f(estado(b))))];
        if let Some(d) = pareja(b) { let q = [c[0] + d[0], c[1] + d[1], c[2] + d[2]]; let o = self.b(q); if tipo(o) == tipo(b) { v.push((q, con_estado(o, f(estado(o))))); } }
        self.mundo.poner(&v);
    }
    /// Celda que guarda las cosas: la mitad de abajo.
    pub fn raiz_de(&self, c: [i32; 3]) -> [i32; 3] { let b = self.b(c); if estado(b) & OTRA > 0 { if let Some(d) = pareja(b) { return [c[0] + d[0], c[1] + d[1], c[2] + d[2]]; } } c }

    /// Clic derecho o toque sobre un mueble. Devuelve si hizo algo.
    pub fn usar(&mut self, m: &Motor, son: &mut Sonidos, c: [i32; 3]) -> bool {
        let b = self.b(c);
        if self.cruzar(b) { m.audio.tocar(&son.listo, Bus::Efectos, 0.8, 0.5); return true; }
        let Some((f, _)) = familia(b) else { return false };
        let q = v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5);
        let sonar = |s: &Sonido, v: f32, t: f32| { m.audio.tocar_en(s, Bus::Efectos, v, t, q, 24.0); };
        // cocinar, tostar, tejer… con lo que hay en la mano
        if let Some(h) = self.bolsa.actual() { if let Some((_, _, n, sale, k)) = PROCESOS.iter().find(|p| p.0 == f && p.1 == h) {
            if !self.libre { if self.bolsa.cuantos(h) < *n as u32 { let t = format!("Necesitas {n} de {}", def(h).nombre); self.decir(t); return true; } let mut o = self.bolsa.clone(); if !o.quitar(h, *n) || o.agregar(*sale, *k) > 0 { self.decir("No te queda espacio en la bolsa"); return true; } self.bolsa = o; }
            else { self.bolsa.agregar(*sale, *k); }
            if matches!(FAMILIAS[f as usize].uso, Uso::Prender) { self.estado_de(c, |e| e | ACTIVO); self.apagar.retain(|a| a.0 != c); self.apagar.push((c, 4.0)); }
            sonar(if matches!(f, F::Telar | F::Tetera) { &son.cajon } else if matches!(f, F::Juguera | F::Lavadora) { &son.chorro } else { &son.freir }, 0.8, 1.0);
            self.humo(q + v3(0.0, 0.5, 0.0), 6);
            let t = format!("{}: listo", def(*sale).nombre); self.decir(t);
            return true;
        } }
        // con las manos en otra cosa, el horno abre el taller para fundir
        if matches!(f, F::Horno | F::CocinaLena | F::CocinaGas | F::Parrilla | F::Fogon) && !self.libre { if estado(b) & ACTIVO == 0 { self.estado_de(c, |e| e | ACTIVO); self.apagar.retain(|a| a.0 != c); self.apagar.push((c, 25.0)); sonar(&son.freir, 0.5, 1.0); } self.taller = true; self.estacion = Some(f); self.golpe = 1.0; return true; }
        match FAMILIAS[f as usize].uso {
            Uso::Nada => return false,
            Uso::Accionar => { self.accionar(c, m, son); }
            Uso::Ajustar => { if f == F::Maqueta { return self.forrar(c); } if f == F::Mando || crate::ingenio::ajuste_de(b).is_none() { return false; } self.ajuste = Some(c); sonar(&son.perilla, 0.4, 1.3); }
            Uso::Abrir => {
                let e = estado(b);
                self.estado_de(c, |e| e ^ ACTIVO);
                // las puertas dobles se mueven juntas
                if matches!(f, F::Puerta | F::Porton) { let d = frente(e + 1); for s in [-1, 1] { let k = [c[0] + d[0] * s, c[1], c[2] + d[2] * s]; let o = self.b(k); if familia(o).is_some_and(|q| q.0 == f) && estado(o) & (GIRO | ACTIVO) == e & (GIRO | ACTIVO) && (f == F::Porton || estado(o) & ESPEJO != e & ESPEJO) { self.estado_de(k, |e| e ^ ACTIVO); } } }
                sonar(if f == F::Cortina { &son.cajon } else if e & ACTIVO > 0 { &son.cierra } else { &son.puerta }, 0.6, 1.0);
            }
            Uso::Sentarse(h) => { if self.asiento.is_none() { let v = self.jug.caja.pies; self.asiento = Some((v3(q.x, c[1] as f32 + h / 16.0 - 0.52, q.z), v)); self.jug.v = Vec3::CERO; self.jug.vuela = false; self.decir(if m.entrada.tactil || m.entrada.con_mando { "Mueve la palanca para levantarte" } else { "Camina o salta para levantarte" }); sonar(&son.cajon, 0.3, 1.3); if f == F::Bano { sonar(&son.chorro, 0.5, 0.7); } } }
            Uso::Dormir => {
                if self.dim() != 0 { self.decir("Aquí no hay noche: no puedes dormir"); return true; }
                if self.fauna.seres.iter().any(|s| s.e.fuerza().is_some() && (s.p - self.jug.caja.pies).largo() < 9.0) { self.decir("No puedes dormir: hay peligro cerca"); return true; }
                self.inicio = self.jug.caja.pies; // desde ahora se despierta aquí
                if (0.23..0.76).contains(&self.hora) { self.decir("Todavía es de día. Si te pasa algo, despertarás aquí"); } else { self.dormir = 0.01; }
            }
            Uso::Guardar | Uso::Basurero => { let r = self.raiz_de(c); if let Some(e) = &self.remota { e.pide(crate::protocolo::Pide::Abre { c: r }); } else { self.mundo.surtir(r); } self.cofre = Some(r); sonar(&son.cajon, 0.6, 1.0); }
            Uso::Prender => {
                let on = estado(b) & ACTIVO == 0;
                self.estado_de(c, |e| e ^ ACTIVO);
                self.apagar.retain(|a| a.0 != c);
                if on { if let Some(t) = tanda(f) { self.apagar.push((c, t)); } }
                sonar(match f { F::Fogon | F::CocinaLena | F::Horno | F::Bosca | F::Parrilla | F::Vela if on => &son.freir, F::Lavadora if on => &son.chorro, _ => &son.perilla }, 0.6, if on { 1.1 } else { 0.8 });
            }
            Uso::Agua => { self.estado_de(c, |e| e | ACTIVO); self.apagar.retain(|a| a.0 != c); self.apagar.push((c, tanda(f).unwrap_or(6.0))); self.quema = 0.0; sonar(&son.chorro, 0.8, 1.0); }
            Uso::Leer => { let i = self.azar.entero(0, DATOS.len() as i32) as usize; self.decir(DATOS[i]); sonar(&son.cajon, 0.3, 1.8); }
            Uso::Hora => { let t = format!("Son las {:02}:{:02}", (self.hora * 24.0) as i32, (self.hora * 1440.0) as i32 % 60); self.decir(t); sonar(&son.perilla, 0.4, 0.6); }
            Uso::Radio => { let on = estado(b) & ACTIVO == 0; self.estado_de(c, |e| e ^ ACTIVO); if let Some((v, _)) = self.radio.take() { m.audio.detener(v); } if on { self.radio = Some((m.audio.repetir(&son.cueca, Bus::Musica, 0.0001), c)); } sonar(&son.perilla, 0.6, 1.0); }
            Uso::Tocar(k) => {
                const TONADA: [i32; 12] = [0, 4, 7, 9, 7, 4, 5, 9, 12, 7, 4, 2];
                let t = 2f32.powf(TONADA[self.nota % 12] as f32 / 12.0); self.nota += 1;
                match k as i32 { 1 => sonar(&son.cuerda, 0.9, t), 2 => sonar(&son.bombo, 1.0, if self.nota % 3 == 0 { 1.0 } else { 1.25 }), 3 => sonar(&son.tecla, 0.9, t), _ => { m.audio.tocar_en(&son.campana, Bus::Efectos, 1.0, 1.0, q, 90.0); } }
            }
            Uso::Mirar(t) => self.decir(t),
            Uso::Cosechar => {
                let (Some(n), Some(da)) = (etapa(b), cosecha(b)) else { return false };
                if n < 3 { self.decir(["Recién sembrado", "Va creciendo", "Le falta poco"][n as usize]); return true; }
                // una se queda para volver a sembrar
                let k = self.azar.entero(1, 4) as u16;
                let p = v3(c[0] as f32 + 0.5, c[1] as f32 + 0.4, c[2] as f32 + 0.5); self.esparcir(da, k, p); if da == TRIGO { let n = self.azar.entero(0, 3) as u16; if n > 0 { self.esparcir(SEMILLAS, n, p); } }
                self.mundo.poner(&[(c, en_etapa(b, 0))]); // queda sembrado de nuevo
                son.tocar(&m.audio, Material::Hojas, p, 0.7);
            }
            Uso::Espejo => { let t = if self.modo == partida::Modo::Supervivencia && self.vida.salud < 8.0 { "Te ves cansado: come algo y descansa" } else { "Te ves bien" }; self.decir(t); }
        }
        self.golpe = 1.0;
        true
    }
    /// Cosas que avanzan solas: aparatos que terminan, la radio, dormir y los huevos.
    pub fn muebles(&mut self, m: &Motor, son: &Sonidos, dt: f32) {
        self.mundo.crecer(dt, &mut self.azar);
        for a in &mut self.apagar { a.1 -= dt; }
        for (c, _) in self.apagar.extract_if(.., |a| a.1 <= 0.0).collect::<Vec<_>>() {
            let b = self.b(c);
            let Some((f, _)) = familia(b) else { continue };
            if estado(b) & ACTIVO > 0 { self.estado_de(c, |e| e & !ACTIVO); }
            if matches!(f, F::Tostador | F::Microondas | F::Hervidor | F::Lavadora | F::Juguera) { m.audio.tocar_en(&son.listo, Bus::Efectos, 0.7, 1.0, v3(c[0] as f32, c[1] as f32, c[2] as f32), 24.0); }
        }
        if let Some((v, c)) = self.radio { let d = (v3(c[0] as f32, c[1] as f32, c[2] as f32) - self.jug.caja.pies).largo(); if !es(self.b(c), F::Radio) { m.audio.detener(v); self.radio = None; } else { m.audio.volumen_de(v, (1.0 - d / 26.0).max(0.0).powi(2) * 0.9); } }
        if self.dormir > 0.0 {
            let antes = self.dormir;
            self.dormir += dt;
            if antes < 1.6 && self.dormir >= 1.6 && self.remota.is_none() { self.hora = 0.27; self.vida.curar(8.0); self.guardar(); }
            if self.dormir > 3.0 { self.dormir = 0.0; self.decir("Buenos días"); }
        }
        for c in std::mem::take(&mut self.fauna.huevos) { self.esparcir(HUEVO, 1, v3(c[0] as f32 + 0.5, c[1] as f32 + 0.2, c[2] as f32 + 0.5)); }
        for p in std::mem::take(&mut self.fauna.nacidos) { for _ in 0..12 { let z = &mut self.azar; self.chispas.agregar(Particula { p: p + v3(z.entre(-0.4, 0.4), z.entre(0.3, 0.9), z.entre(-0.4, 0.4)), v: v3(0.0, z.entre(4.0, 7.0), 0.0), vida: z.entre(0.5, 1.0), tam: 0.06, c: Color::hex(0xe8506a), ..Default::default() }); } m.audio.tocar_en(&son.listo, Bus::Efectos, 0.5, 1.4, p, 20.0); }
        // humo de lo que está encendido cerca
        if self.azar.suerte((dt * 40.0).min(1.0)) {
            let z = &mut self.azar;
            let p = self.jug.caja.pies + v3(z.entre(-7.0, 7.0), z.entre(-2.0, 4.0), z.entre(-7.0, 7.0));
            let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            let b = self.b(c);
            if estado(b) & ACTIVO > 0 && matches!(familia(b), Some((F::Fogon | F::Parrilla | F::Horno | F::Tostador | F::Hervidor, _))) { self.humo(v3(c[0] as f32 + 0.5, c[1] as f32 + 0.7, c[2] as f32 + 0.5), 1); }
        }
    }
    /// Qué se le puede hacer a quien se tiene al frente, sin contar pegarle.
    pub fn trato(&self) -> Option<&'static str> {
        let max = self.mira.map_or(4.0, |i| i.distancia).min(4.0); if self.pelota_en_mira(self.jug.dir(), max).is_some() { return Some("Recoger"); }
        let (i, _) = self.fauna.en_mira(self.jug.ojo(), self.jug.dir(), max)?;
        let s = &self.fauna.seres[i];
        if s.vecino.is_some() { return Some("Hablar"); }
        if s.e.aguante() == 0 { return None; }
        if self.bolsa.actual() == Some(TRIGO) { return Some("Alimentar"); }
        if s.cria > 0.0 || s.da > 0.0 { return None; }
        match s.e { crate::fauna::Especie::Oveja | crate::fauna::Especie::Llama => Some("Esquilar"), crate::fauna::Especie::Vaca => Some("Ordeñar"), _ => None }
    }
    /// Un toque con el dedo: a un enemigo o animal se le pega, con un vecino se conversa. Perdona unos grados, porque el dedo tapa.
    pub fn tocar_ser(&mut self, m: &Motor, son: &Sonidos, dib: &Dibujante, dir: Vec3, tope: f32) -> bool {
        let der = dir.cruz(v3(0.0, 1.0, 0.0)).unitario(); let arr = der.cruz(dir);
        for (a, b) in [(0.0, 0.0), (0.07, 0.0), (-0.07, 0.0), (0.0, 0.07), (0.0, -0.07)] {
            let d = (dir + der * a + arr * b).unitario();
            let habla = self.fauna.en_mira(self.jug.ojo(), d, tope.min(4.0)).is_some_and(|(i, _)| { let s = &self.fauna.seres[i]; s.vecino.is_some() || (s.e.aguante() == 0 && s.e.fuerza().is_none()) });
            if self.con_pelota(m, son, d, tope, true) || self.animal(m, son, dib, d, tope, !habla, habla) { return true; }
        }
        false
    }
    /// La pelota que se tiene delante, si no hay alguien antes.
    fn pelota_en_mira(&self, dir: Vec3, tope: f32) -> Option<usize> { let (i, d) = self.fauna.pelotas.en_mira(self.jug.ojo(), dir, tope.min(4.0))?; self.fauna.en_mira(self.jug.ojo(), dir, d).is_none().then_some(i) }
    /// Con la pelota delante: el botón de romper la recoge y el de usar la patea. Devuelve si había una.
    pub fn con_pelota(&mut self, m: &Motor, son: &Sonidos, dir: Vec3, tope: f32, patea: bool) -> bool {
        let Some(i) = self.pelota_en_mira(dir, tope) else { return false };
        let (id, p) = (self.fauna.pelotas.v[i].id, self.fauna.pelotas.v[i].b.centro);
        self.golpe = 1.0; self.espera = 0.3;
        if patea {
            let fuerza = if self.jug.corre { 1.5 } else { 1.0 } + dir.y.max(0.0) * 0.5; m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.8, 0.6, p, 26.0);
            if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Patea { id, dir, fuerza }); } else { self.fauna.pelotas.patear(i, dir, fuerza); }
        } else if !self.bolsa.cabe(PELOTA) { self.decir("No te queda espacio en la bolsa"); }
        else if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Junta { id }); }
        else { self.fauna.pelotas.quitar(i); self.bolsa.agregar(PELOTA, 1); m.audio.tocar(&son.tomar, Bus::Efectos, 0.4, 1.0); }
        true
    }
    /// Pegar o tratar con el animal que se tiene delante. Devuelve si lo hubo.
    pub fn animal(&mut self, m: &Motor, son: &Sonidos, dib: &Dibujante, dir: Vec3, tope: f32, pega: bool, trata: bool) -> bool {
        if pega && self.duelo(m, son, dir, tope) { return true; }
        let Some((i, _)) = self.fauna.en_mira(self.jug.ojo(), dir, tope.min(if pega { 3.2 } else { 4.0 })) else { return false };
        let p = self.fauna.seres[i].p;
        if pega {
            self.golpe = 1.0; self.espera = 0.05;
            let e = self.fauna.seres[i].e;
            let (dano, empuje, critico) = self.fuerza_golpe();
            m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.6, 1.0, p, 20.0); self.fauna.quejar(&m.audio, e, p);
            if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Pega { id: self.fauna.seres[i].id, dir, dano, empuje }); if critico { self.chispear(dib, [p.x.floor() as i32, (p.y + 1.0).floor() as i32, p.z.floor() as i32], ORO_PULIDO, 9); } return true; }
            let r = self.fauna.golpear(i, dir, dano, empuje);
            if r.is_ok() { self.desgastar(1.0); }
            if critico && r.is_ok() { self.chispear(dib, [p.x.floor() as i32, (p.y + 1.0).floor() as i32, p.z.floor() as i32], ORO_PULIDO, 9); }
            self.resolver(m, son, e, p, r);
            return true;
        }
        if trata { if let Some(t) = self.fauna.hablar(i, self.charla) { self.charla += 1; self.espera = 0.5; self.decir(t); return true; } }
        if let (true, Some(r)) = (trata && self.fauna.seres[i].e.aguante() > 0, &self.remota) { r.pide(crate::protocolo::Pide::Trata { id: self.fauna.seres[i].id, mano: self.bolsa.actual().unwrap_or(0) }); self.golpe = 1.0; self.espera = 0.4; return true; }
        if trata { if let Some((gasta, da, t)) = self.fauna.tratar(i, self.bolsa.actual()) {
            if gasta && !self.libre { self.bolsa.gastar(); }
            if let Some((b, n)) = da { self.bolsa.agregar(b, n); m.audio.tocar(&son.tomar, Bus::Efectos, 0.4, 1.0); }
            if gasta { self.chispear(dib, [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32], PAJA, 6); m.audio.tocar(&son.comer, Bus::Efectos, 0.4, 1.3); }
            self.golpe = 1.0; self.espera = 0.3; self.decir(t);
            return true;
        } }
        false
    }
    /// Cómo queda puesto un bloque según dónde se apunta: lista de cambios, o el motivo por el que no se puede.
    pub fn colocacion(&self, q: Bloque, i: &Impacto, dir: Vec3) -> Option<Vec<([i32; 3], Bloque)>> {
        let [x, y, z] = i.celda;
        let b = self.b(i.celda);
        let punto = self.jug.ojo() + dir * i.distancia;
        let alto = punto.y - y as f32;
        // la nieve se apila capa sobre capa
        if es(q, F::Nevada) { let n = crate::clima::capas(b); if n > 0 && (n < 8 || i.cara[1] == 0) && n < 8 { return Some(vec![(i.celda, crate::clima::capa(n + 1))]); } }
        // dos losas iguales forman un bloque entero
        if let (Some((F::Losa, m)), true) = (familia(q), tipo(b) == q) { let arriba = estado(b) & OTRA > 0; if (i.cara[1] > 0 && !arriba) || (i.cara[1] < 0 && arriba) { return Some(vec![(i.celda, losa_entera(m))]); } }
        let c = if reemplazable(b) { i.celda } else { [x + i.cara[0], y + i.cara[1], z + i.cara[2]] };
        let ahi = self.b(c);
        let en = |d: [i32; 3]| self.b([c[0] + d[0], c[1] + d[1], c[2] + d[2]]);
        let dentro = |y: i32| (1..crate::genera::ALTO as i32 - 1).contains(&y);
        if let (Some((F::Losa, m)), true) = (familia(q), tipo(ahi) == q) { return Some(vec![(c, losa_entera(m))]); }
        if !reemplazable(ahi) || q == ahi || !dentro(c[1]) { return None; }
        // sembrar: lo comestible de la huerta, puesto sobre tierra o pasto
        if let (Some(s), true) = (semilla(q), matches!(en([0, -1, 0]), TIERRA | PASTO | SURCO)) { let mut v = vec![(c, s)]; if en([0, -1, 0]) == PASTO { v.push(([c[0], c[1] - 1, c[2]], TIERRA)); } return Some(v); }
        // la comida y los materiales se llevan en la mano o se sueltan: no son bloques
        if !se_coloca(q) { return None; }
        if def(q).forma == Figura::Planta && !(sostiene(en([0, -1, 0])) || (q == HUIRO && en([0, -1, 0]) == HUIRO)) { return None; }
        if def(q).forma != Figura::Mueble { return Some(vec![(c, q)]); }
        let mira = ((self.jug.giro / std::f32::consts::FRAC_PI_2).round() as i32 + 2).rem_euclid(4) as u16; // el frente queda hacia el jugador
        let g = if de_pared(q) && i.cara[1] == 0 { (0..4).find(|g| frente(*g) == i.cara).unwrap_or(mira) } else { mira };
        let mut n = nuevo(q, g);
        let f = familia(q)?.0;
        if matches!(f, F::Losa | F::Cumbrera | F::Peldano | F::Trampilla) && (i.cara[1] < 0 || (i.cara[1] == 0 && alto > 0.5)) { n = con_estado(n, estado(n) | OTRA); }
        if f == F::Mando { if i.cara[1] != 0 { n = con_estado(n, estado(n) | OTRA); } else { let g = (0..4).find(|g| frente(*g) == i.cara).unwrap_or(mira); n = con_estado(n, g); } }
        // las compuertas y correas apuntan hacia adelante de quien las pone
        if matches!(f, F::Compuerta | F::Modulo | F::Correa) { n = con_estado(n, (mira + 2) & 3); }
        if f == F::Sensor { let g = if i.cara[1] == 0 { (0..4).find(|g| frente(*g) == i.cara).unwrap_or(mira) } else { (mira + 2) & 3 }; n = con_estado(n, g); }
        if seis_lados(f) { if dir.y < -0.75 { n = con_estado(n, estado(n) | OTRA); } else if dir.y > 0.75 { n = con_estado(n, estado(n) | ESPEJO); } }
        let mut v = vec![];
        if f == F::Puerta { // al lado de otra puerta igual, se arma una doble
            let d = frente(g + 1);
            let par = |s: i32| { let o = en([d[0] * s, 0, d[2] * s]); (tipo(o) == q && estado(o) & (GIRO | OTRA | ACTIVO) == g).then_some(o) };
            // la bisagra normal está del lado x = 0 de la figura, que al girar apunta a `-d`
            if par(-1).is_some_and(|o| estado(o) & ESPEJO == 0) { n = con_estado(n, estado(n) | ESPEJO); }
            else if let Some(o) = par(1) { if estado(o) & ESPEJO == 0 { let p = [c[0] + d[0], c[1], c[2] + d[2]]; for (k, h) in [(0, 0), (1, OTRA)] { v.push(([p[0], p[1] + k, p[2]], con_estado(o, estado(o) | ESPEJO | h))); } } }
        }
        v.push((c, n));
        if let Some(d) = pareja(n) { let k = [c[0] + d[0], c[1] + d[1], c[2] + d[2]]; if !reemplazable(self.b(k)) || !dentro(k[1]) { return None; } v.push((k, con_estado(n, estado(n) | OTRA))); }
        Some(v)
    }
    /// ¿Lo que se va a poner choca con el jugador?
    pub fn estorba(&self, v: &[([i32; 3], Bloque)]) -> bool { let (a, b) = (self.jug.caja.min(), self.jug.caja.max()); let mut s = vec![]; for (c, q) in v { solidos(*q, *c, |dx, dz| self.mundo.leer(c[0] + dx, c[1], c[2] + dz), &mut s); } s.iter().any(|s| s.toca(a, b)) }
    /// Levantarse: vuelve a donde estaba antes de sentarse.
    pub fn parar(&mut self) { if let Some((_, v)) = self.asiento.take() { self.jug.caja.pies = v; self.jug.v = Vec3::CERO; } }
    /// Contenido de un mueble que se rompe: queda tirado en el suelo.
    pub fn vaciar(&mut self, c: [i32; 3]) { let c = self.raiz_de(c); if self.remota.is_none() { self.mundo.surtir(c); } if let Some(p) = self.mundo.cofres.remove(&c) { for (b, n) in p.into_iter().flatten() { self.esparcir(b, n, v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5)); } } }
    /// Cierra el baúl abierto; el basurero bota lo que tenga.
    pub fn cerrar_cofre(&mut self) { if let Some(c) = self.cofre.take() { if es(self.b(c), F::Basurero) || self.mundo.cofres.get(&c).is_some_and(|p| p.iter().all(|p| p.is_none())) { self.mundo.cofres.remove(&c); } } }
    pub fn cofres_a_texto(&self) -> String { self.mundo.cofres.iter().map(|(c, p)| format!("{} {} {}|{}\n", c[0], c[1], c[2], pilas_a_texto(p))).collect() }
}
