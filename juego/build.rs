// Exporta los símbolos que NVIDIA y AMD buscan para usar la gráfica dedicada en notebooks.
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") { return; }
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    for s in ["NvOptimusEnablement", "AmdPowerXpressRequestHighPerformance"] {
        if msvc { println!("cargo:rustc-link-arg-bins=/EXPORT:{s},DATA"); }
    }
    if !msvc {
        let d = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("exportar.def");
        std::fs::write(&d, "EXPORTS\n NvOptimusEnablement DATA\n AmdPowerXpressRequestHighPerformance DATA\n").unwrap();
        println!("cargo:rustc-link-arg-bins={}", d.display());
    }
}
