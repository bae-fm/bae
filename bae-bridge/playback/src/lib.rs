//! The apps' interface to the player: playing, the queue, the preview player,
//! casting to network receivers, and the live reads of each.

use std::sync::Arc;

use bae_app_base::OpenLibrary;
use bae_bridge_shared::OperationRuntime;

uniffi::setup_scaffolding!();
coven::records!();

#[macro_use]
extern crate bae_bridge_shared;
#[macro_use]
extern crate bae_mirror;

#[cfg(feature = "cast")]
mod airplay_prompt;
#[cfg(any(test, feature = "test-utils", not(desktop)))]
mod audio_focus;
#[cfg(feature = "cast")]
mod cast;
mod commands;
mod local_time_zone;
/// The measurements `tests/measure.rs` runs.
#[cfg(feature = "test-utils")]
pub mod measurements {
    pub use crate::reads::upcoming::cost::window_cost;
}
pub mod reads;
mod screens;
mod subscriptions;
mod types;
mod upcoming_list;

#[cfg(test)]
mod playback_timeline_tests;
#[cfg(test)]
mod playback_values_tests;
#[cfg(test)]
mod queue_adds_tests;
#[cfg(test)]
mod test_support;

#[cfg(feature = "cast")]
pub use airplay_prompt::AirPlayCodePromptCallback;
#[cfg(any(test, feature = "test-utils", not(desktop)))]
pub use audio_focus::*;
pub use local_time_zone::BridgeLocalTimeZone;
pub use screens::*;
pub use types::*;

/// The apps' playback calls for one open library.
#[derive(uniffi::Object)]
pub struct BridgePlayback {
    library: OpenLibrary,
    runtime: OperationRuntime,
    /// Where a throw from a sheet or a time zone the app handed core is
    /// reported.
    diagnostics: bae_diagnostics::Diagnostics,
}

impl BridgePlayback {
    /// Make the playback object for a library on its runtime.
    pub fn new(
        library: OpenLibrary,
        runtime: OperationRuntime,
        diagnostics: bae_diagnostics::Diagnostics,
    ) -> Arc<Self> {
        Arc::new(Self { library, runtime, diagnostics })
    }
}
