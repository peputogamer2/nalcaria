//! La Supervivencia de punta a cabo: peleas, viajes entre mundos y el camino hasta el final.
use crate::{aldeas, bloques::*, enemigos::*, fauna::*, muebles::{self, F}, mundo::Mundo, partida::*, sonidos::Sonidos, utiles};
use puelche::prelude::*;

/// El camino sugerido. Se cumple solo, mirando la bolsa y lo que se ha hecho.
pub const CAMINO: &[&str] = &[
    "Rompe un árbol y junta tres troncos", "Haz tablas, palos y una picota en el taller (E)", "Saca roca y haz una picota de piedra", "Fabrica un horno de barro con ocho rocas",
    "Busca carbón y veta de hierro bajo tierra", "Funde el hierro: abre el taller junto al horno", "Haz una picota de hierro", "Ármate: un corvo y una manta o coraza",
    "Baja a lo más hondo por plata y litio", "Haz una picota de litio", "Con ella saca obsidiana, cerca de la lava", "Arma el Umbral de la Minche Mapu y úsalo",
    "Sigue la calzada y derrota al Cherufe", "Con su corazón, arma el Umbral de los Césares", "En la plaza de la ciudad te espera Cai Cai Vilú", "Terminaste el camino. El mundo sigue siendo tuyo",
];
pub const JEFES: [(u8, Especie); 2] = [(1, Especie::Cherufe), (2, Especie::CaiCai)];

