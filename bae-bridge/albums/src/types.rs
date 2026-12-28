use bae_bridge_shared::{remote_records, *};
pub(crate) use bae_bridge_shared::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeArtistSummary, BridgeComposerSummary,
    BridgeListedTrack, BridgeReleaseName, BridgeReleaseStorageAction, BridgeSortCriterion,
    BridgeSortField, BridgeTrackRating,
};
use url::Url;

uniffi::use_remote_type!(bae_bridge_shared::BridgeAlbumAppearance);
uniffi::use_remote_type!(bae_bridge_shared::BridgeArtistSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeComposerSummary);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCountLabel);
uniffi::use_remote_type!(bae_bridge_shared::BridgeCreditLine);
uniffi::use_remote_type!(bae_bridge_shared::BridgeDurationClock);
uniffi::use_remote_type!(bae_bridge_shared::BridgeFactTerm);
uniffi::use_remote_type!(bae_bridge_shared::BridgeImageRef);
uniffi::use_remote_type!(bae_bridge_shared::BridgeListedTrack);
uniffi::use_remote_type!(bae_bridge_shared::BridgePersonLink);
uniffi::use_remote_type!(bae_bridge_shared::BridgeReleaseName);
uniffi::use_remote_type!(bae_bridge_shared::BridgeTermLabel);
uniffi::use_remote_type!(bae_bridge_shared::Url);

bae_bridge_albums_records!(remote_records);

mod album_page;
mod lacked_album;
mod ratings;
mod release_details;
mod release_files;
mod release_gallery;
mod release_playability;
mod release_storage;
mod sort;
mod tracks;

pub use album_page::*;
pub use lacked_album::*;
pub use ratings::*;
pub use release_details::*;
pub use release_files::*;
pub use release_gallery::*;
pub use release_playability::*;
pub use release_storage::*;
pub use sort::*;
pub use tracks::*;
