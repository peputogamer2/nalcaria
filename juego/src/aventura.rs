//! La Supervivencia de punta a cabo: peleas, viajes entre mundos y el camino hasta el final.
use crate::{aldeas, bloques::*, enemigos::*, fauna::*, muebles::{self, F}, mundo::Mundo, partida::*, sonidos::Sonidos, utiles};
use puelche::prelude::*;

/// El camino sugerido. Se cumple solo, mirando la bolsa y lo que se ha hecho.
pub const CAMINO: &[&str] = &[
    "Rompe un árbol y junta tres troncos", "Haz tablas, palos y una picota en el taller (E)", "Saca roca y haz una picota de piedra", "Fabrica un horno de barro con ocho rocas",
    "Busca carbón y veta de hierro bajo tierra", "Funde el hierro: abre el taller junto al horno", "Haz una picota de hierro", "Ármate: un corvo y una manta o coraza",
    "Baja a lo más hondo por plata y litio", "Haz una picota de litio", "Con ella saca obsidiana, cerca de la lava", "Arma el Umbral de la Minche Mapu y úsalo",
    "Sigue la calzada y derrota al Cherufe", "Con su corazón, arma el Umbral de los Césares", "En la plaza de la ciudad te espera Cai Cai Vilú", "Con su escama y obsidiana, arma el Umbral del Confín",
    "Rompe los seis cristales y derrota al Piuchén", "Terminaste el camino. El mundo sigue siendo tuyo",
];
pub const JEFES: [(u8, Especie); 3] = [(1, Especie::Cherufe), (2, Especie::CaiCai), (4, Especie::Piuchen)];

