//! The records and enums the playback calls hand the apps.

use bae_bridge_shared::remote_records;
pub(crate) use bae_bridge_shared::{BridgeDurationClock, BridgeListedTrack};

// The records of the reads that contain these name types that the shared
// crate declares for uniffi.
uniffi::use_remote_type!(bae_bridge_shared::BridgeDurationClock);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);

bae_bridge_playback_records!(remote_records);

#[cfg(feature = "cast")]
mod airplay_code;
mod cast;
mod failure;
mod queue;
mod queue_kept_row;
mod queue_motion;
mod seek_bar;
mod values;

#[cfg(feature = "cast")]
pub use airplay_code::*;
pub use cast::*;
pub use failure::*;
pub use queue::*;
pub use queue_kept_row::*;
pub use queue_motion::*;
pub use seek_bar::*;
pub use values::*;

#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;
