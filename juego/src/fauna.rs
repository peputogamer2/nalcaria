//! Animales de Chile y vecinos de los pueblos: modelos de cajas, comportamiento y fichas.
use crate::{aldeas::{Tipo, Zona}, enemigos::{figura, Recibido, Tiro}, bloques::*, genera::{Bioma, MAR}, mundo::Mundo};
use puelche::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub(crate) enum Anim { Fijo, Pata(f32), Cabeza, Cola, Ala(f32), Brazo(f32) }
/// Caja con color que gira alrededor de su pivote. El frente del animal mira hacia -z.
pub(crate) struct Pieza3 { pub c: Vec3, pub t: Vec3, pub color: u32, pub piv: Vec3, pub a: Anim }
pub(crate) type Modelo = Vec<Pieza3>;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Modo { Tierra, Aire, Costa }

macro_rules! especies { ($($n:ident $nombre:literal $dato:literal $modo:ident $vel:literal $timido:literal $grupo:literal ($hz:literal $fin:literal $largo:literal $ruido:literal) [$($b:ident)*];)+) => {
    #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)] #[repr(u8)] pub enum Especie { $($n),+ }
    pub const TODAS: &[Especie] = &[$(Especie::$n),+];
    impl Especie {
        pub fn nombre(self) -> &'static str { match self { $(Especie::$n => $nombre),+ } }
        pub fn dato(self) -> &'static str { match self { $(Especie::$n => $dato),+ } }
        fn modo(self) -> Modo { match self { $(Especie::$n => Modo::$modo),+ } }
        fn vel(self) -> f32 { match self { $(Especie::$n => $vel),+ } }
        fn timido(self) -> bool { match self { $(Especie::$n => $timido),+ } }
        fn grupo(self) -> i32 { match self { $(Especie::$n => $grupo),+ } }
        fn voz(self) -> (f32, f32, f32, f32) { match self { $(Especie::$n => ($hz, $fin, $largo, $ruido)),+ } }
        fn vive_en(self, b: Bioma) -> bool { match self { $(Especie::$n => { let v: &[Bioma] = &[$(Bioma::$b),*]; v.contains(&b) }),+ } }
    }
} }
especies! {
    Guanaco "Guanaco" "El mayor de los camélidos silvestres de Sudamérica." Tierra 1.5 true 5 (420.0 300.0 0.5 0.15) [Estepa DesiertoFlorido DesiertoAtacama PatagoniaNevada MatorralCentral Torres Andes];
    Vicuna "Vicuña" "Vive en el altiplano y su lana es de las más finas del mundo." Tierra 1.6 true 4 (640.0 480.0 0.3 0.1) [Altiplano Salar Geiseres Andes];
    Llama "Llama" "Domesticada en los Andes a partir del guanaco." Tierra 1.0 false 3 (330.0 260.0 0.6 0.1) [Altiplano Geiseres];
    Zorro "Zorro culpeo" "El segundo cánido más grande de Sudamérica." Tierra 1.9 true 1 (760.0 420.0 0.2 0.25) [Estepa MatorralCentral DesiertoFlorido Altiplano Araucania BosqueDeLengas PatagoniaNevada];
    Pudu "Pudú" "Uno de los ciervos más pequeños del mundo." Tierra 1.4 true 1 (900.0 700.0 0.12 0.2) [SelvaValdiviana Chiloe Arrayanes Araucania Alerzal Turbera];
    Huemul "Huemul" "Está en el escudo nacional junto al cóndor. Quedan muy pocos." Tierra 1.3 true 2 (300.0 220.0 0.4 0.3) [BosqueDeLengas CampoDeHielo PatagoniaNevada Torres];
    Puma "Puma" "El felino más grande de Chile. Casi siempre evita a la gente." Tierra 1.8 true 1 (150.0 95.0 0.8 0.5) [Cordillera Estepa Araucania Andes Torres];
    Condor "Cóndor andino" "Sus alas abiertas pueden pasar los tres metros." Aire 7.0 false 1 (240.0 180.0 0.4 0.8) [Andes Torres Cordillera Altiplano Volcan Estepa PatagoniaNevada CampoDeHielo];
    Flamenco "Flamenco chileno" "Su color rosado viene de lo que come." Tierra 0.8 false 6 (520.0 470.0 0.25 0.3) [Salar];
    Pinguino "Pingüino de Humboldt" "Anida en la costa de Chile y Perú." Costa 0.7 false 6 (260.0 230.0 0.6 0.35) [Playa];
    Lobo "Lobo marino" "Descansa en las rocas y ruge para cuidar su lugar." Costa 0.5 false 3 (120.0 90.0 0.9 0.45) [Playa];
    Nandu "Ñandú" "El macho incuba los huevos y cría a los polluelos." Tierra 2.2 true 4 (110.0 80.0 0.5 0.1) [Estepa PatagoniaNevada];
    Vizcacha "Vizcacha" "Le gusta tomar sol entre las rocas." Tierra 1.7 true 2 (1500.0 1900.0 0.1 0.05) [Cordillera Volcan Altiplano Andes Geiseres ValleLuna];
    Degu "Degú" "Pequeño roedor que solo vive en Chile." Tierra 2.0 true 4 (2300.0 2700.0 0.08 0.05) [MatorralCentral ValleCentral PalmarOcoa];
    Chucao "Chucao" "En el bosque se lo escucha mucho más de lo que se lo ve." Tierra 1.6 true 1 (980.0 620.0 0.35 0.05) [SelvaValdiviana Chiloe Arrayanes Alerzal];
    Loica "Loica" "Se reconoce de lejos por su pecho rojo." Tierra 1.2 true 2 (2500.0 3100.0 0.3 0.05) [Pradera ValleCentral MatorralCentral Chiloe PalmarOcoa];
    Queltehue "Queltehue" "Avisa a gritos cuando alguien se acerca." Tierra 1.4 true 2 (1300.0 1050.0 0.16 0.2) [Pradera ValleCentral Araucania Chiloe];
    Quiltro "Quiltro" "Perro mestizo de barrio. Este te quiere seguir." Tierra 2.0 false 1 (420.0 300.0 0.13 0.4) [];
    Gato "Gato" "Hace como que no te vio." Tierra 1.2 false 1 (620.0 760.0 0.35 0.02) [];
    Gallina "Gallina" "Anda suelta por todo el pueblo." Tierra 1.0 true 3 (700.0 900.0 0.1 0.15) [ValleCentral];
    Oveja "Oveja" "Su lana abriga a medio sur de Chile." Tierra 0.8 false 4 (380.0 340.0 0.5 0.12) [Pradera Estepa Chiloe];
    Vaca "Vaca" "Da leche todos los días. Con trigo se encariña." Tierra 0.8 false 3 (150.0 110.0 0.9 0.2) [Pradera ValleCentral Araucania Chiloe];
    Chancho "Chancho" "Le encanta el barro." Tierra 0.9 false 3 (260.0 170.0 0.25 0.5) [Pradera ValleCentral Chiloe];
    Persona "Vecino" "" Tierra 1.1 false 1 (0.0 0.0 0.0 0.0) [];
    Lanza "Lanza" "Sale de noche a robar. Los carabineros lo andan buscando." Tierra 3.1 false 1 (190.0 150.0 0.2 0.5) [];
    TueTue "Tue-tué" "Cabeza de brujo que vuela de noche. Su grito anuncia desgracias." Aire 5.0 false 1 (900.0 520.0 0.3 0.1) [];
    Calchona "Calchona" "Mujer convertida en oveja negra, según se cuenta en el campo." Tierra 2.5 false 1 (240.0 180.0 0.8 0.3) [];
    Chupacabras "Chupacabras" "Se le echa la culpa de cada gallinero vacío." Tierra 3.4 false 1 (520.0 180.0 0.4 0.7) [];
    Culebron "Culebrón" "Serpiente peluda que cuida entierros de plata y oro." Tierra 2.3 false 1 (90.0 60.0 0.9 0.9) [];
    Trauco "Trauco" "Hombrecillo de los bosques de Chiloé, con su hacha de piedra." Tierra 2.2 false 1 (170.0 120.0 0.5 0.4) [];
    Imbunche "Imbunche" "Guardián deforme de la cueva de los brujos." Tierra 2.1 false 1 (110.0 80.0 0.7 0.6) [];
    Anchimallen "Anchimallén" "Bola de fuego que recorre los campos de noche." Tierra 3.6 false 1 (1200.0 1500.0 0.3 0.2) [];
    Camahueto "Camahueto" "Ternero con un cuerno que baja de los cerros al mar." Tierra 3.0 false 1 (130.0 90.0 0.9 0.3) [];
    Soldado "Guardia de los Césares" "Cuida desde hace siglos una ciudad que nadie encuentra." Tierra 2.5 false 1 (200.0 170.0 0.3 0.3) [];
    Cherufe "Cherufe" "Gigante de roca y lava que vive en el fondo de los volcanes." Tierra 2.0 false 1 (60.0 38.0 1.4 0.8) [];
    CaiCai "Cai Cai Vilú" "La serpiente que hizo subir el mar." Aire 8.0 false 1 (80.0 140.0 1.6 0.6) [];
    Viuda "Viuda" "Aparece de negro en los caminos y, cuando te das vuelta, está más cerca." Tierra 2.6 false 1 (420.0 250.0 1.1 0.1) [];
    Brujo "Brujo" "Uno de la Recta Provincia. Se queda lejos y tira fuego." Tierra 2.3 false 1 (180.0 140.0 0.6 0.3) [];
    Basilisco "Basilisco" "Mitad culebra, mitad gallo. Nació de un huevo mal cuidado." Tierra 2.9 false 1 (820.0 360.0 0.5 0.5) [];
    Carbunclo "Carbunclo" "Bajo su concha guarda una luz. Se esconde apenas te siente." Tierra 2.6 true 1 (1700.0 2100.0 0.2 0.02) [];
    Alicanto "Alicanto" "Sus alas brillan con el metal que come. Donde anda, hay oro." Tierra 3.2 true 1 (1450.0 1900.0 0.4 0.03) [];
    Minero "Minero fantasma" "Sigue picando en una mina que cerró hace cien años." Tierra 2.2 false 1 (150.0 110.0 0.9 0.4) [];
    Cuero "Cuero" "Un cuero de vaca que vive en el agua y envuelve a quien se baña." Tierra 3.4 false 1 (90.0 60.0 0.7 0.8) [];
    Colocolo "Colocolo" "Ratón con plumas que se mete a las casas." Tierra 3.8 false 1 (1900.0 1300.0 0.15 0.3) [];
    Anima "Ánima" "Pena por los caminos buscando su animita." Tierra 2.4 false 1 (520.0 430.0 1.4 0.05) [];
    Piuchen "Piuchén" "La serpiente alada. Su silbido se oye antes de verlo." Aire 9.0 false 1 (1250.0 420.0 1.5 0.25) [];
}

impl Especie {
    /// Vida de un animal de granja; 0 para los silvestres, las mascotas y la gente.
    pub fn aguante(self) -> i32 { match self { Especie::Gallina => 4, Especie::Oveja => 8, Especie::Llama => 15, Especie::Vaca | Especie::Chancho => 10, Especie::Carbunclo | Especie::Alicanto => 8, _ => 0 } }
}
/// Pueblo al que pertenece un vecino, según dónde queda la aldea.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pueblo { Aymara, Lickanantay, Mapuche, Aonikenk, Chileno, Venezolano, Haitiano, Peruano, Colombiano, Cuico }
impl Pueblo { pub const TODOS: [Pueblo; 10] = [Pueblo::Aymara, Pueblo::Lickanantay, Pueblo::Mapuche, Pueblo::Aonikenk, Pueblo::Chileno, Pueblo::Venezolano, Pueblo::Haitiano, Pueblo::Peruano, Pueblo::Colombiano, Pueblo::Cuico]; }
#[derive(Clone, Copy, Debug)]
pub struct Vecino { pub pueblo: Pueblo, pub mujer: bool, pub oficio: Option<Tipo>, pub s: u64 }
/// Lo que cada uno tiene en la cabeza: por dónde va y si ya te vio.
#[derive(Default)]
pub(crate) struct Mente { pub ruta: Vec<[i32; 3]>, pub piensa: f32, pub alerta: f32, pub ve: bool, /// Equipo del vecino que juega a la pelota: 1 o 2.
    pub juega: u8, /// Segundos que le quedan ardiendo, y lo que lleva desde la última quemadura.
    pub fuego: f32, pub arde: f32, /// Murió por el fuego; y si fue el sol, no deja nada.
    pub cenizas: Option<bool>, /// Por dónde se camina de la puerta a la cama, y cuánto mide.
    pub pasillo: Vec<Vec3>, pub largo: f32 }
/// Lo que pide saber una pelota del resto: quién la puede patear.
pub(crate) struct Pateador { pub p: Vec3, pub v: Vec3, pub juega: u8, pub gente: bool }
pub struct Ser { pub(crate) mente: Mente, sep: Vec<[u8; 6]>, ropa: u16, desnudo: usize,  /// Lo que se le ve en la mano, y avance del golpe que está dando (1 es quieto).
    pub en_mano: Bloque, pub golpea: f32, /// Animal propio: lo alimentaste o nació de los tuyos. Se guarda con la partida.
    pub propio: bool, pub amor: f32, pub cria: f32, /// Descanso entre crías, y entre esquilas u ordeñas.
    pub descanso: f32, pub da: f32, pub vida: f32, pub dolor: f32, /// Para el jugador: inclinación de la cabeza y si está sentado.
    mira: f32, sentado: bool, semilla: u64, pub e: Especie, pub p: Vec3, pub v: Vec3, pub giro: f32, pub meta: f32, pub reloj: f32, pub anda: bool, pub fase: f32, pub paso: f32, pub corre: f32, pub vecino: Option<Vecino>, casa: Option<Vec3>, come: f32, pub voz: f32, modelo: Modelo, /// Cuánto sobresale el cuerpo hacia adelante y hacia atrás.
    punta: [f32; 2], /// Cuántas veces el tamaño normal.
    pub tam: f32, pub alto: f32, /// Edificio del pueblo que lo trajo.
    obra: (i32, i32, usize), pub id: u32, pub ataque: f32, pub tiro: f32, /// Casa donde duerme o se refugia: puerta, cama y hacia dónde queda la almohada.
    cama: Option<(Vec3, Vec3, f32)>, pub dentro: bool, pub dormido: bool, va: Vec3, foco: f32, entra: f32, frente: Vec3, enojo: bool, susto: f32, camino: f32, /// Lo que un lanza se llevó.
    pub lleva: Option<(Bloque, u16)> }
/// Lo que rodea a cada ser en este cuadro.
pub(crate) struct Entorno<'a> { pub noche: bool, pub blancos: &'a [(u32, Vec3)], pub gente: Vec<Vec3>, pub lanzas: Vec<Vec3>, pub pelotas: Vec<Vec3>, pub trigo: &'a [Vec3] }

/// Nombre de archivo de cada especie, sin espacios ni tildes.
pub fn clave(e: Especie) -> String { format!("{e:?}").to_lowercase() }
/// Los colores del cuerpo de cada especie, en orden fijo: lo que un paquete de texturas puede cambiar.
pub fn paleta() -> Vec<(Especie, Vec<u32>)> {
    static P: std::sync::LazyLock<Vec<(Especie, Vec<u32>)>> = std::sync::LazyLock::new(|| TODAS.iter().map(|e| {
        let mut c: Vec<u32> = vec![]; let mut de = |m: Modelo| for q in m { if !c.contains(&q.color) { c.push(q.color); } };
        if *e == Especie::Persona { for k in 0..60 { de(huaso(k)); } for p in Pueblo::TODOS { for mujer in [false, true] { for o in (0..19).map(Tipo::de).chain([None]) { for s in 0..24u64 { de(persona(&Vecino { pueblo: p, mujer, oficio: o, s: puelche::prelude::revolver(s * 77 + 5) >> 6 })); } } } } } else { for s in 0..40 { de(modelo(*e, None, s).0); } }
        (*e, c)
    }).collect()); P.clone()
}
/// Los dos colores del huevo de cada especie, sacados de su propio cuerpo.
pub fn colores(e: Especie) -> (Color, Color) {
    static C: std::sync::LazyLock<Vec<(u32, u32)>> = std::sync::LazyLock::new(|| TODAS.iter().map(|e| {
        let v = Vecino { pueblo: Pueblo::Mapuche, mujer: true, oficio: None, s: 5 }; let (m, _) = modelo(*e, (*e == Especie::Persona).then_some(&v), 1);
        let mut n: Vec<(u32, f32)> = vec![]; for q in &m { let a = q.t.x * q.t.y + q.t.y * q.t.z + q.t.x * q.t.z; match n.iter_mut().find(|k| k.0 == q.color) { Some(k) => k.1 += a, None => n.push((q.color, a)) } }
        n.sort_by(|a, b| b.1.total_cmp(&a.1)); let a = n[0].0; let d = |k: u32| (Color::hex(k).vec3() - Color::hex(a).vec3()).largo();
        (a, n.iter().skip(1).max_by(|x, y| (d(x.0) * x.1.sqrt()).total_cmp(&(d(y.0) * y.1.sqrt()))).map_or(0x222222, |k| k.0))
    }).collect());
    let (a, b) = C[e as usize]; (Color::hex(a), Color::hex(b))
}
/// Si en ese punto hay una diana: cuál, y de 1 a 15 qué tan cerca del centro.
pub(crate) fn diana(m: &Mundo, p: Vec3) -> Option<([i32; 3], i32)> { let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]; if !matches!(crate::muebles::familia(m.leer(c[0], c[1], c[2])), Some((crate::muebles::F::Sensor, 7))) { return None; } let q = p - v3(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5); let mut a = [q.x.abs(), q.y.abs(), q.z.abs()]; a.sort_by(|a, b| a.total_cmp(b)); Some((c, (15.0 - v2(a[0], a[1]).largo() * 26.0).clamp(1.0, 15.0) as i32)) }
/// Hasta dónde llega el cuerpo por delante y por detrás, sin contar cola ni alas.
fn largura(m: &Modelo) -> [f32; 2] { m.iter().filter(|q| !matches!(q.a, Anim::Cola | Anim::Ala(_) | Anim::Brazo(_))).fold([0.0f32; 2], |a, q| [a[0].max(q.t.z * 0.5 - q.c.z), a[1].max(q.t.z * 0.5 + q.c.z)]).map(|l| l.min(1.6)) }
/// Cuánto sacar cada cara para que no pelee con otra del mismo plano. Solo cuentan entre sí las partes que se mueven juntas.
fn separa(m: &Modelo) -> Vec<[u8; 6]> {
    let grupo = |a: Anim| match a { Anim::Fijo => 0, Anim::Pata(f) => 1 + (f > 1.0) as i32, Anim::Cabeza => 3, Anim::Cola => 4, Anim::Ala(l) => 5 + (l > 0.0) as i32, Anim::Brazo(f) => 7 + (f > 1.0) as i32 };
    // cada grupo se corre lejos de los otros para que no se mezclen
    let c: Vec<_> = m.iter().map(|q| { let g = grupo(q.a) as f32 * 1000.0; let (a, b) = (q.c - q.t * 0.5, q.c + q.t * 0.5); ([a.x + g, a.y, a.z], [b.x + g, b.y, b.z]) }).collect();
    puelche::grafico::cajas::separar(&c)
}
pub(crate) fn pz(c: [f32; 3], t: [f32; 3], color: u32) -> Pieza3 { Pieza3 { c: v3(c[0], c[1], c[2]), t: v3(t[0], t[1], t[2]), color, piv: Vec3::CERO, a: Anim::Fijo } }
pub(crate) fn an(mut p: Pieza3, piv: [f32; 3], a: Anim) -> Pieza3 { p.piv = v3(piv[0], piv[1], piv[2]); p.a = a; p }