/// Bit del jefe que vive en cada dimensión.
pub fn jefe_de(dim: u32) -> u8 { match dim { MINCHE => 1, CESARES => 2, _ => 4 } }
impl Partida {
    pub fn dim(&self) -> u32 { if self.mundo.gen.version >= MINCHE { self.mundo.gen.version } else { 0 } }
    fn carpeta(&self, dim: u32) -> Option<std::path::PathBuf> { self.dir.as_ref().map(|d| if dim == 0 { d.clone() } else { d.join(format!("dim{dim}")) }) }
    /// Cambia el mundo por el de otra dimensión. Hay que guardar antes.
    pub fn cambiar_mundo(&mut self, dim: u32) {
        let radio = self.mundo.radio;
        let d = self.carpeta(dim);
        self.mundo = Mundo::nuevo(self.semilla, if dim == 0 { self.version } else { dim }, d.clone(), radio);
        self.fauna = Fauna::nueva(self.semilla ^ dim as u64); self.objetos = Default::default();
        self.fauna.jefe_vivo = self.jefes & jefe_de(dim) == 0;
        if let Some(d) = d { let l = |a: &str| std::fs::read_to_string(d.join(a)).unwrap_or_default(); self.cofres_de_texto(&l("cofres.txt")); self.fauna.de_texto(&l("animales.txt")); self.fauna.pelotas.de_texto(&l("pelotas.txt")); self.objetos.de_texto(&l("suelto.txt")); self.mundo.saqueados_de(&l("saqueados.txt")); }
        self.clima = Default::default(); self.chispas.v.clear(); self.apagar.clear(); self.asiento = None; self.dormir = 0.0; self.cofre = None; self.mira = None; self.quema = 0.0; self.jug.v = Vec3::CERO; self.lista = false;
        self.a_remoto();
    }
    pub fn viajar(&mut self, dim: u32) {
        if self.dim() == 0 { self.regreso = self.jug.caja.pies; }
        if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Viaja { dim }); self.espera = 2.0; return; }
        if dim == 0 { self.guardar(); let p = self.regreso; self.cambiar_mundo(0); self.jug.caja.pies = p; self.avisos.push("De vuelta en tu mundo".into()); }
        else {
            self.guardar(); self.cambiar_mundo(dim);
            self.jug.caja.pies = self.mundo.gen.inicio(); self.jug.giro = 0.0; self.jug.inc = 0.0;
            self.llego(dim);
        }
        self.espera = 1.0; self.guardar();
    }
    pub fn llego(&mut self, dim: u32) {
        self.hitos |= match dim { MINCHE => 1 << 11, CESARES => 1 << 13, _ => 1 << 15 };
        self.avisos.push(match dim { MINCHE => "La Minche Mapu, el mundo de abajo", CESARES => "La Ciudad de los Césares", _ => "El Confín: no mires para abajo" }.into());
    }
    /// Vuelve al mundo de arriba, a `p`, sin pasar por el umbral.
    pub fn subir(&mut self, p: Vec3) {
        if let Some(r) = &mut self.remota { r.destino = Some(p); r.pide(crate::protocolo::Pide::Viaja { dim: 0 }); }
        else { self.guardar(); self.cambiar_mundo(0); self.jug.caja.pies = p; }
    }
    /// Un jefe cayó: vale para todos los que estén ahí.
    pub fn vencido(&mut self, e: Especie) {
        let Some(j) = JEFES.iter().find(|j| j.1 == e) else { return };
        self.jefes |= j.0; self.fauna.jefe_vivo = false; self.fauna.tiros.clear();
        self.hitos |= match e { Especie::Cherufe => 1 << 12, Especie::CaiCai => 1 << 14, _ => 1 << 16 };
        match e { Especie::Piuchen => self.creditos = true, Especie::CaiCai => self.avisos.push("¡Cai Cai Vilú se hundió! Su escama abre el último umbral".into()), _ => self.avisos.push("¡Venciste al Cherufe! Su corazón abre otro umbral".into()) }
    }
    /// Usar un umbral: va y vuelve.
    pub fn cruzar(&mut self, b: Bloque) -> bool {
        let d = match b { UMBRAL_MINCHE => MINCHE, UMBRAL_CESARES => CESARES, UMBRAL_CONFIN => CONFIN, _ => return false };
        self.viajar(if self.dim() == 0 { d } else { 0 });
        true
    }
    /// Gasta el uso de lo que se lleva en la mano. Se quiebra al llegar a cero.
    pub fn desgastar(&mut self, veces: f32) {
        if self.libre { return; }
        let i = self.bolsa.mano;
        let Some((b, n)) = self.bolsa.p[i].filter(|p| utiles::se_gasta(p.0)) else { return };
        let q = veces * 99.0 / utiles::aguante(b);
        let q = q as u16 + self.azar.suerte(q.fract()) as u16;
        if q >= n { self.bolsa.p[i] = None; self.avisos.push(format!("Se te rompió: {}", def(b).nombre)); } else { self.bolsa.p[i] = Some((b, n - q)); }
    }
    /// Fuerza del golpe con lo que hay en la mano: carga, crítico al caer y empujón al correr, como en Minecraft.
    pub fn fuerza_golpe(&mut self) -> (f32, f32, bool) {
        let (dano, vel) = utiles::golpe(self.bolsa.actual());
        let t = (self.tras_golpe * vel).min(1.0);
        self.tras_golpe = 0.0;
        if self.modo == Modo::Supervivencia { self.vida.cansar(0.1); }
        let j = &self.jug;
        let critico = t > 0.9 && j.v.y < -0.1 && !j.suelo && !j.en_agua && !j.vuela && !j.corre;
        (dano * (0.2 + 0.8 * t * t) * if critico { 1.5 } else { 1.0 }, if j.corre && t > 0.9 { 1.5 } else { 1.0 }, critico)
    }
    /// Reparte lo que dejó un golpe: botín, avisos y jefes vencidos.
    pub fn resolver(&mut self, m: &Motor, son: &Sonidos, e: Especie, p: Vec3, r: Result<Option<Vec<(Bloque, u16)>>, String>) {
        match r {
            Err(t) => self.avisos.push(t),
            Ok(None) => {}
            Ok(Some(v)) => {
                self.humo(p + v3(0.0, 0.4, 0.0), if e.jefe() { 60 } else { 14 });
                m.audio.tocar_en(&son.muere, Bus::Efectos, 0.5, 1.0, p, 24.0);
                for (b, n) in v { self.esparcir(b, n, p + v3(0.0, 0.5, 0.0)); }
                if e.jefe() && self.remota.is_none() { self.vencido(e); self.guardar(); }
            }
        }
    }
    /// Recibe un golpe: coraza, empujón y medio segundo de gracia.
    pub fn recibir(&mut self, r: Recibido) {
        if self.modo != Modo::Supervivencia || self.dif == crate::vida::Dificultad::Pacifico || self.inmune > 0.0 || !self.vida.viva() || self.dormir > 1.5 { return; }
        self.inmune = 0.5; self.vida.cansar(0.1); self.comiendo = 0.0;
        let dano = if r.causa.starts_with("Te ganó") { r.dano } else { self.dif.dano(r.dano) };
        self.vida.herir(utiles::amortiguar(dano, self.bolsa.defensa()), r.causa);
        for k in 0..4 { if let Some((b, n)) = self.bolsa.puesta[k] { let q = 99.0 / utiles::aguante(b) * (r.dano / 4.0).max(1.0); let q = q as u16 + self.azar.suerte(q.fract()) as u16; self.bolsa.puesta[k] = if q >= n { self.avisos.push(format!("Se te rompió: {}", def(b).nombre)); None } else { Some((b, n - q)) }; } }
        self.dormir = 0.0; self.asiento = None;
        self.jug.empujar(r.de, 1.0);
        // el lanza se lleva algo de la bolsa y arranca
        if let Some(id) = r.roba {
            let v: Vec<usize> = (0..36).filter(|i| *i != self.bolsa.mano && self.bolsa.p[*i].is_some_and(|q| !utiles::se_gasta(q.0))).collect();
            if v.is_empty() { return; }
            let i = v[self.azar.entero(0, v.len() as i32) as usize];
            let (b, n) = self.bolsa.p[i].unwrap();
            let k = n.div_ceil(2);
            let Some(s) = self.fauna.seres.iter_mut().find(|s| s.id == id && s.lleva.is_none()) else { return };
            s.lleva = Some((b, k));
            if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Roba { id, b, n: k }); }
            self.bolsa.p[i] = (n > k).then_some((b, n - k));
            self.avisos.push(format!("¡Te cartereó {k} de {}! Alcánzalo", def(b).nombre));
        }
    }
    fn tirar(&mut self, t: Tiro) { if let Some(r) = &self.remota { r.pide(crate::protocolo::Pide::Lanza { p: t.p, v: t.v }); } else { self.fauna.tiros.push(t); } }
    /// Ponerse la manta o coraza que se tiene en la mano; la que estaba puesta vuelve a la mano.
    pub fn vestir(&mut self) -> bool {
        let i = self.bolsa.mano;
        let Some((b, _)) = self.bolsa.p[i] else { return false };
        if !self.bolsa.vestir(i) { return false; }
        self.avisos.push(format!("Te pusiste: {}", def(b).nombre)); self.espera = 0.4;
        true
    }
    /// El salitre hace crecer lo sembrado, y saca pasto del pasto.
    pub fn abonar(&mut self, q: Bloque, c: [i32; 3]) -> bool {
        if q != SALITRE { return false; }
        let b = self.mundo.leer(c[0], c[1], c[2]);
        let Some(e) = muebles::etapa(b).filter(|e| *e < 3) else { return false };
        self.mundo.poner(&[(c, muebles::en_etapa(b, e + 1))]);
        if !self.libre { self.bolsa.gastar(); }
        self.golpe = 1.0; self.espera = 0.3;
        true
    }
    /// Encendedor: prende la mecha de un explosivo, o fuego en la cara que se mira.
    pub fn chispear_mecha(&mut self) -> bool {
        if self.bolsa.actual() != Some(CHISPERO) { return false; }
        let Some(i) = self.mira else { return false };
        self.golpe = 1.0; self.espera = 0.3;
        if crate::tronadura::fuerza(self.mundo.leer(i.celda[0], i.celda[1], i.celda[2])) == 0.0 {
            let c = if self.mundo.puede_arder(i.celda) { i.celda } else { [i.celda[0] + i.cara[0], i.celda[1] + i.cara[1], i.celda[2] + i.cara[2]] };
            if self.mundo.puede_arder(c) { self.mundo.poner(&[(c, FUEGO)]); self.desgastar(1.0); }
            return true;
        }
        self.mundo.encender(i.celda, 4.0); self.desgastar(1.0);
        true
    }
    /// Chispas de las mechas, y ruido, humo y golpe de lo que revienta.
    pub fn explosiones(&mut self, m: &Motor, son: &mut Sonidos, dt: f32) {
        self.destello = (self.destello - dt * 0.6).max(0.0); self.temblor = (self.temblor - dt * 0.55).max(0.0);
        let ojo = self.jug.ojo();
        for (c, t) in self.mundo.mechas.v.clone() {
            let p = v3(c[0] as f32 + 0.5, c[1] as f32 + 1.05, c[2] as f32 + 0.5);
            if (p - ojo).largo() > 60.0 { continue; }
            let z = &mut self.azar;
            if z.suerte((dt * 45.0).min(1.0)) { let v = v3(z.entre(-1.0, 1.0), z.entre(2.0, 4.0), z.entre(-1.0, 1.0)); let vida = z.entre(0.2, 0.5); self.chispas.agregar(Particula { p, v, vida, tam: 0.05, c: Color::hex(if t < 1.0 { 0xffffff } else { 0xffb040 }), ..Default::default() }); }
            if self.azar.suerte(dt * 5.0) { m.audio.tocar_en(&son.vapor, Bus::Efectos, 0.35, 1.8, p, 26.0); }
        }
        for (p, f) in std::mem::take(&mut self.mundo.mechas.estallidos) {
            if self.remota.is_none() { let q = if self.vida.viva() { vec![(0, self.jug.caja.pies)] } else { vec![] }; self.fauna.sacudir(&self.mundo, p, f, &q); }
            let d = (p - ojo).largo();
            son.explotar(&m.audio, (1.5 - f * 0.03).max(0.35), p, 60.0 + f * 9.0);
            self.temblor = self.temblor.max((f * 0.3 / (1.0 + d * 0.12)).min(if f > 20.0 { 1.6 } else { 0.9 }));
            let n = if f > 20.0 { 420 } else { (f * 11.0) as usize };
            for k in 0..n {
                let z = &mut self.azar;
                let g = z.entre(0.0, std::f32::consts::TAU);
                let (v, vida, tam, col) = if f > 20.0 && k % 3 > 0 { // hongo: columna que sube y sombrero que se abre
                    let s = k % 3 == 1; let r = if s { z.entre(0.0, 3.0) } else { z.entre(9.0, 17.0) };
                    (v3(g.cos() * r, z.entre(26.0, if s { 46.0 } else { 40.0 }), g.sin() * r), z.entre(2.2, 4.4), z.entre(0.9, 2.2), [0xffb040, 0xd8602a, 0x6a5a52, 0x4a4240][z.entero(0, 4) as usize])
                } else { let r = z.entre(1.0, 3.0) * f.sqrt() * 1.6; let a = z.entre(0.1, 1.0); (v3(g.cos() * r, a * f.sqrt() * 5.0, g.sin() * r), z.entre(0.4, 1.3), z.entre(0.1, 0.34) * (1.0 + f * 0.03), [0xffd080, 0xff8a30, 0x8a8078, 0x5c5550][z.entero(0, 4) as usize]) };
                self.chispas.agregar(Particula { p, v, vida, tam, c: Color::hex(col), ..Default::default() });
            }
            if f > 20.0 { self.destello = (1.6 - d * 0.004).clamp(0.0, 1.5); }
            if self.remota.is_none() { let i = self.jug.ojo() - p; let k = 1.0 - i.largo() / (f * 2.0); if k > 0.0 { self.jug.v += i.unitario() * (k * 22.0); } }
        }
    }
    /// Balde: recoge una fuente de agua o lava, o la vacía.
    pub fn balde(&mut self, dir: Vec3) -> bool {
        let Some(q) = self.bolsa.actual().filter(|b| matches!(*b, BALDE | BALDE_AGUA | BALDE_LAVA)) else { return false };
        let ojo = self.jug.ojo();
        if q == BALDE {
            let Some(i) = rayo(ojo, dir, 5.0, |x, y, z| { let b = self.mundo.leer(x, y, z); tocable(b) && b != HUIRO || b == AGUA || b == LAVA }) else { return false };
            let b = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]);
            if !liquido(b) { return false; }
            self.mundo.poner(&[(i.celda, AIRE)]);
            if !self.libre { self.bolsa.gastar(); if self.bolsa.agregar(if b == AGUA { BALDE_AGUA } else { BALDE_LAVA }, 1) > 0 { self.tirar_adelante(if b == AGUA { BALDE_AGUA } else { BALDE_LAVA }, 1); } }
        } else {
            let Some(i) = self.mira else { return false };
            let ahi = self.mundo.leer(i.celda[0], i.celda[1], i.celda[2]);
            let c = if reemplazable(ahi) { i.celda } else { [i.celda[0] + i.cara[0], i.celda[1] + i.cara[1], i.celda[2] + i.cara[2]] };
            if !reemplazable(self.mundo.leer(c[0], c[1], c[2])) { return false; }
            if q == BALDE_AGUA && self.dim() == MINCHE { self.humo(v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5), 12); self.avisos.push("Aquí el agua se evapora".into()); }
            else { self.mundo.poner(&[(c, if q == BALDE_AGUA { AGUA } else { LAVA })]); }
            if !self.libre { let i = self.bolsa.mano; self.bolsa.gastar(); if self.bolsa.p[i].is_none() { self.bolsa.p[i] = Some((BALDE, 1)); } else { self.bolsa.agregar(BALDE, 1); } }
        }
        self.golpe = 1.0; self.espera = 0.3;
        true
    }
    /// Lanza las boleadoras que se llevan en la mano.
    pub fn lanzar(&mut self) -> bool {
        if self.bolsa.actual() != Some(BOLEADORAS) { return false; }
        let d = self.jug.dir();
        let t = Tiro { p: self.jug.ojo() + d * 0.5, v: d * 24.0 + self.jug.v * 0.3, dano: 4.0, clase: 2, vida: 3.0, mio: true, de: 0, causa: "Te enredaron las boleadoras" };
        self.tirar(t);
        if !self.libre { self.bolsa.gastar(); }
        self.golpe = 1.0; self.espera = 0.45;
        true
    }
    /// Lo que cambia solo en cada cuadro: golpes recibidos, tiros que dieron, amenazas y camino.
    pub fn aventura(&mut self, m: &Motor, son: &Sonidos, dt: f32) {
        self.tras_golpe += dt; self.inmune = (self.inmune - dt).max(0.0);
        self.fauna.noche = !(0.24..0.79).contains(&self.hora) && self.dim() == 0;
        self.fauna.peligro = self.modo == Modo::Supervivencia && self.dif != crate::vida::Dificultad::Pacifico; self.fauna.cuantos = self.dif.enemigos();
        for (_, r) in std::mem::take(&mut self.fauna.golpes) { self.recibir(r); }
        for (_, id, dano, dir) in std::mem::take(&mut self.fauna.flechados) {
            let Some(i) = self.fauna.seres.iter().position(|s| s.id == id) else { continue };
            let (e, p) = (self.fauna.seres[i].e, self.fauna.seres[i].p);
            m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.6, 1.0, p, 24.0); self.fauna.quejar(&m.audio, e, p);
            let r = self.fauna.golpear(i, dir, dano, 0.6);
            self.resolver(m, son, e, p, r);
        }
        for (e, p, v) in std::mem::take(&mut self.fauna.quemados) { m.audio.tocar_en(&son.vapor, Bus::Efectos, 0.4, 1.2, p, 24.0); self.resolver(m, son, e, p, Ok(Some(v))); }
        for i in 0..self.fauna.seres.len() { let s = &self.fauna.seres[i]; if s.mente.fuego > 0.0 && self.azar.suerte(dt * 14.0) { let (p, a) = (s.p, s.alto); let z = &mut self.azar; self.chispas.agregar(Particula { p: p + v3(z.entre(-0.4, 0.4), z.entre(0.2, a.max(0.4)), z.entre(-0.4, 0.4)), v: v3(z.entre(-0.4, 0.4), z.entre(1.0, 2.4), z.entre(-0.4, 0.4)), vida: z.entre(0.4, 0.9), tam: z.entre(0.03, 0.07), c: Color::hex(if z.suerte(0.5) { 0xffb040 } else { 0xff7020 }), ..Default::default() }); } }
        for p in std::mem::take(&mut self.fauna.humos) { self.humo(p, 7); }
        self.reloj_camino -= dt;
        if self.reloj_camino > 0.0 || self.modo != Modo::Supervivencia { return; }
        self.reloj_camino = 0.5;
        let hay = |b: Bloque| self.bolsa.cuantos(b) > 0;
        let alguno = |v: &[Bloque]| v.iter().any(|b| hay(*b));
        let horno = muebles::mueble(F::Horno, 0);
        let mut h = self.hitos;
        let mut si = |i: u32, q: bool| if q { h |= 1 << i; };
        si(0, [TRONCO_ARAUCARIA, TRONCO_LENGA, TRONCO_ULMO, TRONCO_ALERCE, TRONCO_PALMA, TRONCO_QUILLAY, TRONCO_ARRAYAN].iter().map(|b| self.bolsa.cuantos(*b)).sum::<u32>() >= 3);
        si(1, hay(PICOTA_LENGA)); si(2, hay(PICOTA_PIEDRA)); si(3, hay(horno)); si(4, hay(VETA_HIERRO) && hay(CARBON)); si(5, hay(LINGOTE_HIERRO)); si(6, hay(PICOTA_HIERRO));
        si(7, alguno(&[CORVO_LENGA, CORVO_PIEDRA, CORVO_COBRE, CORVO_HIERRO, CORVO_LITIO]) && self.bolsa.puesta.iter().any(|q| q.is_some()));
        si(8, hay(LITIO) && alguno(&[VETA_PLATA, LINGOTE_PLATA])); si(9, hay(PICOTA_LITIO)); si(10, hay(OBSIDIANA)); si(13, hay(UMBRAL_CESARES)); si(15, hay(UMBRAL_CONFIN));
        // lo de más adelante da por hecho lo anterior, salvo armarse
        let tope = 32 - (h & !(1 << 7)).leading_zeros();
        if tope > 0 { h |= ((1u32 << (tope - 1)) - 1) & !(1 << 7); }
        if tope > 11 { h |= 1 << 7; }
        if h != self.hitos { let nuevo = (h & !self.hitos).trailing_zeros(); if self.hitos > 0 || nuevo == 0 { m.audio.tocar(&son.listo, Bus::Interfaz, 0.6, 1.2); } self.hitos = h; }
    }
    pub fn siguiente(&self) -> &'static str { CAMINO[((!self.hitos).trailing_zeros() as usize).min(CAMINO.len() - 1)] }
    /// Muebles a mano para el taller.
    pub fn cerca(&self, f: F) -> bool {
        let p = self.jug.caja.pies;
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        (-2..=3).any(|j| (-4..=4).any(|k| (-4..=4).any(|i| muebles::es(self.mundo.leer(x + i, y + j, z + k), f))))
    }
    /// Jefe a la vista: nombre y vida de 0 a 1.
    pub fn jefe(&self) -> Option<(&'static str, f32)> { self.fauna.seres.iter().find(|s| s.e.jefe()).map(|s| (s.e.nombre(), (s.vida / s.e.fuerza().unwrap().vida).clamp(0.0, 1.0))) }
    /// Qué tan peligrosa es la noche aquí, para el aviso al anochecer.
    pub fn anochece(&self) -> Option<&'static str> {
        let p = self.jug.caja.pies;
        let a = self.mundo.gen.aldea_cercana(p.x as i32, p.z as i32, 1).filter(|a| a.contiene(p.x as i32, p.z as i32))?;
        Some(if a.barrio && p.z as i32 - a.z > aldeas::Z1 { "Anochece. En el condominio hay guardias" } else if a.barrio { "Anochece. Por aquí andan pocos lanzas" } else { "Anochece: los vecinos se guardan y salen los lanzas" })
    }
}
