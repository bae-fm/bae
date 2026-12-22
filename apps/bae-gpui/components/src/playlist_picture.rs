use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, ThemeRadius},
    BridgeCoverImageSource, BridgeImageRef, BridgePlaylistCover, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryImages};
use gpui::{
    div, px, AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, Styled, Window,
};

use crate::{Artwork, ArtworkMask};

pub struct PlaylistPicture {
    pub side: Pixels,
    pub theme: GpuiTheme,
}

impl PlaylistPicture {
    pub fn load<H: ImageCore>(
        self,
        id: ElementId,
        cover: &BridgePlaylistCover,
        turn: ImageTurn,
        images: &LibraryImages<H>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        window.with_element_namespace(id, |window| {
            self.element(cover, |index, image, style| {
                style.load(
                    ("playlist-cover", index),
                    image.cloned().map(|image| BridgeCoverImageSource::Library { image }.into()),
                    turn,
                    images,
                    strings,
                    window,
                    cx,
                )
            })
        })
    }

    pub fn element(
        self,
        cover: &BridgePlaylistCover,
        mut draw: impl FnMut(usize, Option<&BridgeImageRef>, Artwork) -> AnyElement,
    ) -> AnyElement {
        match cover {
            BridgePlaylistCover::Single { cover } => {
                let style = Artwork {
                    mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
                    ..Artwork::square(self.side, self.theme)
                };
                draw(0, cover.as_ref(), style)
            }
            BridgePlaylistCover::Grid { covers } => {
                let cell = Artwork {
                    mask: ArtworkMask::Rounded(px(0.)),
                    ..Artwork::square(self.side / 2., self.theme)
                };
                let mut row = |start| {
                    div().flex().children((start..start + 2).map(|index| {
                        let cover = covers.get(index).and_then(Option::as_ref);
                        draw(index, cover, cell)
                    }))
                };
                div()
                    .size(self.side)
                    .flex()
                    .flex_col()
                    .overflow_hidden()
                    .rounded(ThemeRadius::ARTWORK)
                    .child(row(0))
                    .child(row(2))
                    .into_any_element()
            }
        }
    }
}
