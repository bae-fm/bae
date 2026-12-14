pub(crate) use bae_bridge_settings::BridgeSavePreset;
use bae_bridge_shared::*;
pub(crate) use bae_bridge_shared::{
    BridgeAlbumAppearance, BridgeAlbumSearchResult, BridgeArtistSummary, BridgeComposerSummary,
    BridgeListedTrack, BridgeQueueWait, BridgeReleaseName, BridgeUploadQueueWait,
    BridgeWorkSummary,
};
use url::Url;

// The records of the bridge that contain these name types that the shared
// crate declares for uniffi.
uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCreditLine);
uniffi::use_remote_type!(bae_bridge_shared::BridgeDurationClock);
uniffi::use_remote_type!(bae_bridge_shared::BridgeFactTerm);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgePersonLink);
uniffi::use_remote_type!(bae_bridge_shared::BridgeReleaseName);
uniffi::use_remote_type!(bae_bridge_shared::BridgeAlbumAppearance);
uniffi::use_remote_type!(bae_bridge_shared::BridgeArtistSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeComposerSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);
uniffi::use_remote_type!(bae_bridge_shared::BridgeWorkSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeTermLabel);
uniffi::use_remote_type!(bae_bridge_shared::Url);
uniffi::use_remote_type!(bae_bridge_settings::BridgeSavePreset);

mod configuration;
#[cfg(desktop)]
mod conversion;
#[cfg(desktop)]
mod cover;
mod cover_image;
mod events_and_transfers;
mod generated;
#[cfg(desktop)]
mod import;
mod library_playback;
mod live_results;
mod picture;
mod picture_tiles;
mod pressing;
mod storage;
mod sync_activity;
mod track_choice;

pub use configuration::*;
#[cfg(desktop)]
pub use cover::*;
pub use cover_image::*;
pub use events_and_transfers::*;
pub use generated::*;
#[cfg(desktop)]
pub use import::*;
pub use library_playback::*;
pub use live_results::*;
pub use picture::*;
pub use picture_tiles::*;
pub use pressing::*;
pub use storage::*;
pub use sync_activity::*;
pub use track_choice::*;

#[cfg(all(test, desktop))]
#[path = "types/loc_key_coverage_tests.rs"]
mod loc_key_coverage_tests;
#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "types/record_tests.rs"]
mod record_tests;

mod personal;
pub use personal::*;

mod bootstrap;
pub use bootstrap::*;
