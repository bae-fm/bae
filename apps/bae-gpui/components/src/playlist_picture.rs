use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiTheme, BridgeCoverImageSource, BridgeImageRef, BridgePictureTurn,
    BridgePlaylistCover,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use gpui::{
    div, AnyElement, App, Corners, ElementId, IntoElement, LayoutDirection, ParentElement, Pixels,
    Styled, Window,
};

use crate::{Artwork, ArtworkMask};

pub struct PlaylistPicture {
    pub side: Pixels,
    /// The radius of the picture's corners.
    pub radius: Pixels,
    pub theme: GpuiTheme,
}

impl PlaylistPicture {
    pub fn load<H: ImageCore>(
        self,
        id: ElementId,
        cover: &BridgePlaylistCover,
        turn: BridgePictureTurn,
        images: &ImageStore<H>,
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
                    mask: ArtworkMask::Rounded(self.radius),
                    ..Artwork::square(self.side, self.theme)
                };
                draw(0, cover.as_ref(), style)
            }
            BridgePlaylistCover::Grid { covers } => {
                // Each cell rounds the one corner of the picture that it fills.
                let mut row = |start| {
                    // Artwork, which keeps its order in each language.
                    let cells = div().flex().layout_direction(LayoutDirection::LeftToRight);
                    cells.children((start..start + 2).map(|index| {
                        let cover = covers.get(index).and_then(Option::as_ref);
                        let mut corners = Corners::default();
                        match index {
                            0 => corners.top_left = self.radius,
                            1 => corners.top_right = self.radius,
                            2 => corners.bottom_left = self.radius,
                            _ => corners.bottom_right = self.radius,
                        }
                        let cell = Artwork {
                            mask: ArtworkMask::Corners(corners),
                            ..Artwork::square(self.side / 2., self.theme)
                        };
                        draw(index, cover, cell)
                    }))
                };
                div()
                    .size(self.side)
                    .flex()
                    .flex_col()
                    .child(row(0))
                    .child(row(2))
                    .into_any_element()
            }
        }
    }
}
