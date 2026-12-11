uniffi::setup_scaffolding!();

// The macro `bae_bridge_records`, which passes `types/generated.rs` each record
// the apps' reads here declare. It comes before the modules that call it.
coven::records!();

#[macro_use]
extern crate bae_mirror;

// The macro `bae_bridge_records`, which declares for uniffi each record that
// the bridge's own reads generate.
coven::records!();

#[cfg(feature = "cast")]
mod airplay_prompt;
mod app_dir;
mod app_services;
#[cfg(any(test, not(desktop)))]
mod audio_focus;
mod bridge_utils;
mod cancellation;
#[cfg(all(feature = "dev-reset", unix))]
mod dev_reset;
mod fast_value_stream;
mod from_app;
mod handle;
mod host;
// A phone calls into its host for its audio focus and sign-in presenter, every
// casting host for the code an AirPlay receiver asks for, and every host for
// the device's time zone.
mod host_calls;
mod init;
pub mod lists;
pub mod live_reads;
mod local_time_zone;
mod oauth;
mod operation_runtime;
pub mod reads;
mod screens;
mod setup;
#[cfg(desktop)]
mod signals;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_services;
mod types;
mod watched_values;

#[cfg(feature = "cast")]
pub use airplay_prompt::*;
pub use app_dir::*;
pub use app_services::*;
#[cfg(any(test, not(desktop)))]
pub use audio_focus::*;
pub use cancellation::BridgeCancellation;
#[cfg(all(feature = "dev-reset", unix))]
pub use dev_reset::*;
pub use fast_value_stream::*;
pub use handle::*;
pub use host::*;
pub use init::*;
pub use local_time_zone::*;
pub use oauth::*;
pub use screens::*;
pub use setup::*;
pub use types::*;
pub use watched_values::WatchedValues;
