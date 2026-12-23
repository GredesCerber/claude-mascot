//! One linker flag: the libraries the program is linked to are looked for in
//! the Windows system folder only (see `src/system_libraries.rs`). In a config
//! file it would be lost, as the workflows set RUSTFLAGS.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // The GNU linker has no such flag.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
}
