//! `device`: a build that draws (the Vita's vitaGL or the R36S's GLES2), against the desktop's pure parts only.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(device)");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../shaders");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "vita" || os == "linux" {
        println!("cargo:rustc-cfg=device");
    }
}
