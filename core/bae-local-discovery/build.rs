//! Sets the `desktop` and `system_bonjour` cfgs ([`bae_desktop_cfg`]).

fn main() {
    bae_desktop_cfg::emit();
    bae_desktop_cfg::emit_system_bonjour();
}
