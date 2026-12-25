//! Catálogo de bloques: nombre, texturas, luz, dureza y sonido.
use crate::{muebles::{self, FAMILIAS, F}, texturas::T};
use std::sync::LazyLock;

/// 11 bits de tipo y 5 de estado (giro, abierto, mitad…). Los bloques comunes tienen estado 0.
pub type Bloque = u16;
pub const TIPOS: usize = 2048;
pub const fn tipo(b: Bloque) -> Bloque { b & 2047 }
pub const fn estado(b: Bloque) -> u16 { b >> 11 }
pub const fn con_estado(b: Bloque, e: u16) -> Bloque { tipo(b) | e << 11 }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Figura { Nada, Cubo, Hoja, Vidrio, Agua, Lava, Planta, Placa, /// Hecho de cajas: ver `muebles.rs`.
    Mueble }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Material { Tierra, Piedra, Madera, Hojas, Arena, Nieve, Vidrio, Metal }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Grupo { Terreno, Madera, Construccion, Naturaleza, Muebles, Comida, Herramientas, Seres, Oculto, Cobre }

#[derive(Clone, Copy)]
pub struct Def { pub nombre: &'static str, pub arriba: T, pub lado: T, pub abajo: T, pub forma: Figura, pub luz: u8, pub dureza: f32, pub mat: Material, pub grupo: Grupo, pub tinte: bool }

/// ¿Se puede dejar puesto en el mundo? La comida, la lana y el cuero no: son cosas para llevar.
pub fn se_coloca(b: Bloque) -> bool { let d = def(b); !matches!(d.grupo, Grupo::Herramientas | Grupo::Seres) && !(d.forma == Figura::Planta && (d.grupo == Grupo::Comida || matches!(b, LANA | CUERO))) }
macro_rules! bloques { ($($c:ident $nombre:literal $a:ident $l:ident $b:ident $f:ident $luz:literal $dur:literal $m:ident $g:ident $t:literal;)+) => {
    #[allow(non_camel_case_types, clippy::upper_case_acronyms)]
    #[allow(dead_code)]
    #[repr(u16)] enum Orden { $($c),+ }
    $(#[allow(dead_code)] pub const $c: Bloque = Orden::$c as u16;)+
    pub static SIMPLES: &[Def] = &[$(Def { nombre: $nombre, arriba: T::$a, lado: T::$l, abajo: T::$b, forma: Figura::$f, luz: $luz, dureza: $dur, mat: Material::$m, grupo: Grupo::$g, tinte: $t }),+];
} }
bloques! {
    AIRE "Aire" Tierra Tierra Tierra Nada 0 0.0 Tierra Oculto false;
    PASTO "Pradera" PastoArriba PastoLado Tierra Cubo 0 0.5 Tierra Terreno true;
    TIERRA "Tierra" Tierra Tierra Tierra Cubo 0 0.45 Tierra Terreno false;
    ROCA "Roca andina" Roca Roca Roca Cubo 0 1.4 Piedra Terreno false;
    BOLONES "Bolones de río" Bolones Bolones Bolones Cubo 0 1.3 Piedra Terreno false;
    ARENA "Arena" Arena Arena Arena Cubo 0 0.4 Arena Terreno false;
    RIPIO "Ripio" Ripio Ripio Ripio Cubo 0 0.5 Arena Terreno false;
    NIEVE "Nieve" Nieve Nieve Nieve Cubo 0 0.3 Nieve Terreno false;
    HIELO "Hielo glaciar" Hielo Hielo Hielo Cubo 0 0.5 Vidrio Terreno false;
    AGUA "Agua" Agua Agua Agua Agua 0 0.0 Tierra Oculto false;
    SAL "Costra de sal" Sal Sal Sal Cubo 0 0.6 Arena Terreno false;
    BASALTO "Basalto" BasaltoArriba BasaltoLado BasaltoArriba Cubo 0 1.6 Piedra Terreno false;
    CENIZA "Ceniza volcánica" Ceniza Ceniza Ceniza Cubo 0 0.4 Arena Terreno false;
    GREDA "Greda roja" Greda Greda Greda Cubo 0 0.8 Piedra Terreno false;
    GREDA_CLARA "Greda clara" GredaClara GredaClara GredaClara Cubo 0 0.8 Piedra Terreno false;
    ARDIENTE "Roca ardiente" Ardiente Ardiente Ardiente Cubo 14 1.6 Piedra Terreno false;
    CIMIENTO "Raíz del mundo" Cimiento Cimiento Cimiento Cubo 0 -1.0 Piedra Oculto false;
    MUSGO "Musgo" Musgo Musgo Musgo Cubo 0 0.3 Hojas Terreno false;
    VETA_CARBON "Veta de carbón" VetaCarbon VetaCarbon VetaCarbon Cubo 0 1.6 Piedra Terreno false;
    VETA_COBRE "Veta de cobre" VetaCobre VetaCobre VetaCobre Cubo 0 1.8 Piedra Terreno false;
    VETA_LAPIS "Veta de lapislázuli" VetaLapis VetaLapis VetaLapis Cubo 0 2.0 Piedra Terreno false;
    CRISTAL "Cristal de litio" Cristal Cristal Cristal Cubo 11 1.0 Vidrio Naturaleza false;
    TRONCO_ARAUCARIA "Tronco de araucaria" CorteAraucaria TroncoAraucaria CorteAraucaria Cubo 0 1.0 Madera Madera false;
    TRONCO_LENGA "Tronco de lenga" CorteLenga TroncoLenga CorteLenga Cubo 0 1.0 Madera Madera false;
    TRONCO_ULMO "Tronco de ulmo" CorteUlmo TroncoUlmo CorteUlmo Cubo 0 1.0 Madera Madera false;
    TRONCO_ALERCE "Tronco de alerce" CorteAlerce TroncoAlerce CorteAlerce Cubo 0 1.1 Madera Madera false;
    HOJAS_ARAUCARIA "Ramas de araucaria" HojasAraucaria HojasAraucaria HojasAraucaria Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_LENGA "Hojas de lenga" HojasLenga HojasLenga HojasLenga Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_COIHUE "Hojas de lenga dorada" HojasDoradas HojasDoradas HojasDoradas Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_ULMO "Hojas de ulmo" HojasUlmo HojasUlmo HojasUlmo Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_FLOR "Ulmo florido" HojasFlor HojasFlor HojasFlor Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_ALERCE "Hojas de alerce" HojasAlerce HojasAlerce HojasAlerce Hoja 0 0.2 Hojas Naturaleza false;
    TABLAS_ARAUCARIA "Tablas de araucaria" TablasAraucaria TablasAraucaria TablasAraucaria Cubo 0 0.8 Madera Madera false;
    TABLAS_LENGA "Tablas de lenga" TablasLenga TablasLenga TablasLenga Cubo 0 0.8 Madera Madera false;
    TABLAS_ULMO "Tablas de ulmo" TablasUlmo TablasUlmo TablasUlmo Cubo 0 0.8 Madera Madera false;
    TABLAS_ALERCE "Tablas de alerce" TablasAlerce TablasAlerce TablasAlerce Cubo 0 0.8 Madera Madera false;
    TEJUELA "Tejuela chilota" Tejuela Tejuela Tejuela Cubo 0 0.8 Madera Construccion false;
    TEJUELA_AZUL "Tejuela azul" TejuelaAzul TejuelaAzul TejuelaAzul Cubo 0 0.8 Madera Construccion false;
    ADOBE "Adobe" Adobe Adobe Adobe Cubo 0 0.9 Tierra Construccion false;
    LADRILLO "Ladrillo" Ladrillo Ladrillo Ladrillo Cubo 0 1.3 Piedra Construccion false;
    SILLAR "Piedra labrada" Sillar Sillar Sillar Cubo 0 1.4 Piedra Construccion false;
    BALDOSA "Baldosa" Baldosa Baldosa Baldosa Cubo 0 1.2 Piedra Construccion false;
    VIDRIO "Vidrio" Vidrio Vidrio Vidrio Vidrio 0 0.3 Vidrio Construccion false;
    COBRE "Plancha de cobre" Cobre Cobre Cobre Cubo 0 1.5 Metal Construccion false;
    COBRE_VERDE "Cobre envejecido" CobreVerde CobreVerde CobreVerde Cubo 0 1.5 Metal Construccion false;
    LAPIS "Lapislázuli pulido" Lapis Lapis Lapis Cubo 0 1.4 Piedra Construccion false;
    FAROL "Farol de puerto" Farol Farol Farol Cubo 15 0.4 Metal Construccion false;
    ZINC_ROJO "Zinc rojo" ZincRojo ZincRojo ZincRojo Cubo 0 1.0 Metal Construccion false;
    ZINC_AMARILLO "Zinc amarillo" ZincAmarillo ZincAmarillo ZincAmarillo Cubo 0 1.0 Metal Construccion false;
    ZINC_CELESTE "Zinc celeste" ZincCeleste ZincCeleste ZincCeleste Cubo 0 1.0 Metal Construccion false;
    ZINC_VERDE "Zinc verde" ZincVerde ZincVerde ZincVerde Cubo 0 1.0 Metal Construccion false;
    ZINC_ROSA "Zinc rosado" ZincRosa ZincRosa ZincRosa Cubo 0 1.0 Metal Construccion false;
    ZINC_BLANCO "Zinc blanco" ZincBlanco ZincBlanco ZincBlanco Cubo 0 1.0 Metal Construccion false;
    TELAR_ROJO "Telar rojo" TelarRojo TelarRojo TelarRojo Cubo 0 0.4 Hojas Construccion false;
    TELAR_GRIS "Telar gris" TelarGris TelarGris TelarGris Cubo 0 0.4 Hojas Construccion false;
    COPAO "Cactus copao" CopaoArriba Copao CopaoArriba Cubo 0 0.4 Hojas Naturaleza false;
    HIERBA "Hierba" Hierba Hierba Hierba Planta 0 0.0 Hojas Naturaleza true;
    HELECHO "Helecho" Helecho Helecho Helecho Planta 0 0.0 Hojas Naturaleza true;
    COIRON "Coirón" Coiron Coiron Coiron Planta 0 0.0 Hojas Naturaleza false;
    NALCA "Nalca" Nalca Nalca Nalca Planta 0 0.0 Hojas Naturaleza false;
    ANANUCA "Añañuca" Ananuca Ananuca Ananuca Planta 0 0.0 Hojas Naturaleza false;
    SUSPIRO "Suspiro" Suspiro Suspiro Suspiro Planta 0 0.0 Hojas Naturaleza false;
    TOPA "Topa-topa" Topa Topa Topa Planta 0 0.0 Hojas Naturaleza false;
    HONGO "Hongo de luz" Hongo Hongo Hongo Planta 9 0.0 Hojas Naturaleza false;
    HUIRO "Huiro" Huiro Huiro Huiro Planta 0 0.0 Hojas Naturaleza false;
    LAVA "Lava" Lava Lava Lava Lava 15 1.2 Piedra Terreno false;
    OBSIDIANA "Obsidiana" Obsidiana Obsidiana Obsidiana Cubo 0 3.0 Vidrio Terreno false;
    HIELO_AZUL "Hielo milenario" HieloAzul HieloAzul HieloAzul Cubo 0 0.7 Vidrio Terreno false;
    LLARETA "Llareta" Llareta Llareta Llareta Cubo 0 0.5 Hojas Naturaleza false;
    TRONCO_PALMA "Tronco de palma chilena" CortePalma TroncoPalma CortePalma Cubo 0 1.0 Madera Madera false;
    HOJAS_PALMA "Hojas de palma chilena" HojasPalma HojasPalma HojasPalma Hoja 0 0.2 Hojas Naturaleza false;
    TRONCO_QUILLAY "Tronco de quillay" CorteUlmo TroncoQuillay CorteUlmo Cubo 0 1.0 Madera Madera false;
    HOJAS_QUILLAY "Hojas de quillay" HojasQuillay HojasQuillay HojasQuillay Hoja 0 0.2 Hojas Naturaleza false;
    HOJAS_ESPINO "Espino en flor" HojasEspino HojasEspino HojasEspino Hoja 0 0.2 Hojas Naturaleza false;
    TRONCO_ARRAYAN "Tronco de arrayán" CorteArrayan TroncoArrayan CorteArrayan Cubo 0 1.0 Madera Madera false;
    HOJAS_ARRAYAN "Hojas de arrayán" HojasArrayan HojasArrayan HojasArrayan Hoja 0 0.2 Hojas Naturaleza false;
    ENCALADO "Adobe encalado" Encalado Encalado Encalado Cubo 0 0.9 Tierra Construccion false;
    PIRCA "Pirca de piedra" Pirca Pirca Pirca Cubo 0 1.2 Piedra Construccion false;
    PAJA "Techo de paja brava" Paja Paja Paja Cubo 0 0.4 Hojas Construccion false;
    TEJA "Teja de greda" Teja Teja Teja Cubo 0 0.9 Piedra Construccion false;
    CALAMINA "Calamina" Calamina Calamina Calamina Cubo 0 1.0 Metal Construccion false;
    TEJUELA_ROJA "Tejuela roja" TejuelaRoja TejuelaRoja TejuelaRoja Cubo 0 0.8 Madera Construccion false;
    TEJUELA_AMARILLA "Tejuela amarilla" TejuelaAmarilla TejuelaAmarilla TejuelaAmarilla Cubo 0 0.8 Madera Construccion false;
    TEJUELA_VERDE "Tejuela verde" TejuelaVerde TejuelaVerde TejuelaVerde Cubo 0 0.8 Madera Construccion false;
    VENTANA "Ventana de madera" Ventana Ventana Ventana Vidrio 0 0.3 Vidrio Construccion false;
    CERCO "Cerco de lenga" TablasLenga TablasLenga TablasLenga Mueble 0 0.5 Madera Muebles false;
    ASFALTO "Asfalto" Asfalto Asfalto Asfalto Cubo 0 1.2 Piedra Construccion false;
    VEREDA "Pastelón de vereda" Vereda Vereda Vereda Cubo 0 1.1 Piedra Construccion false;
    RIEL "Línea del tren" Riel Riel Riel Placa 0 0.4 Metal Construccion false;
    RIEL_CRUZADO "Línea del tren cruzada" RielCruzado RielCruzado RielCruzado Placa 0 0.4 Metal Construccion false;
    PARRA "Parra" Parra Parra Parra Planta 0 0.0 Hojas Naturaleza false;
    TRIGO "Trigo" Trigo Trigo Trigo Planta 0 0.0 Hojas Naturaleza false;
    COPIHUE "Copihue" Copihue Copihue Copihue Planta 0 0.0 Hojas Naturaleza false;
    CHILCO "Chilco" Chilco Chilco Chilco Planta 0 0.0 Hojas Naturaleza false;
    PAN "Pan amasado" Pan Pan Pan Planta 0 0.0 Hojas Comida false;
    SOPAIPILLA "Sopaipilla" Sopaipilla Sopaipilla Sopaipilla Planta 0 0.0 Hojas Comida false;
    EMPANADA "Empanada de pino" Empanada Empanada Empanada Planta 0 0.0 Hojas Comida false;
    CARNE_CRUDA "Carne cruda" CarneCruda CarneCruda CarneCruda Planta 0 0.0 Hojas Comida false;
    CARNE_ASADA "Asado" CarneAsada CarneAsada CarneAsada Planta 0 0.0 Hojas Comida false;
    POLLO_CRUDO "Pollo crudo" PolloCrudo PolloCrudo PolloCrudo Planta 0 0.0 Hojas Comida false;
    POLLO_ASADO "Pollo asado" PolloAsado PolloAsado PolloAsado Planta 0 0.0 Hojas Comida false;
    HUEVO "Huevo" Huevo Huevo Huevo Planta 0 0.0 Hojas Comida false;
    HUEVO_FRITO "Huevo frito" HuevoFrito HuevoFrito HuevoFrito Planta 0 0.0 Hojas Comida false;
    PAN_TOSTADO "Pan tostado" PanTostado PanTostado PanTostado Planta 0 0.0 Hojas Comida false;
    CAZUELA "Cazuela" Cazuela Cazuela Cazuela Planta 0 0.0 Hojas Comida false;
    MATE "Mate" Mate Mate Mate Planta 0 0.0 Hojas Comida false;
    JUGO "Jugo de fruta" Jugo Jugo Jugo Planta 0 0.0 Hojas Comida false;
    LECHE "Leche" Leche Leche Leche Planta 0 0.0 Hojas Comida false;
    LANA "Lana" Lana Lana Lana Planta 0 0.0 Hojas Naturaleza false;
    CUERO "Cuero" Cuerito Cuerito Cuerito Planta 0 0.0 Hojas Naturaleza false;
    ESTUCO_BLANCO "Estuco blanco" EstucoBlanco EstucoBlanco EstucoBlanco Cubo 0 0.9 Tierra Construccion false;
    ESTUCO_CREMA "Estuco crema" EstucoCrema EstucoCrema EstucoCrema Cubo 0 0.9 Tierra Construccion false;
    ESTUCO_AMARILLO "Estuco colonial" EstucoAmarillo EstucoAmarillo EstucoAmarillo Cubo 0 0.9 Tierra Construccion false;
    ESTUCO_ROSADO "Estuco rosado" EstucoRosado EstucoRosado EstucoRosado Cubo 0 0.9 Tierra Construccion false;
    ESTUCO_CELESTE "Estuco celeste" EstucoCeleste EstucoCeleste EstucoCeleste Cubo 0 0.9 Tierra Construccion false;
    ESTUCO_VERDE "Estuco verde agua" EstucoVerde EstucoVerde EstucoVerde Cubo 0 0.9 Tierra Construccion false;
    TINGLADO_BLANCO "Tinglado blanco" TingladoBlanco TingladoBlanco TingladoBlanco Cubo 0 0.8 Madera Construccion false;
    TINGLADO_ROJO "Tinglado rojo" TingladoRojo TingladoRojo TingladoRojo Cubo 0 0.8 Madera Construccion false;
    TINGLADO_AMARILLO "Tinglado amarillo" TingladoAmarillo TingladoAmarillo TingladoAmarillo Cubo 0 0.8 Madera Construccion false;
    TINGLADO_CELESTE "Tinglado celeste" TingladoCeleste TingladoCeleste TingladoCeleste Cubo 0 0.8 Madera Construccion false;
    TINGLADO_VERDE "Tinglado verde" TingladoVerde TingladoVerde TingladoVerde Cubo 0 0.8 Madera Construccion false;
    TINGLADO_NATURAL "Tinglado de alerce" TingladoNatural TingladoNatural TingladoNatural Cubo 0 0.8 Madera Construccion false;
    LAJA "Piedra laja" Laja Laja Laja Cubo 0 1.3 Piedra Construccion false;
    PILAR "Pilar de alerce" Pilar Pilar Pilar Cubo 0 0.8 Madera Construccion false;
    MAIZ "Choclo" Maiz Maiz Maiz Planta 0 0.0 Hojas Comida false;
    PAPA "Papa" Papa Papa Papa Planta 0 0.0 Hojas Comida false;
    TOMATE "Tomate" Tomate Tomate Tomate Planta 0 0.0 Hojas Comida false;
    ZAPALLO "Zapallo" Zapallo Zapallo Zapallo Planta 0 0.0 Hojas Comida false;
    POROTO "Porotos" Poroto Poroto Poroto Planta 0 0.0 Hojas Comida false;
    AJI "Ají" Aji Aji Aji Planta 0 0.0 Hojas Comida false;
    FRUTILLA "Frutilla" Frutilla Frutilla Frutilla Planta 0 0.0 Hojas Comida false;
    QUINOA "Quínoa" Quinoa Quinoa Quinoa Planta 0 0.0 Hojas Comida false;
    HUMITA "Humitas" Humita Humita Humita Planta 0 0.0 Hojas Comida false;
    PASTEL_CHOCLO "Pastel de choclo" PastelChoclo PastelChoclo PastelChoclo Planta 0 0.0 Hojas Comida false;
    PAPAS_FRITAS "Papas fritas" PapasFritas PapasFritas PapasFritas Planta 0 0.0 Hojas Comida false;
    MILCAO "Milcao" Milcao Milcao Milcao Planta 0 0.0 Hojas Comida false;
    CURANTO "Curanto" Curanto Curanto Curanto Planta 0 0.0 Hojas Comida false;
    POROTOS_RIENDAS "Porotos con riendas" PorotosRiendas PorotosRiendas PorotosRiendas Planta 0 0.0 Hojas Comida false;
    GUISO_QUINOA "Guiso de quínoa" GuisoQuinoa GuisoQuinoa GuisoQuinoa Planta 0 0.0 Hojas Comida false;
    PEBRE "Pebre" Pebre Pebre Pebre Planta 0 0.0 Hojas Comida false;
    KUCHEN "Kuchen de frutilla" Kuchen Kuchen Kuchen Planta 0 0.0 Hojas Comida false;
    COMPLETO "Completo" Completo Completo Completo Planta 0 0.0 Hojas Comida false;
    MERKEN "Merkén" Merken Merken Merken Planta 0 0.0 Hojas Comida false;
    VETA_HIERRO "Veta de hierro" VetaHierro VetaHierro VetaHierro Cubo 0 1.9 Piedra Terreno false;
    VETA_PLATA "Veta de plata" VetaPlata VetaPlata VetaPlata Cubo 0 2.0 Piedra Terreno false;
    VETA_ORO "Veta de oro" VetaOro VetaOro VetaOro Cubo 0 2.0 Piedra Terreno false;
    CALICHE "Caliche salitrero" Caliche Caliche Caliche Cubo 0 1.0 Piedra Terreno false;
    UMBRAL_MINCHE "Umbral de la Minche Mapu" UmbralMinche UmbralMinche UmbralMinche Cubo 9 2.0 Piedra Construccion false;
    UMBRAL_CESARES "Umbral de los Césares" UmbralCesares UmbralCesares UmbralCesares Cubo 13 2.0 Piedra Construccion false;
    ORO_PULIDO "Oro de los Césares" OroPulido OroPulido OroPulido Cubo 0 1.8 Metal Construccion false;
    TELARANA "Telaraña" Telarana Telarana Telarana Planta 0 0.6 Hojas Naturaleza false;
    PICOTA_LENGA "Picota de lenga" PicotaLenga PicotaLenga PicotaLenga Planta 0 0.0 Metal Herramientas false;
    HACHA_LENGA "Hacha de lenga" HachaLenga HachaLenga HachaLenga Planta 0 0.0 Metal Herramientas false;
    PALA_LENGA "Pala de lenga" PalaLenga PalaLenga PalaLenga Planta 0 0.0 Metal Herramientas false;
    ECHONA_LENGA "Echona de lenga" EchonaLenga EchonaLenga EchonaLenga Planta 0 0.0 Metal Herramientas false;
    CORVO_LENGA "Corvo de lenga" CorvoLenga CorvoLenga CorvoLenga Planta 0 0.0 Metal Herramientas false;
    PICOTA_PIEDRA "Picota de piedra" PicotaPiedra PicotaPiedra PicotaPiedra Planta 0 0.0 Metal Herramientas false;
    HACHA_PIEDRA "Hacha de piedra" HachaPiedra HachaPiedra HachaPiedra Planta 0 0.0 Metal Herramientas false;
    PALA_PIEDRA "Pala de piedra" PalaPiedra PalaPiedra PalaPiedra Planta 0 0.0 Metal Herramientas false;
    ECHONA_PIEDRA "Echona de piedra" EchonaPiedra EchonaPiedra EchonaPiedra Planta 0 0.0 Metal Herramientas false;
    CORVO_PIEDRA "Corvo de piedra" CorvoPiedra CorvoPiedra CorvoPiedra Planta 0 0.0 Metal Herramientas false;
    PICOTA_COBRE "Picota de cobre" PicotaCobreH PicotaCobreH PicotaCobreH Planta 0 0.0 Metal Herramientas false;
    HACHA_COBRE "Hacha de cobre" HachaCobreH HachaCobreH HachaCobreH Planta 0 0.0 Metal Herramientas false;
    PALA_COBRE "Pala de cobre" PalaCobreH PalaCobreH PalaCobreH Planta 0 0.0 Metal Herramientas false;
    ECHONA_COBRE "Echona de cobre" EchonaCobreH EchonaCobreH EchonaCobreH Planta 0 0.0 Metal Herramientas false;
    CORVO_COBRE "Corvo de cobre" CorvoCobreH CorvoCobreH CorvoCobreH Planta 0 0.0 Metal Herramientas false;
    PICOTA_HIERRO "Picota de hierro" PicotaHierro PicotaHierro PicotaHierro Planta 0 0.0 Metal Herramientas false;
    HACHA_HIERRO "Hacha de hierro" HachaHierro HachaHierro HachaHierro Planta 0 0.0 Metal Herramientas false;
    PALA_HIERRO "Pala de hierro" PalaHierro PalaHierro PalaHierro Planta 0 0.0 Metal Herramientas false;
    ECHONA_HIERRO "Echona de hierro" EchonaHierro EchonaHierro EchonaHierro Planta 0 0.0 Metal Herramientas false;
    CORVO_HIERRO "Corvo de hierro" CorvoHierro CorvoHierro CorvoHierro Planta 0 0.0 Metal Herramientas false;
    PICOTA_LITIO "Picota de litio" PicotaLitio PicotaLitio PicotaLitio Planta 0 0.0 Metal Herramientas false;
    HACHA_LITIO "Hacha de litio" HachaLitio HachaLitio HachaLitio Planta 0 0.0 Metal Herramientas false;
    PALA_LITIO "Pala de litio" PalaLitio PalaLitio PalaLitio Planta 0 0.0 Metal Herramientas false;
    ECHONA_LITIO "Echona de litio" EchonaLitio EchonaLitio EchonaLitio Planta 0 0.0 Metal Herramientas false;
    CORVO_LITIO "Corvo de litio" CorvoLitio CorvoLitio CorvoLitio Planta 0 0.0 Metal Herramientas false;
    CARBON "Carbón" Carbon Carbon Carbon Planta 0 0.0 Metal Herramientas false;
    PALO "Palo" Palo Palo Palo Planta 0 0.0 Metal Herramientas false;
    LINGOTE_COBRE "Lingote de cobre" LingoteCobre LingoteCobre LingoteCobre Planta 0 0.0 Metal Herramientas false;
    LINGOTE_HIERRO "Lingote de hierro" LingoteHierro LingoteHierro LingoteHierro Planta 0 0.0 Metal Herramientas false;
    LINGOTE_PLATA "Lingote de plata" LingotePlata LingotePlata LingotePlata Planta 0 0.0 Metal Herramientas false;
    LINGOTE_ORO "Lingote de oro" LingoteOro LingoteOro LingoteOro Planta 0 0.0 Metal Herramientas false;
    LITIO "Litio" LitioItem LitioItem LitioItem Planta 0 0.0 Metal Herramientas false;
    SALITRE "Salitre" Salitre Salitre Salitre Planta 0 0.0 Metal Herramientas false;
    BOLEADORAS "Boleadoras" Boleadoras Boleadoras Boleadoras Planta 0 0.0 Metal Herramientas false;
    MANTA_CUERO "Manta de cuero" MantaCuero MantaCuero MantaCuero Planta 0 0.0 Metal Herramientas false;
    CORAZA_COBRE "Coraza de cobre" CorazaCobre CorazaCobre CorazaCobre Planta 0 0.0 Metal Herramientas false;
    CORAZA_HIERRO "Coraza de hierro" CorazaHierro CorazaHierro CorazaHierro Planta 0 0.0 Metal Herramientas false;
    CORAZA_LITIO "Coraza de litio" CorazaLitio CorazaLitio CorazaLitio Planta 0 0.0 Metal Herramientas false;
    CORAZON_FUEGO "Corazón del Cherufe" CorazonFuego CorazonFuego CorazonFuego Planta 0 0.0 Metal Herramientas false;
    PINON "Piñones" Pinon Pinon Pinon Planta 0 0.0 Hojas Comida false;
    COCHAYUYO "Cochayuyo" Cochayuyo Cochayuyo Cochayuyo Planta 0 0.0 Hojas Comida false;
    RUMPA "Rumpa" Rumpa Rumpa Rumpa Planta 0 0.0 Hojas Comida false;
    BALDE "Balde" Balde Balde Balde Planta 0 0.0 Metal Herramientas false;
    BALDE_AGUA "Balde con agua" BaldeAgua BaldeAgua BaldeAgua Planta 0 0.0 Metal Herramientas false;
    BALDE_LAVA "Balde con lava" BaldeLava BaldeLava BaldeLava Planta 0 0.0 Metal Herramientas false;
    TRONADURA "Tronadura" Tronadura Tronadura Tronadura Cubo 0 0.05 Hojas Construccion false;
    TRONADURA_CHUQUI "Tronadura de Chuqui" TronaduraChuqui TronaduraChuqui TronaduraChuqui Cubo 0 0.3 Metal Construccion false;
    FURIA_CHERUFE "Furia del Cherufe" FuriaCherufe FuriaCherufe FuriaCherufe Cubo 11 0.8 Metal Construccion false;
    CHISPERO "Encendedor" Chispero Chispero Chispero Planta 0 0.0 Metal Herramientas false;
    CHORIPAN "Choripán" Choripan Choripan Choripan Planta 0 0.0 Hojas Comida false;
    LONGANIZA "Longaniza" Longaniza Longaniza Longaniza Planta 0 0.0 Hojas Comida false;
    LONGANIZA_ASADA "Longaniza asada" LonganizaAsada LonganizaAsada LonganizaAsada Planta 0 0.0 Hojas Comida false;
    SEMILLAS "Semillas de trigo" Semillas Semillas Semillas Planta 0 0.0 Hojas Comida false;
    SURCO "Tierra arada" Surco Tierra Tierra Cubo 0 0.6 Tierra Terreno false;
    GRANITO "Granito" Granito Granito Granito Cubo 0 1.5 Piedra Terreno false;
    GREDA_ROJA "Greda roja" GredaRoja GredaRoja GredaRoja Cubo 0 1.2 Piedra Terreno false;
    TURBA "Turba" Turba Turba Turba Cubo 0 0.5 Tierra Terreno false;
    FUMAROLA "Boca de géiser" Fumarola GredaClara GredaClara Cubo 0 1.2 Piedra Terreno false;
    PIEDRA_CONFIN "Piedra del Confín" PiedraConfin PiedraConfin PiedraConfin Cubo 0 3.0 Piedra Terreno false;
    CRISTAL_LUNA "Cristal de luna" CristalLuna CristalLuna CristalLuna Cubo 15 0.6 Vidrio Construccion false;
    UMBRAL_CONFIN "Umbral del Confín" UmbralConfin UmbralConfin UmbralConfin Cubo 12 2.0 Piedra Construccion false;
    OXIDO "Lata oxidada" Oxido Oxido Oxido Cubo 0 1.0 Metal Construccion false;
    HUESO "Hueso" Hueso Hueso Hueso Cubo 0 1.0 Piedra Construccion false;
    PIEDRA_MUSGOSA "Bolones con musgo" PiedraMusgosa PiedraMusgosa PiedraMusgosa Cubo 0 1.6 Piedra Construccion false;
    MADERA_VIEJA "Tablón gastado" MaderaVieja MaderaVieja MaderaVieja Cubo 0 0.7 Madera Madera false;
    HUEVO_PIUCHEN "Huevo del Piuchén" HuevoPiuchen HuevoPiuchen HuevoPiuchen Cubo 4 3.0 Piedra Construccion false;
    SOMBRERO_CUERO "Sombrero de cuero" SombreroCuero SombreroCuero SombreroCuero Planta 0 0.0 Metal Herramientas false;
    PANTALON_CUERO "Pantalón de cuero" PantalonCuero PantalonCuero PantalonCuero Planta 0 0.0 Metal Herramientas false;
    ZAPATILLAS_CUERO "Zapatillas de cuero" ZapatillasCuero ZapatillasCuero ZapatillasCuero Planta 0 0.0 Metal Herramientas false;
    SOMBRERO_COBRE "Sombrero de cobre" SombreroCobre SombreroCobre SombreroCobre Planta 0 0.0 Metal Herramientas false;
    PANTALON_COBRE "Pantalón de cobre" PantalonCobre PantalonCobre PantalonCobre Planta 0 0.0 Metal Herramientas false;
    ZAPATILLAS_COBRE "Zapatillas de cobre" ZapatillasCobre ZapatillasCobre ZapatillasCobre Planta 0 0.0 Metal Herramientas false;
    SOMBRERO_HIERRO "Sombrero de hierro" SombreroHierro SombreroHierro SombreroHierro Planta 0 0.0 Metal Herramientas false;
    PANTALON_HIERRO "Pantalón de hierro" PantalonHierro PantalonHierro PantalonHierro Planta 0 0.0 Metal Herramientas false;
    ZAPATILLAS_HIERRO "Zapatillas de hierro" ZapatillasHierro ZapatillasHierro ZapatillasHierro Planta 0 0.0 Metal Herramientas false;
    SOMBRERO_LITIO "Sombrero de litio" SombreroLitio SombreroLitio SombreroLitio Planta 0 0.0 Metal Herramientas false;
    PANTALON_LITIO "Pantalón de litio" PantalonLitio PantalonLitio PantalonLitio Planta 0 0.0 Metal Herramientas false;
    ZAPATILLAS_LITIO "Zapatillas de litio" ZapatillasLitio ZapatillasLitio ZapatillasLitio Planta 0 0.0 Metal Herramientas false;
    ESCAMA_MAR "Escama de Cai Cai" EscamaMar EscamaMar EscamaMar Planta 0 0.0 Metal Herramientas false;
    ESCAMA_PIUCHEN "Escama del Piuchén" EscamaPiuchen EscamaPiuchen EscamaPiuchen Planta 0 0.0 Metal Herramientas false;
    FUEGO "Fuego" Llama Llama Llama Planta 14 0.0 Hojas Oculto false;
    SILICIO "Silicio" Silicio Silicio Silicio Planta 0 0.0 Metal Herramientas false;
    CIRCUITO "Circuito impreso" CircuitoItem CircuitoItem CircuitoItem Planta 0 0.0 Metal Herramientas false;
    ENCOGEDOR "Encogedor" Encogedor Encogedor Encogedor Planta 0 0.0 Metal Herramientas false;
    AGRANDADOR "Agrandador" Agrandador Agrandador Agrandador Planta 0 0.0 Metal Herramientas false;
    PLANO "Plano" Plano Plano Plano Planta 0 0.0 Metal Herramientas false;
}
/// Una ficha por tipo: primero los bloques comunes y luego cada familia de muebles con sus materiales.
static DEFS: LazyLock<Vec<Def>> = LazyLock::new(|| (0..TIPOS as Bloque).map(|b| {
    if let Some(d) = SIMPLES.get(b as usize) { return *d; }
    if b == PELOTA { return Def { nombre: "Pelota de fútbol", arriba: T::PelotaFut, lado: T::PelotaFut, abajo: T::PelotaFut, forma: Figura::Planta, luz: 0, dureza: 0.0, mat: Material::Hojas, grupo: Grupo::Herramientas, tinte: false }; }
    if let Some(e) = huevo_de(b) { return Def { nombre: Box::leak(format!("Huevo de {}", if e == crate::fauna::Especie::Persona { "vecino" } else { e.nombre() }).into_boxed_str()), arriba: T::HuevoSer, lado: T::HuevoSer, abajo: T::HuevoSer, forma: Figura::Planta, luz: 0, dureza: 0.0, mat: Material::Hojas, grupo: Grupo::Seres, tinte: false }; }
    if !muebles::existe(b) { return SIMPLES[0]; }
    let (f, m) = muebles::familia(b).unwrap();
    let q = &FAMILIAS[f as usize];
    let (fin, t, _, _) = q.mats[m as usize];
    let nombre: &'static str = if fin.is_empty() { q.nombre } else { Box::leak(format!("{} {fin}", q.nombre).into_boxed_str()) };
    let mat = match t { T::Roca | T::Bolones | T::Ladrillo | T::Sillar | T::Baldosa | T::Teja | T::BasaltoArriba | T::Encalado | T::Adobe => Material::Piedra, T::Cobre | T::CobreVerde | T::Fierro | T::Negro => Material::Metal, T::TablasAraucaria | T::TablasLenga | T::TablasUlmo | T::TablasAlerce | T::Tejuela | T::TejuelaRoja | T::TejuelaAzul => Material::Madera, T::Calamina | T::ZincRojo | T::ZincVerde if matches!(f, F::Tejado | F::Cumbrera) => Material::Metal, T::Paja => Material::Hojas, _ => q.mat };
    Def { nombre, arriba: t, lado: t, abajo: t, forma: Figura::Mueble, luz: q.luz, dureza: q.dureza, mat, grupo: if matches!(f, F::Losa | F::Peldano | F::Tejado | F::Cumbrera) { Grupo::Construccion } else if matches!(f, F::Mata | F::Brazo | F::Maqueta) { Grupo::Oculto } else if f as u16 >= F::Cable as u16 { Grupo::Cobre } else { Grupo::Muebles }, tinte: false }
}).collect());
/// Los huevos para hacer aparecer seres ocupan los últimos números: uno por especie.
pub const HUEVOS: Bloque = 1952;
pub fn huevo_de(b: Bloque) -> Option<crate::fauna::Especie> { crate::fauna::TODAS.get(tipo(b).checked_sub(HUEVOS)? as usize).copied() }
pub const PELOTA: Bloque = 1998;
/// La tabla completa, para los recorridos que miran miles de bloques.
pub fn fichas() -> &'static [Def; TIPOS] { (&DEFS[..]).try_into().unwrap() }
#[inline]
pub fn def(b: Bloque) -> &'static Def { &DEFS[tipo(b) as usize] }
/// Todo lo que se puede tener en la bolsa, en el orden del catálogo.
pub fn catalogo() -> impl Iterator<Item = Bloque> { (1..TIPOS as Bloque).filter(|b| muebles::existe(*b) && def(*b).grupo != Grupo::Oculto) }
/// Luz que da en este momento: una lámpara apagada no alumbra.
pub fn luz(b: Bloque) -> u8 { let d = def(b); if d.forma == Figura::Mueble && estado(b) & muebles::ACTIVO == 0 { 0 } else { d.luz } }
/// Tapa por completo la vista y la luz.
pub fn opaco(b: Bloque) -> bool { def(b).forma == Figura::Cubo }
/// Frena el paso (los muebles, según su figura: ver `muebles::solidos`).
pub fn solido(b: Bloque) -> bool { match def(b).forma { Figura::Cubo | Figura::Hoja | Figura::Vidrio => true, Figura::Mueble => muebles::piezas(con_estado(b, estado(b) & !muebles::GIRO)).0.iter().any(|p| p.choca), _ => false } }
/// Se puede apuntar y romper.
pub fn tocable(b: Bloque) -> bool { !matches!(tipo(b), AIRE | AGUA | LAVA) }
pub fn reemplazable(b: Bloque) -> bool { matches!(def(b).forma, Figura::Nada | Figura::Agua | Figura::Lava | Figura::Planta | Figura::Placa) }

/// Taller del modo Exploración: qué se entrega y qué se obtiene.
const RECETAS_BASE: &[(Bloque, u16, Bloque, u16)] = &[
    (ENCALADO, 1, ESTUCO_BLANCO, 1), (ENCALADO, 1, ESTUCO_CREMA, 1), (ENCALADO, 1, ESTUCO_AMARILLO, 1), (ENCALADO, 1, ESTUCO_ROSADO, 1), (ENCALADO, 1, ESTUCO_CELESTE, 1), (ENCALADO, 1, ESTUCO_VERDE, 1), (TABLAS_LENGA, 1, TINGLADO_BLANCO, 1), (TABLAS_LENGA, 1, TINGLADO_ROJO, 1), (TABLAS_LENGA, 1, TINGLADO_AMARILLO, 1), (TABLAS_LENGA, 1, TINGLADO_CELESTE, 1), (TABLAS_LENGA, 1, TINGLADO_VERDE, 1), (TABLAS_ALERCE, 1, TINGLADO_NATURAL, 1), (ROCA, 1, LAJA, 1), (TRONCO_ALERCE, 1, PILAR, 1),
    (TOMATE, 2, PEBRE, 1), (AJI, 3, MERKEN, 1), (ZAPALLO, 1, SOPAIPILLA, 3),
    (LANA, 2, TELAR_GRIS, 1), (LANA, 3, TELAR_ROJO, 1),
    (TRIGO, 2, PAN, 1), (TRIGO, 3, SOPAIPILLA, 2), (TRIGO, 4, EMPANADA, 1),
    (TRONCO_ARAUCARIA, 1, TABLAS_ARAUCARIA, 4), (TRONCO_LENGA, 1, TABLAS_LENGA, 4), (TRONCO_ULMO, 1, TABLAS_ULMO, 4), (TRONCO_ALERCE, 1, TABLAS_ALERCE, 4),
    (TABLAS_ALERCE, 2, TEJUELA, 2), (TABLAS_LENGA, 2, TEJUELA_AZUL, 2), (ARENA, 1, VIDRIO, 1), (TIERRA, 2, ADOBE, 2), (GREDA, 2, LADRILLO, 2), (ROCA, 2, SILLAR, 2), (RIPIO, 2, BOLONES, 2), (SAL, 2, BALDOSA, 2),
    (VETA_COBRE, 1, COBRE, 2), (COBRE, 1, COBRE_VERDE, 1), (VETA_LAPIS, 1, LAPIS, 2), (VETA_CARBON, 1, FAROL, 2), (CRISTAL, 1, FAROL, 1),
    (COBRE, 1, ZINC_ROJO, 2), (COBRE, 1, ZINC_AMARILLO, 2), (COBRE, 1, ZINC_CELESTE, 2), (COBRE, 1, ZINC_VERDE, 2), (COBRE, 1, ZINC_ROSA, 2), (COBRE, 1, ZINC_BLANCO, 2),
    (TRONCO_PALMA, 1, TABLAS_ULMO, 4), (TRONCO_QUILLAY, 1, TABLAS_ULMO, 4), (TRONCO_ARRAYAN, 1, TABLAS_ALERCE, 4), (ADOBE, 2, ENCALADO, 2), (ROCA, 1, PIRCA, 1), (COIRON, 1, PAJA, 1), (TRIGO, 1, PAJA, 1), (GREDA, 1, TEJA, 1),
    (TEJUELA, 1, TEJUELA_ROJA, 1), (TEJUELA, 1, TEJUELA_AMARILLA, 1), (TEJUELA, 1, TEJUELA_VERDE, 1), (VIDRIO, 1, VENTANA, 1), (TABLAS_LENGA, 1, CERCO, 2), (RIPIO, 1, ASFALTO, 1), (RIPIO, 1, VEREDA, 1), (COBRE, 1, CALAMINA, 2), (COBRE, 1, RIEL, 4), (RIEL, 1, RIEL_CRUZADO, 1),
    (COIRON, 2, TELAR_GRIS, 1), (ANANUCA, 1, TELAR_ROJO, 1),
];
/// Recetas escritas a mano más una por cada mueble y material.
pub static RECETAS: LazyLock<Vec<(Bloque, u16, Bloque, u16)>> = LazyLock::new(|| {
    let mut v = RECETAS_BASE.to_vec();
    v.extend(catalogo().filter(|b| *b >= muebles::PRIMERO && *b < HUEVOS && !crate::cobre::es_circuito(*b)).map(|b| { let (f, m) = muebles::familia(b).unwrap(); let q = &FAMILIAS[f as usize]; (q.mats[m as usize].3, q.costo.0, b, q.costo.1) }));
    v
});
/// Bloques que dejan pasar al jugador y fluyen.
pub fn liquido(b: Bloque) -> bool { matches!(tipo(b), AGUA | LAVA) }
