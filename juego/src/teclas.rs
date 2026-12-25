//! Controles del computador, que se pueden cambiar uno por uno.
use puelche::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Entra { T(Tecla), B(Boton) }
macro_rules! acciones { ($($n:ident $clave:literal $nombre:literal $de:expr;)+) => {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)] pub enum Accion { $($n),+ }
    pub const ACCIONES: &[(Accion, &str, &str, Entra)] = &[$((Accion::$n, $clave, $nombre, $de)),+];
} }
use Entra::*;
acciones! {
    Adelante "adelante" "Avanzar" T(Tecla::W); Atras "atras" "Retroceder" T(Tecla::S); Izquierda "izquierda" "Ir a la izquierda" T(Tecla::A); Derecha "derecha" "Ir a la derecha" T(Tecla::D);
    Saltar "saltar" "Saltar" T(Tecla::Espacio); Agacharse "agacharse" "Agacharse o bajar" T(Tecla::Mayus); Correr "correr" "Correr" T(Tecla::Control); Volar "volar" "Volar (modo Libre)" T(Tecla::F);
    Romper "romper" "Romper o golpear" B(Boton::Izquierdo); Colocar "colocar" "Colocar o usar" B(Boton::Derecho); Tomar "tomar" "Tomar el bloque" B(Boton::Medio); Inventario "inventario" "Inventario" T(Tecla::E);
    Vista "vista" "Cambiar la vista" T(Tecla::F5); Rendimiento "rendimiento" "Ver rendimiento" T(Tecla::F3); Captura "captura" "Sacar una foto" T(Tecla::F2); Completa "completa" "Pantalla completa" T(Tecla::F11); Chat "chat" "Chat (multijugador)" T(Tecla::T); Soltar "soltar" "Soltar lo de la mano" T(Tecla::Q);
}
#[derive(Clone, PartialEq)]
pub struct Teclas(pub [Entra; ACCIONES.len()]);
impl Default for Teclas { fn default() -> Self { Teclas(std::array::from_fn(|i| ACCIONES[i].3)) } }
impl Entra {
    pub fn nombre(self) -> String {
        match self {
            B(Boton::Izquierdo) => "Clic izquierdo".into(), B(Boton::Derecho) => "Clic derecho".into(), B(Boton::Medio) => "Clic del medio".into(),
            T(t) => match t { Tecla::Mayus => "Mayús".into(), Tecla::Entrar => "Entrar".into(), Tecla::Izquierda => "Flecha izquierda".into(), Tecla::Derecha => "Flecha derecha".into(), Tecla::Arriba => "Flecha arriba".into(), Tecla::Abajo => "Flecha abajo".into(), Tecla::Suprimir => "Supr".into(), t => { let s = format!("{t:?}"); match s.strip_prefix('N') { Some(n) if !n.is_empty() => n.into(), _ => s } } },
        }
    }
    fn a_texto(self) -> String { match self { T(t) => format!("{t:?}"), B(b) => format!("Clic{b:?}") } }
    fn de_texto(s: &str) -> Option<Entra> { Tecla::TODAS.iter().map(|t| T(*t)).chain([Boton::Izquierdo, Boton::Derecho, Boton::Medio].map(B)).find(|e| e.a_texto() == s) }
}
impl Teclas {
    pub fn de(&self, a: Accion) -> Entra { self.0[a as usize] }
    pub fn baja(&self, e: &Entrada, a: Accion) -> bool { match self.de(a) { T(t) => e.baja(t), B(b) => e.boton(b) } }
    pub fn pulsada(&self, e: &Entrada, a: Accion) -> bool { match self.de(a) { T(t) => e.pulsada(t), B(b) => e.boton_pulsado(b) } }
    /// Asigna un control. Si otro lo estaba usando, se cambian entre ellos: nunca queda algo sin control.
    pub fn poner(&mut self, a: Accion, e: Entra) { let antes = self.de(a); if let Some(i) = self.0.iter().position(|x| *x == e) { self.0[i] = antes; } self.0[a as usize] = e; }
    /// Lo que se acaba de apretar, para asignarlo. Escape no se puede usar.
    pub fn apretado(e: &Entrada) -> Option<Entra> { Tecla::TODAS.iter().filter(|t| **t != Tecla::Escape && e.pulsada(**t)).map(|t| T(*t)).chain([Boton::Izquierdo, Boton::Derecho, Boton::Medio].into_iter().filter(|b| e.boton_pulsado(*b)).map(B)).next() }
    pub fn a_texto(&self) -> String { self.0.iter().zip(ACCIONES).map(|(e, a)| format!("{}:{}", a.1, e.a_texto())).collect::<Vec<_>>().join(",") }
    pub fn de_texto(s: &str) -> Teclas { let mut t = Teclas::default(); for p in s.split(',') { if let Some((k, v)) = p.split_once(':') { if let (Some(a), Some(e)) = (ACCIONES.iter().find(|a| a.1 == k), Entra::de_texto(v)) { t.poner(a.0, e); } } } t }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn se_guardan_y_nunca_se_repiten() {
        let mut t = Teclas::default();
        t.poner(Accion::Romper, B(Boton::Derecho)); // los clics se invierten solos
        assert_eq!(t.de(Accion::Colocar), B(Boton::Izquierdo));
        t.poner(Accion::Saltar, T(Tecla::W)); t.poner(Accion::Vista, T(Tecla::N4));
        assert!(t.de(Accion::Adelante) == T(Tecla::Espacio) && t.de(Accion::Vista).nombre() == "4");
        assert!(Teclas::de_texto(&t.a_texto()) == t && Teclas::de_texto("basura,romper:Nada") == Teclas::default());
        for i in 0..t.0.len() { for j in 0..i { assert_ne!(t.0[i], t.0[j]); } }
    }
}
