//! Bloques con forma propia: puertas, cercos, escaleras, losas y muebles. Cada uno se arma con cajas medidas en
//! dieciseisavos de bloque; de esa misma lista salen el dibujo, el choque y dónde se puede apuntar.
//!
//! El número de bloque lleva su tipo en los 11 bits bajos y su estado en los 5 altos (ver las constantes de abajo).
//! Las familias se agregan **al final** de `FAMILIAS`: las partidas guardan su orden.
use crate::{bloques::*, texturas::T};
use puelche::prelude::*;
use std::sync::LazyLock;

/// Giro: hacia dónde mira el frente (0 norte, 1 este, 2 sur, 3 oeste).
pub const GIRO: u16 = 3;
/// Puerta abierta, lámpara prendida, tele encendida…
pub const ACTIVO: u16 = 4;
/// Mitad de arriba de una puerta, cabecera de la cama, losa alta, escalón invertido.
pub const OTRA: u16 = 8;
/// Bisagra al otro lado.
pub const ESPEJO: u16 = 16;
pub const PRIMERO: u16 = 256;

/// Qué pasa al usarlo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Uso { Nada, Abrir, Sentarse(f32), Dormir, Guardar, Prender, Leer, Hora, Radio, Agua, Tocar(f32), Mirar(&'static str), Espejo, Basurero, Cosechar, /// Interruptores: se accionan a mano.
    Accionar, /// Piezas de circuito que abren su ventana de ajustes.
    Ajustar }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Modo { Fijo, Gira, Conecta, Alto, Largo }

