use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    AppHandle, BridgeCoverImageSource, BridgeError, BridgeGallerySource, BridgeImageRef,
    BridgePictureSlot, BridgePictureTiles, BridgePictureTurnSignal, BridgeRemoteImageSet,
    ShareChange, ShareStream,
};
use bae_gpui_bae_kit_store::FastStream;

pub trait ImageCore: Send + Sync + 'static {
    type ReadShares: FastStream<Change = ShareChange>;

    /// How far the read of the picture a viewer shows from `source` in `slot` has got, from 0 to
    /// 1, as core writes it.
    fn feed_picture_read_share(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
    ) -> Arc<Self::ReadShares>;

    fn fetch_library_image_bytes(
        self: &Arc<Self>,
        image: BridgeImageRef,
        slot: BridgePictureSlot,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, BridgeError>> + Send;

    fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        slot: BridgePictureSlot,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send;

    fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        slot: BridgePictureSlot,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, BridgeError>> + Send;

    fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send;

    fn fetch_avatar_bytes(
        self: &Arc<Self>,
        member: String,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, BridgeError>> + Send;

    /// The bytes of the cover a catalog serves at `url`, none when the address serves no image.
    fn fetch_catalog_cover_bytes(
        self: &Arc<Self>,
        url: String,
    ) -> impl Future<Output = Result<Option<Vec<u8>>, BridgeError>> + Send;

    /// The bytes of the picture of a person that a source serves at `url`.
    fn fetch_source_picture_bytes(
        self: &Arc<Self>,
        url: String,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send;

    fn picture_tiles(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
    ) -> impl Future<Output = Result<BridgePictureTiles, BridgeError>> + Send;

    fn picture_tile(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        level: u32,
        x: u32,
        y: u32,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send;
}

impl ImageCore for AppHandle {
    type ReadShares = ShareStream;

    fn feed_picture_read_share(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
    ) -> Arc<ShareStream> {
        AppHandle::feed_picture_read_share(self, source, slot)
    }

    async fn fetch_library_image_bytes(
        self: &Arc<Self>,
        image: BridgeImageRef,
        slot: BridgePictureSlot,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        AppHandle::fetch_library_image_bytes(self.clone(), image, Some(slot)).await
    }

    async fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        slot: BridgePictureSlot,
    ) -> Result<Vec<u8>, BridgeError> {
        AppHandle::fetch_release_image_bytes(self.clone(), release_id, source, slot).await
    }

    async fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        slot: BridgePictureSlot,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.import().fetch_remote_image_bytes(image, slot).await
    }

    async fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> Result<Vec<u8>, BridgeError> {
        self.import().picture(source, slot, turn).await
    }

    async fn fetch_avatar_bytes(
        self: &Arc<Self>,
        member: String,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.settings().avatar(member).await
    }

    async fn fetch_catalog_cover_bytes(
        self: &Arc<Self>,
        url: String,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        self.people().fetch_catalog_cover_bytes(url).await
    }

    async fn fetch_source_picture_bytes(
        self: &Arc<Self>,
        url: String,
    ) -> Result<Vec<u8>, BridgeError> {
        self.people().source_picture_bytes(url).await
    }

    async fn picture_tiles(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
    ) -> Result<BridgePictureTiles, BridgeError> {
        AppHandle::picture_tiles(self.clone(), source).await
    }

    async fn picture_tile(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        level: u32,
        x: u32,
        y: u32,
    ) -> Result<Vec<u8>, BridgeError> {
        AppHandle::picture_tile(self.clone(), source, level, x, y).await
    }
}
