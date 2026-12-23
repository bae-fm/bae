//! The release column's cell.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeCoverImageSource, BridgeImageRef, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, px, AnyElement, App, InteractiveElement, IntoElement, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

/// The release's cover beside its album's title.
pub struct GpuiReleaseCell<'a> {
    pub title: SharedString,
    pub cover: Option<&'a BridgeImageRef>,
}

impl GpuiReleaseCell<'_> {
    /// The side of the cover beside the title.
    pub(crate) const COVER: Pixels = px(24.);

    pub fn element<H: ImageCore>(
        self,
        images: &ImageStore<H>,
        strings: &Strings,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let source = self.cover.map(|image| {
            ImageContent::Picture(BridgeCoverImageSource::Library { image: image.clone() })
        });
        let art = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(Self::COVER, theme)
        }
        .load("release-cover", source, ImageTurn::Visible, images, strings, window, cx);
        TextDirection::translated(strings)
            .row(div())
            .w_full()
            .min_w_0()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(div().flex_none().size(Self::COVER).child(art))
            .child(
                GpuiThemeTextStyle::BODY
                    .styled_div(true)
                    .id("release-title")
                    .role(Role::Label)
                    .aria_value(self.title.clone())
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .child(shot_text(self.title, cx)),
            )
            .into_any_element()
    }
}