/// (cómo termina el nombre, textura principal, textura de apoyo, con qué se fabrica)
type Mat = (&'static str, T, T, Bloque);
const MADERAS: &[Mat] = &[("de araucaria", T::TablasAraucaria, T::TroncoAraucaria, TABLAS_ARAUCARIA), ("de lenga", T::TablasLenga, T::TroncoLenga, TABLAS_LENGA), ("de ulmo", T::TablasUlmo, T::TroncoUlmo, TABLAS_ULMO), ("de alerce", T::TablasAlerce, T::TroncoAlerce, TABLAS_ALERCE)];
const MADERAS_Y_METAL: &[Mat] = &[MADERAS[0], MADERAS[1], MADERAS[2], MADERAS[3], ("de fierro", T::Fierro, T::Negro, COBRE), ("de cobre", T::Cobre, T::CobreVerde, COBRE), ("pintada roja", T::TingladoRojo, T::EstucoBlanco, TABLAS_LENGA), ("pintada celeste", T::TingladoCeleste, T::EstucoBlanco, TABLAS_LENGA), ("pintada verde", T::TingladoVerde, T::EstucoBlanco, TABLAS_LENGA)];
const CERCOS: &[Mat] = &[MADERAS[0], MADERAS[1], MADERAS[2], MADERAS[3], ("de fierro", T::Negro, T::Fierro, COBRE), ("blanco", T::EstucoBlanco, T::EstucoBlanco, TABLAS_LENGA)];
const TELAS: &[Mat] = &[("roja", T::TelarRojo, T::TablasAlerce, TELAR_ROJO), ("gris", T::TelarGris, T::TablasLenga, TELAR_GRIS), ("azul", T::TelaAzul, T::TablasUlmo, LANA), ("verde", T::TelaVerde, T::TablasLenga, LANA), ("amarilla", T::TelaAmarilla, T::TablasAlerce, LANA), ("blanca", T::TelaBlanca, T::TablasAraucaria, LANA)];
const TELAS_O: &[Mat] = &[("rojo", T::TelarRojo, T::TablasAlerce, TELAR_ROJO), ("gris", T::TelarGris, T::TablasLenga, TELAR_GRIS), ("azul", T::TelaAzul, T::TablasUlmo, LANA), ("verde", T::TelaVerde, T::TablasLenga, LANA), ("amarillo", T::TelaAmarilla, T::TablasAlerce, LANA), ("de cuero", T::Cuero, T::TablasUlmo, CUERO)];
const OBRA: &[Mat] = &[MADERAS[0], MADERAS[1], MADERAS[2], MADERAS[3], ("de roca", T::Roca, T::Roca, ROCA), ("de bolones", T::Bolones, T::Bolones, BOLONES), ("de ladrillo", T::Ladrillo, T::Ladrillo, LADRILLO), ("de adobe", T::Adobe, T::Adobe, ADOBE), ("encalada", T::Encalado, T::Encalado, ENCALADO), ("de piedra labrada", T::Sillar, T::Sillar, SILLAR), ("de baldosa", T::Baldosa, T::Baldosa, BALDOSA), ("de teja", T::Teja, T::Teja, TEJA), ("de tejuela", T::Tejuela, T::Tejuela, TEJUELA), ("de cobre", T::Cobre, T::Cobre, COBRE), ("de cobre envejecido", T::CobreVerde, T::CobreVerde, COBRE_VERDE), ("de basalto", T::BasaltoArriba, T::BasaltoArriba, BASALTO)];
const TECHOS: &[Mat] = &[("de teja", T::Teja, T::Teja, TEJA), ("de tejuela", T::Tejuela, T::Tejuela, TEJUELA), ("de paja", T::Paja, T::Paja, PAJA), ("de calamina", T::Calamina, T::Calamina, CALAMINA), ("de tejuela roja", T::TejuelaRoja, T::TejuelaRoja, TEJUELA_ROJA), ("de tejuela azul", T::TejuelaAzul, T::TejuelaAzul, TEJUELA_AZUL), ("de zinc rojo", T::ZincRojo, T::ZincRojo, ZINC_ROJO), ("de zinc verde", T::ZincVerde, T::ZincVerde, ZINC_VERDE), ("de cobre", T::CobreVerde, T::CobreVerde, COBRE_VERDE)];
/// Material de techo que corresponde a un bloque entero.
pub fn nombre(f: F) -> &'static str { FAMILIAS[f as usize].nombre }
pub fn techo_de(b: Bloque) -> Option<u16> { TECHOS.iter().position(|t| t.3 == b).map(|i| i as u16) }
/// Formas de construcción: se ven desde lejos y no dejan pasar la luz del cielo.
pub fn de_obra(b: Bloque) -> bool { matches!(familia(b), Some((F::Losa | F::Peldano | F::Tejado | F::Cumbrera, _))) }
/// Cultivos: (planta madura, con qué se siembra y qué da).
const NIEVES: &[Mat] = &[("", T::Nieve, T::Nieve, NIEVE)];
const CULTIVOS: &[Mat] = &[("trigo", T::MataTrigo, T::MataTrigo, TRIGO), ("choclo", T::MataMaiz, T::MataMaiz, MAIZ), ("papa", T::MataPapa, T::MataPapa, PAPA), ("tomate", T::MataTomate, T::MataTomate, TOMATE), ("zapallo", T::MataZapallo, T::MataZapallo, ZAPALLO), ("poroto", T::MataPoroto, T::MataPoroto, POROTO), ("ají", T::MataAji, T::MataAji, AJI), ("frutilla", T::MataFrutilla, T::MataFrutilla, FRUTILLA), ("quínoa", T::MataQuinoa, T::MataQuinoa, QUINOA)];
/// Mata que nace al sembrar algo.
pub fn semilla(b: Bloque) -> Option<Bloque> { if b == TRIGO { return None; } let b = if b == SEMILLAS { TRIGO } else { b }; CULTIVOS.iter().position(|c| c.3 == b).map(|i| mueble(F::Mata, i as u16)) }
/// Etapa de una mata, de 0 (recién sembrada) a 3 (lista).
pub fn etapa(b: Bloque) -> Option<u16> { es(b, F::Mata).then(|| estado(b) >> 2 & 3) }
pub fn en_etapa(b: Bloque, n: u16) -> Bloque { con_estado(b, n << 2) }
pub fn cosecha(b: Bloque) -> Option<Bloque> { match familia(b) { Some((F::Mata, m)) => Some(CULTIVOS[m as usize].3), _ => None } }
/// Bloque entero que se forma al juntar dos losas iguales.
pub fn losa_entera(m: u16) -> Bloque { OBRA[m as usize].3 }
const LOZA: &[Mat] = &[("", T::Loza, T::Fierro, SILLAR), ("de cobre", T::Cobre, T::CobreVerde, COBRE)];
const UNO: &[Mat] = &[("", T::Loza, T::Fierro, COBRE)];
const APARATO: &[Mat] = &[("", T::Loza, T::Fierro, COBRE), ("de fierro", T::Fierro, T::Negro, COBRE), ("rojo", T::Rojo, T::Fierro, COBRE), ("celeste", T::EstucoCeleste, T::Fierro, COBRE)];
const LUCES: &[Mat] = &[("de cobre", T::Cobre, T::TelaBlanca, COBRE), ("de fierro", T::Negro, T::TelaAmarilla, COBRE), ("de madera", T::TablasAlerce, T::TelaBlanca, TABLAS_ALERCE), ("roja", T::Fierro, T::TelarRojo, TELAR_ROJO)];
const PLANTAS: &[Mat] = &[("con copihue", T::Greda, T::Copihue, GREDA), ("con chilco", T::Greda, T::Chilco, GREDA), ("con añañuca", T::Greda, T::Ananuca, GREDA), ("con suspiro", T::Greda, T::Suspiro, GREDA), ("con helecho", T::Greda, T::Helecho, GREDA), ("con nalca", T::Greda, T::Nalca, GREDA)];
const CUADROS: &[Mat] = &[("del volcán", T::CuadroVolcan, T::TablasUlmo, TABLAS_ULMO), ("del copihue", T::CuadroCopihue, T::TablasUlmo, TABLAS_ULMO), ("del puerto", T::CuadroMar, T::TablasUlmo, TABLAS_ULMO), ("de la araucaria", T::CuadroAraucaria, T::TablasUlmo, TABLAS_ULMO), ("de la ballena", T::CuadroBallena, T::TablasUlmo, TABLAS_ULMO), ("de la noche", T::CuadroNoche, T::TablasUlmo, TABLAS_ULMO)];

// el cobre: cables, mandos, compuertas y máquinas
const CABLES: &[Mat] = &[("pelado", T::Cobre, T::Cobre, LINGOTE_COBRE), ("rojo", T::ZincRojo, T::Cobre, LINGOTE_COBRE), ("azul", T::Lapis, T::Cobre, LINGOTE_COBRE), ("amarillo", T::ZincAmarillo, T::Cobre, LINGOTE_COBRE), ("verde", T::ZincVerde, T::Cobre, LINGOTE_COBRE), ("blanco", T::Loza, T::Cobre, LINGOTE_COBRE), ("negro", T::Negro, T::Cobre, LINGOTE_COBRE)];
const MANDOS: &[Mat] = &[("de palanca", T::Bolones, T::TablasUlmo, ROCA), ("de botón de madera", T::TablasAlerce, T::TablasAlerce, TABLAS_LENGA), ("de botón de piedra", T::Sillar, T::Sillar, ROCA), ("de emergencia", T::Franjas, T::ZincRojo, LINGOTE_HIERRO), ("de perilla", T::Chapa, T::Cobre, LINGOTE_COBRE), ("de cuchilla", T::Pizarra, T::Cobre, LINGOTE_COBRE)];
const PLACAS: &[Mat] = &[("de madera", T::TablasUlmo, T::TroncoUlmo, TABLAS_LENGA), ("de fierro", T::Chapa, T::Negro, LINGOTE_HIERRO)];
const SENSORES: &[Mat] = &[("de luz", T::Celda, T::Chapa, LINGOTE_COBRE), ("de movimiento", T::Lente, T::Chapa, LINGOTE_COBRE), ("de lluvia", T::LataHoyos, T::Chapa, LINGOTE_COBRE), ("de baúl", T::Lente, T::TablasUlmo, LINGOTE_COBRE), ("de bloques", T::Lente, T::Bolones, LINGOTE_COBRE), ("láser", T::ZincRojo, T::Chapa, LINGOTE_COBRE), ("de sonido", T::Rejilla, T::Chapa, LINGOTE_COBRE), ("diana", T::Diana, T::Paja, PAJA)];
const COMPUERTAS: &[Mat] = &[("Y", T::PlacaVerde, T::ZincVerde, LINGOTE_COBRE), ("O", T::PlacaVerde, T::ZincAmarillo, LINGOTE_COBRE), ("NO", T::PlacaVerde, T::ZincRojo, LINGOTE_COBRE), ("O EXCLUSIVO", T::PlacaVerde, T::ZincCeleste, LINGOTE_COBRE)];
const MODULOS: &[Mat] = &[("de retardo", T::PlacaVerde, T::Reloj, LINGOTE_COBRE), ("de memoria", T::PlacaVerde, T::OroPulido, LINGOTE_COBRE), ("contador", T::PlacaVerde, T::Teclas, LINGOTE_COBRE), ("de pulsos", T::PlacaVerde, T::Ambar, LINGOTE_COBRE), ("comparador", T::PlacaVerde, T::Loza, LINGOTE_COBRE), ("calculador", T::PlacaVerde, T::LataHoyos, LINGOTE_COBRE), ("de azar", T::PlacaVerde, T::TelaBlanca, LINGOTE_COBRE), ("programable", T::PlacaVerde, T::Chip, LINGOTE_COBRE), ("de entrada", T::PlacaVerde, T::ZincVerde, LINGOTE_COBRE), ("de salida", T::PlacaVerde, T::ZincRojo, LINGOTE_COBRE)];
const ANTENAS: &[Mat] = &[("emisora", T::Chapa, T::ZincRojo, LINGOTE_COBRE), ("receptora", T::Chapa, T::ZincCeleste, LINGOTE_COBRE)];
const PISTONES: &[Mat] = &[("", T::TablasAlerce, T::Cobre, LINGOTE_HIERRO), ("pegajoso", T::Musgo, T::Cobre, LINGOTE_HIERRO)];
const MAQUINAS: &[Mat] = &[("perforadora", T::Broca, T::Franjas, LINGOTE_HIERRO), ("colocadora", T::BocaColoca, T::Chapa, LINGOTE_HIERRO), ("tiradora", T::BocaTira, T::Chapa, LINGOTE_HIERRO), ("aspiradora", T::LataHoyos, T::Chapa, LINGOTE_HIERRO), ("descrafteadora", T::BocaDes, T::Oxido, LINGOTE_HIERRO), ("encogedora", T::BocaEncoge, T::Chapa, LINGOTE_HIERRO), ("fabricadora", T::BocaFabrica, T::Chapa, LINGOTE_HIERRO)];
pub struct Familia { pub nombre: &'static str, pub mats: &'static [Mat], pub modo: Modo, pub uso: Uso, pub luz: u8, pub dureza: f32, pub mat: Material, /// Cuánto material pide y cuántos salen.
    pub costo: (u16, u16) }
macro_rules! familias { ($($n:ident $nombre:literal $m:ident $modo:ident $uso:expr, $luz:literal $dur:literal $mat:ident $c:literal $s:literal;)+) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u16)] pub enum F { $($n),+ }
    pub const TODAS: &[F] = &[$(F::$n),+];
    pub static FAMILIAS: &[Familia] = &[$(Familia { nombre: $nombre, mats: $m, modo: Modo::$modo, uso: $uso, luz: $luz, dureza: $dur, mat: Material::$mat, costo: ($c, $s) }),+];
} }
familias! {
    Puerta "Puerta" MADERAS_Y_METAL Alto Uso::Abrir, 0 0.8 Madera 3 1;
    Porton "Portón" CERCOS Gira Uso::Abrir, 0 0.6 Madera 2 1;
    Cerco "Cerco" CERCOS Conecta Uso::Nada, 0 0.5 Madera 1 2;
    Trampilla "Trampilla" MADERAS_Y_METAL Gira Uso::Abrir, 0 0.6 Madera 2 1;
    Ventanal "Ventana batiente" MADERAS_Y_METAL Gira Uso::Abrir, 0 0.4 Vidrio 1 1;
    Panel "Panel de vidrio" UNO Conecta Uso::Nada, 0 0.3 Vidrio 1 4;
    Losa "Losa" OBRA Fijo Uso::Nada, 0 0.9 Piedra 1 2;
    Peldano "Escalera" OBRA Gira Uso::Nada, 0 1.0 Piedra 1 1;
    Escala "Escala de mano" MADERAS Gira Uso::Nada, 0 0.4 Madera 1 2;
    Cama "Cama" TELAS Largo Uso::Dormir, 0 0.5 Madera 3 1;
    Silla "Silla" MADERAS Gira Uso::Sentarse(9.0), 0 0.4 Madera 1 1;
    Sillon "Sillón" TELAS_O Gira Uso::Sentarse(8.0), 0 0.5 Hojas 2 1;
    Sofa "Sofá" TELAS_O Gira Uso::Sentarse(8.0), 0 0.5 Hojas 2 1;
    Banca "Banca" MADERAS Gira Uso::Sentarse(8.0), 0 0.6 Madera 1 1;
    Piso "Piso" MADERAS Fijo Uso::Sentarse(10.0), 0 0.4 Madera 1 1;
    Mesa "Mesa" MADERAS Conecta Uso::Nada, 0 0.6 Madera 2 1;
    Meson "Mesón de cocina" MADERAS Gira Uso::Guardar, 0 0.7 Madera 2 1;
    Escritorio "Escritorio" MADERAS Gira Uso::Guardar, 0 0.7 Madera 3 1;
    Velador "Velador" MADERAS Gira Uso::Guardar, 0 0.5 Madera 2 1;
    Baul "Baúl" MADERAS Gira Uso::Guardar, 0 0.8 Madera 4 1;
    Comoda "Cómoda" MADERAS Gira Uso::Guardar, 0 0.8 Madera 4 1;
    Ropero "Ropero" MADERAS Alto Uso::Guardar, 0 0.9 Madera 6 1;
    Estante "Estante de libros" MADERAS Gira Uso::Leer, 0 0.7 Madera 3 1;
    Repisa "Repisa" MADERAS Gira Uso::Nada, 0 0.3 Madera 1 2;
    LamparaMesa "Lámpara de mesa" LUCES Fijo Uso::Prender, 13 0.2 Metal 1 1;
    LamparaPie "Lámpara de pie" LUCES Alto Uso::Prender, 14 0.4 Metal 2 1;
    LamparaTecho "Lámpara de techo" LUCES Fijo Uso::Prender, 15 0.3 Metal 1 1;
    Aplique "Aplique de pared" LUCES Gira Uso::Prender, 12 0.2 Metal 1 1;
    Vela "Vela" UNO Fijo Uso::Prender, 9 0.0 Hojas 1 4;
    CocinaLena "Cocina a leña" APARATO Gira Uso::Prender, 8 1.2 Metal 4 1;
    CocinaGas "Cocina a gas" APARATO Gira Uso::Prender, 6 1.2 Metal 4 1;
    Tostador "Tostador de pan" UNO Gira Uso::Prender, 5 0.2 Metal 1 1;
    Horno "Horno de barro" UNO Gira Uso::Prender, 9 1.2 Piedra 3 1;
    Parrilla "Parrilla" APARATO Gira Uso::Prender, 10 0.8 Metal 3 1;
    Fogon "Fogón" UNO Fijo Uso::Prender, 14 0.5 Madera 1 1;
    Bosca "Estufa a leña" APARATO Gira Uso::Prender, 11 1.2 Metal 4 1;
    Parafina "Estufa a parafina" APARATO Gira Uso::Prender, 8 0.8 Metal 3 1;
    Microondas "Microondas" APARATO Gira Uso::Prender, 5 0.5 Metal 2 1;
    Hervidor "Hervidor" APARATO Gira Uso::Prender, 0 0.2 Metal 1 1;
    Juguera "Juguera" APARATO Gira Uso::Prender, 0 0.2 Metal 1 1;
    Refrigerador "Refrigerador" APARATO Alto Uso::Guardar, 0 1.2 Metal 5 1;
    Lavadora "Lavadora" APARATO Gira Uso::Prender, 0 1.0 Metal 4 1;
    Ventilador "Ventilador" APARATO Gira Uso::Prender, 0 0.4 Metal 2 1;
    Televisor "Televisor" UNO Gira Uso::Prender, 9 0.6 Vidrio 3 1;
    Radio "Radio" MADERAS Gira Uso::Radio, 0 0.3 Madera 1 1;
    Computador "Computador" UNO Gira Uso::Prender, 7 0.5 Vidrio 3 1;
    Lavaplatos "Lavaplatos" LOZA Gira Uso::Agua, 0 0.9 Metal 2 1;
    Lavamanos "Lavamanos" LOZA Gira Uso::Agua, 0 0.8 Piedra 2 1;
    Bano "Excusado" UNO Gira Uso::Sentarse(8.0), 0 0.8 Piedra 2 1;
    Tina "Tina" LOZA Largo Uso::Sentarse(4.0), 0 1.0 Piedra 4 1;
    Ducha "Ducha" UNO Gira Uso::Agua, 0 0.6 Metal 2 1;
    Espejo "Espejo" MADERAS Gira Uso::Espejo, 0 0.3 Vidrio 1 1;
    Cuadro "Cuadro" CUADROS Gira Uso::Mirar("Pintado a mano por un vecino"), 0 0.1 Madera 1 1;
    RelojPared "Reloj de pared" MADERAS Gira Uso::Hora, 0 0.2 Madera 1 1;
    RelojPie "Reloj de pie" MADERAS Alto Uso::Hora, 0 0.7 Madera 4 1;
    Alfombra "Alfombra" TELAS Fijo Uso::Nada, 0 0.1 Hojas 1 3;
    Cortina "Cortina" TELAS Gira Uso::Abrir, 0 0.1 Hojas 1 2;
    Macetero "Macetero" PLANTAS Fijo Uso::Nada, 0 0.1 Piedra 1 1;
    Barril "Barril" MADERAS Fijo Uso::Guardar, 0 0.8 Madera 3 1;
    Basurero "Basurero" APARATO Fijo Uso::Basurero, 0 0.4 Metal 1 1;
    Telar "Telar" MADERAS Gira Uso::Mirar("Úsalo con lana o coirón en la mano para tejer"), 0 0.6 Madera 3 1;
    Guitarra "Guitarra" MADERAS Gira Uso::Tocar(1.0), 0 0.3 Madera 2 1;
    Bombo "Bombo" MADERAS Fijo Uso::Tocar(2.0), 0 0.4 Madera 2 1;
    Piano "Piano" MADERAS Gira Uso::Tocar(3.0), 0 1.2 Madera 6 1;
    Campana "Campana" UNO Fijo Uso::Tocar(4.0), 0 1.0 Metal 3 1;
    Pizarron "Pizarrón" MADERAS Gira Uso::Mirar("«Hoy: los pueblos originarios de Chile»"), 0 0.3 Madera 1 1;
    Tetera "Mate y tetera" UNO Gira Uso::Mirar("Úsalo con el hervidor para preparar mate"), 0 0.1 Metal 1 1;
    Libros "Libros apilados" UNO Gira Uso::Leer, 0 0.1 Madera 1 2;
    Frutera "Frutera" MADERAS Fijo Uso::Mirar("Manzanas, uvas y chirimoyas"), 0 0.1 Madera 1 1;
    Elastica "Cama elástica" UNO Fijo Uso::Nada, 0 0.6 Metal 3 1;
    Comedero "Comedero" MADERAS Gira Uso::Mirar("Los animales se acercan a comer"), 0 0.5 Madera 2 1;
    Nido "Nido de gallina" MADERAS Fijo Uso::Mirar("Las gallinas ponen huevos aquí cerca"), 0 0.3 Madera 1 1;
    Tejado "Tejado" TECHOS Gira Uso::Nada, 0 0.8 Piedra 1 1;
    Mata "Mata de" CULTIVOS Fijo Uso::Cosechar, 0 0.0 Hojas 1 1;
    Cumbrera "Cumbrera" TECHOS Fijo Uso::Nada, 0 0.8 Piedra 1 2;
    Nevada "Capa de nieve" NIEVES Fijo Uso::Nada, 0 0.1 Nieve 1 8;
    Cable "Cable" CABLES Fijo Uso::Nada, 0 0.05 Metal 1 6;
    Mando "Interruptor" MANDOS Gira Uso::Accionar, 0 0.3 Metal 1 1;
    Placa "Placa de presión" PLACAS Fijo Uso::Nada, 0 0.4 Madera 2 1;
    Sensor "Sensor" SENSORES Gira Uso::Ajustar, 0 0.5 Metal 2 1;
    Compuerta "Compuerta" COMPUERTAS Gira Uso::Nada, 0 0.2 Metal 1 1;
    Modulo "Módulo" MODULOS Gira Uso::Ajustar, 0 0.2 Metal 1 1;
    Antena "Antena" ANTENAS Fijo Uso::Ajustar, 0 0.5 Metal 2 1;
    Led "Bloque LED" UNO Fijo Uso::Ajustar, 0 0.5 Metal 1 2;
    Pantalla "Pantalla LED" UNO Gira Uso::Ajustar, 0 0.5 Metal 1 2;
    Piston "Pistón" PISTONES Gira Uso::Nada, 0 1.0 Metal 3 1;
    Brazo "Brazo de pistón" PISTONES Gira Uso::Nada, 0 1.0 Metal 1 1;
    Maquina "Máquina" MAQUINAS Gira Uso::Ajustar, 0 1.4 Metal 5 1;
    Parlante "Parlante" UNO Gira Uso::Ajustar, 0 0.6 Madera 2 1;
    Correa "Correa transportadora" UNO Gira Uso::Nada, 0 0.5 Metal 1 3;
    Maqueta "Maqueta" UNO Fijo Uso::Ajustar, 0 0.3 Metal 1 1;
    Embudo "Embudo" UNO Fijo Uso::Guardar, 0 0.8 Metal 5 1;
    Bateria "Batería de litio" UNO Fijo Uso::Ajustar, 0 0.8 Metal 2 1;
}
pub fn existe(b: Bloque) -> bool { let t = tipo(b); if t < PRIMERO { (t as usize) < SIMPLES.len() } else if t >= crate::bloques::HUEVOS { t == crate::bloques::PELOTA || crate::bloques::huevo_de(b).is_some() } else { let (f, m) = ((t - PRIMERO) as usize / 16, (t % 16) as usize); f < FAMILIAS.len() && m < FAMILIAS[f].mats.len() && !(TODAS[f] == F::Cerco && m == 1) } }
/// Familia y material. El cerco de lenga nació como bloque suelto y conserva su número.
pub fn familia(b: Bloque) -> Option<(F, u16)> { let t = tipo(b); if t == CERCO { return Some((F::Cerco, 1)); } if t < PRIMERO || t >= crate::bloques::HUEVOS { return None; } let f = (t - PRIMERO) as usize / 16; Some((*TODAS.get(f)?, t % 16)) }
pub fn es(b: Bloque, f: F) -> bool { familia(b).is_some_and(|q| q.0 == f) }
pub fn mueble(f: F, m: u16) -> Bloque { if f == F::Cerco && m == 1 { CERCO } else { PRIMERO + f as u16 * 16 + m } }
#[cfg(test)]
pub fn girado(b: Bloque, g: u16) -> Bloque { con_estado(b, estado(b) & !GIRO | (g & 3)) }
pub fn modo(b: Bloque) -> Modo { familia(b).map_or(Modo::Fijo, |f| FAMILIAS[f.0 as usize].modo) }
pub fn frente(g: u16) -> [i32; 3] { [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0]][(g & 3) as usize] }
/// Dónde está la otra mitad de una puerta, ropero o cama.
pub fn pareja(b: Bloque) -> Option<[i32; 3]> { let e = estado(b); let s = if e & OTRA > 0 { -1 } else { 1 }; match modo(b) { Modo::Alto => Some([0, s, 0]), Modo::Largo => { let f = frente(e); Some([-f[0] * s, 0, -f[2] * s]) } _ => None } }
/// Estado con el que se pone a mano: las luces parten prendidas.
pub fn nuevo(b: Bloque, g: u16) -> Bloque { let e = if modo(b) == Modo::Fijo || modo(b) == Modo::Conecta { 0 } else { g & 3 }; con_estado(b, e | if matches!(familia(b), Some((F::LamparaMesa | F::LamparaPie | F::LamparaTecho | F::Aplique | F::Vela, _))) { ACTIVO } else { 0 }) }

