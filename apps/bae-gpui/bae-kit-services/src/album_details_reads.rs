use std::sync::Arc;

use bae_bridge_albums::{
    BridgeAlbums, BridgeReleaseDetails, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
    BridgeReleaseGallerySnapshot, BridgeTrackCredits,
};
use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::PulledValues;

use crate::{bridge_list_queries::values, KeyedDetailDelivery, KeyedDetailQuery};

pub trait AlbumDetailsReads {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError>;

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError>;

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>;
}

impl AlbumDetailsReads for BridgeAlbums {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError> {
        crate::people_reads::detail!(self.subscribe_release_details(), release)
    }

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError> {
        crate::people_reads::detail!(self.subscribe_track_credits(), track)
    }

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>
    {
        let source = self.subscribe_release_gallery();
        source.set_release(Some(request.release_id), request.focus)?;
        let target = source.clone();
        Ok(KeyedDetailQuery {
            set_id: Box::new(move |request| {
                target.set_release(Some(request.release_id), request.focus)
            }),
            values: values!(source, |value: BridgeReleaseGallerySnapshot| KeyedDetailDelivery {
                id: Some(value.request),
                value: value.gallery
            }),
        })
    }
}
