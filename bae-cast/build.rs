//! Sets the `system_bonjour` cfg: on iOS without the multicast networking
//! entitlement, Cast and AirPlay receivers are found through the system's
//! Bonjour service, because the app cannot open the multicast sockets bae's own
//! browse needs. The `multicast` feature, which the iOS build turns on once
//! Apple has granted the entitlement, switches to bae's own browse.
//!
//! Sets `desktop` too ([`bae_desktop_cfg`]).
//!
//! With `discovery-test`, the fragments build compiles the discovery test's read
//! over playback's receiver fragment.

fn main() {
    bae_desktop_cfg::emit();
    println!("cargo::rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    println!("cargo::rerun-if-env-changed=CARGO_FEATURE_MULTICAST");
    println!("cargo::rustc-check-cfg=cfg(system_bonjour)");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS")
        .expect("cargo sets CARGO_CFG_TARGET_OS for a build script");
    let multicast = std::env::var_os("CARGO_FEATURE_MULTICAST").is_some();
    if target_os == "ios" && !multicast {
        println!("cargo::rustc-cfg=system_bonjour");
    }
    #[cfg(feature = "discovery-test")]
    bae_fragments_build::emit();
}
