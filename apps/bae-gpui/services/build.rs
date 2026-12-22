use std::{env, fs, path::PathBuf};

#[expect(
    clippy::disallowed_methods,
    reason = "the build copies its declared model inputs into Cargo's OUT_DIR"
)]
fn main() {
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    for (variable, name) in [
        ("BAE_GPUI_TEXT_DETECTION", "text-detection.onnx"),
        ("BAE_GPUI_TEXT_RECOGNITION", "text-recognition.onnx"),
    ] {
        println!("cargo:rerun-if-env-changed={variable}");
        let input = PathBuf::from(
            env::var_os(variable).unwrap_or_else(|| panic!("Set {variable} to the model file")),
        );
        println!("cargo:rerun-if-changed={}", input.display());
        fs::copy(&input, output.join(name))
            .unwrap_or_else(|error| panic!("Copy the model from {}: {error}", input.display()));
    }
}