/// Una caja de la figura. `t` es la textura; las que brillan no dependen de la luz del lugar.
#[derive(Clone, Copy, Debug)]
pub struct Pieza { pub a: [i8; 3], pub b: [i8; 3], pub t: T, pub brilla: bool, pub choca: bool, /// Cuánto se saca cada cara para que no pelee con otra del mismo plano.
    pub sep: [u8; 6] }
fn c(x0: i8, y0: i8, z0: i8, x1: i8, y1: i8, z1: i8, t: T) -> Pieza { Pieza { a: [x0, y0, z0], b: [x1, y1, z1], t, brilla: false, choca: true, sep: [0; 6] } }
impl Pieza { fn luz(mut self) -> Pieza { self.brilla = true; self } fn aire(mut self) -> Pieza { self.choca = false; self } }
fn girar(p: [i8; 3], g: u16) -> [i8; 3] { (0..g & 3).fold(p, |p, _| [16 - p[2], p[1], p[0]]) }
/// Extremos de una pieza ya girada, en bloques.
pub fn extremos(p: &Pieza, g: u16) -> (Vec3, Vec3) { let (a, b) = (girar(p.a, g), girar(p.b, g)); let f = |i: usize| (a[i].min(b[i]) as f32 / 16.0, a[i].max(b[i]) as f32 / 16.0); let (x, y, z) = (f(0), f(1), f(2)); (v3(x.0, y.0, z.0), v3(x.1, y.1, z.1)) }

fn planta(t: T, y: i8) -> [Pieza; 2] { [c(1, y, 8, 15, 16, 8, t).aire(), c(8, y, 1, 8, 16, 15, t).aire()] }