pub(crate) struct Cuad { pub pata: f32, pub gp: f32, pub cuerpo: [f32; 3], pub cuello: [f32; 3], pub cab: [f32; 3], pub hocico: f32, pub oreja: [f32; 2], pub cola: [f32; 2], pub c: [u32; 4] }
/// Animal de cuatro patas. Colores: lomo, vientre, patas, cara.
pub(crate) fn cuadrupedo(q: &Cuad) -> Modelo {
    let [w, h, l] = q.cuerpo;
    let y = q.pata + h / 2.0;
    let mut m = vec![pz([0.0, y + h * 0.08, 0.0], [w, h * 0.84, l], q.c[0]), pz([0.0, y - h * 0.38, 0.0], [w * 0.86, h * 0.26, l * 0.92], q.c[1]), pz([0.0, y + h * 0.06, l * 0.36], [w * 1.08, h * 0.8, l * 0.3], q.c[0])];
    for (x, z, f) in [(-1.0, -1.0, 0.0), (1.0, -1.0, PI), (-1.0, 1.0, PI), (1.0, 1.0, 0.0)] {
        let (px, pz_) = (x * (w / 2.0 - q.gp * 0.55), z * (l / 2.0 - q.gp * 0.7));
        m.push(an(pz([px, q.pata * 0.55, pz_], [q.gp, q.pata * 1.1, q.gp], q.c[2]), [px, q.pata, pz_], Anim::Pata(f)));
        m.push(an(pz([px, q.gp * 0.25, pz_ - q.gp * 0.12], [q.gp * 1.12, q.gp * 0.5, q.gp * 1.25], 0x2a2420), [px, q.pata, pz_], Anim::Pata(f)));
    }
    let base = [0.0, y + h * 0.25, -l / 2.0 + q.cuello[2] * 0.3];
    let [cw, ch, cz] = q.cuello;
    let cabeza = [0.0, base[1] + ch, base[2] - cz * 0.7];
    let mut c = |p: Pieza3| m.push(an(p, base, Anim::Cabeza));
    if ch > 0.05 { c(pz([0.0, base[1] + ch * 0.25, base[2] - cz * 0.15], [cw * 1.15, ch * 0.7, cz], q.c[0])); c(pz([0.0, base[1] + ch * 0.7, base[2] - cz * 0.45], [cw, ch * 0.65, cz * 0.9], q.c[0])); }
    let [aw, ah, al] = q.cab;
    c(pz([0.0, cabeza[1] + ah * 0.3, cabeza[2] - al * 0.3], [aw, ah, al], q.c[3]));
    c(pz([0.0, cabeza[1] + ah * 0.12, cabeza[2] - al * 0.8 - q.hocico / 2.0], [aw * 0.66, ah * 0.6, q.hocico], q.c[1]));
    c(pz([0.0, cabeza[1] + ah * 0.3, cabeza[2] - al * 0.82 - q.hocico], [aw * 0.34, ah * 0.22, 0.03], 0x201a18));
    for s in [-1.0, 1.0] {
        c(pz([s * aw * 0.5, cabeza[1] + ah * 0.45, cabeza[2] - al * 0.55], [0.025, ah * 0.22, al * 0.2], 0x14100f));
        c(pz([s * aw * 0.36, cabeza[1] + ah * 0.8 + q.oreja[1] / 2.0, cabeza[2] - al * 0.05], [q.oreja[0], q.oreja[1], q.oreja[0] * 0.6], q.c[3]));
    }
    if q.cola[1] > 0.0 { let r = [0.0, y + h * 0.3, l / 2.0]; m.push(an(pz([0.0, r[1] - q.cola[1] * 0.3, r[2] + q.cola[1] * 0.35], [q.cola[0], q.cola[0].max(q.cola[1] * 0.55), q.cola[1] * 0.8], q.c[0]), r, Anim::Cola)); }
    m
}
/// Ave que camina: patas, cuerpo, cuello, pico. Colores: dorso, pecho, patas, cabeza, pico.
fn ave(pata: f32, cuerpo: [f32; 3], cuello: [f32; 2], cab: f32, pico: f32, cola: f32, c: [u32; 5]) -> Modelo {
    let [w, h, l] = cuerpo;
    let y = pata + h / 2.0;
    let mut m = vec![pz([0.0, y, 0.0], [w, h, l], c[0]), pz([0.0, y - h * 0.08, -l * 0.46], [w * 0.82, h * 0.78, l * 0.16], c[1])];
    for s in [-1.0f32, 1.0] {
        let x = s * w * 0.24;
        m.push(an(pz([x, pata / 2.0, 0.0], [w * 0.1, pata, w * 0.1], c[2]), [x, pata, 0.0], Anim::Pata(if s > 0.0 { PI } else { 0.0 })));
        m.push(an(pz([x, 0.02, -w * 0.12], [w * 0.24, 0.04, w * 0.36], c[2]), [x, pata, 0.0], Anim::Pata(if s > 0.0 { PI } else { 0.0 })));
        m.push(pz([s * w * 0.52, y + h * 0.08, l * 0.05], [w * 0.1, h * 0.62, l * 0.78], c[0]));
    }
    m.push(pz([0.0, y + h * 0.15, l / 2.0 + cola / 2.0], [w * 0.5, h * 0.22, cola], c[0]));
    let b = [0.0, y + h * 0.3, -l * 0.42];
    let mut q = |p: Pieza3| m.push(an(p, b, Anim::Cabeza));
    q(pz([0.0, b[1] + cuello[1] / 2.0, b[2]], [cuello[0], cuello[1] + 0.02, cuello[0]], c[3]));
    let t = b[1] + cuello[1] + cab * 0.3;
    q(pz([0.0, t, b[2] - cab * 0.12], [cab * 0.85, cab, cab * 1.15], c[3])); q(pz([0.0, t - cab * 0.1, b[2] - cab * 0.65 - pico / 2.0], [cab * 0.34, cab * 0.3, pico], c[4]));
    for s in [-1.0, 1.0] { q(pz([s * cab * 0.43, t + cab * 0.14, b[2] - cab * 0.34], [0.02, cab * 0.2, cab * 0.2], 0x120e0d)); }
    m
}
/// El jugador: huaso con chupalla, chaqueta corta, manta de franjas, faja y botas con espuelas.
fn huaso(k: u32) -> Modelo {
    // cada jugador con su chaqueta y su faja, para distinguirse
    let n = k as usize;
    let faja = [0xb3202au32, 0x2f6fb0, 0x2e8b57, 0xe0902c, 0x8a3aa0, 0xd9508a, 0x2a9d9d, 0xd8c02a][n % 8];
    let (piel, negro, gris, paja) = ([0xb9805a, 0xa8714d, 0xc99872, 0x966343][n % 4], [0x1f1c1d, 0x24344f, 0x40281e, 0x2f3f2c, 0x4a2436][n % 5], 0x5d5a5c, [0xdcc07a, 0x3a2c22, 0xc9c2b4][n / 8 % 3]);
    let mut m = vec![];
    for s in [-1.0f32, 1.0] {
        let f = if s > 0.0 { PI } else { 0.0 };
        let (cad, hom) = ([s * 0.105, 0.76, 0.0], [s * 0.28, 1.26, 0.0]);
        let mut pata = |p: Pieza3| m.push(an(p, cad, Anim::Pata(f)));
        pata(pz([s * 0.105, 0.56, 0.0], [0.18, 0.42, 0.20], gris)); for x in [-0.05, 0.0, 0.05] { pata(pz([s * 0.105 + x, 0.56, -0.102], [0.014, 0.42, 0.006], 0x35333a)); } // pantalón a rayas
        pata(pz([s * 0.105, 0.21, 0.0], [0.20, 0.32, 0.215], 0x2c1c14)); pata(pz([s * 0.105, 0.05, -0.05], [0.19, 0.10, 0.31], 0x20140e)); // botas corraleras
        pata(pz([s * 0.105, 0.10, 0.14], [0.03, 0.03, 0.10], 0xcfd4d8)); pata(pz([s * 0.105, 0.10, 0.20], [0.02, 0.11, 0.09], 0xe3e6e8)); // espuelas
        let mut brazo = |p: Pieza3| m.push(an(p, hom, Anim::Brazo(f + PI)));
        brazo(pz([s * 0.295, 1.05, 0.0], [0.13, 0.42, 0.16], negro)); brazo(pz([s * 0.295, 0.83, 0.0], [0.135, 0.05, 0.165], 0xf3efe6)); brazo(pz([s * 0.295, 0.76, 0.0], [0.11, 0.10, 0.12], piel));
    }
    let mut c = |c0, t, k| m.push(pz(c0, t, k));
    c([0.0, 1.08, 0.0], [0.45, 0.44, 0.27], negro); c([0.0, 1.10, -0.138], [0.15, 0.40, 0.012], 0xf6f2ea); // chaquetilla y camisa
    c([0.0, 1.24, -0.148], [0.06, 0.05, 0.012], faja); for y in [1.12, 1.02] { c([0.0, y, -0.147], [0.022, 0.022, 0.01], 0x6b6660); }
    c([0.0, 0.83, 0.0], [0.455, 0.10, 0.28], faja); c([0.20, 0.70, -0.11], [0.06, 0.22, 0.03], faja); c([0.20, 0.585, -0.11], [0.065, 0.04, 0.035], 0xf0c04a); // faja con flecos
    // manta de huaso doblada al hombro izquierdo, con sus franjas
    for (i, k) in [0x7a1420u32, 0xf0ead8, 0x1d4a36, 0xf0c04a, 0x7a1420, 0x1d2a55, 0xf0ead8].into_iter().enumerate() { let x = -0.225 + i as f32 * 0.027; for z in [-0.158f32, 0.158] { c([x, 1.10, z], [0.027, 0.46, 0.022], k); } c([x, 1.325, 0.0], [0.027, 0.022, 0.338], k); }
    c([0.0, 1.32, 0.0], [0.15, 0.07, 0.15], piel);
    let b = [0.0, 1.34, 0.0];
    let mut c = |c0, t, k| m.push(an(pz(c0, t, k), b, Anim::Cabeza));
    c([0.0, 1.49, 0.0], [0.28, 0.28, 0.28], piel); c([0.0, 1.55, 0.02], [0.295, 0.17, 0.27], 0x1c1310);
    for s in [-1.0, 1.0] { c([s * 0.068, 1.50, -0.143], [0.045, 0.04, 0.01], 0x1c1411); c([s * 0.068, 1.54, -0.145], [0.07, 0.018, 0.012], 0x1c1310); }
    c([0.0, 1.45, -0.155], [0.045, 0.06, 0.04], 0xa9714c); c([0.0, 1.415, -0.147], [0.13, 0.028, 0.02], 0x1c1310); // nariz y bigote
    c([0.0, 1.655, 0.0], [0.74, 0.028, 0.74], paja); c([0.0, 1.655, 0.0], [0.66, 0.032, 0.66], 0xe8d08e); c([0.0, 1.72, 0.0], [0.32, 0.11, 0.32], paja); c([0.0, 1.69, 0.0], [0.33, 0.045, 0.33], negro); // chupalla
    for s in [-1.0, 1.0] { c([s * 0.143, 1.46, -0.02], [0.012, 0.34, 0.02], 0x2a201c); } // barbiquejo
    m
}
fn persona(v: &Vecino) -> Modelo {
    let e = |n: usize, k: u32| ((v.s >> k) % n as u64) as usize;
    let piel = match v.pueblo {
        Pueblo::Haitiano => [0x4a2f22, 0x5a3a2a, 0x3f281d, 0x6a4632], Pueblo::Colombiano | Pueblo::Venezolano => [0xa8714d, 0x6f4a35, 0xc99872, 0x8c5c40], Pueblo::Chileno => [0xc99872, 0xb67d57, 0xd6a884, 0xa8714d],
        Pueblo::Cuico => [0xecc9ae, 0xf0d2ba, 0xe3b898, 0xe8c0a4], _ => [0xa8714d, 0xb67d57, 0x966343, 0xc08a63],
    }[e(4, 8)];
    let pelo = [0x17110f, 0x241a16, 0x5c5652][e(3, 12) * (e(4, 30) == 0) as usize];
    let mayor = e(5, 20) == 0;
    let pelo = if v.pueblo == Pueblo::Cuico { [0xc9a25e, 0x8a5f38, 0xdcbc7c][e(3, 12)] } else { pelo };
    let pelo = if mayor { 0xb9b4ae } else { pelo };
    let (mut torso, mut pierna) = ([0x4c6f8a, 0x7d4a5e, 0x5d7a55, 0x8a6a3f, 0x46506b, 0xb05a3c][e(6, 14)], [0x2f3a4f, 0x3c3834, 0x4b4238][e(3, 18)]);
    match v.oficio { Some(Tipo::Carabineros) => { torso = 0x3f5a3c; pierna = 0x33482f; } Some(Tipo::Bomberos) => { torso = 0x9c2a24; pierna = 0x1f2024; } Some(Tipo::Posta) => { torso = 0xe9f0f2; pierna = 0x5a8fa6; } Some(Tipo::Municipalidad) => { torso = 0x2b3145; pierna = 0x2b3145; } Some(Tipo::Iglesia) => { torso = 0x1b1a1e; pierna = 0x1b1a1e; } Some(Tipo::Garita) => { torso = 0x2c3a5a; pierna = 0x23262e; }
        _ => match v.pueblo { Pueblo::Cuico => { torso = [0xf3f1ec, 0xbcd3ea, 0xf0c9d2][e(3, 14)]; pierna = [0xd8c7a3, 0x2f3a55, 0xece6d8][e(3, 18)]; } Pueblo::Haitiano => { torso = [0xd8a028, 0x2f6fb0, 0xc0392f, 0x3d8a5a][e(4, 14)]; } Pueblo::Colombiano | Pueblo::Venezolano => { torso = [0xe8b93a, 0x2b4f9c, 0xc4392f, 0xe9e4da][e(4, 14)]; } _ => {} } }
    let manga = torso;
    let mut m = vec![];
    for s in [-1.0f32, 1.0] {
        let f = if s > 0.0 { PI } else { 0.0 };
        m.push(an(pz([s * 0.105, 0.40, 0.0], [0.17, 0.72, 0.19], pierna), [s * 0.105, 0.76, 0.0], Anim::Pata(f))); m.push(an(pz([s * 0.105, 0.05, -0.04], [0.18, 0.10, 0.28], 0x2a211c), [s * 0.105, 0.76, 0.0], Anim::Pata(f)));
        m.push(an(pz([s * 0.285, 1.02, 0.0], [0.13, 0.46, 0.15], manga), [s * 0.27, 1.24, 0.0], Anim::Brazo(f + PI))); m.push(an(pz([s * 0.285, 0.75, 0.0], [0.11, 0.11, 0.12], piel), [s * 0.27, 1.24, 0.0], Anim::Brazo(f + PI)));
    }
    m.push(pz([0.0, 1.02, 0.0], [0.44, 0.54, 0.26], torso)); m.push(pz([0.0, 1.31, 0.0], [0.15, 0.08, 0.15], piel));
    let b = [0.0, 1.34, 0.0];
    let mut c = |p: Pieza3| m.push(an(p, b, Anim::Cabeza));
    c(pz([0.0, 1.49, 0.0], [0.30, 0.31, 0.29], piel)); c(pz([0.0, 1.63, 0.015], [0.33, 0.10, 0.33], pelo)); c(pz([0.0, 1.53, 0.135], [0.33, 0.26, 0.09], pelo)); c(pz([0.0, 1.47, -0.16], [0.05, 0.07, 0.05], piel));
    for s in [-1.0, 1.0] { c(pz([s * 0.075, 1.525, -0.147], [0.045, 0.04, 0.01], 0x1c1411)); c(pz([s * 0.075, 1.565, -0.147], [0.065, 0.015, 0.012], pelo)); }
    c(pz([0.0, 1.415, -0.147], [0.10, 0.018, 0.01], 0x7a3f36));
    if v.mujer { c(pz([0.0, 1.32, 0.16], [0.26, 0.42, 0.07], pelo)); } // pelo largo
    match v.oficio {
        Some(Tipo::Carabineros) => { c(pz([0.0, 1.70, 0.0], [0.36, 0.09, 0.36], 0x3f5a3c)); c(pz([0.0, 1.665, -0.20], [0.28, 0.025, 0.12], 0x16181a)); }
        // sotana y cuello blanco
        Some(Tipo::Iglesia) => { m.push(pz([0.0, 0.52, 0.0], [0.42, 0.50, 0.30], 0x1b1a1e)); m.push(pz([0.0, 1.285, -0.02], [0.17, 0.05, 0.20], 0xf4f1ea)); m.push(pz([0.0, 1.05, -0.137], [0.03, 0.14, 0.012], 0xd9b24a)); m.push(pz([0.0, 1.08, -0.138], [0.09, 0.03, 0.012], 0xd9b24a)); }
        Some(Tipo::Bomberos) => { c(pz([0.0, 1.70, 0.0], [0.36, 0.12, 0.38], 0xd9a02c)); c(pz([0.0, 1.655, 0.03], [0.44, 0.025, 0.52], 0xd9a02c)); }
        // prendas tradicionales sobre ropa de todos los días; no todos las llevan puestas
        _ => match v.pueblo {
            Pueblo::Mapuche if v.mujer => { c(pz([0.0, 1.60, 0.0], [0.345, 0.045, 0.345], 0xcfd6da)); if e(2, 24) == 0 { m.push(pz([0.0, 1.10, 0.06], [0.50, 0.44, 0.30], 0x1e2440)); m.push(pz([0.0, 1.16, -0.145], [0.13, 0.16, 0.02], 0xcfd6da)); } }
            Pueblo::Mapuche => { c(pz([0.0, 1.60, 0.0], [0.345, 0.05, 0.345], 0xb23a34)); if e(2, 24) == 0 { m.push(pz([0.0, 1.06, 0.0], [0.60, 0.50, 0.34], 0x8f8a84)); m.push(pz([0.0, 1.06, 0.0], [0.61, 0.10, 0.35], 0x26211f)); } }
            Pueblo::Aymara if v.mujer => { c(pz([0.0, 1.71, 0.0], [0.27, 0.13, 0.27], 0x3a2b22)); c(pz([0.0, 1.66, 0.0], [0.42, 0.025, 0.42], 0x3a2b22)); m.push(pz([0.0, 1.12, 0.17], [0.46, 0.34, 0.10], 0xc23f6a)); m.push(pz([0.0, 1.16, 0.225], [0.47, 0.05, 0.01], 0xf0c04a)); m.push(pz([0.0, 1.06, 0.225], [0.47, 0.05, 0.01], 0x3f9a8a)); }
            Pueblo::Aymara => { c(pz([0.0, 1.70, 0.0], [0.34, 0.12, 0.34], 0xb8443f)); c(pz([0.0, 1.67, 0.0], [0.35, 0.03, 0.35], 0xf0c04a)); if e(2, 24) == 0 { m.push(pz([0.0, 1.08, 0.0], [0.60, 0.46, 0.34], 0x9a6a44)); } }
            Pueblo::Lickanantay => { c(pz([0.0, 1.72, 0.0], [0.28, 0.12, 0.28], 0xd8c08a)); c(pz([0.0, 1.665, 0.0], [0.54, 0.025, 0.54], 0xd8c08a)); if e(2, 24) == 0 { m.push(pz([0.0, 1.20, 0.0], [0.50, 0.16, 0.32], 0xb5603c)); } }
            // gorro tricolor, de los que traen de allá
            Pueblo::Venezolano => if e(2, 24) == 0 { c(pz([0.0, 1.70, 0.0], [0.345, 0.05, 0.345], 0x2b4f9c)); c(pz([0.0, 1.745, 0.0], [0.33, 0.05, 0.33], 0xe8b93a)); c(pz([0.0, 1.665, 0.0], [0.35, 0.03, 0.35], 0xc4392f)); c(pz([0.0, 1.66, -0.22], [0.27, 0.02, 0.13], 0x2b4f9c)); },
            Pueblo::Haitiano => if v.mujer { c(pz([0.0, 1.68, 0.02], [0.36, 0.14, 0.34], [0xd8662a, 0x8a3a8c][e(2, 25)])); c(pz([0.0, 1.78, 0.04], [0.20, 0.10, 0.18], 0xe8b93a)); } else if e(2, 24) == 0 { c(pz([0.0, 1.71, 0.0], [0.34, 0.09, 0.34], 0xe8e0cc)); c(pz([0.0, 1.66, 0.0], [0.48, 0.02, 0.48], 0xe8e0cc)); },
            Pueblo::Peruano => if e(2, 24) == 0 { c(pz([0.0, 1.69, 0.0], [0.345, 0.12, 0.345], 0xc4392f)); c(pz([0.0, 1.66, 0.0], [0.355, 0.03, 0.355], 0xf3f1ec)); for s in [-1.0, 1.0] { c(pz([s * 0.17, 1.52, 0.0], [0.02, 0.22, 0.14], 0xc4392f)); } } else { m.push(pz([0.0, 1.0, -0.135], [0.34, 0.50, 0.015], 0xf3f1ec)); },
            Pueblo::Colombiano => if e(2, 24) == 0 { c(pz([0.0, 1.72, 0.0], [0.29, 0.12, 0.29], 0xf0e6cc)); c(pz([0.0, 1.69, 0.0], [0.30, 0.03, 0.30], 0x2a211c)); c(pz([0.0, 1.66, 0.0], [0.56, 0.022, 0.56], 0xf0e6cc)); },
            Pueblo::Chileno => match e(3, 24) { 0 => { c(pz([0.0, 1.69, 0.0], [0.345, 0.08, 0.345], 0xc4392f)); c(pz([0.0, 1.66, -0.22], [0.27, 0.02, 0.13], 0x24428a)); } 1 => m.push(pz([0.0, 1.30, 0.0], [0.34, 0.09, 0.32], 0x4c6f8a)), _ => {} },
            // chaleco sin mangas, suéter anudado al cuello y lentes de sol en la cabeza
            Pueblo::Cuico => {
                if v.mujer { c(pz([0.0, 1.62, -0.155], [0.27, 0.05, 0.02], 0x16181a)); c(pz([0.0, 1.70, 0.0], [0.34, 0.03, 0.30], pelo)); m.push(pz([0.0, 1.27, -0.135], [0.20, 0.03, 0.02], 0xf4efe2)); m.push(pz([0.34, 0.80, 0.0], [0.05, 0.20, 0.26], 0xb98a5a)); }
                else { c(pz([0.0, 1.60, -0.155], [0.27, 0.05, 0.02], 0x16181a)); m.push(pz([0.0, 1.04, 0.0], [0.47, 0.46, 0.29], 0x24304a)); m.push(pz([0.0, 1.06, -0.15], [0.07, 0.44, 0.01], torso)); m.push(pz([0.0, 1.27, 0.03], [0.46, 0.07, 0.33], 0xd98f9c)); }
            }
            Pueblo::Aonikenk => { c(pz([0.0, 1.61, 0.0], [0.345, 0.05, 0.345], 0x7c5a3c)); if e(2, 24) == 0 { m.push(pz([0.0, 0.98, 0.10], [0.56, 0.72, 0.18], 0xa07a52)); } else { m.push(pz([0.0, 1.30, 0.0], [0.34, 0.09, 0.32], 0x8a3a34)); } }
        },
    }
    if v.oficio == Some(Tipo::Municipalidad) { m.push(pz([0.0, 1.05, -0.135], [0.12, 0.50, 0.015], 0xf0f0f0)); m.push(pz([0.0, 1.05, -0.145], [0.05, 0.50, 0.012], 0xb23a34)); }
    m
}
pub(crate) fn modelo(e: Especie, v: Option<&Vecino>, s: u64) -> (Modelo, f32) {
    let cam = |lomo: u32, vientre: u32, cara: u32, k: f32| cuadrupedo(&Cuad { pata: 0.78 * k, gp: 0.15 * k, cuerpo: [0.48 * k, 0.55 * k, 1.05 * k], cuello: [0.22 * k, 0.72 * k, 0.26 * k], cab: [0.23 * k, 0.23 * k, 0.27 * k], hocico: 0.13 * k, oreja: [0.07 * k, 0.19 * k], cola: [0.14 * k, 0.2 * k], c: [lomo, vientre, vientre, cara] });
    match e {
        Especie::Guanaco => (cam(0xb5794a, 0xeadfc8, 0x6d625a, 1.0), 1.7),
        Especie::Vicuna => (cam(0xc78d52, 0xf5ecda, 0xc08a55, 0.8), 1.4),
        Especie::Llama => { let c = [0xf1e8d8, 0x7a5a42, 0xc9b59a, 0x3b322d][(s % 4) as usize]; let mut m = cam(c, c, c, 1.05); // borlas de lana de colores en las orejas
            for x in [-1.0, 1.0] { m.push(an(pz([x * 0.15, 2.16, -0.66], [0.06, 0.09, 0.06], if x > 0.0 { 0xd8365a } else { 0xf0b83a }), [0.0, 1.25, -0.44], Anim::Cabeza)); } m.push(pz([0.0, 1.45, 0.0], [0.56, 0.06, 0.62], 0xb23a34)); m.push(pz([0.0, 1.455, 0.0], [0.565, 0.06, 0.16], 0xf0c04a)); (m, 1.9) }
        Especie::Zorro => (cuadrupedo(&Cuad { pata: 0.3, gp: 0.085, cuerpo: [0.25, 0.25, 0.62], cuello: [0.18, 0.08, 0.14], cab: [0.23, 0.19, 0.2], hocico: 0.14, oreja: [0.08, 0.13], cola: [0.15, 0.5], c: [0x8f8478, 0xd9cdbb, 0xb4693a, 0xb8703f] }), 0.7),
        Especie::Pudu => { let mut m = cuadrupedo(&Cuad { pata: 0.22, gp: 0.065, cuerpo: [0.26, 0.27, 0.5], cuello: [0.15, 0.14, 0.14], cab: [0.17, 0.16, 0.18], hocico: 0.1, oreja: [0.09, 0.1], cola: [0.05, 0.06], c: [0x7a4326, 0x9c6238, 0x8a4f2c, 0x8a4c2a] }); for x in [-1.0, 1.0] { m.push(an(pz([x * 0.04, 0.79, -0.31], [0.025, 0.09, 0.025], 0xd9c9a8), [0.0, 0.42, -0.2], Anim::Cabeza)); } (m, 0.8) }
        Especie::Huemul => { let mut m = cuadrupedo(&Cuad { pata: 0.68, gp: 0.13, cuerpo: [0.46, 0.5, 1.05], cuello: [0.23, 0.4, 0.25], cab: [0.23, 0.22, 0.27], hocico: 0.16, oreja: [0.1, 0.2], cola: [0.1, 0.12], c: [0x7d6245, 0xa88c68, 0x6d553c, 0x74593f] }); for x in [-1.0, 1.0] { for (h, z, l) in [(0.12, 0.0, 0.26), (0.2, -0.06, 0.14)] { m.push(an(pz([x * (0.08 + h * 0.25), 1.72 + h, -0.72 + z], [0.035, l, 0.035], 0xcdb68e), [0.0, 1.05, -0.45], Anim::Cabeza)); } } (m, 1.5) }
        Especie::Puma => (cuadrupedo(&Cuad { pata: 0.42, gp: 0.15, cuerpo: [0.4, 0.38, 1.05], cuello: [0.26, 0.1, 0.2], cab: [0.29, 0.25, 0.24], hocico: 0.1, oreja: [0.08, 0.08], cola: [0.09, 0.85], c: [0xb98a5a, 0xe8d9bd, 0xb08254, 0xbd8f60] }), 1.0),
        Especie::Vizcacha => (cuadrupedo(&Cuad { pata: 0.1, gp: 0.07, cuerpo: [0.23, 0.23, 0.36], cuello: [0.1, 0.03, 0.1], cab: [0.19, 0.17, 0.17], hocico: 0.05, oreja: [0.06, 0.17], cola: [0.08, 0.34], c: [0x9a9388, 0xcdbfa4, 0x867e74, 0x9f988c] }), 0.45),
        Especie::Degu => (cuadrupedo(&Cuad { pata: 0.06, gp: 0.045, cuerpo: [0.15, 0.14, 0.23], cuello: [0.08, 0.02, 0.08], cab: [0.13, 0.12, 0.12], hocico: 0.04, oreja: [0.05, 0.06], cola: [0.035, 0.18], c: [0x84664a, 0xc9ab80, 0x9c8464, 0x8a6c4e] }), 0.25),
        Especie::Quiltro => { let c = [[0x2b2725, 0xd9cbb4], [0xb98550, 0xe9d9bd], [0xe6ddcf, 0xf5f0e6], [0x7a5a40, 0xcdb594]][(s % 4) as usize]; (cuadrupedo(&Cuad { pata: 0.32, gp: 0.1, cuerpo: [0.29, 0.29, 0.62], cuello: [0.2, 0.12, 0.16], cab: [0.25, 0.22, 0.2], hocico: 0.13, oreja: [0.09, 0.1], cola: [0.07, 0.26], c: [c[0], c[1], c[1], c[0]] }), 0.75) }
        Especie::Gato => { let c = [0xc8803f, 0x2a2826, 0x8f8a84, 0xe9e2d6][(s % 4) as usize]; (cuadrupedo(&Cuad { pata: 0.16, gp: 0.06, cuerpo: [0.17, 0.17, 0.4], cuello: [0.12, 0.05, 0.1], cab: [0.18, 0.16, 0.14], hocico: 0.03, oreja: [0.06, 0.07], cola: [0.05, 0.34], c: [c, 0xf2ece2, c, c] }), 0.45) }
        Especie::Oveja => (cuadrupedo(&Cuad { pata: 0.32, gp: 0.1, cuerpo: [0.56, 0.52, 0.86], cuello: [0.28, 0.1, 0.24], cab: [0.23, 0.23, 0.22], hocico: 0.13, oreja: [0.12, 0.06], cola: [0.1, 0.1], c: [0xefe8da, 0xe2d8c5, 0x3b342f, 0x4a423c] }), 1.0),
        Especie::Vaca => { let c = [[0x2c2826, 0xf1ece2], [0x8a4a2a, 0xe9d9bd], [0xefe8da, 0x3a322c]][(s % 3) as usize]; let mut m = cuadrupedo(&Cuad { pata: 0.55, gp: 0.17, cuerpo: [0.66, 0.66, 1.3], cuello: [0.36, 0.14, 0.3], cab: [0.34, 0.34, 0.36], hocico: 0.18, oreja: [0.16, 0.08], cola: [0.06, 0.5], c: [c[0], c[1], c[0], c[0]] }); for x in [-1.0, 1.0] { m.push(pz([x * 0.335, 0.95, 0.15 * x], [0.012, 0.34, 0.46], c[1])); } m.push(pz([0.0, 0.52, 0.38], [0.26, 0.12, 0.26], 0xe9a79c)); (m, 1.4) }
        Especie::Chancho => (cuadrupedo(&Cuad { pata: 0.24, gp: 0.13, cuerpo: [0.5, 0.46, 0.9], cuello: [0.34, 0.03, 0.2], cab: [0.34, 0.32, 0.3], hocico: 0.12, oreja: [0.12, 0.1], cola: [0.05, 0.1], c: [[0xe7a79a, 0x3a3230, 0xc98d76][(s % 3) as usize], 0xf0bdb0, 0xd98f83, 0xe09c90] }), 0.85),
        Especie::Flamenco => (ave(0.85, [0.3, 0.32, 0.5], [0.07, 0.62], 0.13, 0.13, 0.16, [0xf0a39c, 0xf7c4bb, 0xb9a79c, 0xf3b2aa, 0x2c2220]), 1.7),
        Especie::Nandu => (ave(0.72, [0.46, 0.5, 0.72], [0.11, 0.62], 0.16, 0.13, 0.14, [0x8d8377, 0xb3a899, 0xa2937f, 0x9f9486, 0x6d5f50]), 1.7),
        Especie::Pinguino => { let mut m = ave(0.08, [0.28, 0.5, 0.24], [0.17, 0.03], 0.19, 0.1, 0.05, [0x25272c, 0xf4f1ea, 0x3a3432, 0x25272c, 0x4a4240]); m.push(pz([0.0, 0.47, -0.138], [0.24, 0.035, 0.012], 0x25272c)); m.push(pz([0.0, 0.66, -0.13], [0.12, 0.05, 0.02], 0xe59a92)); (m, 0.75) }
        Especie::Chucao => (ave(0.09, [0.12, 0.12, 0.17], [0.07, 0.02], 0.1, 0.05, 0.08, [0x5d4632, 0xb4bcc0, 0x4a3a2e, 0x6a4d36, 0x2a2320]).into_iter().chain([pz([0.0, 0.18, -0.092], [0.09, 0.06, 0.012], 0xc9662f)]).collect(), 0.28),
        Especie::Loica => (ave(0.1, [0.14, 0.14, 0.2], [0.08, 0.03], 0.11, 0.08, 0.09, [0x5a4c3e, 0xd8322c, 0x6a5a4a, 0x54463a, 0x9f978c]), 0.32),
        Especie::Queltehue => (ave(0.26, [0.17, 0.17, 0.28], [0.08, 0.09], 0.12, 0.08, 0.1, [0x8b8578, 0x2a2828, 0xc07a72, 0x9a968c, 0xc0504a]), 0.55),
        Especie::Gallina => (ave(0.14, [0.22, 0.22, 0.3], [0.1, 0.08], 0.12, 0.06, 0.12, [[0xb5713a, 0xf1ece2, 0x2c2a2a][(s % 3) as usize], 0xd9b98a, 0xe0a63a, 0xc98a4c, 0xe5b04a]).into_iter().chain([an(pz([0.0, 0.58, -0.15], [0.03, 0.07, 0.1], 0xcc2f2a), [0.0, 0.32, -0.12], Anim::Cabeza)]).collect(), 0.5),
        Especie::Condor => { let mut m = vec![pz([0.0, 0.3, 0.0], [0.34, 0.28, 0.85], 0x1d1c1f), pz([0.0, 0.33, -0.44], [0.27, 0.23, 0.1], 0xf1eee8), pz([0.0, 0.33, -0.56], [0.13, 0.13, 0.2], 0x8a5a54), pz([0.0, 0.30, -0.70], [0.06, 0.07, 0.1], 0xe5dcc5), pz([0.0, 0.3, 0.6], [0.36, 0.05, 0.42], 0x1d1c1f)];
            for s in [-1.0f32, 1.0] { let r = [s * 0.15, 0.38, 0.0]; m.push(an(pz([s * 0.62, 0.38, 0.0], [0.95, 0.05, 0.52], 0x232226), r, Anim::Ala(s))); m.push(an(pz([s * 0.68, 0.412, 0.08], [0.8, 0.02, 0.26], 0xe9e6e0), r, Anim::Ala(s))); for k in 0..5 { m.push(an(pz([s * 1.3, 0.38, -0.2 + k as f32 * 0.11], [0.5 - (k as f32 - 1.5).abs() * 0.06, 0.03, 0.08], 0x17161a), r, Anim::Ala(s))); } } (m, 0.8) }
        Especie::Lobo => { let c = if s % 2 == 0 { 0x4a3a30 } else { 0x8a6a4a }; let mut m = vec![pz([0.0, 0.3, 0.1], [0.62, 0.52, 1.0], c), pz([0.0, 0.22, 0.75], [0.42, 0.34, 0.5], c), pz([0.0, 0.08, 1.1], [0.5, 0.08, 0.3], 0x2c2420)]; let b = [0.0, 0.4, -0.35]; for q in [pz([0.0, 0.62, -0.42], [0.46, 0.6, 0.4], c), pz([0.0, 0.98, -0.5], [0.32, 0.3, 0.32], c), pz([0.0, 0.92, -0.72], [0.2, 0.17, 0.14], 0x6a5240), pz([0.0, 0.97, -0.795], [0.08, 0.06, 0.02], 0x141010), pz([0.12, 1.04, -0.665], [0.04, 0.05, 0.02], 0x100c0c), pz([-0.12, 1.04, -0.665], [0.04, 0.05, 0.02], 0x100c0c)] { m.push(an(q, b, Anim::Cabeza)); } for s in [-1.0, 1.0] { m.push(an(pz([s * 0.42, 0.08, -0.25], [0.34, 0.07, 0.3], 0x2c2420), [s * 0.28, 0.12, -0.25], Anim::Pata(if s > 0.0 { PI } else { 0.0 }))); } (m, 1.1) }
        Especie::Persona => (persona(v.unwrap()), 1.72),
        _ => figura(e, s),
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct VSer { pub p: Vec3, pub n: Vec3, pub c: Color, /// Lugar en el dibujo y capa de textura; una capa negativa es un pelaje de `Pelo`.
    pub t: [f32; 3] }
pub const VSER: &[Atributo] = &[Atributo::F(3), Atributo::F(3), Atributo::Color, Atributo::F(3)];
/// Las seis caras de una caja: hacia dónde mira y sus dos lados.
pub(crate) const CARAS3: [(Vec3, Vec3, Vec3); 6] = [(v3(1., 0., 0.), v3(0., 0., -1.), Vec3::ARRIBA), (v3(-1., 0., 0.), v3(0., 0., 1.), Vec3::ARRIBA), (Vec3::ARRIBA, v3(1., 0., 0.), v3(0., 0., -1.)), (v3(0., -1., 0.), v3(1., 0., 0.), v3(0., 0., 1.)), (v3(0., 0., 1.), v3(1., 0., 0.), Vec3::ARRIBA), (v3(0., 0., -1.), v3(-1., 0., 0.), Vec3::ARRIBA)];
/// Patrones que dibuja el sombreador sobre las cajas.
pub mod pelo { pub const PELO: f32 = -1.0; pub const PLUMA: f32 = -2.0; pub const LANA: f32 = -3.0; pub const TELA: f32 = -4.0; pub const PIEL: f32 = -5.0; pub const MANCHAS: f32 = -6.0; pub const ESCAMA: f32 = -7.0; pub const LISO: f32 = -8.0; /// Luz propia: ni el sol ni la noche le cambian el color.
    pub const LUZ: f32 = -9.0; }

impl Ser {
    /// Solo para otros jugadores: van agachados.
    pub fn agachado(&self) -> bool { self.susto > 0.0 }
    pub(crate) fn nuevo(e: Especie, p: Vec3, vecino: Option<Vecino>, casa: Option<Vec3>, z: &mut Azar) -> Ser {
        let s = z.u64() >> 8;
        Self::con(e, p, vecino, casa, z, s)
    }
    fn con(e: Especie, p: Vec3, vecino: Option<Vecino>, casa: Option<Vec3>, z: &mut Azar, s: u64) -> Ser {
        let (modelo, alto) = modelo(e, vecino.as_ref(), s);
        let giro = z.entre(0.0, TAU);
        let desnudo = modelo.len(); let sep = separa(&modelo); Ser { mente: Mente::default(), sep, ropa: 0, desnudo, en_mano: 0, golpea: 1.0, propio: false, amor: 0.0, cria: 0.0, descanso: 0.0, da: 0.0, tam: 1.0, punta: largura(&modelo), vida: e.fuerza().map_or(if e == Especie::Persona { 20.0 } else if e.aguante() > 0 { e.aguante() as f32 } else { 8.0 }, |f| f.vida), dolor: 0.0, mira: 0.0, sentado: false, semilla: s, e, p, v: Vec3::CERO, giro, meta: giro, reloj: z.entre(0.0, 3.0), anda: false, fase: z.entre(0.0, 9.0), paso: 0.0, corre: 0.0, vecino, casa, come: 0.0, voz: z.entre(2.0, 20.0), modelo, alto, obra: (0, 0, 0), id: 0, ataque: 0.0, tiro: 2.5, cama: None, dentro: false, dormido: false, va: p, foco: -1.0, entra: 0.0, frente: Vec3::CERO, enojo: false, susto: 0.0, camino: 0.0, lleva: None }
    }
    /// Busca por dónde se camina de la puerta a la cama sin meterse en murallas ni muebles. Si no hay paso, se queda sin camino y la persona aparece adentro.
    fn trazar_pasillo(&mut self, m: &Mundo, puerta: Vec3, cama: Vec3) -> bool {
        use crate::muebles::{familia, F};
        let en = |p: Vec3| [p.x.floor() as i32, (p.y + 0.05).floor() as i32, p.z.floor() as i32];
        let libre = |c: [i32; 3]| { let b = m.leer(c[0], c[1], c[2]); !solido(b) || matches!(familia(b), Some((F::Puerta | F::Alfombra, _))) };
        let v = puelche::camino::buscar(en(puerta), en(cama), 1, 900, |c| libre(c) && libre([c[0], c[1] + 1, c[2]]) && solido(m.leer(c[0], c[1] - 1, c[2])));
        let mut r = vec![puerta]; r.extend(v.iter().map(|c| v3(c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5)));
        let bien = r.len() > 1 && { let d = *r.last().unwrap() - cama; v2(d.x, d.z).largo() < 2.3 && d.y.abs() < 1.6 };
        if !bien { r.clear(); }
        self.mente.largo = r.windows(2).map(|q| (q[1] - q[0]).largo()).sum(); self.mente.pasillo = r; bien
    }
    /// Cambia de tamaño. La vida crece y se achica con el cuerpo.
    pub fn crecer(&mut self, t: f32) { let k = t / self.tam; self.tam = t; self.alto *= k; self.punta = self.punta.map(|p| p * k); self.vida = (self.vida * k.sqrt()).max(1.0); }
    /// Lo mueve algo de afuera: una correa o un pistón.
    pub fn arrastrar(&mut self, m: &Mundo, d: Vec3) { let mut c = Caja { pies: self.p, ancho: (self.alto * 0.4).clamp(0.12, 0.7 * self.tam.max(1.0)), alto: self.alto.min(1.7 * self.tam.max(1.0)) }; c.mover_entre(d, 0.3, true, &mut vec![], |a, b, v| m.solidos(a, b, v)); self.p = c.pies; }
    /// Si quedó metido en un bloque (le construyeron encima, nació apretado, se cerró una puerta), lo saca por el lado más corto; si no hay, hacia arriba.
    fn soltar(&mut self, m: &Mundo) {
        let ancho = (self.alto * 0.4).clamp(0.12, 0.7 * self.tam.max(1.0)); let mut c = Caja { pies: self.p, ancho, alto: self.alto.min(1.7 * self.tam.max(1.0)) };
        if !m.toca(&c) { return; }
        if c.liberar(1.4, &mut vec![], |a, b, v| m.solidos(a, b, v)) { self.p = c.pies; self.v = Vec3::CERO; return; }
        let (x, z) = (self.p.x.floor() as i32, self.p.z.floor() as i32);
        for y in self.p.y.floor() as i32 + 1..self.p.y.floor() as i32 + 24 { for (i, j) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { let c = Caja { pies: v3((x + i) as f32 + 0.5, y as f32, (z + j) as f32 + 0.5), ..c }; if solido(m.leer(x + i, y - 1, z + j)) && !m.toca(&c) { self.p = c.pies; self.v = Vec3::CERO; return; } } }
    }
    /// La cabeza y las ancas tampoco se meten en las murallas: si una toca, el cuerpo se corre para el otro lado.
    fn despegar(&mut self, m: &Mundo, f: Vec3, dt: f32) {
        let ancho = (self.alto * 0.4).clamp(0.12, 0.7 * self.tam.max(1.0)); let mut mueve = 0.0;
        for (s, l) in [(1.0, self.punta[0]), (-1.0, self.punta[1])] {
            if l < ancho * 0.5 + 0.12 { continue; }
            let q = Caja { pies: self.p + f * (s * (l - 0.12)) + v3(0.0, 0.62f32.min(self.alto * 0.5), 0.0), ancho: 0.24, alto: (self.alto * 0.4).max(0.1) };
            if m.toca(&q) { mueve -= s; if s > 0.0 && self.anda { self.reloj = self.reloj.min(0.25); self.meta = self.giro + if self.semilla & 1 == 0 { 1.3 } else { -1.3 }; } }
        }
        if mueve == 0.0 { return; }
        let mut c = Caja { pies: self.p, ancho, alto: self.alto.min(1.7 * self.tam.max(1.0)) }; c.mover_entre(f * (mueve * 2.6 * dt), 0.0, false, &mut vec![], |a, b, v| m.solidos(a, b, v)); self.p = c.pies;
    }
    /// Lava, fogones prendidos y, para los de la noche, el sol: se prende, corre y pierde vida hasta apagarse en el agua.
    fn arder(&mut self, m: &Mundo, dt: f32, noche: bool) {
        use crate::{fluidos::{es_agua, es_lava}, muebles::{familia, ACTIVO, F}};
        if self.dentro || matches!(self.e, Especie::Cherufe | Especie::Anchimallen | Especie::Alicanto | Especie::Anima | Especie::Piuchen | Especie::CaiCai) { return; }
        let (x, z) = (self.p.x.floor() as i32, self.p.z.floor() as i32); let b = |h: f32| m.leer(x, (self.p.y + h).floor() as i32, z);
        let (a, c) = (b(0.1), b(self.alto * 0.5));
        if es_agua(a) || es_agua(c) { self.mente.fuego = 0.0; return; }
        let lava = es_lava(a) || es_lava(c);
        let brasa = [a, c].iter().any(|b| crate::fuego::es_fuego(*b)) || [a, b(-0.1)].iter().any(|b| estado(*b) & ACTIVO > 0 && matches!(familia(*b), Some((F::Fogon | F::Parrilla, _))));
        let sol = !noche && m.gen.version < crate::enemigos::MINCHE && self.e.fuerza().is_some() && self.e != Especie::Lanza && !self.propio && !self.e.jefe() && self.p.y > m.superficie(x, z) as f32 - 1.5;
        if lava { self.mente.fuego = 15.0; } else if brasa { self.mente.fuego = self.mente.fuego.max(8.0); } else if sol { self.mente.fuego = self.mente.fuego.max(1.5); }
        if self.mente.fuego <= 0.0 { self.mente.arde = 0.0; return; }
        self.mente.fuego -= dt; self.mente.arde += dt;
        if self.mente.arde < 0.5 { return; }
        self.mente.arde -= 0.5; self.vida -= if lava { 4.0 } else if sol { 2.0 } else { 0.5 }; self.dolor = self.dolor.max(0.22);
        if self.e.fuerza().is_none() && self.corre <= 0.0 { self.corre = 1.2; self.anda = true; self.reloj = 1.0; self.meta = self.giro + (self.fase * 5.0).sin() * 1.6; }
        if self.vida <= 0.0 { self.mente.cenizas = Some(sol && !lava && !brasa); }
    }
    /// De noche los vecinos se acuestan; si hay lanzas cerca corren a la casa. Devuelve si ya está todo hecho.
    fn refugiarse(&mut self, m: &Mundo, ent: &Entorno, jug: Vec3, dt: f32) -> bool {
        if !self.vecino.is_some_and(|v| !matches!(v.oficio, Some(Tipo::Carabineros | Tipo::Garita))) { return false; }
        let cerca = ent.lanzas.iter().copied().map(|l| (l - self.p, (l - self.p).largo())).filter(|l| l.1 < 17.0).min_by(|a, b| a.1.total_cmp(&b.1));
        self.susto = if cerca.is_some() { 7.0 } else { (self.susto - dt).max(0.0) };
        let quiere = ent.noche || self.susto > 0.0;
        let Some((puerta, lecho, giro)) = self.cama else { if let (Some((l, _)), true) = (cerca, self.reloj <= 0.15) { self.meta = (-l.x).atan2(l.z); self.anda = true; self.reloj = 0.15; self.corre = 0.4; } return false };
        // le rompieron la cama: se levanta ahí mismo y después busca otra
        let c = lecho + v3(-giro.sin(), 0.0, giro.cos()) * 0.86;
        if self.dentro && (c - jug).largo() < 40.0 && ![0.45f32, -0.45].iter().any(|k| { let q = c + v3(-giro.sin(), 0.0, giro.cos()) * *k; let b = m.leer(q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32); matches!(crate::muebles::familia(b), Some((crate::muebles::F::Cama | crate::muebles::F::Alfombra, _))) }) {
            self.cama = None; self.dentro = false; self.dormido = false; self.sentado = false; self.p = v3(c.x, c.y.floor(), c.z); self.v = Vec3::CERO; self.susto = 0.0; self.enojo = true;
            return false;
        }
        if self.entra > 0.0 { // cruza la puerta y llega a la cama caminando (o sale, al revés)
            self.entra -= dt * 1.7 / self.mente.largo.max(1.0);
            let sale = !quiere;
            let k = suave(0.0, 1.0, if sale { self.entra } else { 1.0 - self.entra });
            let antes = self.p;
            let (mut falta, v) = (k * self.mente.largo, &self.mente.pasillo);
            if let Some(u) = v.last() { self.p = *u; } for q in v.windows(2) { let l = (q[1] - q[0]).largo(); if falta <= l { self.p = q[0].mezcla(q[1], falta / l.max(0.01)); break; } falta -= l; }
            let d = self.p - antes; self.v = d / dt.max(0.001); if d.largo() > 0.001 { self.giro = d.x.atan2(-d.z); } self.paso += v2(d.x, d.z).largo() * 2.6;
            self.dentro = true; self.dormido = false; self.sentado = false;
            if self.entra <= 0.0 && sale { self.dentro = false; self.p = puerta; self.reloj = 0.0; self.entra = 0.0; }
            return true;
        }
        if self.dentro {
            if quiere { self.dormido = ent.noche; self.p = if ent.noche { lecho } else { lecho - v3(0.0, 0.9, 0.0) }; self.giro = giro; self.v = Vec3::CERO; self.sentado = !ent.noche; return true; }
            if self.mente.pasillo.len() < 2 && !self.trazar_pasillo(m, puerta, c) { self.dentro = false; self.dormido = false; self.sentado = false; self.p = puerta; return true; }
            self.entra = 1.0;
            return true;
        }
        if !quiere { self.camino = 0.0; return false; }
        self.camino += dt;
        let d = puerta - self.p;
        if v2(d.x, d.z).largo() < 1.4 || (self.camino > 18.0 && (self.p - jug).largo() > 14.0) || self.camino > 40.0 { self.dentro = true; self.camino = 0.0; self.come = 0.0; if v2(d.x, d.z).largo() < 1.4 { self.p = puerta; self.entra = if self.trazar_pasillo(m, puerta, c) { 1.0 } else { 0.0 }; } return true; }
        if self.reloj <= 0.15 { self.meta = d.x.atan2(-d.z); self.anda = true; self.reloj = 0.16; }
        if self.susto > 0.0 { self.corre = 0.4; }
        false
    }
    fn mover(&mut self, m: &Mundo, ent: &Entorno, jug: Vec3, dt: f32, z: &mut Azar) {
        let (x, y, zz) = (self.p.x.floor() as i32, self.p.y.floor() as i32, self.p.z.floor() as i32);
        if !m.cargada(x, zz) { return; }
        if !self.dentro && self.entra <= 0.0 && (self.fase * 2.0) as i32 != ((self.fase + dt) * 2.0) as i32 && self.e.modo() != Modo::Aire && !self.e.jefe() { self.soltar(m); }
        self.arder(m, dt, ent.noche || self.e.jefe());
        self.fase += dt; self.reloj -= dt; self.corre = (self.corre - dt).max(0.0);
        for t in [&mut self.amor, &mut self.cria, &mut self.descanso, &mut self.dolor] { *t = (*t - dt).max(0.0); }
        if self.e != Especie::Gallina { self.da = (self.da - dt).max(0.0); }
        if self.refugiarse(m, ent, jug, dt) { return; }
        let apurado = self.susto > 0.0 || (self.camino > 0.0 && ent.noche);
        if let Some(f) = self.e.fuerza() { if self.acechar(m, ent, f, dt, z) { return; } }
        let al = self.p - jug;
        let d = v2(al.x, al.z).largo();
        if self.e.modo() == Modo::Aire { // planea en círculos sobre las corrientes de aire
            let piso = m.superficie(x, zz) as f32;
            self.giro += dt * (0.22 + 0.1 * (self.fase * 0.13).sin());
            let f = v3(self.giro.sin(), 0.0, -self.giro.cos());
            self.p += f * (self.e.vel() * dt); self.p.y += ((piso + 26.0 + 6.0 * (self.fase * 0.1).sin()) - self.p.y).clamp(-2.0, 2.0) * dt;
            self.paso += dt * if (self.fase * 0.21).sin() > 0.8 { 5.0 } else { 0.4 };
            return;
        }
        let antojo = if self.e.aguante() > 0 && self.corre <= 0.0 { ent.trigo.iter().map(|t| *t - self.p).filter(|d| d.largo() < 10.0).min_by(|a, b| a.largo().total_cmp(&b.largo())) } else { None };
        let pelota = if self.mente.juega > 0 && !apurado && !ent.noche { ent.pelotas.iter().map(|t| *t - self.p).filter(|d| d.largo() < 18.0).min_by(|a, b| a.largo().total_cmp(&b.largo())) } else { None };
        // los animales siguen a quien lleva trigo, y los de la cancha corren tras la pelota
        if let Some(q) = antojo { self.meta = q.x.atan2(-q.z); self.anda = v2(q.x, q.z).largo() > 1.8; self.reloj = 0.3; self.come = 0.0; }
        else if let Some(q) = pelota { if self.reloj <= 0.15 { self.meta = q.x.atan2(-q.z) + (self.fase * 0.9 + self.semilla as f32 % 7.0).sin() * 0.35; self.anda = true; self.reloj = 0.3; self.corre = if q.largo() > 2.5 && (self.fase * 0.5 + self.mente.juega as f32 * 2.0).sin() > -0.4 { 0.32 } else { 0.0 }; } }
        else if self.e.timido() && !self.propio && d < 6.5 { self.corre = 2.2; self.meta = al.x.atan2(-al.z); self.anda = true; self.reloj = 1.5; }
        else if self.e == Especie::Quiltro && (3.0..18.0).contains(&d) { self.meta = (-al.x).atan2(al.z); self.anda = true; self.corre = if d > 7.0 { 0.3 } else { 0.0 }; self.reloj = 0.5; }
        else if self.vecino.is_some() && !apurado && self.corre <= 0.0 && d < 3.2 { self.meta = (-al.x).atan2(al.z); self.anda = false; self.reloj = 1.0; }
        else if self.reloj < 0.0 {
            self.anda = z.suerte(0.5);
            self.reloj = if self.anda { z.entre(1.5, 5.0) } else { z.entre(2.0, 7.0) };
            self.meta = z.entre(0.0, TAU);
            self.come = if !self.anda && self.vecino.is_none() && z.suerte(0.6) { 1.0 } else { 0.0 };
            // los vecinos y animales del pueblo vuelven a su lugar
            if let Some(c) = self.casa { let b = c - self.p; if v2(b.x, b.z).largo() > if self.vecino.is_some_and(|v| matches!(v.oficio, Some(Tipo::Carabineros | Tipo::Garita)) && ent.noche) { 30.0 } else if self.vecino.is_some_and(|v| v.oficio.is_some()) { 5.0 } else { 16.0 } { self.meta = b.x.atan2(-b.z); self.anda = true; } }
        }
        let mut g = (self.meta - self.giro).rem_euclid(TAU);
        if g > PI { g -= TAU; }
        self.giro += g * (1.0 - (-6.0 * dt).exp());
        let f = v3(self.giro.sin(), 0.0, -self.giro.cos());
        let sol = |x: i32, y: i32, z: i32| solido(m.leer(x, y, z));
        let en_agua = crate::fluidos::es_agua(m.leer(x, y, zz));
        if self.anda { // no se tira a barrancos, ni al agua, ni a la lava
            let q = self.p + f * 0.9;
            let (qx, qz) = (q.x.floor() as i32, q.z.floor() as i32);
            let abajo = (0..4).find(|k| { let b = m.leer(qx, y - k, qz); solido(b) || liquido(b) });
            let malo = match abajo { None => true, Some(k) => { let b = m.leer(qx, y - k, qz); crate::fluidos::es_lava(b) || crate::fuego::es_fuego(m.leer(qx, y - k + 1, qz)) || (crate::fluidos::es_agua(b) && self.e.modo() != Modo::Costa) } };
            if malo && !en_agua { self.anda = false; self.meta = self.giro + PI + z.entre(-0.8, 0.8); self.reloj = 0.4; }
        }
        let vel = self.tam.sqrt() * if self.anda { self.e.vel() * if self.corre > 0.0 { if self.e.fuerza().is_some() { 1.5 } else { 2.8 } } else { 1.0 } } else { 0.0 };
        let k = 1.0 - (-dt * if self.dolor > 0.12 { 2.2 } else { 8.0 }).exp(); // tras un golpe sale volando y tarda en retomar el paso
        self.v.x += (f.x * vel - self.v.x) * k; self.v.z += (f.z * vel - self.v.z) * k;
        self.v.y = if en_agua { (self.v.y + 6.0 * dt).min(1.2) } else { (self.v.y - 28.0 * dt).max(-40.0) };
        let mut c = Caja { pies: self.p, ancho: (self.alto * 0.4).clamp(0.12, 0.7 * self.tam.max(1.0)), alto: self.alto.min(1.7 * self.tam.max(1.0)) };
        let r = c.mover_entre(self.v * dt, 0.6 * self.tam.max(1.0), true, &mut vec![], |a, b, v| m.solidos(a, b, v));
        if r.suelo || r.techo { self.v.y = 0.0; }
        if r.pared && r.suelo && self.anda { let q = self.p + f * 0.8; let (a, b) = (q.x.floor() as i32, q.z.floor() as i32); if !sol(a, y + 1, b) && !sol(a, y + 2, b) && m.leer(a, y, b) != PIRCA && def(m.leer(a, y, b)).forma != Figura::Mueble { self.v.y = 8.2; } else { self.meta = self.giro + z.entre(1.4, 4.8); self.reloj = 1.0; } }
        self.paso += v2(c.pies.x - self.p.x, c.pies.z - self.p.z).largo() * 3.4 / self.alto.max(0.3).sqrt();
        self.p = c.pies;
        self.despegar(m, f, dt);
    }
    /// Agrega los triángulos del modelo, ya puestos en su lugar respecto de la cámara.
    /// Con qué se dibuja cada parte: pelo, plumas, lana, tela, piel…
    fn pelaje(&self, q: &Pieza3) -> f32 {
        use Especie::*;
        if q.t.x.max(q.t.y).max(q.t.z) < 0.09 || (q.t.x.min(q.t.y).min(q.t.z) < 0.03 && q.t.x.max(q.t.y).max(q.t.z) < 0.2) { return pelo::LISO; }
        let gris = { let c = Color::hex(q.color).vec3(); (c.x + c.y + c.z) / 3.0 };
        match self.e {
            Persona | Lanza | Soldado => { let c = Color::hex(q.color).vec3(); let piel = c.x > c.y * 1.18 && c.y > c.z * 1.12 && q.t.x < 0.32; if piel { pelo::PIEL } else if matches!(q.a, Anim::Cabeza) { pelo::PELO } else { pelo::TELA } }
            Oveja | Llama | Calchona => if matches!(q.a, Anim::Pata(_)) { pelo::PELO } else { pelo::LANA },
            Vaca => if matches!(q.a, Anim::Pata(_)) || gris < 0.12 { pelo::PELO } else { pelo::MANCHAS },
            Chancho => pelo::PIEL, Culebron | CaiCai | Piuchen | Basilisco | Carbunclo => pelo::ESCAMA, Cuero => pelo::MANCHAS, Viuda | Brujo | Anima => pelo::TELA, Minero => pelo::TELA, Cherufe | Anchimallen => pelo::LANA,
            Alicanto | Condor | Gallina | Loica | Chucao | Queltehue | TueTue => if matches!(q.a, Anim::Pata(_)) { pelo::LISO } else { pelo::PLUMA },
            Flamenco | Pinguino | Nandu => if matches!(q.a, Anim::Pata(_)) { pelo::LISO } else { pelo::PLUMA },
            _ => pelo::PELO,
        }
    }
    /// Dónde está la mano derecha, para poner ahí lo que lleva.
    fn mano(&self, o: Vec3) -> (Mat4, Mat4) {
        let anda = v2(self.v.x, self.v.z).largo().min(2.0) / 2.0;
        let rx = self.brazo_derecho((self.paso * 2.0).sin() * 0.55 * (anda * 1.6).min(1.0));
        let g = Mat4::rotar_y(-self.giro) * Mat4::rotar_x(rx);
        (Mat4::trasladar(o) * Mat4::rotar_y(-self.giro) * Mat4::trasladar(v3(0.27, 1.24, 0.0)) * Mat4::rotar_x(rx) * Mat4::trasladar(v3(0.015, -0.49, -0.02)), g)
    }
    /// Le pone encima la ropa que lleva; vuelve a armar el cuerpo solo cuando cambia.
    fn vestir(&mut self, ropa: u16) {
        if self.ropa == ropa { return; }
        self.modelo.truncate(self.desnudo); self.ropa = ropa;
        let m = &mut self.modelo;
        let color = |k: usize| { let q = (ropa >> (k * 3) & 7) as usize; (q > 0).then(|| [[0x8f5a36u32, 0x6a3f24, 0xc98d5a], [0xc8703f, 0x8f4a28, 0xeda070], [0xb4bbc1, 0x7d858c, 0xe6eaed], [0x5fd0cf, 0x2f8f98, 0xc4f6f2]][(q - 1).min(3)]) };
        let (cab, bot) = ([0.0, 1.34, 0.0], [0.0, 0.0, 0.0]); let _ = bot;
        if let Some([a, b, c]) = color(0) { for (o, t, k) in [([0.0, 1.70, 0.0], [0.80, 0.045, 0.80], a), ([0.0, 1.735, 0.0], [0.72, 0.03, 0.72], c), ([0.0, 1.80, 0.0], [0.37, 0.16, 0.37], a), ([0.0, 1.755, 0.0], [0.385, 0.05, 0.385], b)] { m.push(an(pz(o, t, k), cab, Anim::Cabeza)); } }
        if let Some([a, b, c]) = color(1) { for (o, t, k) in [([0.0, 1.09, 0.0], [0.50, 0.47, 0.34], a), ([0.0, 1.30, 0.0], [0.51, 0.05, 0.35], c), ([0.0, 0.875, 0.0], [0.505, 0.045, 0.345], b), ([0.0, 1.12, -0.172], [0.22, 0.24, 0.012], c)] { m.push(pz(o, t, k)); }
            for s in [-1.0f32, 1.0] { let p = an(pz([s * 0.295, 1.20, 0.0], [0.175, 0.17, 0.21], c), [s * 0.28, 1.26, 0.0], Anim::Brazo(if s > 0.0 { 0.0 } else { PI })); m.push(p); } }
        for s in [-1.0f32, 1.0] { let (cad, f) = ([s * 0.105, 0.76, 0.0], if s > 0.0 { PI } else { 0.0 });
            if let Some([a, b, _]) = color(2) { m.push(an(pz([s * 0.105, 0.55, 0.0], [0.212, 0.40, 0.235], a), cad, Anim::Pata(f))); m.push(an(pz([s * 0.105, 0.44, -0.12], [0.16, 0.10, 0.02], b), cad, Anim::Pata(f))); }
            if let Some([a, b, c]) = color(3) { m.push(an(pz([s * 0.105, 0.15, 0.0], [0.225, 0.18, 0.24], a), cad, Anim::Pata(f))); m.push(an(pz([s * 0.105, 0.07, -0.06], [0.215, 0.10, 0.36], c), cad, Anim::Pata(f))); m.push(an(pz([s * 0.105, 0.02, -0.06], [0.225, 0.035, 0.37], b), cad, Anim::Pata(f))); } }
        self.sep = separa(&self.modelo);
    }
    fn brazo_derecho(&self, rx: f32) -> f32 { let b = if self.en_mano != 0 { rx * 0.6 + 0.32 } else { rx }; if self.golpea > 0.0 && self.golpea < 1.0 { b + (self.golpea.sqrt() * PI).sin() * 1.5 } else { b } }
    fn dibujar(&self, s: &mut Vec<VSer>, ojo: Vec3, luz: f32, foco: f32, tiempo: f32) {
        let (sg, cg) = self.giro.sin_cos();
        let o = self.p - ojo;
        let esc = if self.cria > 0.0 { 0.5 } else { 1.0 } * self.tam;
        let anda = v2(self.v.x, self.v.z).largo().min(2.0) / 2.0;
        if self.mente.fuego > 0.0 { // lenguas chicas repartidas por el contorno, cada una a su ritmo
            let cr = esc / self.tam; let alto = self.alto.min(3.0 * self.tam) * cr; let (fr, at) = (self.punta[0].min(1.0) * 0.85 * cr, self.punta[1].min(1.0) * 0.85 * cr); let lado = (self.alto * 0.16).clamp(0.05, 0.32 * self.tam) * cr;
            for k in 0..9 { let kf = k as f32; let t = tiempo * (7.0 + kf % 3.0) + kf * 2.4 + self.fase; let vive = 0.75 + 0.25 * t.sin();
                let (a, h0) = (kf * TAU / 9.0, [0.0, 0.35, 0.12][k % 3] * alto); let l = v3(a.cos() * lado, h0, if a.sin() > 0.0 { a.sin() * at } else { a.sin() * fr });
                let c = v3(l.x * cg - l.z * sg, l.y, l.x * sg + l.z * cg); let g = kf * 1.3 + self.fase; let d = v3(g.cos(), 0.0, g.sin()); let n = v3(-d.z, 0.4, d.x); let (w, h) = ((alto * 0.16).clamp(0.09, 0.24) * (0.8 + 0.2 * (t * 1.7).cos()), (alto * 0.55).clamp(0.22, 1.0) * vive);
                let v = [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, y): (f32, f32)| VSer { p: o + c + d * (x * w) + v3(0.0, y * h, 0.0), n, c: Color::rgb(255, 245, 230).alfa(1.0), t: [x * 0.5 + 0.5, 1.0 - y, crate::texturas::T::Llama as u32 as f32] });
                s.extend(v); s.extend([v[1], v[0], v[3], v[2]]); }
        }
        let pinta = crate::paquetes::PINTA.read().unwrap(); let e = self.e as u8;
        for (iq, q) in self.modelo.iter().enumerate() {
            let mut pat = self.pelaje(q); let mut div = 1.0; let mut claro = 1.0; let mut color = q.color;
            if let Some(p) = &*pinta { if let Some(k) = p.colores.get(&(e, q.color)) { color = *k; } if let Some(l) = p.piel.get((-pat) as usize - 1).copied().flatten() { pat = l as f32; div = 32.0; claro = 2.0; } }
            let (mut rx, mut ry, mut rz) = (0.0f32, 0.0f32, 0.0f32);
            match q.a {
                Anim::Fijo => {}
                Anim::Pata(_) if self.sentado => rx = 1.45,
                Anim::Pata(f) => rx = (self.paso * 2.0 + f).sin() * 0.65 * (anda * 1.6).min(1.0),
                Anim::Brazo(f) => { rx = (self.paso * 2.0 + f).sin() * 0.55 * (anda * 1.6).min(1.0); if q.piv.x > 0.0 { rx = self.brazo_derecho(rx); } }
                Anim::Cabeza => { let c = self.come * if self.vecino.is_some() { 0.0 } else { 0.9 + 0.1 * (tiempo * 5.0 + self.fase).sin() }; rx = -c + self.mira + (self.fase * 0.7).sin() * 0.05; ry = (self.fase * 0.37).sin() * 0.35 * (1.0 - self.come); }
                Anim::Cola => ry = (tiempo * if self.e == Especie::Quiltro { 14.0 } else { 2.2 } + self.fase).sin() * 0.4,
                Anim::Ala(l) => rz = l * (0.12 + (self.paso * 2.2).sin() * 0.28),
            }
            let ((sx, cx), (sy, cy), (sz, cz)) = (rx.sin_cos(), ry.sin_cos(), rz.sin_cos());
            let gira = |v: Vec3| { let v = v3(v.x * cz - v.y * sz, v.x * sz + v.y * cz, v.z); let v = v3(v.x, v.y * cx - v.z * sx, v.y * sx + v.z * cx); let v = v3(v.x * cy + v.z * sy, v.y, -v.x * sy + v.z * cy); v };
            let mundo = |v: Vec3| { let v = if self.dormido { v3(v.x, -v.z, v.y) } else { v }; v3(v.x * cg - v.z * sg, v.y, v.x * sg + v.z * cg) };
            let (c, h) = (q.c - q.piv, q.t * 0.5);
            let col = Color::hex(color).vec3().mezcla(v3(1.0, 0.25, 0.2), if self.dolor > 0.0 { 0.55 } else { 0.0 }) * (luz * claro);
            for (cara, (n, u, w)) in CARAS3.into_iter().enumerate() {
                let corre = n * (self.sep[iq][cara] as f32 * 0.0022);
                let nn = mundo(gira(n));
                // cada caja lleva píxeles enteros, para que el dibujo calce con sus bordes
                let (du, dw) = ((u.por(q.t).largo() * 20.0).round().max(1.0), (w.por(q.t).largo() * 20.0).round().max(1.0)); let corr = (iq * 13) as f32;
                for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                    let v = c + (n + u * a + w * b).por(h) + corre;
                    // el pelaje se oscurece un poco hacia abajo, para dar volumen
                    let k = 0.86 + 0.14 * (b * 0.5 + 0.5);
                    s.push(VSer { p: o + mundo(gira(v) + q.piv) * esc, n: nn, c: Color::de_vec3(col * k).alfa(foco), t: [(corr + (a * 0.5 + 0.5) * du) / div, (corr + (b * 0.5 + 0.5) * dw) / div, pat] });
                }
            }
        }
    }
}

