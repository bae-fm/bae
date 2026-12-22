use std::path::PathBuf;

fn main() {
    bae_desktop_cfg::emit();
    bae_schema_manifest::emit_crate();
    bae_fragments_build::emit();
    emit_coven_pin();
}

/// Writes the lines of the workspace's Cargo.toml that pin coven to
/// `coven_pin.txt`, which the kept test stores' folder names hash. The library
/// then compiles again when the pin changes, and not when another line of a
/// workspace manifest or lock file does.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the build script reads the workspace's Cargo.toml and writes its own output folder, which no library's file reaches"
)]
fn emit_coven_pin() {
    let folder = |variable: &str| {
        PathBuf::from(std::env::var_os(variable).unwrap_or_else(|| panic!("cargo sets {variable}")))
    };
    let manifest = folder("CARGO_MANIFEST_DIR").join("../../Cargo.toml");
    println!("cargo::rerun-if-changed={}", manifest.display());
    let text = std::fs::read_to_string(&manifest)
        .unwrap_or_else(|error| panic!("read {}: {error}", manifest.display()));
    let pin: String = text
        .lines()
        .filter(|line| line.contains("bae-fm/coven"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert!(!pin.is_empty(), "{} names no coven pin", manifest.display());
    let written = folder("OUT_DIR").join("coven_pin.txt");
    std::fs::write(&written, pin)
        .unwrap_or_else(|error| panic!("write {}: {error}", written.display()));
}
