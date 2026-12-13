use bae_bridge_shared::*;
pub(crate) use bae_bridge_shared::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumSearchResult, BridgeArtistSummary,
    BridgeComposerSummary, BridgeListedTrack, BridgeReleaseName, BridgeTrackRating,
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

mod admin_change;
#[cfg(feature = "cast")]
mod airplay_code;
mod album_page;
mod configuration;
#[cfg(desktop)]
mod conversion;
#[cfg(desktop)]
mod cover;
mod cover_image;
mod device_stop;
mod device_storage;
mod editing;
mod events_and_transfers;
mod generated;
#[cfg(desktop)]
mod import;
mod library_playback;
mod live_results;
mod operation_rejection;
mod pending;
mod picture;
mod picture_tiles;
mod play_outcome;
mod playback_values;
mod pressing;
mod release_details;
mod release_playability;
mod seek_bar;
mod storage;
#[cfg(desktop)]
mod storage_inspector;
mod sync_activity;

pub use crate::reads::playlists::BridgePlaylistCover;
pub use admin_change::*;
#[cfg(feature = "cast")]
pub use airplay_code::*;
pub use album_page::*;
pub use configuration::*;
#[cfg(desktop)]
pub use cover::*;
pub use cover_image::*;
pub use device_stop::*;
pub use device_storage::*;
pub use editing::*;
pub use events_and_transfers::*;
pub use generated::*;
#[cfg(desktop)]
pub use import::*;
pub use library_playback::*;
pub use live_results::*;
pub use operation_rejection::*;
pub use pending::*;
pub use picture::*;
pub use picture_tiles::*;
pub use playback_values::*;
pub use pressing::*;
pub use release_details::*;
pub use release_playability::*;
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

mod membership;
pub use membership::*;

mod bootstrap;
pub use bootstrap::*;