/// Luz de faroles y lámparas que llega a un lugar, de 0 a 1.
pub fn foco_en(m: &Mundo, p: Vec3) -> f32 {
    let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32); let mut mejor = 0;
    for j in -3..=5i32 { for k in -8..=8i32 { for i in -8..=8i32 { let b = m.leer(x + i, y + j, z + k); if b != AIRE { let l = luz(b) as i32 - i.abs() - j.abs() - k.abs(); if l > mejor { mejor = l; } } } } }
    (mejor as f32 / 14.0).min(1.0).powf(1.3)
}
pub struct Fauna { pub seres: Vec<Ser>, z: Azar, reloj: f32, pub v: Vec<VSer>, /// Lo que lleva cada persona en la mano: dónde va, su giro, qué es y su luz.
    pub manos: Vec<(Mat4, Mat4, Bloque, f32, f32)>, voces: Vec<[Sonido; 3]>, pueblos: std::collections::HashMap<(i32, i32), Vec<bool>>, turno: u32, sig: u32,
    /// Es de noche; hay enemigos (Supervivencia); el jefe de esta dimensión sigue vivo.
    pub noche: bool, pub peligro: bool, pub cuantos: f32, pub jefe_vivo: bool, pub golpes: Vec<(u32, Recibido)>, pub tiros: Vec<Tiro>, pub humos: Vec<Vec3>, pub flechados: Vec<(u32, u32, f32, Vec3)>, /// Otros jugadores, dibujados como personas; y si se pueden pegar entre ellos.
    pub otros: Vec<Ser>, pub pvp: bool, /// Jugadores con trigo en la mano; las pelotas que hay cerca; y dónde estaba cada uno, para saber a qué velocidad viene.
    pub trigo: Vec<Vec3>, pub pelotas: crate::pelotas::Pelotas, /// Los que murieron quemados: qué eran, dónde y lo que dejaron.
    /// Dianas a las que les llegó algo, y qué tan al centro.
    pub dianas: Vec<([i32; 3], i32)>, pub quemados: Vec<(Especie, Vec3, Vec<(Bloque, u16)>)>, pub(crate) antes: Vec<(u32, Vec3, Vec3)>,
    pub huevos: Vec<[i32; 3]>, pub nacidos: Vec<Vec3>, pub(crate) yo: Option<Ser> }
