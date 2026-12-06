// Põe o ícone do gatinho no .exe (só no Windows) e monta a skin detalhada
// a partir do pacote de gatos (pasta cats_clipart, que fica fora do Git).
#[path = "casa_build.rs"]
mod casa_build;
#[path = "pack_build.rs"]
mod pack_build;

fn main() {
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=../build/icon.ico");
    println!("cargo:rerun-if-changed=pack_build.rs");
    println!("cargo:rerun-if-env-changed=CAT_PANIAL_PACK");
    let dir = std::env::var("CAT_PANIAL_PACK")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("../cats_clipart/cats"));
    println!("cargo:rerun-if-changed={}", dir.display());
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("pacote.rs");
    pack_build::generate(&dir, &out);

    // A casinha: mapas do Tiled em pixelartpack/mapas (fora do Git).
    println!("cargo:rerun-if-changed=casa_build.rs");
    println!("cargo:rerun-if-env-changed=CAT_PANIAL_MAPAS");
    let mapas = std::env::var("CAT_PANIAL_MAPAS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("../pixelartpack/mapas"));
    let out = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("casa.rs");
    for d in casa_build::generate(&mapas, &out) {
        println!("cargo:rerun-if-changed={}", d.display());
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("app.rc", embed_resource::NONE);
    }
}
