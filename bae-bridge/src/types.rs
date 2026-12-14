pub(crate) use bae_bridge_settings::BridgeSavePreset;
#[cfg(desktop)]
pub(crate) use bae_bridge_shared::BridgePendingWait;
use bae_bridge_shared::*;
pub(crate) use bae_bridge_shared::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumSearchResult, BridgeArtistSummary,
    BridgeComposerSummary, BridgeListedTrack, BridgeReleaseName, BridgeReleaseStorageAction,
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

#[cfg(feature = "cast")]
mod airplay_code;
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
mod playback_values;
mod pressing;
mod seek_bar;
mod storage;
#[cfg(desktop)]
mod storage_inspector;
mod sync_activity;

#[cfg(feature = "cast")]
pub use airplay_code::*;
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
pub use playback_values::*;
pub use pressing::*;
pub use seek_bar::*;
pub use storage::*;
#[cfg(desktop)]
pub use storage_inspector::*;
pub use sync_activity::*;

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
