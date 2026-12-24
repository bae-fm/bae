use super::*;

forward! { AppHandle: read this => {
    /// A library image's bytes, or `None` when no image is stored. A cover
    /// has a browse copy and a large copy: `slot`, the slot that draws it,
    /// picks one, and with none the call returns the large copy. An artist's
    /// image has one copy.
    fn fetch_library_image_bytes(image: bae_bridge_shared::BridgeImageRef, slot: Option<bae_bridge_shared::BridgePictureSlot>) -> Option<Vec<u8>> {
        this.library
            .records()
            .read_image_bytes(&image, slot.map(bae_bridge_shared::BridgePictureSlot::into_core), this.library.files())
            .await
            .map_err(BridgeError::from)
    }

    /// One slot of a release's pictures. `slot` is the slot that draws it: a
    /// cover slot returns the copy that covers it and an image file's slot its
    /// preview. A size above the largest copy returns the picture itself.
    fn fetch_release_image_bytes(release_id: String, source: BridgeGallerySource, slot: bae_bridge_shared::BridgePictureSlot) -> Vec<u8> {
        this.library
            .manager()
            .read_gallery_bytes(&release_id, &source.into_core(), slot.into_core())
            .await
            .map_err(BridgeError::from)
    }

    /// The tiles the viewer zooms `source` from: the picture's levels, each
    /// with its size and how many tiles across and down. Core cuts the
    /// picture into tiles once, reading it in chunks, and keeps them in this
    /// device's tile cache, so a later call answers from the kept tiles.
    /// Dropping the call stops the cut when no other call wants the picture.
    fn picture_tiles(source: bae_bridge_shared::BridgeCoverImageSource) -> crate::types::BridgePictureTiles {
        Ok(crate::types::BridgePictureTiles::from_core(
            this.services.picture_tiles(crate::tiled_picture(source)?).await?,
        ))
    }

    /// The bytes of one tile of `source`, a JPEG or, for a picture with
    /// transparency, a PNG: column `x` and row `y` of level `level`, 0 being
    /// the picture's own size, as `picture_tiles` lists the levels.
    fn picture_tile(source: bae_bridge_shared::BridgeCoverImageSource, level: u32, x: u32, y: u32) -> Vec<u8> {
        Ok(this.services.picture_tile(crate::tiled_picture(source)?, level, x, y).await?)
    }
} }
