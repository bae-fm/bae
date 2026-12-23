//! The cover beside a release's identity, and the header's sizes.

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, ThemeRadius, ThemeSpace},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{px, AnyElement, App, ElementId, Pixels, Window};

/// The release header's sizes, shared with the surfaces that show it.
pub struct ReleaseMetadataLayout;

impl ReleaseMetadataLayout {
    /// The cover beside the album identity.
    pub const COVER_SIZE: Pixels = px(132.);
    /// Between the header's blocks.
    pub const BLOCK_SPACING: Pixels = ThemeSpace::GROUP;
}

/// A card's cover, or a plain tile where the release has none.
pub struct ReleaseCoverWell {
    pub id: ElementId,
    pub cover: Option<ImageContent>,
    pub theme: GpuiTheme,
}

impl ReleaseCoverWell {
    pub fn element<H: ImageCore>(
        self,
        images: &ImageStore<H>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(ReleaseMetadataLayout::COVER_SIZE, self.theme)
        };
        // A well that takes no action says nothing about a cover that is not there.
        if self.cover.is_none() {
            return artwork.face(None, None, cx);
        }
        // The cover is shown large over the release's other pictures.
        artwork.load(self.id, self.cover, ImageTurn::Focused, images, strings, window, cx)
    }
}
