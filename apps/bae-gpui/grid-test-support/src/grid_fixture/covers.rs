//! The covers of the fixture's albums, and the pictures its fake library answers for them.

use bae_gpui_app_host::pictures::blank_png;
use bae_gpui_bae_kit::{BridgeCoverImageSource, BridgeImageRef, BridgeLibraryImageType};
use bae_gpui_fake_core::FakeImages;

use super::Albums;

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

    /// Answer the picture of each cover, at every size a card asks for.
    pub(super) fn answer_covers(&self, pictures: &FakeImages) {
        for (number, row) in (1..).zip(&self.flat) {
            let Some(image) = row.album.cover.clone() else { continue };
            pictures.answer_picture_at_every_size(
                &BridgeCoverImageSource::Library { image },
                Ok(Some(blank_png(number, number))),
            );
        }
    }
}
