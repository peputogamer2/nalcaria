//! Servidor de Nalcaria sin ventana, para un equipo arrendado: `Nalcaria-Servidor-linux CARPETA`. En tu PC se hostea desde el launcher.
fn main() { let a: Vec<String> = std::env::args().skip(1).filter(|a| a != "--consola").collect(); juego_nalcaria::servidor::consola(a.first().map_or_else(|| "servidor".into(), std::path::PathBuf::from)); }
