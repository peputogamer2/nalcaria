//! Quién vive en cada pueblo: origen, nombre, oficio y lo que cuenta. La gente de afuera trae su comida, su oficio y su
//! manera de hablar; la talla pesada queda para los cuicos, por cómo tratan al resto.
use crate::{aldeas::{Tipo, Zona}, fauna::{Pueblo, Vecino}};
use puelche::prelude::*;

/// El pueblo originario de cada zona: de ahí son el cura, la alcaldesa, los carabineros y el resto de los cargos.
pub fn originario(zona: Zona, altiplano: bool) -> Pueblo { match zona { Zona::Norte => if altiplano { Pueblo::Aymara } else { Pueblo::Lickanantay }, Zona::Centro | Zona::Sur => Pueblo::Mapuche, Zona::Patagonia => Pueblo::Aonikenk } }
/// Sortea de dónde es alguien que vive en un pueblo.
pub fn origen(zona: Zona, altiplano: bool, z: &mut Azar) -> Pueblo {
    use Pueblo::*;
    let local = originario(zona, altiplano);
    // la mayoría es del lugar, después chilenos, y los de afuera son minoría
    // (del lugar, chileno, venezolano, haitiano, peruano, colombiano)
    let p: [i32; 6] = match zona { Zona::Norte => [62, 22, 5, 2, 6, 3], Zona::Centro => [60, 24, 5, 4, 4, 3], Zona::Sur => [70, 20, 3, 3, 2, 2], Zona::Patagonia => [62, 26, 4, 3, 2, 3] };
    let mut k = z.entero(0, p.iter().sum());
    for (n, q) in p.into_iter().zip([local, Chileno, Venezolano, Haitiano, Peruano, Colombiano]) { if k < n { return q; } k -= n; }
    local
}
type Lista = &'static [&'static str];
fn nombres(p: Pueblo, mujer: bool) -> Lista {
    use Pueblo::*;
    match (p, mujer) {
        (Mapuche, true) => &["Rayén", "Millaray", "Ayelén", "Sayén"], (Mapuche, false) => &["Nahuel", "Lautaro", "Antü", "Aukán"],
        (Aymara, true) => &["Nayra", "Wara", "Sami", "Julia"], (Aymara, false) => &["Amaru", "Willka", "Santos", "Inti"],
        (Lickanantay | Aonikenk, true) => &["Elena", "Rosa", "Carmen", "Ana"], (Lickanantay | Aonikenk, false) => &["Ramón", "Manuel", "José", "Eliseo"],
        (Chileno, true) => &["Jacqueline", "Yasna", "Marta", "Constanza", "Señora Gladys"], (Chileno, false) => &["Brayan", "Don Lucho", "Patricio", "Matías", "Tito"],
        (Venezolano, true) => &["Yuleisy", "Mariángel", "Génesis", "Oriana"], (Venezolano, false) => &["Wilmer", "José Gregorio", "Yorman", "Leonardo"],
        (Haitiano, true) => &["Mirlande", "Wideline", "Roseline", "Fabiola"], (Haitiano, false) => &["Jean-Claude", "Frantz", "Wilner", "Emmanuel"],
        (Peruano, true) => &["Milagros", "Flor de María", "Yolanda", "Maricielo"], (Peruano, false) => &["Edwin", "Percy", "Wálter", "César"],
        (Colombiano, true) => &["Leidy", "Paola", "Valentina", "Luz Dary"], (Colombiano, false) => &["Jhon Jairo", "Andrés", "Duván", "Hernando"],
        (Cuico, true) => &["María Ignacia", "Josefa", "Cuqui", "Trinidad"], (Cuico, false) => &["Juan Cristóbal", "Benjamín", "José Tomás", "Don Agustín"],
    }
}
fn oficios(p: Pueblo) -> &'static [(&'static str, &'static str)] {
    use Pueblo::*;
    match p {
        Venezolano => &[("arepera", "arepero"), ("doctora", "doctor"), ("barbera", "barbero"), ("ingeniera", "ingeniero"), ("repartidora", "repartidor")],
        Haitiano => &[("pastelera", "pastelero"), ("maestra de obra", "maestro de obra"), ("costurera", "sastre"), ("profesora de francés", "profesor de francés"), ("jardinera", "jardinero")],
        Peruano => &[("cocinera", "cocinero"), ("panadera", "panadero"), ("comerciante", "comerciante"), ("tejedora de alpaca", "tejedor de alpaca")],
        Colombiano => &[("cafetera", "cafetero"), ("profesora de baile", "profesor de baile"), ("peluquera", "peluquero"), ("enfermera", "enfermero")],
        Chileno => &[("feriante", "feriante"), ("micrera", "micrero"), ("pescadora", "pescador"), ("estudiante", "estudiante"), ("jubilada", "jubilado"), ("maestra chasquilla", "maestro chasquilla")],
        Cuico => &[("heredera", "heredero"), ("directora de la empresa familiar", "gerente de la empresa del papá"), ("influencer", "inversionista"), ("socia del club de golf", "socio del club de golf")],
        _ => &[("agricultora", "agricultor"), ("tejedora", "tejedor"), ("estudiante", "estudiante"), ("artesana", "artesano")],
    }
}
fn frases(p: Pueblo) -> Lista {
    use Pueblo::*;
    match p {
        Mapuche => &["¡Mari mari! ¿Vienes de lejos?", "Mapu es tierra y che es gente: somos gente de la tierra.", "Si ves una araucaria, junta piñones, pero deja para los choroyes.", "En we tripantu el sol empieza a volver."],
        Aymara => &["¡Kamisaraki! Abrígate, que en el altiplano la noche no perdona.", "La quínoa se siembra mirando el cielo.", "Mis llamas conocen el camino mejor que yo.", "¿Te apunaste? Camina lento y respira."],
        Lickanantay => &["¡Buenas! El agua aquí vale más que el cobre.", "De noche se ven tantas estrellas que cuesta dormir.", "Ese muro de adobe lo levantó mi abuelo.", "El chañar aguanta la sequía. Uno también."],
        Aonikenk => &["¡Buenas! Afirma el sombrero, que viene viento.", "Mis abuelos seguían al guanaco por toda la pampa.", "Cuando el viento para, desconfía.", "Con el calafate, el que lo come vuelve."],
        Chileno => &["¡Wena! ¿Cómo estai?", "¿Tomaste once? En mi casa siempre queda pan.", "Al tiro te ayudo... mañana.", "Dicen que va a temblar. Bah, siempre va a temblar.", "La marraqueta se llama marraqueta y no se discute.", "¡Chuta que hace frío! ¿Un tecito?"],
        Venezolano => &["¡Epa, chamo! ¿Ya comiste? Tengo arepas con queso.", "Allá era ingeniero de petróleo. Aquí estoy revalidando el título.", "La primera vez que tembló salí corriendo; ahora ni suelto el café.", "¡Qué chévere te quedó esa casa!", "Extraño el mar tibio. Este es una nevera con olas.", "Mi hijo ya habla puro chileno: ¡me dijo «cachai»!"],
        Haitiano => &["Bonjou! Kijan ou ye? Así se dice hola en creole.", "Hablo creole, francés y español. Con el chileno todavía peleo.", "El primero de enero hacemos sopa de zapallo: es la sopa de la libertad.", "Trabajo de día y estudio de noche. Me falta poco.", "La primera vez que vi nieve la probé. ¡Obvio!", "Mi pastel de coco se acaba siempre antes del mediodía."],
        Peruano => &["¡Causa! Pásate, que hay ceviche.", "El pisco es peruano, pues. Pero te convido igual.", "La papa: tres mil variedades tenemos allá.", "¿Le pusiste palta a todo otra vez? Ya eres de aquí.", "El secreto del ají de gallina no te lo cuento.", "Domingo de pollada, ¡no faltes!"],
        Colombiano => &["¡Quiubo, parce! ¿Un tinto? Café, no vino.", "Aquí bailan cueca, allá cumbia. El sábado enseño las dos.", "¡Qué berraquera de cordillera!", "¿Qué más? ¿Bien o no? Así saludamos, no te asustes.", "Una arepa colombiana no es igual a una venezolana. No abras ese debate.", "Me vine por un año y ya van ocho."],
        Cuico => &["O sea... ¿tú entraste por la puerta principal?", "¿Y en qué colegio estudiaste? Digo, para ubicarte.", "Yo partí de cero: mi papá solo me prestó la empresa.", "¿Feria? ¿Como la de vinos?", "Galla, qué atroz: vi a alguien colgar ropa al sol.", "Pobre es el que quiere. Lo leí en el yate.", "¿Micro? ¿Eso es como un Uber grande?", "No me pises el pasto, porfa, es importado.", "Conozco perfecto el sur: tengo un lago."],
    }
}
impl Vecino {
    pub fn nombre(&self) -> &'static str { let l = nombres(self.pueblo, self.mujer); l[(self.s % l.len() as u64) as usize] }
    pub fn oficio(&self) -> &'static str {
        let m = self.mujer;
        match self.oficio {
            Some(Tipo::Carabineros) => if m { "carabinera" } else { "carabinero" }, Some(Tipo::Bomberos) => if m { "bombera" } else { "bombero" }, Some(Tipo::Liceo) => if m { "profesora del liceo" } else { "profesor del liceo" },
            Some(Tipo::Iglesia) => if m { "religiosa" } else { "cura del pueblo" }, Some(Tipo::Municipalidad) => if m { "alcaldesa" } else { "alcalde" }, Some(Tipo::Posta) => if m { "enfermera" } else { "enfermero" }, Some(Tipo::Almacen) => if m { "almacenera" } else { "almacenero" }, Some(Tipo::Garita) => if m { "conserje del condominio" } else { "guardia del condominio" },
            _ => { let l = oficios(self.pueblo); let o = l[((self.s >> 4) % l.len() as u64) as usize]; if m { o.0 } else { o.1 } }
        }
    }
    /// Lo que dice al mirarlo.
    pub fn saludo(&self) -> String {
        use Pueblo::*;
        let g = |a: &'static str, b: &'static str| if self.mujer { a } else { b };
        match self.pueblo {
            Mapuche => "¡Mari mari! Soy mapuche.".into(), Aymara => "¡Kamisaraki! Soy aymara.".into(), Lickanantay => "¡Buenas! Soy lickanantay.".into(), Aonikenk => "¡Buenas! Soy aónikenk.".into(), Chileno => "¡Wena! ¿Cómo estai?".into(),
            Venezolano => format!("¡Epa! Soy {}.", g("venezolana", "venezolano")), Haitiano => format!("¡Bonjou! Soy {}.", g("haitiana", "haitiano")), Peruano => format!("¡Hola, causa! Soy {}.", g("peruana", "peruano")), Colombiano => format!("¡Quiubo! Soy {}.", g("colombiana", "colombiano")),
            Cuico => "Te mira de arriba abajo.".into(),
        }
    }
    /// Una frase distinta cada vez que se le habla.
    pub fn frase(&self, n: u32) -> &'static str {
        if self.oficio == Some(Tipo::Garita) { return ["Buenas. ¿A qué casa viene? ... Pase nomás, si yo tampoco soy de aquí.", "Aquí me saludan dos personas: el perro y el jardinero.", "Piden silencio. Hasta los pájaros firman el libro."][n as usize % 3]; }
        if n % 2 == 0 { match self.oficio {
            Some(Tipo::Carabineros) => return ["De noche salimos a buscar a los lanzas. Usted enciérrese en su casa.", "Si ve un lanza, avise. Y si se anima, écheme una mano.", "Donde hay más luz roban menos: ponga faroles."][(n / 2) as usize % 3],
            Some(Tipo::Iglesia) => return ["La misa es a las doce, y después hay sopaipillas.", "La campana la tocamos cuando alguien necesita ayuda.", "Que tenga un buen camino."][(n / 2) as usize % 3],
            Some(Tipo::Municipalidad) => return ["Estamos gestionando los faroles que faltan.", "¿El hoyo de la calle? Está en licitación.", "Este municipio atiende hasta las dos. Ya son las dos."][(n / 2) as usize % 3],
            _ => {} } }
        let l = frases(self.pueblo);
        l[((self.s >> 9) as usize + n as usize) % l.len()]
    }
}
#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn hay_variedad_en_todos_los_pueblos() {
        let mut z = Azar::nuevo(3);
        for zona in [Zona::Norte, Zona::Centro, Zona::Sur, Zona::Patagonia] {
            let v: std::collections::HashSet<_> = (0..400).map(|_| format!("{:?}", origen(zona, false, &mut z))).collect();
            assert_eq!(v.len(), 6, "{zona:?}: {v:?}");
        }
    }
}
