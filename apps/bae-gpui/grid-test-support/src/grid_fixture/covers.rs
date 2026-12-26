//! The covers of the fixture's albums, the pictures its fake library answers for them, and their
//! decoding ahead of a motion.

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_app_host::pictures::blank_png;
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType, BridgePictureFit,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::FakeImages;
use gpui::px;

use super::{Albums, GridFixture};

impl Albums {
    /// `count` albums by one artist, each with a cover. A cover's picture is as many pixels
    /// across as its album's number, so a painted picture tells whose it is.
    pub(crate) fn covered(count: usize) -> Self {
        let mut albums = Self::flat(count);
        for (number, row) in (1..).zip(&mut albums.flat) {
            row.album.cover = Some(BridgeImageRef {
                id: format!("cover-{number}"),
                version: "1".into(),
                image_type: BridgeLibraryImageType::Cover,
            });
        }
        albums
    }

    /// Answer the picture of each cover, at every size a card asks for. Gives the covers.
    pub(super) fn answer_covers(&self, pictures: &FakeImages) -> Vec<BridgeCoverImageSource> {
        let mut covers = Vec::new();
        for (number, row) in (1..).zip(&self.flat) {
            let Some(image) = row.album.cover.clone() else { continue };
            let cover = BridgeCoverImageSource::Library { image };
            pictures.answer_picture_at_every_size(&cover, Ok(Some(blank_png(number, number))));
            covers.push(cover);
        }
        covers
    }
}

impl GridFixture {
    /// Decode each album's cover at the size the cards have now. A cover decodes on a worker
    /// thread, which a motion's frames do not wait for, so a card that a motion brings into view
    /// paints its picture on its first frame only when the store already has it decoded.
    pub(crate) fn decode_covers(&mut self) {
        let frame = self.shown();
        let card = frame.view.items.values().next().expect("the grid draws a card");
        let side = GpuiAlbumTile::cover_side(px(card.rect.width as f32));
        let scale = self.window.visual.update(|window, _| window.scale_factor());
        let pixels = ImageStore::<FakeImages>::pixel_width(side.into(), scale);
        let executor = self.app.cx.executor();
        let warm = |cover: &BridgeCoverImageSource| {
            let decoded = self.images.warm(cover.clone().into(), pixels, BridgePictureFit::Cover);
            executor.spawn(decoded)
        };
        let decoding: Vec<_> = self.covers.iter().map(warm).collect();
        self.settle();
        // Dropping a task ends its decode, so each is kept until the pictures have arrived.
        drop(decoding);
    }
}