/// La figura sin girar: el frente mira a z = 0. Para lo que se conecta, `e` trae los lados unidos (norte, este, sur, oeste).
fn figura(f: F, m: u16, e: u16) -> Vec<Pieza> {
    let (_, t, u, _) = FAMILIAS[f as usize].mats[m as usize];
    let (on, otra) = (e & ACTIVO > 0, e & OTRA > 0);
    let patas = |h: i8, t: T| [c(1, 0, 1, 3, h, 3, t), c(13, 0, 1, 15, h, 3, t), c(1, 0, 13, 3, h, 15, t), c(13, 0, 13, 15, h, 15, t)];
    let fuego = |x0: i8, y0: i8, z0: i8, x1: i8, y1: i8, z1: i8| c(x0, y0, z0, x1, y1, z1, if on { T::Fuego } else { T::Negro });
    let prende = |p: Pieza| if on { p.luz() } else { p };
    let cajon = |x0: i8, y0: i8, x1: i8, y1: i8, z: i8| [c(x0, y0, z, x1, y1, z + 1, u), c((x0 + x1) / 2 - 1, (y0 + y1) / 2, z - 1, (x0 + x1) / 2 + 1, (y0 + y1) / 2 + 1, z, T::Cobre).aire()];
    let mut v: Vec<Pieza> = vec![];
    match f {
        F::Puerta => {
            v.extend([c(0, 0, 0, 2, 16, 3, u), c(14, 0, 0, 16, 16, 3, u)]);
            if otra { v.extend([c(2, 13, 0, 14, 16, 3, u), c(2, 0, 0, 14, 2, 3, u), c(7, 2, 0, 9, 13, 3, u), c(2, 2, 1, 14, 13, 2, if m == 4 || m == 5 { t } else { T::Vidrio })]); }
            else { v.extend([c(2, 0, 0, 14, 3, 3, u), c(2, 14, 0, 14, 16, 3, u), c(2, 3, 1, 14, 14, 2, t), c(13, 11, 0, 15, 13, 4, T::Cobre).aire()]); }
            if on { for q in &mut v { (q.a, q.b) = ([q.a[2], q.a[1], q.a[0]], [q.b[2], q.b[1], q.b[0]]); } } // la hoja queda contra el costado
            if e & ESPEJO > 0 { for q in &mut v { (q.a[0], q.b[0]) = (16 - q.b[0], 16 - q.a[0]); } }
        }
        F::Porton => {
            v.extend([c(0, 2, 7, 2, 16, 9, u), c(14, 2, 7, 16, 16, 9, u)]);
            for x in [2, 8] { for y in [4, 11] { v.push(c(x, y, 7, x + 6, y + 2, 9, t)); } }
            v.push(c(6, 4, 7, 10, 13, 9, t)); v.push(c(3, 6, 7, 5, 11, 9, t)); v.push(c(11, 6, 7, 13, 11, 9, t));
            if on { for q in &mut v[2..] { let k = |x: i8| if x <= 8 { x } else { 16 - x }; let der = q.a[0] >= 8; let (a, b) = (k(q.a[0]).min(k(q.b[0])), k(q.a[0]).max(k(q.b[0]))); (q.a[0], q.b[0]) = if der { (14, 16) } else { (0, 2) }; (q.a[2], q.b[2]) = (9 + (a - 2).max(0), 9 + (b - 2).max(1)); q.choca = false; } }
        }
        F::Cerco => {
            v.push(c(6, 0, 6, 10, 16, 10, u));
            for k in 0..4 { if e >> k & 1 > 0 { for mut q in [c(7, 5, 0, 9, 7, 6, t), c(7, 11, 0, 9, 13, 6, t), c(7, 1, 1, 9, 15, 4, t)] { (q.a, q.b) = lado(q, k); v.push(q); } } }
        }
        F::Trampilla => { let mut q = [c(0, 0, 0, 16, 3, 2, u), c(0, 0, 14, 16, 3, 16, u), c(0, 0, 2, 2, 3, 14, u), c(14, 0, 2, 16, 3, 14, u), c(2, 1, 2, 14, 2, 14, t), c(7, 0, 2, 9, 3, 14, u)]; for q in &mut q { if on { (q.a, q.b) = ([q.a[0], q.a[2], 16 - q.b[1]], [q.b[0], q.b[2], 16 - q.a[1]]); } else if otra { (q.a[1], q.b[1]) = (16 - q.b[1], 16 - q.a[1]); } } v.extend(q); }
        F::Ventanal => {
            v.extend([c(0, 0, 6, 16, 1, 10, u), c(0, 15, 6, 16, 16, 10, u), c(0, 1, 6, 1, 15, 10, u), c(15, 1, 6, 16, 15, 10, u)]);
            for x in [1i8, 8] { let mut h = vec![c(x, 1, 7, x + 1, 15, 9, t), c(x + 6, 1, 7, x + 7, 15, 9, t), c(x + 1, 1, 7, x + 6, 2, 9, t), c(x + 1, 14, 7, x + 6, 15, 9, t), c(x + 1, 7, 7, x + 6, 8, 9, t), c(x + 1, 2, 8, x + 6, 14, 8, T::Vidrio)]; if on { for q in &mut h { let (a, b) = if x == 1 { (q.a[0] - 1, q.b[0] - 1) } else { (15 - q.b[0], 15 - q.a[0]) }; let (z0, z1) = (q.a[2] - 7, q.b[2] - 7); let b0 = if x == 1 { 1 } else { 13 }; (q.a[0], q.b[0]) = (b0 + z0, b0 + z1); (q.a[2], q.b[2]) = (6 - b.min(6), 6 - a.min(6)); q.choca = false; } } v.extend(h); }
        }
        F::Panel => { v.push(c(7, 0, 7, 9, 16, 9, T::Fierro)); for k in 0..4 { if e >> k & 1 > 0 { for mut q in [c(8, 1, 0, 8, 15, 7, T::Vidrio), c(7, 0, 0, 9, 1, 7, T::Fierro), c(7, 15, 0, 9, 16, 7, T::Fierro)] { (q.a, q.b) = lado(q, k); v.push(q); } } } }
        F::Nevada => { let n = ((e >> 2 & 7) as i8 + 1) * 2; let q = c(0, 0, 0, 16, n, 16, t); v.push(if n > 2 { q } else { q.aire() }); }
        F::Mata => { let n = [5, 9, 13, 16][(e >> 2 & 3) as usize]; for x in [4, 12] { v.push(c(x, 0, 0, x, n, 16, t).aire()); v.push(c(0, 0, x, 16, n, x, t).aire()); } }
        F::Tejado => v.extend([c(0, 0, 0, 16, 8, 16, t), c(0, 8, 8, 16, 16, 16, t)]),
        F::Cumbrera => v.push(if otra { c(0, 8, 0, 16, 16, 16, t) } else { c(0, 0, 0, 16, 8, 16, t) }),
        F::Losa => v.push(if otra { c(0, 8, 0, 16, 16, 16, t) } else { c(0, 0, 0, 16, 8, 16, t) }),
        F::Peldano => v.extend(if otra { [c(0, 8, 0, 16, 16, 16, t), c(0, 0, 8, 16, 8, 16, t)] } else { [c(0, 0, 0, 16, 8, 16, t), c(0, 8, 8, 16, 16, 16, t)] }),
        F::Escala => { v.extend([c(1, 0, 14, 3, 16, 16, u), c(13, 0, 14, 15, 16, 16, u)]); for y in [2, 6, 10, 14] { v.push(c(3, y, 14, 13, y + 1, 15, t)); } for q in &mut v { q.choca = false; } }
        F::Cama => {
            let bl = T::TelaBlanca;
            if otra { v.extend([c(0, 0, 13, 3, 3, 16, u), c(13, 0, 13, 16, 3, 16, u), c(0, 3, 0, 16, 5, 14, u), c(0, 3, 14, 16, 15, 16, u), c(1, 5, 0, 15, 8, 14, bl), c(0, 6, 0, 16, 9, 5, t), c(2, 8, 7, 14, 10, 13, bl)]); }
            else { v.extend([c(0, 0, 0, 3, 3, 3, u), c(13, 0, 0, 16, 3, 3, u), c(0, 3, 0, 16, 5, 16, u), c(0, 5, 0, 16, 10, 1, u), c(1, 5, 1, 15, 6, 16, bl), c(0, 6, 1, 16, 9, 16, t)]); }
        }
        F::Silla => { v.extend([c(2, 0, 2, 4, 7, 4, u), c(12, 0, 2, 14, 7, 4, u), c(2, 0, 12, 4, 7, 14, u), c(12, 0, 12, 14, 7, 14, u), c(2, 7, 2, 14, 9, 14, t), c(2, 9, 12, 4, 22, 14, u), c(12, 9, 12, 14, 22, 14, u), c(4, 18, 12, 12, 22, 13, t), c(4, 14, 12, 12, 16, 13, t), c(4, 11, 12, 12, 12, 13, t)]); }
        F::Sillon => v.extend([c(1, 0, 2, 15, 3, 15, u), c(3, 3, 1, 13, 8, 13, t), c(0, 3, 1, 3, 11, 15, t), c(13, 3, 1, 16, 11, 15, t), c(3, 3, 12, 13, 16, 16, t), c(4, 9, 11, 12, 14, 12, t)]),
        F::Sofa => v.extend([c(0, 0, 2, 16, 3, 15, u), c(0, 3, 1, 16, 8, 13, t), c(0, 8, 12, 16, 16, 16, t), c(1, 9, 11, 8, 14, 12, t), c(8, 9, 11, 15, 14, 12, t)]),
        F::Banca => v.extend([c(1, 0, 3, 3, 7, 13, u), c(13, 0, 3, 15, 7, 13, u), c(0, 7, 2, 16, 8, 5, t), c(0, 7, 6, 16, 8, 9, t), c(0, 7, 10, 16, 8, 13, t), c(1, 8, 13, 3, 16, 14, u), c(13, 8, 13, 15, 16, 14, u), c(0, 10, 12, 16, 12, 13, t), c(0, 13, 12, 16, 15, 13, t)]),
        F::Piso => { v.extend([c(3, 8, 3, 13, 10, 13, t), c(4, 4, 5, 5, 5, 11, u), c(11, 4, 5, 12, 5, 11, u)]); for (x, z) in [(4, 4), (10, 4), (4, 10), (10, 10)] { v.push(c(x, 0, z, x + 2, 8, z + 2, u)); } }
        F::Mesa => { v.push(c(0, 14, 0, 16, 16, 16, t)); for (x, z, a, b) in [(1, 1, 0, 3), (13, 1, 0, 1), (13, 13, 1, 2), (1, 13, 2, 3)] { if e >> a & 1 == 0 && e >> b & 1 == 0 { v.push(c(x, 0, z, x + 2, 14, z + 2, u)); } } }
        F::Meson => { v.extend([c(0, 0, 3, 16, 2, 16, T::Negro), c(0, 2, 2, 16, 14, 16, t), c(0, 14, 0, 16, 16, 16, T::Sillar)]); v.extend(cajon(1, 10, 15, 13, 1)); v.extend([c(1, 3, 1, 7, 9, 2, u), c(9, 3, 1, 15, 9, 2, u)]); }
        F::Escritorio => { v.extend([c(0, 14, 0, 16, 16, 16, t), c(0, 0, 1, 2, 14, 15, u), c(10, 0, 2, 16, 14, 15, t), c(2, 6, 14, 10, 14, 15, t)]); for y in [1, 5, 10] { v.extend(cajon(11, y, 15, y + 3, 1)); } }
        F::Velador => { v.extend([c(2, 2, 3, 14, 12, 15, t), c(1, 12, 2, 15, 14, 16, u)]); v.extend([c(2, 0, 3, 4, 2, 5, u), c(12, 0, 3, 14, 2, 5, u), c(2, 0, 13, 4, 2, 15, u), c(12, 0, 13, 14, 2, 15, u)]); v.extend(cajon(3, 8, 13, 11, 2)); v.extend(cajon(3, 3, 13, 7, 2)); }
        F::Baul => { v.extend([c(1, 0, 2, 15, 9, 14, t), c(0, 9, 1, 16, 14, 15, t), c(3, 0, 1, 5, 14, 15, T::Cobre), c(11, 0, 1, 13, 14, 15, T::Cobre), c(7, 7, 0, 9, 11, 1, T::Cobre).aire()]); }
        F::Comoda => { v.extend([c(0, 1, 2, 16, 14, 16, t), c(0, 14, 1, 16, 16, 16, u), c(1, 0, 3, 15, 1, 15, T::Negro)]); for y in [2, 6, 10] { v.extend(cajon(1, y, 7, y + 3, 1)); v.extend(cajon(9, y, 15, y + 3, 1)); } }
        F::Ropero => { v.extend([c(0, 0, 2, 16, 16, 16, t), c(1, if otra { 0 } else { 2 }, 1, 7, if otra { 14 } else { 16 }, 2, u), c(9, if otra { 0 } else { 2 }, 1, 15, if otra { 14 } else { 16 }, 2, u)]); if otra { v.push(c(0, 15, 1, 16, 16, 2, u)); } else { v.extend([c(6, 12, 0, 7, 15, 1, T::Cobre).aire(), c(9, 12, 0, 10, 15, 1, T::Cobre).aire()]); } }
        F::Estante => { v.extend([c(0, 0, 4, 1, 16, 16, t), c(15, 0, 4, 16, 16, 16, t), c(1, 0, 15, 15, 16, 16, u), c(1, 0, 4, 15, 1, 15, t), c(1, 7, 4, 15, 8, 15, t), c(1, 15, 4, 15, 16, 15, t), c(1, 1, 6, 12, 6, 14, T::Libros), c(3, 8, 6, 15, 14, 14, T::Libros)]); }
        F::Repisa => v.extend([c(0, 8, 8, 16, 9, 16, t), c(2, 5, 14, 3, 8, 16, u), c(13, 5, 14, 14, 8, 16, u), c(2, 9, 10, 7, 14, 14, T::Libros).aire(), c(11, 9, 11, 13, 13, 13, T::Greda).aire()]),
        F::LamparaMesa => v.extend([c(5, 0, 5, 11, 1, 11, t), c(7, 1, 7, 9, 7, 9, t), prende(c(4, 6, 4, 12, 13, 12, u))]),
        F::LamparaPie => if otra { v.extend([c(7, 0, 7, 9, 6, 9, t), prende(c(3, 5, 3, 13, 14, 13, u))]); } else { v.extend([c(4, 0, 4, 12, 1, 12, t), c(7, 1, 7, 9, 16, 9, t)]); },
        F::LamparaTecho => v.extend([c(6, 15, 6, 10, 16, 10, t), c(7, 9, 7, 9, 15, 9, t), prende(c(3, 4, 3, 13, 9, 13, u)), c(4, 9, 4, 12, 10, 12, t)]),
        F::Aplique => v.extend([c(6, 4, 14, 10, 10, 16, t), c(7, 6, 11, 9, 8, 14, t), prende(c(5, 8, 8, 11, 14, 14, u))]),
        F::Vela => { v.extend([c(5, 0, 5, 11, 1, 11, T::Cobre), c(7, 1, 7, 9, 7, 9, T::TelaBlanca)]); if on { v.push(c(7, 7, 7, 9, 10, 9, T::Fuego).luz()); } }
        F::CocinaLena => { v.extend([c(1, 0, 3, 15, 2, 15, T::Negro), c(0, 2, 2, 16, 14, 16, t), c(0, 14, 1, 16, 16, 16, T::Negro), c(8, 4, 1, 15, 11, 2, u), prende(fuego(1, 6, 1, 7, 11, 2)), c(1, 3, 1, 7, 5, 2, u), c(9, 10, 0, 14, 11, 1, T::Cobre).aire(), c(0, 11, 0, 16, 12, 1, T::Cobre).aire()]); }
        F::CocinaGas => { v.extend([c(0, 0, 1, 16, 14, 16, t), c(0, 14, 1, 16, 15, 16, u), c(1, 2, 0, 15, 10, 1, T::Negro), c(2, 10, 0, 14, 11, 1, T::Fierro).aire()]); for x in [2, 5, 9, 12] { v.push(c(x, 12, 0, x + 2, 13, 1, T::Negro).aire()); } for (x, z) in [(2, 3), (9, 3), (2, 10), (9, 10)] { v.push(c(x, 15, z, x + 5, 16, z + 5, T::Negro)); if on { v.push(c(x + 1, 16, z + 1, x + 4, 16, z + 4, T::FuegoAzul).luz()); } } }
        // el clásico tostador de lata: base con hoyitos, rejilla y mango de alambre
        F::Tostador => { v.extend([c(2, 0, 3, 14, 1, 15, T::LataHoyos), c(2, 1, 3, 3, 3, 15, T::Fierro), c(13, 1, 3, 14, 3, 15, T::Fierro), c(7, 1, 0, 9, 2, 3, T::Fierro)]); for x in [4, 6, 8, 10, 12] { v.push(c(x, 2, 3, x + 1, 3, 15, T::Fierro)); } v.extend([c(2, 2, 8, 14, 3, 9, T::Fierro)]); if on { v.extend([c(3, 1, 4, 13, 1, 14, T::Fuego).luz(), c(3, 3, 4, 8, 5, 9, T::PanCorteza), c(8, 3, 9, 13, 5, 14, T::PanCorteza)]); } }
        F::Horno => { v.extend([c(0, 0, 0, 16, 5, 16, T::Ladrillo), c(1, 5, 2, 15, 12, 16, T::Adobe), c(3, 12, 4, 13, 15, 14, T::Adobe), c(4, 6, 1, 12, 11, 2, T::Ladrillo), prende(fuego(5, 5, 0, 11, 10, 1))]); }
        F::Parrilla => { v.extend(patas(8, T::Fierro)); v.extend([c(0, 8, 1, 16, 12, 15, t), c(1, 12, 2, 15, 13, 14, if on { T::Ardiente } else { T::Negro })]); if on { v.last_mut().unwrap().brilla = true; } for x in [2, 5, 8, 11, 14] { v.push(c(x, 14, 1, x + 1, 15, 15, T::Fierro)); } v.push(c(0, 14, 1, 16, 15, 2, T::Fierro)); v.push(c(0, 14, 14, 16, 15, 15, T::Fierro)); }
        F::Fogon => { v.extend([c(1, 0, 6, 15, 3, 9, T::TroncoLenga), c(6, 1, 1, 9, 4, 15, T::TroncoUlmo)]); for (x, z) in [(1, 1), (12, 1), (1, 12), (12, 12), (6, 0), (6, 14), (0, 6), (14, 6)] { v.push(c(x, 0, z, (x + 3).min(16), 2, (z + 3).min(16), T::Roca)); } if on { v.extend([c(3, 3, 8, 13, 15, 8, T::Llama).luz(), c(8, 3, 3, 8, 15, 13, T::Llama).luz()]); } for q in &mut v { q.choca = q.b[1] < 5; } }
        F::Bosca => { v.extend(patas(3, T::Negro)); v.extend([c(1, 3, 2, 15, 13, 15, t), c(0, 13, 1, 16, 14, 16, T::Negro), prende(fuego(4, 5, 1, 12, 11, 2)), c(6, 14, 9, 10, 16, 13, T::Fierro)]); }
        F::Parafina => { v.extend([c(3, 0, 3, 13, 2, 13, u), c(4, 2, 4, 12, 5, 12, t), prende(c(5, 5, 5, 11, 12, 11, if on { T::Fuego } else { T::Fierro })), c(4, 12, 4, 12, 13, 12, u), c(7, 13, 4, 9, 15, 5, T::Fierro).aire()]); for (x, z) in [(4, 4), (11, 4), (4, 11), (11, 11)] { v.push(c(x, 5, z, x + 1, 12, z + 1, T::Fierro)); } }
        F::Microondas => v.extend([c(1, 0, 4, 15, 9, 15, t), prende(c(2, 1, 3, 10, 8, 4, if on { T::Ambar } else { T::Negro })), c(11, 1, 3, 14, 8, 4, u), c(12, 6, 2, 13, 7, 3, T::Negro).aire()]),
        F::Hervidor => { v.extend([c(5, 0, 5, 11, 1, 11, T::Negro), c(5, 1, 5, 11, 8, 11, t), c(6, 8, 6, 10, 9, 10, T::Negro), c(7, 5, 3, 9, 8, 5, t), c(7, 2, 12, 9, 8, 13, T::Negro).aire(), c(7, 7, 11, 9, 8, 12, T::Negro).aire()]); if on { v.push(c(7, 9, 7, 9, 10, 9, T::Ambar).luz()); } }
        F::Juguera => v.extend([c(5, 0, 5, 11, 4, 11, t), c(5, 4, 5, 11, 12, 11, T::Vidrio), c(6, 4, 6, 10, if on { 10 } else { 7 }, 10, T::Fruta), c(5, 12, 5, 11, 13, 11, T::Negro), c(7, 1, 4, 9, 3, 5, T::Negro).aire()]),
        F::Refrigerador => if otra { v.extend([c(0, 0, 2, 16, 15, 16, t), c(0, 0, 1, 16, 14, 2, t), c(2, 1, 0, 3, 8, 1, u).aire(), c(9, 7, 0, 12, 10, 1, T::ZincRojo).aire()]); } else { v.extend([c(1, 0, 3, 15, 1, 15, T::Negro), c(0, 1, 2, 16, 16, 16, t), c(0, 1, 1, 16, 15, 2, t), c(2, 8, 0, 3, 14, 1, u).aire()]); },
        F::Lavadora => v.extend([c(0, 0, 1, 16, 14, 16, t), c(0, 14, 1, 16, 16, 16, u), c(3, 2, 0, 13, 11, 1, u), prende(c(5, 3, 0, 11, 10, 0, if on { T::Agua } else { T::Negro })), c(11, 12, 0, 14, 13, 1, T::Negro).aire()]),
        F::Ventilador => { v.extend([c(4, 0, 5, 12, 1, 13, t), c(7, 1, 8, 9, 7, 10, u), c(6, 8, 8, 10, 12, 11, t), c(1, 3, 6, 2, 16, 8, u), c(14, 3, 6, 15, 16, 8, u), c(2, 3, 6, 14, 4, 8, u), c(2, 15, 6, 14, 16, 8, u)]); if on { v.push(c(2, 4, 7, 14, 15, 7, T::Aspas).aire()); } else { v.extend([c(3, 9, 7, 13, 11, 8, t), c(7, 5, 7, 9, 14, 8, t)]); } }
        F::Televisor => v.extend([c(3, 0, 6, 13, 1, 12, T::Negro), c(7, 1, 8, 9, 3, 10, T::Negro), c(0, 3, 7, 16, 14, 10, T::Negro), prende(c(1, 4, 6, 15, 13, 7, if on { T::PantallaTele } else { T::PantallaApagada }))]),
        F::Radio => { v.extend([c(1, 0, 5, 15, 8, 12, t), c(2, 1, 4, 7, 7, 5, T::Fierro), c(9, 4, 4, 14, 7, 5, if on { T::Ambar } else { T::Negro }), c(9, 1, 4, 11, 3, 5, T::Cobre).aire(), c(12, 1, 4, 14, 3, 5, T::Cobre).aire(), c(13, 8, 10, 14, 15, 11, T::Fierro).aire(), c(4, 8, 8, 12, 10, 9, u).aire()]); if on { v[2].brilla = true; } }
        F::Computador => v.extend([c(4, 0, 9, 12, 1, 14, T::Negro), c(7, 1, 11, 9, 3, 12, T::Negro), c(1, 3, 10, 15, 13, 12, T::Negro), prende(c(2, 4, 9, 14, 12, 10, if on { T::PantallaPc } else { T::PantallaApagada })), c(2, 0, 2, 11, 1, 6, T::Teclas), c(12, 0, 3, 14, 1, 6, T::Fierro)]),
        F::Lavaplatos => { v.extend([c(0, 0, 1, 16, 12, 16, T::TablasAlerce), c(0, 12, 0, 16, 13, 16, t), c(0, 13, 0, 16, 15, 2, t), c(0, 13, 13, 16, 15, 16, t), c(0, 13, 2, 2, 15, 13, t), c(14, 13, 2, 16, 15, 13, t), c(7, 15, 13, 9, 16, 15, T::Fierro), c(7, 15, 8, 9, 16, 13, T::Fierro), c(1, 1, 0, 7, 11, 1, T::TablasLenga), c(9, 1, 0, 15, 11, 1, T::TablasLenga)]); if on { v.push(c(2, 14, 2, 14, 14, 13, T::Agua).aire()); v.push(c(7, 14, 8, 9, 15, 9, T::Agua).aire()); } }
        F::Lavamanos => { v.extend([c(6, 0, 8, 10, 10, 12, t), c(2, 10, 3, 14, 11, 16, t), c(2, 11, 3, 14, 14, 4, t), c(2, 11, 13, 14, 14, 16, t), c(2, 11, 4, 3, 14, 13, t), c(13, 11, 4, 14, 14, 13, t), c(7, 14, 12, 9, 16, 14, u), c(7, 15, 9, 9, 16, 12, u)]); if on { v.push(c(3, 13, 4, 13, 13, 13, T::Agua).aire()); } }
        F::Bano => v.extend([c(5, 0, 4, 11, 5, 12, t), c(3, 5, 2, 13, 7, 12, t), c(4, 7, 3, 12, 8, 12, T::TablasAlerce), c(5, 8, 5, 11, 8, 11, T::Agua), c(3, 5, 12, 13, 15, 16, t), c(2, 15, 11, 14, 16, 16, t), c(7, 13, 11, 9, 14, 12, u).aire()]),
        F::Tina => { v.extend([c(0, 1, 0, 16, 3, 16, t), c(0, 3, 0, 2, 11, 16, t), c(14, 3, 0, 16, 11, 16, t), c(2, 8, 0, 14, 8, 16, T::Agua).aire()]); if otra { v.extend([c(2, 3, 14, 14, 11, 16, t), c(7, 11, 13, 9, 15, 15, u), c(7, 14, 10, 9, 15, 13, u), c(1, 0, 12, 4, 1, 15, u), c(12, 0, 12, 15, 1, 15, u)]); } else { v.extend([c(2, 3, 0, 14, 11, 2, t), c(1, 0, 1, 4, 1, 4, u), c(12, 0, 1, 15, 1, 4, u)]); } }
        F::Ducha => { v.extend([c(7, 0, 14, 9, 16, 16, T::Fierro).aire(), c(7, 14, 6, 9, 16, 14, T::Fierro).aire(), c(5, 13, 4, 11, 14, 10, T::Fierro).aire()]); if on { for (x, z) in [(5, 5), (8, 4), (10, 7), (6, 9), (9, 9)] { v.push(c(x, 0, z, x + 1, 13, z, T::Agua).aire()); } } }
        F::Espejo => v.extend([c(2, 0, 15, 14, 1, 16, t), c(2, 15, 15, 14, 16, 16, t), c(2, 1, 15, 3, 15, 16, t), c(13, 1, 15, 14, 15, 16, t), c(3, 1, 15, 13, 15, 16, T::Espejo)].map(Pieza::aire)),
        F::Cuadro => v.extend([c(0, 1, 15, 16, 2, 16, u), c(0, 14, 15, 16, 15, 16, u), c(0, 2, 15, 1, 14, 16, u), c(15, 2, 15, 16, 14, 16, u), c(1, 2, 15, 15, 14, 16, t)].map(Pieza::aire)),
        F::RelojPared => v.extend([c(3, 3, 14, 13, 13, 16, t), c(4, 4, 13, 12, 12, 14, T::Reloj)].map(Pieza::aire)),
        F::RelojPie => if otra { v.extend([c(3, 0, 5, 13, 13, 14, t), c(2, 13, 4, 14, 15, 15, u), c(4, 2, 4, 12, 10, 5, T::Reloj)]); } else { v.extend([c(2, 0, 4, 14, 3, 15, u), c(3, 3, 5, 13, 16, 14, t), c(5, 4, 4, 11, 15, 5, T::Vidrio), c(7, 5, 4, 9, 14, 5, T::Cobre)]); },
        F::Alfombra => v.push(c(0, 0, 0, 16, 1, 16, t).aire()),
        F::Cortina => { v.push(c(0, 15, 14, 16, 16, 15, T::Cobre).aire()); if on { v.extend([c(0, 0, 13, 3, 15, 16, t).aire(), c(13, 0, 13, 16, 15, 16, t).aire()]); } else { for x in 0..4 { v.push(c(x * 4, 0, 13 + x % 2, x * 4 + 4, 15, 14 + x % 2, t).aire()); } } }
        F::Macetero => { v.extend([c(4, 0, 4, 12, 5, 12, t), c(3, 5, 3, 13, 7, 13, t), c(4, 7, 4, 12, 7, 12, T::Tierra)]); v.extend(planta(u, 7)); }
        F::Barril => v.extend([c(2, 0, 2, 14, 16, 14, t), c(1, 3, 1, 15, 13, 15, t), c(1, 4, 1, 15, 5, 15, T::Fierro), c(1, 11, 1, 15, 12, 15, T::Fierro)]),
        F::Basurero => v.extend([c(3, 0, 3, 13, 12, 13, t), c(2, 12, 2, 14, 13, 14, u), c(7, 13, 7, 9, 14, 9, u)]),
        F::Telar => v.extend([c(0, 0, 9, 2, 16, 11, u), c(14, 0, 9, 16, 16, 11, u), c(0, 0, 5, 2, 2, 15, u), c(14, 0, 5, 16, 2, 15, u), c(2, 14, 9, 14, 16, 11, t), c(2, 2, 9, 14, 4, 11, t), c(2, 4, 10, 14, 10, 10, T::TelarRojo), c(3, 10, 10, 13, 14, 10, T::TelaBlanca)]),
        F::Guitarra => v.extend([c(4, 1, 9, 12, 5, 12, t), c(5, 5, 9, 11, 8, 12, t), c(7, 5, 8, 9, 15, 10, u), c(6, 14, 8, 10, 16, 10, T::Negro), c(7, 3, 8, 9, 5, 9, T::Negro), c(3, 0, 6, 13, 1, 14, T::Negro)]),
        F::Bombo => v.extend([c(3, 1, 3, 13, 12, 13, t), c(2, 0, 2, 14, 1, 14, T::Cobre), c(2, 12, 2, 14, 13, 14, T::Cobre), c(3, 13, 3, 13, 13, 13, T::Cuero), c(5, 14, 6, 14, 15, 7, u).aire()]),
        F::Piano => v.extend([c(0, 0, 8, 16, 16, 16, t), c(0, 7, 1, 16, 9, 8, t), c(0, 0, 1, 2, 7, 3, u), c(14, 0, 1, 16, 7, 3, u), c(1, 9, 2, 15, 10, 7, T::Teclas), c(3, 10, 7, 13, 14, 8, T::TelaBlanca)]),
        F::Campana => v.extend([c(7, 13, 7, 9, 16, 9, T::Fierro), c(5, 9, 5, 11, 13, 11, T::Cobre), c(4, 5, 4, 12, 9, 12, T::Cobre), c(3, 3, 3, 13, 5, 13, T::Cobre), c(7, 1, 7, 9, 3, 9, T::Negro)]),
        F::Pizarron => v.extend([c(0, 1, 15, 16, 2, 16, t), c(0, 15, 15, 16, 16, 16, t), c(0, 2, 15, 16, 15, 16, T::Pizarra), c(0, 1, 13, 16, 2, 15, t)].map(Pieza::aire)),
        F::Tetera => v.extend([c(2, 0, 4, 9, 6, 11, T::Fierro), c(4, 6, 6, 7, 7, 9, T::Negro), c(9, 3, 7, 11, 6, 8, T::Fierro), c(11, 0, 9, 15, 4, 13, T::TablasUlmo), c(12, 4, 10, 14, 4, 12, T::Musgo), c(13, 4, 11, 14, 8, 12, T::Fierro)].map(Pieza::aire)),
        F::Libros => v.extend([c(3, 0, 3, 13, 2, 12, T::ZincRojo), c(4, 2, 4, 13, 4, 12, T::Lapis), c(3, 4, 5, 11, 6, 12, T::ZincVerde), c(5, 6, 5, 12, 7, 11, T::ZincAmarillo)]),
        F::Frutera => v.extend([c(5, 0, 5, 11, 1, 11, u), c(2, 1, 2, 14, 3, 14, t), c(3, 3, 3, 7, 7, 7, T::Fruta), c(8, 3, 4, 12, 7, 8, T::Musgo), c(5, 3, 8, 9, 7, 12, T::ZincAmarillo), c(9, 3, 9, 12, 6, 12, T::Fruta)]),
        F::Elastica => { v.extend(patas(6, T::Fierro)); v.extend([c(0, 6, 0, 16, 8, 2, T::ZincCeleste), c(0, 6, 14, 16, 8, 16, T::ZincCeleste), c(0, 6, 2, 2, 8, 14, T::ZincCeleste), c(14, 6, 2, 16, 8, 14, T::ZincCeleste), c(2, 7, 2, 14, 7, 14, T::Negro)]); v.last_mut().unwrap().a[1] = 6; }
        F::Comedero => v.extend([c(1, 0, 5, 3, 4, 11, u), c(13, 0, 5, 15, 4, 11, u), c(0, 4, 3, 16, 5, 13, t), c(0, 5, 3, 16, 9, 4, t), c(0, 5, 12, 16, 9, 13, t), c(0, 5, 4, 1, 9, 12, t), c(15, 5, 4, 16, 9, 12, t), c(1, 5, 4, 15, 8, 12, T::Paja)]),
        F::Cable => return cable(m, 0b110011),
        F::Mando => {
            // sin OTRA cuelga de la pared (atrás, z = 16); con OTRA se apoya en el suelo
            let base = |v: &mut Vec<Pieza>, a: i8, b: i8| { if otra { v.push(c(a, 0, b, 16 - a, 2, 16 - b, t)); } else { v.push(c(a, b, 14, 16 - a, 16 - b, 16, t)); } };
            match m {
                0 => { base(&mut v, 5, 3); if otra { v.extend(if on { [c(7, 2, 5, 9, 8, 7, u), c(7, 7, 3, 9, 12, 5, u)] } else { [c(7, 2, 9, 9, 8, 11, u), c(7, 7, 11, 9, 12, 13, u)] }); } else { v.extend(if on { [c(7, 6, 9, 9, 8, 14, u), c(7, 3, 6, 9, 5, 10, u)] } else { [c(7, 8, 9, 9, 10, 14, u), c(7, 11, 6, 9, 13, 10, u)] }); } }
                1 | 2 => { let h = if on { 1 } else { 3 }; v.push(if otra { c(5, 0, 6, 11, h, 10, t) } else { c(5, 6, 16 - h, 11, 10, 16, t) }); }
                3 => { base(&mut v, 2, 2); let h = if on { 3 } else { 6 }; v.push(prende(if otra { c(4, 2, 4, 12, h, 12, u) } else { c(4, 4, 16 - h, 12, 12, 14, u) })); }
                4 => { base(&mut v, 3, 3); v.extend(if otra { [c(5, 2, 5, 11, 5, 11, u), c(7, 5, 5, 9, 6, 8, T::Negro)] } else { [c(5, 5, 11, 11, 11, 14, u), c(7, 8, 10, 9, 11, 11, T::Negro)] }); }
                _ => { base(&mut v, 3, 1); for x in [5, 9] { v.extend(if otra { [c(x, 2, 2, x + 2, 5, 4, u), c(x, 2, 12, x + 2, 5, 14, u)] } else { [c(x, 12, 11, x + 2, 14, 14, u), c(x, 2, 11, x + 2, 4, 14, u)] });
                        v.push(match (otra, on) { (true, true) => c(x, 4, 3, x + 2, 5, 13, u), (true, false) => c(x, 4, 12, x + 2, 13, 13, u), (false, true) => c(x, 3, 11, x + 2, 13, 12, u), (false, false) => c(x, 3, 3, x + 2, 4, 12, u) }); }
                    v.push(match (otra, on) { (true, true) => c(5, 5, 2, 11, 7, 3, T::Negro), (true, false) => c(5, 13, 12, 11, 14, 13, T::Negro), (false, true) => c(5, 13, 10, 11, 14, 12, T::Negro), (false, false) => c(5, 3, 2, 11, 4, 3, T::Negro) }); }
            }
            for q in &mut v { q.choca = false; }
        }
        F::Placa => { v.push(c(1, 0, 1, 15, if on { 1 } else { 2 }, 15, t).aire()); if m == 1 { v.push(c(3, 0, 3, 13, if on { 1 } else { 2 }, 13, u).aire()); v.last_mut().unwrap().b[1] += 0; } }
        F::Sensor => match m {
            0 => v.extend([c(0, 0, 0, 16, 5, 16, u), c(1, 5, 1, 15, 6, 15, t)]),
            2 => v.extend([c(1, 0, 1, 15, 3, 15, u), c(3, 3, 3, 5, 7, 13, u), c(11, 3, 3, 13, 7, 13, u), c(5, 3, 3, 11, 7, 5, u), c(5, 3, 11, 11, 7, 13, u), c(5, 3, 5, 11, 4, 11, t)]),
            7 => v.extend([c(0, 0, 2, 16, 16, 16, u), c(1, 1, 1, 15, 15, 2, t)]),
            _ => v.extend([c(1, 1, 3, 15, 15, 16, u), c(4, 4, 1, 12, 12, 3, T::Negro), prende(c(5, 5, 0, 11, 11, 1, t)), c(0, 0, 6, 16, 2, 16, T::Chapa)]),
        },
        F::Compuerta => { v.extend([c(1, 0, 1, 15, 2, 15, t), c(7, 2, 0, 9, 3, 5, T::Cobre), c(5, 2, 5, 11, 5, 11, T::Negro), c(6, 5, 6, 10, 6, 10, u), c(1, 2, 7, 5, 3, 9, T::Cobre), c(11, 2, 7, 15, 3, 9, T::Cobre), c(7, 2, 11, 9, 3, 15, T::Cobre)]); v.push(prende(c(7, 3, 1, 9, 5, 3, if on { T::Ambar } else { T::Negro }))); }
        F::Modulo => {
            v.extend([c(1, 0, 1, 15, 2, 15, t), c(7, 2, 0, 9, 3, 4, T::Cobre)]);
            if m >= 8 { v.extend([c(3, 2, 4, 13, 6, 12, T::Negro), c(5, 6, 6, 11, 7, 10, u), c(7, 2, 12, 9, 3, 16, T::Cobre)]); }
            else { v.extend([c(3, 2, 4, 13, 5, 13, T::Negro), c(4, 5, 5, 12, 6, 12, u), c(1, 2, 7, 3, 3, 9, T::Cobre), c(13, 2, 7, 15, 3, 9, T::Cobre), c(7, 2, 13, 9, 3, 15, T::Cobre)]); }
            v.push(prende(c(12, 2, 2, 14, 4, 4, if on { T::Ambar } else { T::Negro })));
        }
        F::Antena => { v.extend([c(4, 0, 4, 12, 3, 12, t), c(7, 3, 7, 9, 13, 9, T::Fierro), c(6, 13, 6, 10, 16, 10, u)]); for (a, b, y) in [(3, 13, 7), (4, 12, 10)] { v.push(c(a, y, 7, b, y + 1, 9, T::Fierro)); } }
        F::Led => v.extend([c(0, 0, 0, 16, 16, 16, T::LedApagado)]),
        F::Pantalla => v.extend([c(0, 0, 1, 16, 16, 4, T::LedApagado), c(1, 1, 4, 15, 15, 6, T::Chapa), c(5, 5, 6, 11, 11, 7, T::LataHoyos)]),
        F::Piston => { let h = if on { 4 } else { 0 }; v.push(c(0, 0, 4, 16, 16, 16, T::Bolones)); if on { v.push(c(6, 6, 0, 10, 10, 4, T::Fierro)); } else { v.push(c(0, 0, h, 16, 16, 4, t)); } v.push(c(0, 0, 14, 16, 16, 16, u)); v[0].b[2] = 14; }
        F::Brazo => v.extend([c(0, 0, 0, 16, 16, 4, t), c(6, 6, 4, 10, 10, 16, T::Fierro)]),
        F::Maquina => { v.extend([c(0, 0, 2, 16, 16, 16, u), c(1, 1, 1, 15, 15, 2, T::Negro)]); match m { 0 => v.extend([c(4, 4, 0, 12, 12, 1, T::Fierro), prende(c(12, 12, 0, 14, 14, 1, if on { T::Ambar } else { T::Negro }))]), _ => v.extend([c(2, 2, 0, 14, 14, 1, t), prende(c(13, 14, 0, 15, 15, 1, if on { T::Ambar } else { T::Negro }))]) } if m == 0 { v.push(c(3, 3, 0, 13, 13, 1, t)); v.remove(2); } }
        F::Parlante => v.extend([c(1, 0, 2, 15, 16, 15, T::TablasUlmo), c(2, 1, 1, 14, 15, 2, T::Negro), c(4, 9, 0, 12, 14, 1, T::Rejilla), c(3, 2, 0, 13, 8, 1, T::Rejilla)]),
        F::Correa => v.extend([c(0, 0, 0, 2, 5, 16, T::Franjas), c(14, 0, 0, 16, 5, 16, T::Franjas), c(2, 1, 0, 14, 4, 16, T::Cinta)]),
        F::Embudo => v.extend([c(0, 10, 0, 16, 16, 2, T::Chapa), c(0, 10, 14, 16, 16, 16, T::Chapa), c(0, 10, 2, 2, 16, 14, T::Chapa), c(14, 10, 2, 16, 16, 14, T::Chapa), c(2, 10, 2, 14, 11, 14, T::Negro), c(4, 4, 4, 12, 10, 12, T::Chapa), c(6, 0, 6, 10, 4, 10, T::Fierro)]),
        F::Bateria => v.extend([c(1, 0, 1, 15, 14, 15, T::Negro), c(0, 3, 0, 16, 5, 16, T::Cobre), c(0, 9, 0, 16, 11, 16, T::Cobre), c(3, 14, 3, 6, 16, 6, T::OroPulido), c(10, 14, 10, 13, 16, 13, T::Cristal), c(5, 5, 0, 11, 9, 1, T::Ambar).luz()]),
        F::Maqueta => v.push(c(0, 0, 0, 16, 1, 16, T::Chapa)),
        F::Nido => v.extend([c(1, 0, 1, 15, 4, 15, t), c(2, 4, 2, 14, 5, 14, T::Paja), c(5, 5, 6, 7, 7, 8, T::TelaBlanca), c(9, 5, 8, 11, 7, 10, T::TelaBlanca)]),
    }
    v
}
/// Un cable según a qué lados se une: un bit por cara, en el orden del motor (+x, -x, +y, -y, +z, -z).
pub fn cable(m: u16, une: u8) -> Vec<Pieza> {
    let (_, t, _, _) = CABLES[m as usize]; let g = |k: usize| une >> k & 1 > 0; let mut v = vec![c(6, 0, 6, 10, 3, 10, t)]; if m > 0 { v.push(c(7, 3, 7, 9, 4, 9, T::Cobre)); }
    for (k, a, b) in [(0, [10, 0, 7], [16, 2, 9]), (1, [0, 0, 7], [6, 2, 9]), (4, [7, 0, 10], [9, 2, 16]), (5, [7, 0, 0], [9, 2, 6])] { if g(k) { v.push(c(a[0], a[1], a[2], b[0], b[1], b[2], t)); } }
    if g(2) { v.push(c(7, 3, 7, 9, 16, 9, t)); }
    for q in &mut v { q.choca = false; } v
}
static CABLEADO: LazyLock<Vec<Box<[Pieza]>>> = LazyLock::new(|| (0..CABLES.len() as u16 * 64).map(|i| cable(i / 64, (i % 64) as u8).into_boxed_slice()).collect());
/// Dibujo de un cable ya con sus uniones.
pub fn cableado(b: Bloque, une: u8) -> &'static [Pieza] { &CABLEADO[familia(b).map_or(0, |f| f.1 as usize) * 64 + (une & 63) as usize] }
/// Si un cable se tiende hacia lo que hay en su cara `k`.
pub fn cable_une(b: Bloque, o: Bloque, k: usize) -> bool { match (familia(b), familia(o)) { (Some((F::Cable, a)), Some((F::Cable, c))) => puelche::circuito::se_unen(a as u8, c as u8), _ => match crate::cobre::parte(o) { Some(puelche::circuito::Parte::Pieza { lee, da }) => (lee | da) >> (k ^ 1) & 1 > 0, _ => false } } }
/// Mira hacia arriba (OTRA) o hacia abajo (ESPEJO), además de los cuatro lados.
pub fn seis_lados(f: F) -> bool { matches!(f, F::Piston | F::Brazo | F::Maquina) }
/// Cara del motor hacia la que mira el frente.
pub fn cara_frente(b: Bloque) -> usize { let e = estado(b); if familia(b).is_some_and(|q| seis_lados(q.0)) { if e & OTRA > 0 { return 2; } if e & ESPEJO > 0 { return 3; } } [5, 0, 4, 1][(e & GIRO) as usize] }
/// Lleva una pieza dibujada hacia el norte al lado `k`.
fn lado(q: Pieza, k: u16) -> ([i8; 3], [i8; 3]) { let (a, b) = (girar(q.a, k), girar(q.b, k)); (std::array::from_fn(|i| a[i].min(b[i])), std::array::from_fn(|i| a[i].max(b[i]))) }

