use bae_bridge_albums::{BridgeAlbums, BridgeReleaseDetails, BridgeTrackCredits};
use bae_gpui_bae_kit::BridgeError;

use crate::KeyedDetailQuery;

pub trait AlbumDetailsReads {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError>;

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError>;
}

impl AlbumDetailsReads for BridgeAlbums {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError> {
        crate::detail_reader::detail!(self.subscribe_release_details(), release)
    }

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError> {
        crate::detail_reader::detail!(self.subscribe_track_credits(), track)
    }
}
