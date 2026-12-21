use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    copy_input("BAE_GPUI_STRINGS", &output.join("strings.rs"));
    copy_input("BAE_GPUI_INTER", &output.join("InterVariable.ttf"));
}

#[expect(
    clippy::disallowed_methods,
    reason = "the build copies its declared inputs into Cargo's OUT_DIR"
)]
fn copy_input(variable: &str, destination: &Path) {
    println!("cargo:rerun-if-env-changed={variable}");
    let source = PathBuf::from(env::var_os(variable).unwrap_or_else(|| {
        panic!("Set {variable} to the path of the build input");
    }));
    println!("cargo:rerun-if-changed={}", source.display());
    fs::copy(&source, destination).unwrap_or_else(|error| {
        panic!("Copy {} to {}: {error}", source.display(), destination.display());
    });
}