impl Partida {
    pub fn dim(&self) -> u32 { if self.mundo.gen.version >= MINCHE { self.mundo.gen.version } else { 0 } }
    fn carpeta(&self, dim: u32) -> Option<std::path::PathBuf> { self.dir.as_ref().map(|d| if dim == 0 { d.clone() } else { d.join(format!("dim{dim}")) }) }
    /// Cambia el mundo por el de otra dimensión. Hay que guardar antes.
    pub fn cambiar_mundo(&mut self, dim: u32) {
        let radio = self.mundo.radio;
        let d = self.carpeta(dim);
        self.mundo = Mundo::nuevo(self.semilla, if dim == 0 { self.version } else { dim }, d.clone(), radio);
        self.fauna = Fauna::nueva(self.semilla ^ dim as u64);
        self.fauna.jefe_vivo = self.jefes & if dim == MINCHE { 1 } else { 2 } == 0;
        if let Some(d) = d { let l = |a: &str| std::fs::read_to_string(d.join(a)).unwrap_or_default(); self.cofres_de_texto(&l("cofres.txt")); self.fauna.de_texto(&l("animales.txt")); }
        self.clima = Default::default(); self.chispas.clear(); self.apagar.clear(); self.asiento = None; self.dormir = 0.0; self.cofre = None; self.mira = None; self.quema = 0.0; self.jug.v = Vec3::CERO; self.lista = false;
    }
    pub fn viajar(&mut self, dim: u32) {
        if dim == 0 { self.guardar(); let p = self.regreso; self.cambiar_mundo(0); self.jug.caja.pies = p; self.avisos.push("De vuelta en tu mundo".into()); }
        else {
            if self.dim() == 0 { self.regreso = self.jug.caja.pies; }
            self.guardar(); self.cambiar_mundo(dim);
            self.jug.caja.pies = self.mundo.gen.inicio(); self.jug.giro = 0.0; self.jug.inc = 0.0;
            self.hitos |= if dim == MINCHE { 1 << 11 } else { 1 << 13 };
            self.avisos.push(if dim == MINCHE { "La Minche Mapu, el mundo de abajo" } else { "La Ciudad de los Césares" }.into());
        }
        self.espera = 1.0; self.guardar();
    }
    /// Usar un umbral: va y vuelve.
    pub fn cruzar(&mut self, b: Bloque) -> bool {
        let d = match b { UMBRAL_MINCHE => MINCHE, UMBRAL_CESARES => CESARES, _ => return false };
        if self.remota.is_some() { self.avisos.push("Los umbrales todavía no funcionan en multijugador".into()); return true; }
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
                let mut t = vec![];
                for (b, n) in v { if self.bolsa.agregar(b, n) > 0 { self.avisos.push("No te queda espacio en la bolsa".into()); } t.push(format!("+{n} {}", def(b).nombre)); }
                if !t.is_empty() { self.avisos.push(t.join("  ·  ")); }
                m.audio.tocar(&son.tomar, Bus::Efectos, 0.4, 1.0);
                if let Some(j) = JEFES.iter().find(|j| j.1 == e) {
                    self.jefes |= j.0; self.fauna.jefe_vivo = false; self.fauna.tiros.clear();
                    self.hitos |= if e == Especie::Cherufe { 1 << 12 } else { 1 << 14 };
                    if e == Especie::CaiCai { self.creditos = true; } else { self.avisos.push("¡Venciste al Cherufe! Su corazón abre otro umbral".into()); }
                    self.guardar();
                }
            }
        }
    }
    /// Recibe un golpe: coraza, empujón y medio segundo de gracia.
    pub fn recibir(&mut self, r: Recibido) {
        if self.modo != Modo::Supervivencia || self.inmune > 0.0 || !self.vida.viva() || self.dormir > 1.5 { return; }
        self.inmune = 0.5;
        let def_ = self.bolsa.puesta.map_or(0.0, |p| utiles::coraza(p.0));
        self.vida.herir(r.dano * (1.0 - 0.04 * def_), r.causa);
        if let Some((b, n)) = self.bolsa.puesta { let q = 99.0 / utiles::aguante(b) * (r.dano / 4.0).max(1.0); let q = q as u16 + self.azar.suerte(q.fract()) as u16; self.bolsa.puesta = if q >= n { self.avisos.push(format!("Se te rompió: {}", def(b).nombre)); None } else { Some((b, n - q)) }; }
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
            self.bolsa.p[i] = (n > k).then_some((b, n - k));
            self.avisos.push(format!("¡Te cartereó {k} de {}! Alcánzalo", def(b).nombre));
        }
    }
    fn tirar(&mut self, t: Tiro) { self.fauna.tiros.push(t); }
    /// Ponerse la manta o coraza que se tiene en la mano; la que estaba puesta vuelve a la mano.
    pub fn vestir(&mut self) -> bool {
        let i = self.bolsa.mano;
        if self.bolsa.p[i].is_none_or(|p| utiles::coraza(p.0) == 0.0) { return false; }
        std::mem::swap(&mut self.bolsa.p[i], &mut self.bolsa.puesta);
        self.avisos.push(format!("Te pusiste: {}", def(self.bolsa.puesta.unwrap().0).nombre)); self.espera = 0.4;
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
    /// Lanza las boleadoras que se llevan en la mano.
    pub fn lanzar(&mut self) -> bool {
        if self.bolsa.actual() != Some(BOLEADORAS) { return false; }
        let d = self.jug.dir();
        let t = Tiro { p: self.jug.ojo() + d * 0.5, v: d * 24.0 + self.jug.v * 0.3, dano: 4.0, clase: 2, vida: 3.0, mio: true, causa: "Te enredaron las boleadoras" };
        self.tirar(t);
        if !self.libre { self.bolsa.gastar(); }
        self.golpe = 1.0; self.espera = 0.45;
        true
    }
    /// Lo que cambia solo en cada cuadro: golpes recibidos, tiros que dieron, amenazas y camino.
    pub fn aventura(&mut self, m: &Motor, son: &Sonidos, dt: f32) {
        self.tras_golpe += dt; self.inmune = (self.inmune - dt).max(0.0);
        self.fauna.noche = !(0.24..0.79).contains(&self.hora) && self.dim() == 0;
        self.fauna.peligro = self.modo == Modo::Supervivencia;
        for (_, r) in std::mem::take(&mut self.fauna.golpes) { self.recibir(r); }
        for (id, dano, dir) in std::mem::take(&mut self.fauna.flechados) {
            let Some(i) = self.fauna.seres.iter().position(|s| s.id == id) else { continue };
            let (e, p) = (self.fauna.seres[i].e, self.fauna.seres[i].p);
            m.audio.tocar_en(&son.golpe_animal, Bus::Efectos, 0.6, 1.0, p, 24.0);
            let r = self.fauna.golpear(i, dir, dano, 0.6);
            self.resolver(m, son, e, p, r);
        }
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
        si(7, alguno(&[CORVO_LENGA, CORVO_PIEDRA, CORVO_COBRE, CORVO_HIERRO, CORVO_LITIO]) && self.bolsa.puesta.is_some());
        si(8, hay(LITIO) && alguno(&[VETA_PLATA, LINGOTE_PLATA])); si(9, hay(PICOTA_LITIO)); si(10, hay(OBSIDIANA)); si(13, hay(UMBRAL_CESARES));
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