static FIGURAS: LazyLock<Vec<Box<[Pieza]>>> = LazyLock::new(|| {
    let mut v = Vec::with_capacity(FAMILIAS.len() * 16 * 32);
    for f in TODAS { for m in 0..16u16 { for e in 0..32u16 {
        let q = &FAMILIAS[*f as usize];
        v.push(if (m as usize) < q.mats.len() && (q.modo == Modo::Conecta || e & GIRO == 0) { let mut p = if seis_lados(*f) && e & (OTRA | ESPEJO) > 0 { figura(*f, m, e & !(OTRA | ESPEJO)).into_iter().map(|mut q| { let (a, b) = (q.a, q.b); if e & OTRA > 0 { (q.a, q.b) = ([a[0], 16 - b[2], a[1]], [b[0], 16 - a[2], b[1]]); } else { (q.a, q.b) = ([a[0], a[2], 16 - b[1]], [b[0], b[2], 16 - a[1]]); } q }).collect() } else { figura(*f, m, e) }; let c: Vec<_> = p.iter().map(|p| (p.a.map(f32::from), p.b.map(f32::from))).collect(); for (p, s) in p.iter_mut().zip(puelche::grafico::cajas::separar(&c)) { p.sep = s; } p.into_boxed_slice() } else { Box::default() });
    } } }
    v
});
/// Cajas de un bloque ya resuelto con [`visto`], y cuánto hay que girarlas.
pub fn piezas(b: Bloque) -> (&'static [Pieza], u16) {
    let Some((f, m)) = familia(b) else { return (&[], 0) };
    let e = estado(b);
    let (e, g) = if modo(b) == Modo::Conecta { (e, 0) } else { (e & !GIRO, e & GIRO) };
    (&FIGURAS[f as usize * 512 + m as usize * 32 + e as usize], g)
}
/// Para cercos, paneles y mesas: agrega al estado con qué vecinos se une. `lee` recibe dx, dz.
pub fn visto(b: Bloque, lee: impl Fn(i32, i32) -> Bloque) -> Bloque {
    let Some((f, _)) = familia(b) else { return b };
    if modo(b) != Modo::Conecta { return b; }
    let mut e = 0;
    for k in 0..4u16 {
        let d = frente(k);
        let n = lee(d[0], d[2]);
        let une = match (f, familia(n)) {
            (F::Mesa, _) => tipo(n) == tipo(b),
            (F::Cerco, Some((F::Cerco, _))) => true,
            (F::Cerco, Some((F::Porton, _))) => (estado(n) ^ k) & 1 == 1, // solo por los costados del portón
            (F::Panel, Some((F::Panel | F::Ventanal, _))) => true,
            (_, None) => opaco(n) || (f == F::Panel && matches!(n, VENTANA | VIDRIO)),
            _ => false,
        };
        e |= (une as u16) << k;
    }
    con_estado(b, e)
}
/// Sostiene plantas y objetos apoyados encima.
pub fn sostiene(b: Bloque) -> bool { opaco(b) || (def(b).forma == Figura::Mueble && piezas(con_estado(b, estado(b) & !GIRO)).0.iter().any(|p| p.choca && p.b[1] == 16)) }
/// Se cuelga de la pared: mira hacia donde mira la cara que se tocó.
pub fn de_pared(b: Bloque) -> bool { matches!(familia(b), Some((F::Aplique | F::Espejo | F::Cuadro | F::RelojPared | F::Pizarron | F::Repisa | F::Escala | F::Cortina, _))) }
/// Alto con el que un cerco detiene: no se salta, aunque se vea de un bloque.
fn alto_choque(b: Bloque, y: f32) -> f32 { if es(b, F::Cerco) || (es(b, F::Porton) && estado(b) & ACTIVO == 0) { 1.5 } else { y } }
/// Agrega las cajas sólidas de un bloque puesto en `c`.
pub fn solidos(b: Bloque, c: [i32; 3], lee: impl Fn(i32, i32) -> Bloque, v: &mut Vec<Solido>) {
    let o = v3(c[0] as f32, c[1] as f32, c[2] as f32);
    if def(b).forma != Figura::Mueble { if solido(b) { v.push(Solido { min: o, max: o + v3(1.0, 1.0, 1.0) }); } return; }
    let (p, g) = piezas(visto(b, lee));
    for q in p.iter().filter(|q| q.choca) { let (a, mut z) = extremos(q, g); z.y = alto_choque(b, z.y); v.push(Solido { min: o + a, max: o + z }); }
}
/// Rayo contra la figura exacta.
pub fn rayo_figura(b: Bloque, c: [i32; 3], o: Vec3, d: Vec3, lee: impl Fn(i32, i32) -> Bloque) -> Option<(f32, [i32; 3])> {
    let k = v3(c[0] as f32, c[1] as f32, c[2] as f32);
    let (p, g) = piezas(visto(b, lee));
    p.iter().filter_map(|q| { let (a, z) = extremos(q, g); let e = v3(0.012, 0.012, 0.012); Solido { min: k + a - e, max: k + z + e }.rayo(o, d) }).min_by(|a, b| a.0.total_cmp(&b.0))
}
/// Caja que envuelve la figura, para el contorno.
pub fn contorno(b: Bloque) -> (Vec3, Vec3) { let (p, g) = piezas(b); p.iter().map(|q| extremos(q, g)).reduce(|a, b| (v3(a.0.x.min(b.0.x), a.0.y.min(b.0.y), a.0.z.min(b.0.z)), v3(a.1.x.max(b.1.x), a.1.y.max(b.1.y), a.1.z.max(b.1.z)))).unwrap_or((Vec3::CERO, v3(1.0, 1.0, 1.0))) }
/// Las seis caras de una pieza sin girar: normal, esquinas y coordenadas de textura (en dieciseisavos).
pub fn caras(p: &Pieza) -> [([i8; 3], [[i8; 3]; 4], [[i8; 2]; 4]); 6] {
    let ([x0, y0, z0], [x1, y1, z1]) = (p.a, p.b);
    let f = |n: [i8; 3], q: [[i8; 3]; 4], uv: fn([i8; 3]) -> [i8; 2]| (n, q, q.map(uv));
    [f([1, 0, 0], [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]], |p| [16 - p[2], 16 - p[1]]), f([-1, 0, 0], [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], |p| [p[2], 16 - p[1]]),
     f([0, 1, 0], [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]], |p| [p[0], p[2]]), f([0, -1, 0], [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], |p| [p[0], 16 - p[2]]),
     f([0, 0, 1], [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], |p| [p[0], 16 - p[1]]), f([0, 0, -1], [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]], |p| [16 - p[0], 16 - p[1]])]
}
/// Punto girado, en dieciseisavos. Las normales se giran sin el corrimiento del centro.
/// Cuánto se saca una cara, en bloques.
pub const SEPARA: f32 = 0.0022;
pub fn girar_punto(p: [i8; 3], g: u16) -> [i8; 3] { girar(p, g) }
pub fn girar_normal(n: [i8; 3], g: u16) -> [i8; 3] { (0..g & 3).fold(n, |n, _| [-n[2], n[1], n[0]]) }

