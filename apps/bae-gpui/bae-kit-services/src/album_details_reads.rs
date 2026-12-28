use bae_bridge_albums::{
    BridgeAlbums, BridgeLackedAlbum, BridgeReleaseDetails, BridgeTrackCredits,
};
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

    /// The page of an album the library lacks, by the id its lists give it.
    fn lacked_album(
        &self,
        item: String,
    ) -> Result<KeyedDetailQuery<String, BridgeLackedAlbum>, BridgeError>;

    /// The title of that page, whose read has bae read nothing of the album.
    fn lacked_album_title(
        &self,
        item: String,
    ) -> Result<KeyedDetailQuery<String, String>, BridgeError>;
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

    fn lacked_album(
        &self,
        item: String,
    ) -> Result<KeyedDetailQuery<String, BridgeLackedAlbum>, BridgeError> {
        crate::detail_reader::detail!(self.subscribe_lacked_album(), item)
    }

    fn lacked_album_title(
        &self,
        item: String,
    ) -> Result<KeyedDetailQuery<String, String>, BridgeError> {
        crate::detail_reader::detail!(self.subscribe_lacked_album_title(), item)
    }
}
