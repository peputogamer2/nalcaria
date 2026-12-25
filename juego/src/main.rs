//! Programa para Windows y Linux. Todo el juego está en `lib.rs`, que también usa la versión Android.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
puelche::usar_gpu_dedicada!();
fn main() { juego_nalcaria::iniciar(); }