/// Lo que hace cada aparato con lo que llevas en la mano: (aparato, entra, cuántos, sale, cuántos).
pub const PROCESOS: &[(F, Bloque, u16, Bloque, u16)] = &[
    (F::Tostador, PAN, 1, PAN_TOSTADO, 1),
    (F::CocinaLena, CARNE_CRUDA, 1, CARNE_ASADA, 1), (F::CocinaLena, POLLO_CRUDO, 1, POLLO_ASADO, 1), (F::CocinaLena, HUEVO, 1, HUEVO_FRITO, 1), (F::CocinaLena, TRIGO, 1, PAN, 1), (F::CocinaLena, PAN, 1, PAN_TOSTADO, 1),
    (F::CocinaGas, CARNE_CRUDA, 1, CARNE_ASADA, 1), (F::CocinaGas, POLLO_CRUDO, 1, CAZUELA, 1), (F::CocinaGas, HUEVO, 1, HUEVO_FRITO, 1), (F::CocinaGas, TRIGO, 2, SOPAIPILLA, 2),
    (F::Horno, TRIGO, 1, PAN, 1), (F::Horno, MAIZ, 2, PASTEL_CHOCLO, 1), (F::Horno, PAPA, 2, MILCAO, 1), (F::Horno, FRUTILLA, 3, KUCHEN, 1), (F::CocinaLena, MAIZ, 1, HUMITA, 1), (F::CocinaLena, PAPA, 1, PAPAS_FRITAS, 1), (F::CocinaLena, QUINOA, 2, GUISO_QUINOA, 1), (F::CocinaLena, POROTO, 2, POROTOS_RIENDAS, 1), (F::CocinaLena, ZAPALLO, 1, SOPAIPILLA, 3), (F::CocinaGas, MAIZ, 1, HUMITA, 1), (F::CocinaGas, PAPA, 1, PAPAS_FRITAS, 1), (F::CocinaGas, QUINOA, 2, GUISO_QUINOA, 1), (F::CocinaGas, POROTO, 2, POROTOS_RIENDAS, 1), (F::CocinaGas, PAN, 1, COMPLETO, 1), (F::CocinaGas, ZAPALLO, 1, SOPAIPILLA, 3), (F::Fogon, PAPA, 3, CURANTO, 1), (F::Fogon, MAIZ, 1, HUMITA, 1), (F::Juguera, FRUTILLA, 1, JUGO, 1), (F::Juguera, TOMATE, 1, PEBRE, 1), (F::Juguera, AJI, 2, MERKEN, 1), (F::Parrilla, PAN, 1, COMPLETO, 1), (F::Horno, CARNE_CRUDA, 1, EMPANADA, 1), (F::Horno, POLLO_CRUDO, 1, POLLO_ASADO, 1),
    (F::Parrilla, LONGANIZA, 1, LONGANIZA_ASADA, 1), (F::Fogon, LONGANIZA, 1, LONGANIZA_ASADA, 1), (F::CocinaLena, LONGANIZA, 1, LONGANIZA_ASADA, 1), (F::CocinaGas, LONGANIZA, 1, LONGANIZA_ASADA, 1), (F::Parrilla, CARNE_CRUDA, 1, CARNE_ASADA, 1), (F::Parrilla, POLLO_CRUDO, 1, POLLO_ASADO, 1), (F::Fogon, CARNE_CRUDA, 1, CARNE_ASADA, 1), (F::Fogon, POLLO_CRUDO, 1, POLLO_ASADO, 1),
    (F::Microondas, TRIGO, 1, PAN, 1), (F::Microondas, HUEVO, 1, HUEVO_FRITO, 1), (F::Hervidor, HIERBA, 1, MATE, 1), (F::Hervidor, MUSGO, 1, MATE, 1), (F::Tetera, HIERBA, 1, MATE, 1),
    (F::Juguera, PARRA, 1, JUGO, 1), (F::Juguera, NALCA, 1, JUGO, 1), (F::Juguera, COPIHUE, 1, JUGO, 1), (F::Bosca, PAN, 1, PAN_TOSTADO, 1),
    (F::Telar, LANA, 2, TELAR_ROJO, 1), (F::Telar, COIRON, 2, TELAR_GRIS, 1), (F::Lavadora, TELAR_ROJO, 1, LANA, 2), (F::Lavadora, TELAR_GRIS, 1, LANA, 2),
];

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn todas_las_figuras_caben_en_su_celda() {
        let mut n = 0;
        for f in TODAS { for m in 0..FAMILIAS[*f as usize].mats.len() as u16 { n += 1; for e in 0..32 {
            let q = figura(*f, m, e);
            assert!(!q.is_empty() && q.len() < 26, "{f:?}");
            for p in &q { for i in 0..3 { assert!(p.a[i] >= 0 && p.b[i] <= if i == 1 { 22 } else { 16 } && p.a[i] <= p.b[i], "{f:?} {e} {p:?}"); } assert!((0..3).filter(|i| p.a[*i] == p.b[*i]).count() <= 1, "{f:?} {p:?}"); }
            for p in &q { for (n, q, _) in caras(p) { for g in 0..4 { let v = q.map(|p| { let p = girar_punto(p, g); v3(p[0] as f32, p[1] as f32, p[2] as f32) }); let n = girar_normal(n, g); assert!((v[1] - v[0]).cruz(v[2] - v[0]).punto(v3(n[0] as f32, n[1] as f32, n[2] as f32)) >= 0.0); } } }
        } } }
        println!("{} familias, {n} objetos", TODAS.len());
        assert!(PRIMERO as usize + TODAS.len() * 16 <= TIPOS);
    }
    #[test]
    fn puerta_abierta_deja_pasar_y_el_cerco_no_se_salta() {
        let aire = |_: i32, _: i32| AIRE;
        let paso = |b: Bloque| { let mut v = vec![]; solidos(b, [0, 0, 0], aire, &mut v); let q = Caja { pies: v3(0.5, 0.0, 0.5), ancho: 0.6, alto: 1.75 }; let mut c = Caja { pies: v3(0.5, 0.0, -0.5), ..q }; let w = v.clone(); let mut l = vec![]; c.mover_entre(v3(0.0, 0.0, 2.0), 0.6, true, &mut l, |_, _, s| s.extend(&w)); c.pies.z };
        let p = mueble(F::Puerta, 0);
        assert!(paso(p) < -0.2 && paso(con_estado(p, ACTIVO)) > 1.0 && paso(con_estado(p, ACTIVO | ESPEJO)) > 1.0);
        let mut v = vec![]; solidos(CERCO, [0, 0, 0], |x, _| if x == 1 { CERCO } else { AIRE }, &mut v);
        assert!(v.iter().all(|s| s.max.y == 1.5) && v.iter().any(|s| s.max.x == 1.0) && !v.iter().any(|s| s.min.x == 0.0));
        assert_eq!(pareja(p), Some([0, 1, 0]));
        assert_eq!(pareja(girado(mueble(F::Cama, 0), 1)), Some([-1, 0, 0]));
        for (_, a, _, b, _) in PROCESOS { assert!(existe(*a) && existe(*b)); }
    }
}