/// Voces grabadas de los animales de campo y de casa. Los silvestres siguen sintetizados.
fn grabada(e: Especie) -> Option<[Sonido; 3]> {
    use crate::sonidos::{grab, tres};
    Some(match e { Especie::Vaca => tres!("vaca"), Especie::Oveja => tres!("oveja"), Especie::Gallina => tres!("gallina"), Especie::Chancho => tres!("chancho"), Especie::Quiltro => [grab!("perro1"), grab!("perro2"), grab!("perro1")], Especie::Gato => [grab!("gato1"), grab!("gato2"), grab!("gato1")], _ => return None })
}
impl Fauna {
    /// Queja al recibir un golpe: su propia voz, más aguda y más fuerte.
    pub fn quejar(&mut self, audio: &Audio, e: Especie, p: Vec3) { let (i, t) = (self.z.entero(0, 3) as usize, self.z.entre(1.12, 1.3)); audio.tocar_en(&self.voces[e as usize][i], Bus::Efectos, 0.7, t, p, 26.0); }
    /// Pone al jugador en escena para verlo desde afuera; `None` en primera persona.
    pub fn verme(&mut self, como: Option<(Vec3, f32, f32, Vec3, f32, bool, f32)>, en_mano: Bloque, golpea: f32, ropa: u16) {
        let Some((p, giro, inc, v, paso, sentado, dolor)) = como else { self.yo = None; return };
        if self.yo.is_none() { let mut s = Ser::con(Especie::Oveja, p, None, None, &mut Azar::nuevo(1), 0); s.e = Especie::Persona; s.modelo = huaso(0); s.desnudo = s.modelo.len(); s.sep = separa(&s.modelo); s.alto = 1.78; s.fase = 0.0; self.yo = Some(s); }
        let s = self.yo.as_mut().unwrap();
        (s.en_mano, s.golpea) = (en_mano, golpea); s.vestir(ropa);
        (s.p, s.giro, s.mira, s.v, s.paso, s.sentado, s.dolor) = (p, giro, inc * 0.7, v, paso, sentado, dolor);
    }
    /// Lo que se manda a un jugador: los seres que tiene cerca.
    pub fn a_red(&self, p: Vec3) -> crate::protocolo::Dice {
        let v = self.seres.iter().filter(|s| (s.p - p).largo() < 84.0 || s.e.jefe()).map(|s| crate::protocolo::DSer { id: s.id, e: s.e as u8, s: s.semilla, vecino: s.vecino.map(|v| (v.pueblo as u8, (v.mujer, (v.oficio.map_or(255, |o| o as u8), v.s)))), p: s.p, v: s.v, giro: s.giro, vida: s.vida,
            marcas: s.dormido as u8 | (s.sentado as u8) << 1 | ((s.cria > 0.0) as u8) << 2 | ((s.dolor > 0.0) as u8) << 3 | (s.dentro as u8) << 4 | ((s.come > 0.0) as u8) << 5 | ((s.amor > 0.0) as u8) << 6 | ((s.mente.fuego > 0.0) as u8) << 7, tam: s.tam }).collect();
        crate::protocolo::Dice::Seres { v, tiros: self.tiros.iter().filter(|t| (t.p - p).largo() < 84.0).map(|t| (t.p, t.clase)).collect() }
    }
    /// Cliente: pone al día los seres con lo que dijo el servidor.
    pub fn de_red(&mut self, v: Vec<crate::protocolo::DSer>, tiros: Vec<(Vec3, u8)>) {
        let hay: std::collections::HashSet<u32> = v.iter().map(|d| d.id).collect();
        self.seres.retain(|s| hay.contains(&s.id));
        for d in v {
            let i = match self.seres.iter().position(|s| s.id == d.id) { Some(i) => i, None => {
                let Some(e) = TODAS.get(d.e as usize) else { continue };
                let vecino = d.vecino.and_then(|(p, (mujer, (o, s)))| Some(Vecino { pueblo: *Pueblo::TODOS.get(p as usize)?, mujer, oficio: Tipo::de(o), s }));
                if (*e == Especie::Persona) != vecino.is_some() { continue; }
                let mut s = Ser::con(*e, d.p, vecino, None, &mut self.z, d.s); s.id = d.id; s.giro = d.giro; self.seres.push(s); self.seres.len() - 1
            } };
            let s = &mut self.seres[i];
            let m = |k: u8| d.marcas >> k & 1 > 0;
            s.va = d.p; s.v = d.v; s.meta = d.giro; s.vida = d.vida; s.dormido = m(0); s.sentado = m(1); s.cria = m(2) as u8 as f32; s.dolor = if m(3) { 0.2 } else { 0.0 }; s.dentro = m(4); s.come = m(5) as u8 as f32; s.amor = m(6) as u8 as f32; s.mente.fuego = m(7) as u8 as f32; if d.tam != s.tam && (0.2..=4.0).contains(&d.tam) { s.crecer(d.tam); }
        }
        self.tiros = tiros.into_iter().map(|(p, clase)| Tiro { p, v: Vec3::CERO, dano: 0.0, clase, vida: 1.0, mio: false, de: 0, causa: "" }).collect();
    }
    /// Cliente: suaviza entre un aviso del servidor y el siguiente.
    pub fn suavizar(&mut self, audio: &Audio, dt: f32) {
        let k = 1.0 - (-13.0 * dt).exp();
        for s in self.seres.iter_mut().chain(&mut self.otros) {
            s.va += s.v * dt * 0.8;
            let d = s.va - s.p;
            let antes = s.p;
            s.p = if d.largo() > 6.0 || s.dormido { s.va } else { s.p + d * k };
            let g = (s.meta - s.giro + PI).rem_euclid(TAU) - PI; s.giro += g * k;
            s.fase += dt; s.paso += v2(s.p.x - antes.x, s.p.z - antes.z).largo().min(1.0) * 3.4 / s.alto.max(0.3).sqrt();
            if s.e.modo() == Modo::Aire { s.paso += dt * 2.0; }
            s.voz -= dt;
            if s.voz < 0.0 && s.vecino.is_none() && s.id < 1 << 31 { s.voz = self.z.entre(7.0, 28.0); audio.tocar_en(&self.voces[s.e as usize][self.z.entero(0, 3) as usize], Bus::Ambiente, 0.5, self.z.entre(0.92, 1.1), s.p, 30.0); }
        }
    }
    /// Los cuerpos no se atraviesan: cuánto empujan los que están encima, como en Minecraft.
    pub fn apreton(&self, p: Vec3) -> Vec3 {
        self.seres.iter().chain(&self.otros).filter(|s| !s.dentro && s.e.modo() != Modo::Aire).fold(Vec3::CERO, |a, s| { let d = v3(p.x - s.p.x, 0.0, p.z - s.p.z); let l = d.largo(); let r = 0.3 + (s.alto * 0.2).clamp(0.12, 0.5); if l > r || (p.y - s.p.y).abs() > s.alto.max(1.0) { a } else { a + if l > 0.01 { d / l } else { v3(0.7, 0.0, 0.7) } * (1.0 - l / r) } })
    }
    /// Pone o mueve a otro jugador.
    pub fn otro(&mut self, d: &crate::protocolo::DOtro) {
        let id = d.id | 1 << 31;
        let i = self.otros.iter().position(|s| s.id == id).unwrap_or_else(|| { let mut s = Ser::con(Especie::Oveja, d.p, None, None, &mut self.z, d.id as u64); s.e = Especie::Persona; s.modelo = huaso(d.id); s.desnudo = s.modelo.len(); s.sep = separa(&s.modelo); s.alto = 1.78; s.id = id; self.otros.push(s); self.otros.len() - 1 });
        let s = &mut self.otros[i];
        let m = |k: u8| d.marcas >> k & 1 > 0;
        s.va = d.p - v3(0.0, if m(1) { 0.24 } else { 0.0 }, 0.0); s.v = d.v; s.meta = d.giro; s.mira = d.inc * 0.7; s.sentado = m(1); s.dormido = m(2); s.dolor = if m(4) { 0.2 } else { 0.0 }; s.vida = d.salud; if d.tam != s.tam && (0.2..=4.0).contains(&d.tam) { s.crecer(d.tam); s.vida = d.salud; } s.dentro = m(6); s.susto = m(0) as u8 as f32; s.en_mano = if crate::muebles::existe(d.mano) { d.mano } else { 0 }; s.vestir(d.ropa); if m(3) && s.golpea >= 1.0 { s.golpea = 0.0; }
        if s.dormido { s.va.y += 0.6; }
    }
    pub fn otro_en_mira(&self, ojo: Vec3, dir: Vec3, max: f32) -> Option<(u32, Vec3, f32)> { self.otros.iter().filter(|s| !s.dentro).filter_map(|s| Solido { min: s.p - v3(0.35, 0.0, 0.35) * s.tam, max: s.p + v3(0.35, 1.85, 0.35) * s.tam }.rayo(ojo, dir).filter(|h| h.0 < max).map(|h| (s.id & !(1 << 31), s.p, h.0))).min_by(|a, b| a.2.total_cmp(&b.2)) }
    /// Grietas del bloque que se está rompiendo: puntos oscuros que avanzan desde el centro de cada cara.
    pub fn grietas(&mut self, ojo: Vec3, lo: Vec3, hi: Vec3, avance: f32) {
        static FISURA: std::sync::LazyLock<Vec<(i32, i32)>> = std::sync::LazyLock::new(|| {
            let mut z = Azar::nuevo(77);
            let mut v: Vec<(i32, i32)> = vec![];
            let mut ramas: Vec<(f32, f32, f32)> = (0..5).map(|k| (8.0, 8.0, k as f32 * TAU / 5.0 + z.entre(-0.4, 0.4))).collect();
            for paso in 0..13 { for k in 0..ramas.len() { let r = &mut ramas[k]; r.2 += z.entre(-0.7, 0.7); r.0 += r.2.cos(); r.1 += r.2.sin(); let q = (r.0 as i32, r.1 as i32); if (0..16).contains(&q.0) && (0..16).contains(&q.1) && !v.contains(&q) { v.push(q); } if paso % 4 == 2 { let r = ramas[k]; let g = r.2 + if z.suerte(0.5) { 1.0 } else { -1.0 }; ramas.push((r.0, r.1, g)); } } }
            v
        });
        // diez etapas, como en Minecraft
        let n = ((avance * 10.0).ceil() / 10.0 * FISURA.len() as f32) as usize;
        let (lo, t) = (lo - ojo, hi - lo);
        let c = Color::hex(0x141210);
        for (n3, u, w) in [(v3(1., 0., 0.), v3(0., 0., -1.), Vec3::ARRIBA), (v3(-1., 0., 0.), v3(0., 0., 1.), Vec3::ARRIBA), (Vec3::ARRIBA, v3(1., 0., 0.), v3(0., 0., -1.)), (v3(0., -1., 0.), v3(1., 0., 0.), v3(0., 0., 1.)), (v3(0., 0., 1.), v3(1., 0., 0.), Vec3::ARRIBA), (v3(0., 0., -1.), v3(-1., 0., 0.), Vec3::ARRIBA)] {
            let cara = lo + t * 0.5 + n3.por(t) * 0.5 + n3 * 0.004;
            if cara.punto(n3) >= 0.0 { continue; } // de espaldas
            for (x, y) in &FISURA[..n.min(FISURA.len())] { for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 1)] { let q = u.por(t) * ((x + a) as f32 / 16.0 - 0.5) + w.por(t) * ((y + b) as f32 / 16.0 - 0.5); self.v.push(VSer { p: cara + q, n: n3, c: c.alfa(0.0), t: [0.0, 0.0, pelo::LISO] }); } }
        }
    }
    pub fn nueva(s: u64) -> Fauna {
        let voces = TODAS.iter().map(|e| { if let Some(v) = grabada(*e) { return v; } let v = (|| { let (hz, fin, largo, ruido) = e.voz(); if hz == 0.0 { return std::sync::Arc::new(vec![0.0; 2]); }
            let r = |t: f32, k: f32| (t, Receta { onda: if hz > 900.0 { Onda::Seno } else { Onda::Sierra }, hz: hz * k, hz_final: fin * k, largo, ruido, corte: (hz * 4.5).min(9000.0), corte_final: (fin * 3.0).min(7000.0), resonancia: 0.35, vibrato: 0.03, volumen: 0.45, env: Envolvente { ataque: 0.02, caida: largo, sosten: 0.5, soltar: largo * 0.4 }, semilla: hz as u64 }.muestras());
            match e { Especie::Chucao => capas(&[r(0.0, 0.8), r(0.3, 1.0), r(0.5, 1.25), r(0.72, 0.9), r(0.95, 0.8)]), Especie::Queltehue | Especie::Quiltro | Especie::Gallina | Especie::Degu => capas(&[r(0.0, 1.0), r(largo + 0.08, 1.06), r(largo * 2.0 + 0.18, 0.97)]), Especie::Loica => capas(&[r(0.0, 1.0), r(0.25, 1.2)]), _ => capas(&[r(0.0, 1.0)]) } })(); [v.clone(), v.clone(), v] }).collect();
        Fauna { seres: vec![], z: Azar::nuevo(s ^ 0xFA), reloj: 0.0, v: vec![], manos: vec![], voces, pueblos: Default::default(), turno: 0, sig: 1, noche: false, peligro: false, cuantos: 1.0, jefe_vivo: true, golpes: vec![], tiros: vec![], humos: vec![], flechados: vec![], otros: vec![], pvp: false, trigo: vec![], pelotas: Default::default(), quemados: vec![], dianas: vec![], antes: vec![], huevos: vec![], nacidos: vec![], yo: None }
    }
    pub(crate) fn id(&mut self) -> u32 { self.sig += 1; self.sig }
    /// `blancos` son los jugadores: cada ser reacciona al más cercano.
    pub fn actualizar(&mut self, m: &Mundo, audio: Option<&Audio>, blancos: &[(u32, Vec3)], dt: f32, max: usize) {
        if blancos.is_empty() { return; }
        let mut z = self.z.clone();
        let cercano = |p: Vec3| blancos.iter().map(|b| b.1).min_by(|a, b| (*a - p).largo().total_cmp(&(*b - p).largo())).unwrap();
        self.antes = blancos.iter().map(|b| { let v = self.antes.iter().find(|a| a.0 == b.0).map_or(Vec3::CERO, |a| { let v = (b.1 - a.1) / dt.max(0.001); if v.largo() > 40.0 { Vec3::CERO } else { a.2 + (v - a.2) * (1.0 - (-14.0 * dt).exp()) } }); (b.0, b.1, v) }).collect();
        let pelotas = self.pelotas.en_juego();
        let pies: Vec<Pateador> = if pelotas.is_empty() { vec![] } else { self.antes.iter().map(|a| Pateador { p: a.1, v: a.2, juega: 0, gente: false }).chain(self.seres.iter().filter(|s| !s.dentro && s.e.modo() != Modo::Aire && pelotas.iter().any(|p| (*p - s.p).largo() < 3.0)).map(|s| Pateador { p: s.p, v: s.v, juega: s.mente.juega, gente: s.vecino.is_some() })).collect() };
        let trigo = std::mem::take(&mut self.trigo);
        let ent = Entorno { pelotas, trigo: &trigo, noche: self.noche, blancos, gente: self.seres.iter().filter(|s| s.vecino.is_some() && !s.dentro).map(|s| s.p).collect(), lanzas: self.seres.iter().filter(|s| s.e == Especie::Lanza).map(|s| s.p).collect() };
        self.pelotas.actualizar(m, &pies, dt);
        for q in &self.pelotas.v { if q.suena > 0.0 { let c = q.b.centro; for d in puelche::circuito::CARAS { let r = 0.3; let p = c + v3(d[0] as f32, d[1] as f32, d[2] as f32) * r; if let Some(x) = diana(m, p) { self.dianas.push(x); } } } }
        self.turno = self.turno.wrapping_add(1);
        for (i, s) in self.seres.iter_mut().enumerate() {
            // a lo lejos basta moverlos un cuadro de cada tres
            let jug = cercano(s.p);
            let d = s.p - jug;
            if d.punto(d) < 40.0 * 40.0 || s.e.jefe() { s.mover(m, &ent, jug, dt, &mut z); } else if (self.turno as usize + i) % 3 == 0 { s.mover(m, &ent, jug, (dt * 3.0).min(0.1), &mut z); }
            s.voz -= dt;
            if s.voz < 0.0 { s.voz = z.entre(7.0, 28.0); if let (None, Some(audio)) = (s.vecino, audio) { audio.tocar_en(&self.voces[s.e as usize][z.entero(0, 3) as usize], Bus::Ambiente, 0.5, z.entre(0.92, 1.1), s.p, if s.e == Especie::Condor { 60.0 } else { 30.0 }); } }
        }
        self.pelear(m, blancos, dt, &mut z);
        // los que no aguantaron el fuego: lo que dejan queda asado
        for i in (0..self.seres.len()).rev() { if let Some(sol) = self.seres[i].mente.cenizas {
            let s = self.seres.swap_remove(i); let mut v = if sol || s.cria > 0.0 || s.e.aguante() == 0 && s.e.fuerza().is_none() { vec![] } else { s.e.botin(&mut z) };
            for q in &mut v { q.0 = match q.0 { CARNE_CRUDA => CARNE_ASADA, POLLO_CRUDO => POLLO_ASADO, b => b }; } v.extend(s.lleva); self.quemados.push((s.e, s.p, v));
        } }
        self.reproducir(blancos[0].1, &mut z, dt);
        self.seres.retain(|s| s.propio || { let d = s.p - cercano(s.p); (s.casa.is_some() || v2(d.x, d.z).largo() < if s.e.fuerza().is_some() && !s.e.jefe() { 64.0 } else { 92.0 }) && s.p.y > 0.0 });
        self.reloj -= dt;
        if self.reloj < 0.0 { self.reloj = 0.35; let b = blancos[self.turno as usize % blancos.len()].1; self.poblar(m, b, blancos, max * blancos.len(), &mut z); self.amenazas(m, b, &mut z); }
        self.z = z;
    }
    pub(crate) fn suelo(m: &Mundo, x: i32, z: i32) -> Option<Vec3> { if !m.cargada(x, z) { return None; } let y = m.superficie(x, z); let b = m.leer(x, y - 1, z); (opaco(b) && !matches!(b, PAJA | TEJA | CALAMINA | TEJUELA | TABLAS_ULMO)).then(|| v3(x as f32 + 0.5, y as f32, z as f32 + 0.5)) }
    /// Suelo a la altura del pueblo, aunque arriba haya un árbol o un alero; si está ocupado, prueba al lado.
    pub(crate) fn vereda(m: &Mundo, x: i32, z: i32, alto: i32) -> Option<Vec3> {
        let libre = |b: Bloque| !solido(b) && !liquido(b);
        [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (2, 0), (0, 2), (-2, 0), (0, -2)].into_iter().find_map(|(i, j)| {
            let (x, z) = (x + i, z + j);
            if !m.cargada(x, z) { return None; }
            (alto - 1..=alto + 3).find(|&y| opaco(m.leer(x, y - 1, z)) && libre(m.leer(x, y, z)) && libre(m.leer(x, y + 1, z))).map(|y| v3(x as f32 + 0.5, y as f32, z as f32 + 0.5))
        })
    }
    /// Puerta y camas de un edificio, leídas del mundo tal como está ahora.
    fn camas(m: &Mundo, a: &crate::aldeas::Aldea, o: &crate::aldeas::Obra) -> Vec<(Vec3, Vec3, f32, Vec3)> {
        use crate::muebles::{self, F, OTRA};
        let (mut puerta, mut v, mut alf) = (None, vec![], None);
        for y in a.y..a.y + 9 { for z in a.z + o.z - 1..=a.z + o.z + o.d { for x in a.x + o.x - 1..=a.x + o.x + o.w {
            let b = m.leer(x, y, z);
            if estado(b) & OTRA > 0 { continue; }
            let q = v3(x as f32 + 0.5, y as f32, z as f32 + 0.5);
            match muebles::familia(b) {
                Some((F::Puerta, _)) if puerta.is_none() => { let f = muebles::frente(estado(b)); puerta = [2, -2].into_iter().map(|k| (v3(q.x + (f[0] * k) as f32, q.y, q.z + (f[2] * k) as f32), v3((-f[0] * k.signum()) as f32, 0.0, (-f[2] * k.signum()) as f32))).find(|(p, _)| { let (i, j) = (p.x.floor() as i32 - a.x, p.z.floor() as i32 - a.z); i < o.x || i >= o.x + o.w || j < o.z || j >= o.z + o.d }); }
                Some((F::Cama, _)) => if let Some(d) = muebles::pareja(b) { let d = v3(d[0] as f32, 0.0, d[2] as f32); v.push((q + d * 0.5, d)); },
                Some((F::Alfombra, _)) if alf.is_none() => alf = Some((q, v3(1.0, 0.0, 0.0))),
                _ => {}
            }
        } } }
        let Some(p) = puerta else { return vec![] };
        // la cabeza va hacia la almohada
        v.into_iter().map(|c| (c, 0.72)).chain(alf.map(|c| (c, 0.20))).map(|((c, d), h)| { let giro = d.x.atan2(-d.z) + PI; let f = v3(-giro.sin(), 0.0, giro.cos()); (p.0, v3(c.x, c.y + h, c.z) - f * 0.86, giro, p.1) }).collect()
    }
    fn poblar(&mut self, m: &Mundo, jug: Vec3, blancos: &[(u32, Vec3)], max: usize, z: &mut Azar) {
        // Vecinos: aparecen todos juntos al acercarse a un pueblo
        let (jx, jz) = (jug.x as i32, jug.z as i32);
        if let Some(a) = m.gen.aldea_cercana(jx, jz, 1).filter(|a| (a.x - jx).abs() < 130 && (a.z - jz).abs() < 130) {
            // Cada edificio trae a su gente cuando queda cerca, y la guarda al alejarse: siempre es la misma.
            let k = (a.x, a.z);
            let mut puestas = self.pueblos.remove(&k).unwrap_or_else(|| vec![false; a.obras.len()]);
            let antes = self.seres.len();
                let mut poner = |v: &mut Vec<Ser>, az: &mut Azar, i: usize, e: Especie, x: i32, zz: i32, oficio: Option<Tipo>, vec: bool| { let cuico = a.obras[i].tipo == Tipo::Mansion; let de_aqui = crate::vecinos::originario(a.zona, a.altiplano); let pueblo = if cuico { Pueblo::Cuico } else if matches!(oficio, Some(Tipo::Iglesia | Tipo::Municipalidad | Tipo::Carabineros | Tipo::Bomberos | Tipo::Liceo | Tipo::Posta)) { de_aqui } else { crate::vecinos::origen(a.zona, a.altiplano, az) }; if let Some(p) = Self::vereda(m, a.x + x, a.z + zz, a.y) { let ve = vec.then(|| Vecino { pueblo, mujer: az.suerte(0.5), oficio, s: az.u64() >> 6 }); let mut s = Ser::nuevo(e, p, ve, Some(p), z); s.obra = (k.0, k.1, i); v.push(s); } };
                for (i, o) in a.obras.iter().enumerate() {
                    let (cx, cz) = (a.x + o.x + o.w / 2, a.z + o.z + o.d / 2);
                    let d = blancos.iter().map(|b| v2(cx as f32 - b.1.x, cz as f32 - b.1.z).largo()).fold(f32::MAX, f32::min);
                    if puestas[i] { continue; }
                    if d > 72.0 || !m.cargada(a.x + o.x - 1, a.z + o.z - 1) || !m.cargada(a.x + o.x + o.w, a.z + o.z + o.d) { continue; }
                    puestas[i] = true;
                    let mut az = Azar::nuevo(hash2(m.gen.semilla ^ 7 ^ ((i as u64) << 40), a.x, a.z));
                    let (fx, fz) = (o.x + o.w / 2, o.z - 1);
                    match o.tipo {
                        Tipo::Carabineros => for k in 0..3 { poner(&mut self.seres, &mut az, i, Especie::Persona, fx - 2 + k * 2, fz - (k % 2), Some(o.tipo), true); },
                        Tipo::Iglesia | Tipo::Bomberos | Tipo::Liceo | Tipo::Posta | Tipo::Almacen | Tipo::Municipalidad | Tipo::Garita => poner(&mut self.seres, &mut az, i, Especie::Persona, fx, fz, Some(o.tipo), true),
                        Tipo::Mansion => { for dx in [4, 8, o.w - 5] { poner(&mut self.seres, &mut az, i, Especie::Persona, o.x + dx, o.z - 4, None, true); } poner(&mut self.seres, &mut az, i, Especie::Gato, fx + 3, o.z - 3, None, false); }
                        Tipo::Plaza => { for (dx, dz) in [(3, 4), (o.w - 4, 5), (4, o.d - 5), (o.w - 5, o.d - 4), (2, o.d / 2 + 3), (o.w - 3, o.d / 2 - 4)] { poner(&mut self.seres, &mut az, i, Especie::Persona, o.x + dx, o.z + dz, None, true); } poner(&mut self.seres, &mut az, i, Especie::Quiltro, o.x + 6, o.z + 3, None, false); }
                        Tipo::Huerta if o.d > 4 => { poner(&mut self.seres, &mut az, i, Especie::Persona, o.x + 3, o.z + 6, None, true); poner(&mut self.seres, &mut az, i, Especie::Gallina, fx, fz, None, false); poner(&mut self.seres, &mut az, i, Especie::Gallina, fx + 1, fz, None, false); }
                        Tipo::Corral => for k in 0..5 { poner(&mut self.seres, &mut az, i, match (a.zona, k) { (Zona::Norte, _) => Especie::Llama, (_, 3) => Especie::Vaca, (_, 4) => Especie::Chancho, _ => Especie::Oveja }, o.x + 4 + k * 2, o.z + 3 + k % 3, None, false); },
                        Tipo::Cancha => {
                            let c = v3((a.x + o.x + (o.w - 1) / 2) as f32 + 1.0, a.y as f32 + 1.0, (a.z + o.z + (o.d - 1) / 2) as f32 + 0.5);
                            let desde = self.seres.len();
                            for k in 0..4 { poner(&mut self.seres, &mut az, i, Especie::Persona, fx - 3 + k * 2, o.z + o.d / 2 + [-4, 3, 5, -3][k as usize], None, true); }
                            for (k, s) in self.seres[desde..].iter_mut().enumerate() { s.mente.juega = 1 + (k % 2) as u8; }
                            let obra = (k.0, k.1, i);
                            self.pelotas.poner(c + v3(0.0, 0.3, 0.0), Some(crate::pelotas::Cancha { centro: c, arcos: [v3(c.x, c.y, (a.z + o.z) as f32 + 1.5), v3(c.x, c.y, (a.z + o.z + o.d) as f32 - 1.5)], obra }));
                        }
                        Tipo::Estacion => for k in 0..2 { poner(&mut self.seres, &mut az, i, Especie::Persona, fx - 1 + k * 3, o.z + o.d / 2, None, true); },
                        // dos de cada tres casas tienen a alguien afuera; en el centro la entrada da al oriente
                        Tipo::Casa | Tipo::Palafito if o.s % 3 != 0 => { let (x, zz) = if o.tipo == Tipo::Palafito || a.zona == Zona::Centro { (o.x + o.w + 1, o.z + o.d / 2) } else { (fx, fz - 1) }; poner(&mut self.seres, &mut az, i, Especie::Persona, x, zz, None, true); }
                        Tipo::Casa if o.s % 5 == 0 => poner(&mut self.seres, &mut az, i, if o.s % 2 == 0 { Especie::Gato } else { Especie::Quiltro }, fx, fz, None, false),
                        _ => {}
                    }
                }
            // a cada vecino nuevo le toca su casa, o la primera cama libre del pueblo
            if self.seres.len() > antes || (self.turno % 64 < 8 && self.seres.iter().any(|s| s.vecino.is_some() && s.cama.is_none() && s.obra.0 == k.0 && s.obra.1 == k.1)) {
                let mut libres: Vec<(usize, (Vec3, Vec3, f32, Vec3))> = a.obras.iter().enumerate().filter(|(_, o)| matches!(o.tipo, Tipo::Casa | Tipo::Palafito | Tipo::Mansion) && m.cargada(a.x + o.x - 1, a.z + o.z - 1) && m.cargada(a.x + o.x + o.w, a.z + o.z + o.d)).flat_map(|(i, o)| Self::camas(m, &a, o).into_iter().map(move |c| (i, c))).filter(|c| !self.seres.iter().any(|s| s.cama.is_some_and(|q| (q.1 - c.1.1).largo() < 0.3))).collect();
                for s in self.seres.iter_mut().filter(|s| s.cama.is_none() && (s.obra.0, s.obra.1) == k) {
                    let Some(v) = s.vecino.filter(|v| !matches!(v.oficio, Some(Tipo::Carabineros | Tipo::Garita))) else { continue };
                    // los del condominio duermen en el condominio, y el resto en el pueblo
                    let rico = |i: usize| a.obras[i].tipo == Tipo::Mansion;
                    let j = libres.iter().position(|c| c.0 == s.obra.2).or_else(|| libres.iter().enumerate().filter(|(_, c)| rico(c.0) == (v.pueblo == Pueblo::Cuico)).min_by(|x, y| (x.1.1.0 - s.p).largo().total_cmp(&(y.1.1.0 - s.p).largo())).map(|q| q.0));
                    if let Some(j) = j { let c = libres.swap_remove(j).1; s.frente = c.3; s.cama = Some((c.0, c.1, c.2)); s.dentro = self.noche && s.id == 0; }
                }
            }
            self.pueblos.insert(k, puestas);
        }
        // los edificios que quedaron lejos de todos guardan a su gente
        for (k, puestas) in &mut self.pueblos { let Some(a) = m.gen.aldea_cercana(k.0, k.1, 0) else { continue }; for (i, o) in a.obras.iter().enumerate() { if puestas[i] && blancos.iter().all(|b| v2((a.x + o.x + o.w / 2) as f32 - b.1.x, (a.z + o.z + o.d / 2) as f32 - b.1.z).largo() > 104.0) { puestas[i] = false; self.seres.retain(|s| s.casa.is_none() || s.obra != (k.0, k.1, i)); self.pelotas.v.retain(|q| q.cancha.is_none_or(|c| c.obra != (k.0, k.1, i))); } } }
        self.pueblos.retain(|_, p| p.iter().any(|p| *p));
        for i in 0..self.seres.len() { if self.seres[i].id == 0 { self.seres[i].id = self.id(); } }
        let salvajes = self.seres.iter().filter(|s| s.casa.is_none() && !s.propio && s.e.fuerza().is_none()).count();
        if salvajes >= max { return; }
        let (a, r) = (z.entre(0.0, TAU), z.entre(24.0, 62.0));
        let (x, zz) = (jx + (a.cos() * r) as i32, jz + (a.sin() * r) as i32);
        let Some(p) = Self::suelo(m, x, zz) else { return };
        if m.gen.aldea_cercana(x, zz, 1).is_some_and(|a| a.contiene(x, zz)) { return; }
        let b = m.bioma(x, zz);
        let v: Vec<Especie> = TODAS.iter().copied().filter(|e| e.vive_en(b)).collect();
        if v.is_empty() { return; }
        let e = v[z.entero(0, v.len() as i32) as usize];
        if self.seres.iter().filter(|s| s.e == e).count() as i32 >= e.grupo() * 2 || (e.modo() == Modo::Costa && p.y > MAR as f32 + 4.0) { return; }
        for _ in 0..z.entero(1, e.grupo() + 1) {
            let q = if e.modo() == Modo::Aire { Some(p + v3(0.0, 26.0, 0.0)) } else { Self::suelo(m, x + z.entero(-4, 5), zz + z.entero(-4, 5)) };
            if let Some(q) = q { if (q.y - p.y).abs() < 30.0 { let s = Ser::nuevo(e, q, None, None, z); self.seres.push(s); } }
        }
    }
    /// Los animales con cariño se buscan; si se encuentran, nace una cría. Las gallinas ponen huevos.
    fn reproducir(&mut self, jug: Vec3, z: &mut Azar, dt: f32) {
        for s in &mut self.seres { if s.e == Especie::Gallina && s.cria <= 0.0 { s.da += dt; if s.da > 150.0 { s.da = -z.entre(0.0, 90.0); let d = s.p - jug; if d.punto(d) < 60.0 * 60.0 { self.huevos.push([s.p.x.floor() as i32, s.p.y.floor() as i32, s.p.z.floor() as i32]); } } } }
        let v: Vec<usize> = (0..self.seres.len()).filter(|i| self.seres[*i].amor > 0.0).collect();
        for (n, &i) in v.iter().enumerate() { for &j in &v[n + 1..] {
            let (a, b) = (&self.seres[i], &self.seres[j]);
            if a.e != b.e || a.amor <= 0.0 || b.amor <= 0.0 { continue; }
            let d = b.p - a.p;
            let l = v2(d.x, d.z).largo();
            if l < 1.6 && d.y.abs() < 2.0 {
                let mut s = Ser::nuevo(a.e, (a.p + b.p) * 0.5, None, None, z);
                s.cria = 300.0; s.propio = true;
                for k in [i, j] { self.seres[k].amor = 0.0; self.seres[k].descanso = 150.0; }
                self.nacidos.push(s.p); self.seres.push(s);
            } else if l < 12.0 { for (k, d) in [(i, d), (j, -d)] { let s = &mut self.seres[k]; s.meta = d.x.atan2(-d.z); s.anda = true; s.reloj = 0.6; s.come = 0.0; } }
        } }
    }
    /// Animal o vecino más cercano en la mira, con su distancia.
    pub fn en_mira(&self, ojo: Vec3, dir: Vec3, max: f32) -> Option<(usize, f32)> {
        self.seres.iter().enumerate().filter_map(|(i, s)| { let k = if s.cria > 0.0 { 0.5 } else { 1.0 }; let r = (s.alto * 0.32).clamp(0.22, if s.e.jefe() { 1.3 } else { 0.6 }); let r = if s.tam == 1.0 { r } else { (s.alto * 0.32).max(0.15) }; Solido { min: s.p - v3(r, 0.0, r), max: s.p + v3(r, s.alto * k + 0.1, r) }.rayo(ojo, dir).filter(|h| h.0 < max).map(|h| (i, h.0)) }).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Pegarle a un animal de granja. Devuelve lo que suelta si muere, o un aviso.
    pub fn golpear(&mut self, i: usize, dir: Vec3, dano: f32, empuje: f32) -> Result<Option<Vec<(Bloque, u16)>>, String> {
        let s = &mut self.seres[i];
        if s.dormido { return Err("Shhh, está durmiendo".into()); }
        if let Some(v) = s.vecino { return Err(if v.pueblo == Pueblo::Cuico { format!("{}: «¡¿Tú sabes quién es mi papá?!»", v.nombre()) } else { "¡Oiga, tranquilo! Somos vecinos".into() }); }
        let bravo = s.e.fuerza().is_some();
        if !bravo { s.corre = 3.0; s.meta = dir.x.atan2(-dir.z); s.anda = true; s.reloj = 2.5; }
        if s.e.aguante() == 0 && !bravo { return Err(if matches!(s.e, Especie::Quiltro | Especie::Gato) { format!("{}: no le pegues, solo quiere compañía", s.e.nombre()) } else { format!("{}: especie silvestre, déjala en paz", s.e.nombre()) }); }
        // medio segundo sin poder recibir otro golpe, y un empujón, como en Minecraft
        if s.dolor > 0.02 { return Ok(None); }
        s.vida -= dano; s.dolor = 0.5; s.mente.alerta = 12.0; if s.e == Especie::Lanza && s.vida < 8.0 { s.corre = 7.0; }
        if !s.e.jefe() { let d = v3(dir.x, 0.0, dir.z); let d = if d.largo() > 0.01 { d.unitario() } else { d }; s.v = v3(s.v.x * 0.5 + d.x * 8.0 * empuje, 7.2, s.v.z * 0.5 + d.z * 8.0 * empuje); }
        if s.vida > 0.0 { return Ok(None); }
        let s = self.seres.swap_remove(i);
        let mut z = self.z.clone();
        let mut v = if s.cria > 0.0 { vec![] } else { s.e.botin(&mut z) };
        v.extend(s.lleva); self.z = z;
        Ok(Some(v))
    }
    /// Conversar con un vecino: nombre y frase.
    pub fn hablar(&self, i: usize, n: u32) -> Option<String> { if self.seres[i].dormido { return Some("Zzz…".into()); } if self.seres[i].enojo && n % 2 == 0 { return Some(format!("{}: «¡Oye! ¿Y mi cama?»", self.seres[i].vecino?.nombre())); } self.seres[i].vecino.map(|v| format!("{}: «{}»", v.nombre(), v.frase(n))) }
    /// Usar algo con un animal: trigo para encariñarlo; sin trigo, esquilar u ordeñar. (se gastó el trigo, lo que dio, aviso)
    pub fn tratar(&mut self, i: usize, mano: Option<Bloque>) -> Option<(bool, Option<(Bloque, u16)>, String)> {
        let s = &mut self.seres[i];
        if s.e.aguante() == 0 || matches!(s.e, Especie::Alicanto | Especie::Carbunclo) { return None; }
        let n = s.e.nombre();
        if mano == Some(TRIGO) {
            s.propio = true; s.casa = None;
            if s.cria > 0.0 { s.cria = (s.cria - 60.0).max(0.1); return Some((true, None, "La cría comió y crece más rápido".into())); }
            if s.descanso > 0.0 { return Some((false, None, format!("{n}: está descansando, espera un poco"))); }
            s.amor = 25.0; s.vida = s.e.aguante() as f32;
            return Some((true, None, format!("{n}: contenta con el trigo. Dale también a otra para que críen")));
        }
        if s.cria > 0.0 { return None; }
        let (q, espera, t) = match s.e { Especie::Oveja | Especie::Llama => ((LANA, 2), 180.0, "Esquilaste"), Especie::Vaca => ((LECHE, 1), 90.0, "Ordeñaste"), _ => return None };
        if s.da > 0.0 { return Some((false, None, format!("{n}: todavía no tiene más, vuelve en un rato"))); }
        s.da = espera; s.propio = true; s.casa = None;
        Some((false, Some(q), format!("{t}: {}", def(q.0).nombre)))
    }
    /// Hace aparecer a alguien donde se usa su huevo. Los animales quedan como propios, para que no se vayan.
    pub fn criar(&mut self, e: Especie, p: Vec3, zona: Zona, altiplano: bool) {
        let mut z = self.z.clone();
        let vecino = (e == Especie::Persona).then(|| Vecino { pueblo: crate::vecinos::origen(zona, altiplano, &mut z), mujer: z.suerte(0.5), oficio: None, s: z.u64() });
        let mut s = Ser::nuevo(e, p, vecino, vecino.map(|_| p), &mut z);
        // donde no hay enemigos por su cuenta (modo Libre, pacífico), los que alguien llama se quedan
        s.propio = vecino.is_none() && (e.fuerza().is_none() || (!self.peligro && !e.jefe())); s.id = self.id(); self.seres.push(s); self.z = z;
    }
    pub fn a_texto(&self) -> String { self.seres.iter().filter(|s| s.propio).map(|s| format!("{},{:.2},{:.2},{:.2},{:.0},{},{}\n", TODAS.iter().position(|e| *e == s.e).unwrap(), s.p.x, s.p.y, s.p.z, s.cria, s.semilla, s.tam)).collect() }
    pub fn de_texto(&mut self, t: &str) {
        for l in t.lines().take(200) {
            let v: Vec<&str> = l.split(',').collect();
            // en la 0.8.0 la pelota se guardaba aquí
            if v[0] == "46" { if let [Ok(x), Ok(y), Ok(z)] = [1, 2, 3].map(|i| v.get(i).unwrap_or(&"").parse::<f32>()) { self.pelotas.poner(v3(x, y, z), None); } continue; }
            let (Some(e), Some(p), Some(s)) = (v.first().and_then(|e| e.parse().ok()).and_then(|e: usize| TODAS.get(e)), (|| Some(v3(v.get(1)?.parse().ok()?, v.get(2)?.parse().ok()?, v.get(3)?.parse().ok()?)))(), v.get(5).and_then(|s| s.parse().ok())) else { continue };
            if e.fuerza().is_some() || *e == Especie::Persona || !(p.x + p.y + p.z).is_finite() { continue; }
            let mut s = Ser::con(*e, p, None, None, &mut self.z, s);
            s.propio = true; s.cria = v[4].parse().unwrap_or(0.0); if let Some(t) = v.get(6).and_then(|t| t.parse::<f32>().ok()).filter(|t| crate::escala::TAMANOS.contains(t)) { s.crecer(t); } self.seres.push(s);
        }
    }
    /// Junta los modelos visibles en un solo búfer.
    pub fn armar(&mut self, m: &Mundo, cam: &Camara, aspecto: f32, tiempo: f32) {
        self.v.clear(); self.manos.clear();
        // la luz de faroles y lámparas que le llega a cada uno: se mide por turnos
        self.turno = self.turno.wrapping_add(1);
        for (i, s) in self.seres.iter_mut().chain(&mut self.otros).chain(&mut self.yo).enumerate() {
            if (s.foco >= 0.0 && (self.turno as usize + i) % 24 != 0) || (s.p - cam.ojo).largo() > 60.0 { continue; }
            s.foco = foco_en(m, s.p + v3(0.0, 0.9, 0.0));
        }
        let fr = Frustum::de(&cam.matriz_local(aspecto));
        for s in self.seres.iter().chain(&self.otros).chain(&self.yo) {
            let o = s.p - cam.ojo;
            let r = if s.e == Especie::Condor { 2.0 } else if matches!(s.e, Especie::CaiCai | Especie::Piuchen) { 11.0 } else { s.alto * 0.9 };
            if (s.id >> 31 > 0 && (s.p - cam.ojo + v3(0.0, 1.5, 0.0)).largo() < 0.75) || o.largo() > 85.0 || !fr.toca_caja(o - v3(r, 0.2, r), o + v3(r, s.alto + 0.3, r)) { continue; }
            let (x, y, z) = (s.p.x.floor() as i32, (s.p.y + s.alto) as i32, s.p.z.floor() as i32);
            let techo = (y + 1..y + 14).any(|y| opaco(m.leer(x, y, z)));
            // las criaturas de fuego brillan solas
            s.dibujar(&mut self.v, cam.ojo, if techo && s.foco < 0.1 { 0.6 } else { 1.0 }, if matches!(s.e, Especie::Anchimallen | Especie::Cherufe | Especie::Alicanto | Especie::Carbunclo | Especie::Anima) || s.mente.fuego > 0.0 { 1.0 } else { s.foco }, tiempo);
            if s.en_mano != 0 && !s.dormido { let (a, g) = s.mano(o); self.manos.push((a, g, s.en_mano, if techo && s.foco < 0.1 { 0.6 } else { 1.0 }, s.foco)); }
        }
        self.pelotas.dibujar(m, cam.ojo, &fr, self.turno, &mut self.v);
        for t in &self.tiros {
            let o = t.p - cam.ojo;
            let (r, c) = [(0.24, 0xff8a20), (0.24, 0x5ac0e8), (0.11, 0x8b8f96), (0.28, 0xb45cff)][t.clase as usize % 4];
            let c = Color::de_vec3(Color::hex(c).vec3() * if matches!(t.clase, 0 | 3) { 1.6 } else { 1.0 });
            for (n, u, w) in [(v3(1., 0., 0.), v3(0., 0., -1.), Vec3::ARRIBA), (v3(-1., 0., 0.), v3(0., 0., 1.), Vec3::ARRIBA), (Vec3::ARRIBA, v3(1., 0., 0.), v3(0., 0., -1.)), (v3(0., -1., 0.), v3(1., 0., 0.), v3(0., 0., 1.)), (v3(0., 0., 1.), v3(1., 0., 0.), Vec3::ARRIBA), (v3(0., 0., -1.), v3(-1., 0., 0.), Vec3::ARRIBA)] { for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { self.v.push(VSer { p: o + (n + u * a + w * b) * r, n, c, t: [a * 4.0 + 4.0, b * 4.0 + 4.0, if t.clase == 2 { pelo::PIEL } else { pelo::PLUMA }] }); } }
        }
    }
    /// A quién se está mirando: nombre y descripción.
    pub fn mirado(&self, ojo: Vec3, dir: Vec3, max: f32) -> Option<(String, String)> {
        let s = self.seres.iter().filter_map(|s| {
            let c = s.p + v3(0.0, s.alto * 0.55, 0.0) - ojo;
            let t = c.punto(dir);
            let lim = if s.e == Especie::Condor { 60.0 } else { max };
            (t > 0.0 && t < lim && (c - dir * t).largo() < s.alto * 0.5 + 0.12 + t * 0.02).then_some((t, s))
        }).min_by(|a, b| a.0.total_cmp(&b.0))?.1;
        Some(match &s.vecino { Some(v) => (format!("{}, {}", v.nombre(), v.oficio()), v.saludo()), None => (if s.cria > 0.0 { format!("Cría de {}", s.e.nombre().to_lowercase()) } else { s.e.nombre().into() }, if s.amor > 0.0 { "Busca pareja".into() } else { s.e.dato().into() }) })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn criar_cazar_y_guardar() {
        let mut f = Fauna::nueva(3);
        let mut z = Azar::nuevo(1);
        for x in [0.0, 1.0] { f.seres.push(Ser::nuevo(Especie::Oveja, v3(x, 0.0, 0.0), None, None, &mut z)); }
        f.seres[1].dolor = 0.0;
        f.seres.push(Ser::nuevo(Especie::Huemul, v3(5.0, 0.0, 0.0), None, None, &mut z));
        assert!(f.golpear(2, v3(1.0, 0.0, 0.0), 1.0, 1.0).is_err() && f.seres.len() == 3); // lo silvestre no se caza
        assert_eq!(f.tratar(0, None).unwrap().1, Some((LANA, 2)));
        assert!(f.tratar(0, None).unwrap().1.is_none());
        assert!(f.tratar(0, Some(TRIGO)).unwrap().0 && f.tratar(1, Some(TRIGO)).unwrap().0);
        f.reproducir(Vec3::CERO, &mut z, 0.1);
        assert!(f.seres.len() == 4 && f.seres[3].cria > 0.0 && f.nacidos.len() == 1);
        assert!(!f.tratar(0, Some(TRIGO)).unwrap().0); // necesita descansar
        let t = f.a_texto(); let mut g = Fauna::nueva(9); g.de_texto(&t); g.de_texto("mal,1\n99,1,1,1,1,1\n");
        assert_eq!(g.a_texto(), t); assert_eq!(g.seres.len(), 3);
        assert!(matches!(f.golpear(1, Vec3::CERO, 5.0, 1.0), Ok(None)) && matches!(f.golpear(1, Vec3::CERO, 5.0, 1.0), Ok(None))); // el segundo cae en el medio segundo de gracia
        f.seres[1].dolor = 0.0;
        assert_eq!(f.golpear(1, Vec3::CERO, 5.0, 1.0).unwrap().unwrap(), vec![(CARNE_CRUDA, 2), (LANA, 1)]);
    }
    #[test]
    fn todos_los_modelos_son_sanos_y_cada_bioma_tiene_fauna() {
        let mut z = Azar::nuevo(1);
        for e in TODAS { for k in 0..12u64 {
            let ve = (*e == Especie::Persona).then(|| Vecino { pueblo: [Pueblo::Aymara, Pueblo::Lickanantay, Pueblo::Mapuche, Pueblo::Aonikenk][k as usize % 4], mujer: k % 2 == 0, oficio: if k > 7 { Some(Tipo::Bomberos) } else { None }, s: z.u64() });
            let s = Ser::nuevo(*e, Vec3::CERO, ve, None, &mut z);
            let mut v = vec![]; s.dibujar(&mut v, Vec3::CERO, 1.0, 0.0, 0.0);
            assert!(v.len() > 100 && v.len() < if e.jefe() { 3000 } else { 1400 } && v.iter().all(|q| q.p.largo() < if e.jefe() { 13.0 } else { 2.7 } && q.p.y > -0.35), "{e:?} {}", v.len());
            for c in v.chunks(4) { assert!((c[1].p - c[0].p).cruz(c[2].p - c[0].p).punto(c[0].n) > -1e-6, "{e:?} cara al revés"); }
        } }
        use Bioma::*;
        for b in [Playa, Pradera, DesiertoFlorido, Salar, SelvaValdiviana, BosqueDeLengas, Araucania, Estepa, PatagoniaNevada, Cordillera, Volcan, DesiertoAtacama, Altiplano, MatorralCentral, ValleCentral, Chiloe, Arrayanes, CampoDeHielo] { assert!(TODAS.iter().any(|e| e.vive_en(b)), "{b:?} sin animales"); }
    }
}
