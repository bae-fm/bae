uniffi::setup_scaffolding!();

#[macro_use]
extern crate bae_mirror;
// The macros that declare the pulls, exported calls and fast value streams.
#[macro_use]
extern crate bae_bridge_shared;

// The static and shared libraries keep each component's exports.
bae_bridge_albums::uniffi_reexport_scaffolding!();
bae_bridge_editing::uniffi_reexport_scaffolding!();
bae_bridge_people::uniffi_reexport_scaffolding!();
bae_bridge_playlists::uniffi_reexport_scaffolding!();
bae_bridge_search::uniffi_reexport_scaffolding!();
bae_bridge_settings::uniffi_reexport_scaffolding!();
bae_bridge_shared::uniffi_reexport_scaffolding!();
bae_bridge_transfers::uniffi_reexport_scaffolding!();

// The macro `bae_bridge_records`, which declares for uniffi each record that
// the bridge's own reads generate.
coven::records!();

#[cfg(feature = "cast")]
mod airplay_prompt;
mod app_dir;
mod app_services;
#[cfg(any(test, not(desktop)))]
mod audio_focus;
#[cfg(all(feature = "dev-reset", unix))]
mod dev_reset;
mod handle;
mod host;
mod init;
pub mod lists;
pub mod live_reads;
mod local_time_zone;
mod oauth;
pub mod reads;
mod screens;
mod setup;
#[cfg(desktop)]
mod signals;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_services;
mod types;

#[cfg(feature = "cast")]
pub use airplay_prompt::*;
pub use app_dir::*;
pub use app_services::*;
#[cfg(any(test, not(desktop)))]
pub use audio_focus::*;
#[cfg(all(feature = "dev-reset", unix))]
pub use dev_reset::*;
pub use handle::*;
pub use host::*;
pub use init::*;
pub use local_time_zone::*;
pub use oauth::*;
pub use screens::*;
pub use setup::*;
pub use types::*;
