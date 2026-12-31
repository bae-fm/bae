//! Sets the `desktop` and `system_bonjour` cfgs ([`bae_desktop_cfg`]). Without
//! multicast (`system_bonjour`), UPnP receivers are not searched for.
//!
//! With `discovery-test`, the fragments build compiles the discovery test's read
//! over playback's receiver fragment.

fn main() {
    bae_desktop_cfg::emit();
    bae_desktop_cfg::emit_system_bonjour();
    #[cfg(feature = "discovery-test")]
    bae_fragments_build::emit();
}
