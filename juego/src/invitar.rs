//! Invitar amigos: la dirección para la misma casa y el código para otras casas, con el permiso del router pedido solo.
use crate::{piel, protocolo::PUERTO};
use puelche::{plataforma::portapapeles, prelude::*, red::{juego::{con_puerto, mi_ip}, router::{self, codigo, Abierto, Falla}, Espera}};

enum Paso { Nada, Abriendo(Espera<Result<Abierto, Falla>>), Listo(Abierto, f32), Mal(Falla) }
pub struct Casas { pub puerto: u16, /// Dirección escrita por quien hostea: un dominio, un túnel o la de una red privada.
    pub propia: String, paso: Paso, copiado: f32 }
impl Casas {
    pub fn nueva(puerto: u16, propia: &str) -> Casas { Casas { puerto, propia: propia.into(), paso: Paso::Nada, copiado: 0.0 } }
    pub fn abrir(&mut self) { let p = self.puerto; self.paso = Paso::Abriendo(Espera::nueva(move || Ok(router::abrir(p, "Nalcaria")))); }
    pub fn cerrar(&mut self) { if let Paso::Listo(a, _) = std::mem::replace(&mut self.paso, Paso::Nada) { a.cerrar(); } }
    pub fn abierta(&self) -> bool { matches!(self.paso, Paso::Listo(..)) }
    /// Cada cuadro: recibe la respuesta del router y renueva el permiso.
    pub fn andar(&mut self, dt: f32) {
        self.copiado = (self.copiado - dt).max(0.0);
        if let Paso::Abriendo(e) = &self.paso { if let Some(r) = e.lista() { self.paso = match r { Ok(Ok(a)) => Paso::Listo(a, 0.0), Ok(Err(f)) => Paso::Mal(f), Err(_) => Paso::Mal(Falla::SinPermiso) }; } }
        if let Paso::Listo(a, t) = &mut self.paso { *t += dt; if *t > router::DURA as f32 / 2.0 { *t = 0.0; let a = a.clone(); std::thread::spawn(move || a.renovar()); } }
    }
    /// Lo que se le manda a un amigo de otra casa.
    pub fn compartir(&self) -> Option<String> { if !self.propia.trim().is_empty() { let p = self.propia.trim(); return Some(if self.puerto == PUERTO { p.into() } else { con_puerto(p, self.puerto) }); } if let Paso::Listo(a, _) = &self.paso { Some(codigo(a.ip, a.puerto, PUERTO)) } else { None } }
    /// Dibuja las dos maneras de invitar. Devuelve el alto usado.
    pub fn panel(&mut self, m: &mut Motor, x: f32, y: f32, w: f32) -> f32 {
        const GRIS: Color = Color::hex(0xc4d2c6); let y0 = y; let mut y = y; let puede = !m.entrada.tactil;
        let dato = |m: &mut Motor, y: f32, t: &str, n: &str| { let b = if puede { 104.0 } else { 0.0 }; let r = rect(x, y, w - b, 48.0); m.ui().hueco(r); let mut z = 17.0; while z > 9.0 && m.pintor.fuente.medir(t, z) > r.w - 20.0 { z -= 0.5; } m.pintor.texto_peso(t, v2(r.centro().x, r.y + (r.h - z) / 2.0), z, 0.8, piel::AMARILLO, Alinear::Centro); puede && m.ui().boton(n, rect(x + w - 96.0, y, 96.0, 48.0), Estilo::Normal) };
        m.ui().titulo("En tu misma casa", v2(x, y), 12.0, Alinear::Izquierda); y += 20.0;
        let casa = mi_ip().map_or("Sin red".into(), |i| if self.puerto == PUERTO { i.to_string() } else { format!("{i}:{}", self.puerto) });
        y += m.pintor.parrafo("Les aparece solo en «Jugar con otros». Si no aparece, que escriban esto:", v2(x, y), 9.4, w, GRIS) + 6.0;
        if dato(m, y, &casa, "Copiar ") { portapapeles::copiar(&casa); self.copiado = 2.0; } y += 66.0;
        m.ui().titulo("En otras casas", v2(x, y), 12.0, Alinear::Izquierda); y += 20.0;
        if let Some(c) = self.compartir() {
            y += m.pintor.parrafo("Mándale esto a tus amigos. Lo escriben en «Jugar con otros» y entran.", v2(x, y), 9.4, w, GRIS) + 6.0;
            if dato(m, y, &c, "Copiar") { portapapeles::copiar(&c); self.copiado = 2.0; } y += 56.0;
            let t = if self.copiado > 0.0 { "Copiado" } else if self.propia.trim().is_empty() { "Dáselo solo a quien quieras invitar: contiene la dirección de tu casa." } else { "Es la dirección propia que pusiste en los ajustes." }; y += m.pintor.parrafo(t, v2(x, y), 9.0, w, if self.copiado > 0.0 { piel::AMARILLO } else { GRIS }) + 4.0;
        } else { match &self.paso {
            Paso::Abriendo(_) => { let r = rect(x, y, w, 48.0); m.ui().hueco(r); m.ui().etiqueta("Hablando con tu router…", r.centro() - v2(0.0, 5.0), 10.0, Alinear::Centro); y += 58.0; }
            q => {
                let (t, c) = match q { Paso::Mal(Falla::Compartida) => ("Tu compañía de internet comparte una misma dirección entre varias casas y no deja entrar a nadie. Pídeles una «IP pública», o usa un túnel como playit.gg y escribe su dirección en «Dirección propia».", piel::AMARILLO), Paso::Mal(Falla::SinRed) => ("No hay internet en este equipo.", piel::AMARILLO), Paso::Mal(_) => ("Tu router no dio permiso. Activa «UPnP» en su página, o usa un túnel como playit.gg y escribe su dirección en «Dirección propia».", piel::AMARILLO), _ => ("Abre la puerta de tu router y te da un código para mandarles. Se cierra al apagar.", GRIS) };
                y += m.pintor.parrafo(t, v2(x, y), 9.4, w, c) + 8.0; if m.ui().boton(if matches!(self.paso, Paso::Mal(_)) { "Probar de nuevo" } else { "Invitar de otras casas" }, rect(x, y, w, 48.0), Estilo::Principal) { self.abrir(); } y += 58.0; }
        } }
        y - y0
    }
}
impl Drop for Casas { fn drop(&mut self) { self.cerrar(); } }
