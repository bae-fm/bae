uniffi::setup_scaffolding!();

#[macro_use]
extern crate bae_mirror;
// The macros that declare the pulls, exported calls and fast value streams.
#[macro_use]
extern crate bae_bridge_shared;

// The static and shared libraries keep each component's exports.
bae_bridge_motion::uniffi_reexport_scaffolding!();
bae_bridge_album_grid::uniffi_reexport_scaffolding!();
bae_bridge_albums::uniffi_reexport_scaffolding!();
bae_bridge_editing::uniffi_reexport_scaffolding!();
bae_bridge_import::uniffi_reexport_scaffolding!();
bae_bridge_people::uniffi_reexport_scaffolding!();
bae_bridge_playback::uniffi_reexport_scaffolding!();
bae_bridge_playlists::uniffi_reexport_scaffolding!();
bae_bridge_search::uniffi_reexport_scaffolding!();
bae_bridge_settings::uniffi_reexport_scaffolding!();
bae_bridge_shared::uniffi_reexport_scaffolding!();
bae_bridge_transfers::uniffi_reexport_scaffolding!();
bae_bridge_sync::uniffi_reexport_scaffolding!();

// The macro `bae_bridge_records`, which declares for uniffi each record that
// the bridge's own reads generate.
coven::records!();

mod app_dir;
mod app_services;
pub use app_services::{picture_extensions, picture_mime_types};
#[cfg(all(feature = "dev-reset", unix))]
mod dev_reset;
mod handle;
mod host;
mod init;
pub mod lists;
mod oauth;
mod screens;
mod setup;
#[cfg(desktop)]
mod signals;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_services;
mod types;

pub use app_dir::*;
pub use app_services::*;
#[cfg(all(feature = "dev-reset", unix))]
pub use dev_reset::*;
pub use handle::*;
pub use host::*;
pub use init::*;
pub use oauth::*;
pub use screens::*;
pub use setup::*;
pub use types::*;
