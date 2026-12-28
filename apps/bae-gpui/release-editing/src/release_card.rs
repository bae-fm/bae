//! A found album's header on the pressing table's columns.

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        AppearanceColor, GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
    BridgeCatalog, BridgeCoverImageSource, BridgePictureTurn, BridgeRemoteCover,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiDivider};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, px, AnyElement, App, Div, ElementId, ParentElement, Pixels, SharedString, Styled, Window,
};

use crate::{
    pressing_columns::{COLUMN_GAP, INSET},
    PressingColumns,
};

const COVER: Pixels = px(40.);

/// An album's cover, then its title over its artist where the label column starts, with a
/// rule under them.
pub struct GpuiReleaseCard {
    pub title: SharedString,
    pub artist: Option<SharedString>,
    /// [`GpuiReleaseCard::cover`]'s picture, or one drawn in its geometry.
    pub cover: AnyElement,
    /// The catalogs on which what the album is elsewhere could not be read, so it may also
    /// be listed as a card of its own.
    pub unread_links: Vec<BridgeCatalog>,
}

impl GpuiReleaseCard {
    /// How the card draws its cover.
    pub fn artwork(theme: GpuiTheme) -> Artwork {
        Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(COVER, theme)
        }
    }

    /// The album's cover as its catalog serves it.
    pub fn cover<H: ImageCore>(
        id: impl Into<ElementId>,
        cover: Option<&BridgeRemoteCover>,
        images: &ImageStore<H>,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let source = cover.map(|cover| {
            ImageContent::from(BridgeCoverImageSource::Remote { image: cover.image.clone() })
        });
        Self::artwork(theme).load(
            id,
            source,
            BridgePictureTurn::Visible,
            images,
            strings,
            window,
            cx,
        )
    }

    pub fn element(
        self,
        columns: &PressingColumns,
        theme: GpuiTheme,
        strings: &Strings,
        window: &Window,
        cx: &App,
    ) -> Div {
        let direction = TextDirection::translated(strings);
        let line = |style: GpuiThemeTextStyle, color: AppearanceColor| {
            style
                .styled_div(true)
                .min_w_0()
                .overflow_hidden()
                .whitespace_nowrap()
                .text_ellipsis()
                .text_color(theme.color(color))
        };
        let unread_links = self.unread_links.into_iter().map(|catalog| {
            let name = bae_gpui_bae_kit::bridge_catalog_name(catalog);
            let words = text!(
                strings,
                Localizable,
                "Could not read this album’s links on %@; it may also be listed separately.",
                &name
            );
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(words.into_owned(), cx))
        });
        let titles = direction
            .pad(div(), Pixels::ZERO, ThemeSpace::EDGE)
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                line(GpuiThemeTextStyle::STRONG, GpuiThemeColor::TEXT_PRIMARY)
                    .child(shown_text(self.title, cx)),
            )
            .children(self.artist.map(|artist| {
                line(GpuiThemeTextStyle::BODY, GpuiThemeColor::TEXT_SECONDARY)
                    .child(shown_text(artist, cx))
            }))
            .children(unread_links);
        // The cover is in the year's column, so the titles start where the labels do.
        let band = div()
            .flex()
            .w_full()
            .items_center()
            .gap(COLUMN_GAP)
            .px(INSET)
            .child(div().flex().w(columns.year).flex_none().child(self.cover))
            .child(titles);
        div().w_full().flex().flex_col().child(band).child(
            div()
                .px(INSET)
                .mt(ThemeSpace::RELATED)
                .pb(ThemeSpace::LINE)
                .child(GpuiDivider::horizontal().element(theme, window)),
        )
    }
}
