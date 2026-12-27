//! The covers of the fixture's albums, the pictures its fake library answers for them, and their
//! decoding ahead of a motion.

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_app_host::pictures::{answer_numbered_cover, decode_covers, numbered_cover};
use bae_gpui_bae_kit::BridgeCoverImageSource;
use bae_gpui_fake_core::FakeImages;
use gpui::px;

use super::{Albums, GridFixture};

impl Albums {
    /// `count` albums by one artist, each with the cover of its number.
    pub(crate) fn covered(count: usize) -> Self {
        let mut albums = Self::flat(count);
        for (number, row) in (1..).zip(&mut albums.flat) {
            row.album.cover = Some(numbered_cover(number));
        }
        albums
    }

    /// Answer the picture of each cover, at every size a card asks for. Gives the covers.
    pub(super) fn answer_covers(&self, pictures: &FakeImages) -> Vec<BridgeCoverImageSource> {
        let mut covers = Vec::new();
        for (number, row) in (1..).zip(&self.flat) {
            if row.album.cover.is_some() {
                covers.push(answer_numbered_cover(pictures, number));
            }
        }
        covers
    }
}

impl GridFixture {
    /// Decode each album's cover at the size the cards have now, ahead of a motion.
    pub(crate) fn decode_covers(&mut self) {
        let frame = self.shown();
        let card = frame.view.items.values().next().expect("the grid draws a card");
        let side = GpuiAlbumTile::cover_side(px(card.rect.width as f32));
        let scale = self.window.visual.update(|window, _| window.scale_factor());
        let executor = self.app.cx.executor();
        let covers = self.covers.iter().cloned();
        decode_covers(&self.images, covers, side, scale, &executor, || self.settle());
    }
}
