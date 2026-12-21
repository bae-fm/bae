use std::{env, fs, path::PathBuf};

#[expect(
    clippy::disallowed_methods,
    reason = "the build copies its declared catalog input into Cargo's OUT_DIR"
)]
fn main() {
    println!("cargo:rerun-if-env-changed=BAE_GPUI_STRINGS");
    let source = PathBuf::from(
        env::var_os("BAE_GPUI_STRINGS").expect("BAE_GPUI_STRINGS names the generated Rust catalog"),
    );
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    println!("cargo:rerun-if-changed={}", source.display());
    fs::copy(&source, output.join("strings.rs")).unwrap_or_else(|error| {
        panic!("copy the Rust catalog from {}: {error}", source.display());
    });
}
