//! The `desktop` cfg, written once for every crate with desktop-only code, and
//! the `system_bonjour` cfg of the crates that browse the local network
//! ([`emit_system_bonjour`]).
//!
//! Mobile is a sync and playback client: no import pipeline, no signal
//! extraction, no metadata providers. What only the desktop builds carry is
//! gated `#[cfg(desktop)]`. Each such crate has a `build.rs` of its own that
//! calls [`emit`], so cargo records the script by a path inside the crate (a
//! script shared by path from another crate is recorded by absolute path, which
//! a cloned build folder then resolves to the checkout it was cloned from). A
//! manifest's `[target.'cfg(..)']` tables cannot read a cfg a build script sets,
//! so the desktop-only dependencies spell it out:
//! `cfg(not(any(target_os = "ios", target_os = "android", bae_phone)))`.
//!
//! `bae_phone` is the phones' build on a desktop host: the Android app's host
//! tests load the bridge built so (bae-bridge/build-android-host.sh), whose
//! exports are the Android build's. The build passes it in its rustflags
//! (`--cfg bae_phone`), which both the manifests' `cfg(..)` tables and the
//! build scripts (`CARGO_CFG_BAE_PHONE`) read.

/// Prints the cargo directives of a build script that sets `desktop` on every
/// desktop build ([`is_desktop`]). The only inputs are the target OS and
/// `bae_phone`, so the script reruns only when one of them changes, never for
/// an edit of the crate using it.
pub fn emit() {
    println!("cargo::rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo::rerun-if-env-changed=CARGO_CFG_BAE_PHONE");
    println!("cargo::rustc-check-cfg=cfg(desktop)");
    if is_desktop_build() {
        println!("cargo::rustc-cfg=desktop");
    }
}

/// Prints the cargo directives of a build script that sets `system_bonjour`,
/// for a crate with a `multicast` feature: on iOS without the feature, services
/// on the local network are found through the system's Bonjour service, because
/// the app cannot open the multicast sockets bae's own browse needs. The iOS
/// build turns the feature on once Apple has granted the multicast networking
/// entitlement.
pub fn emit_system_bonjour() {
    println!("cargo::rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo::rerun-if-env-changed=CARGO_FEATURE_MULTICAST");
    println!("cargo::rustc-check-cfg=cfg(system_bonjour)");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS")
        .expect("cargo sets CARGO_CFG_TARGET_OS for a build script");
    if target_os == "ios" && std::env::var_os("CARGO_FEATURE_MULTICAST").is_none() {
        println!("cargo::rustc-cfg=system_bonjour");
    }
}

/// Whether the build a build script runs for is a desktop build, from the
/// target OS and `bae_phone` that cargo hands the script ([`is_desktop`]).
/// [`emit`] sets the `desktop` cfg by this test, and a build step that needs
/// the same answer asks it here.
pub fn is_desktop_build() -> bool {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS")
        .expect("cargo sets CARGO_CFG_TARGET_OS for a build script");
    is_desktop(&target_os, std::env::var_os("CARGO_CFG_BAE_PHONE").is_some())
}

/// Whether a build for `target_os` (cargo's `CARGO_CFG_TARGET_OS`) is a
/// desktop build: every target that is not iOS or Android, unless the build
/// is the phones' build on a desktop host (`phone`, the `bae_phone` cfg).
pub fn is_desktop(target_os: &str, phone: bool) -> bool {
    target_os != "ios" && target_os != "android" && !phone
}
