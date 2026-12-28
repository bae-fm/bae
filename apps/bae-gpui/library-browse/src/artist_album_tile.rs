use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace},
    BridgeAlbumAppearance, BridgeCoverImageSource, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shot_button, shown_text, Role as ShotRole, Semantics},
};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, IntoElement, ParentElement, Pixels, Role,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

/// One album on a person's page: the cover over the title and the line of
/// artists and year, in one button that opens the album. The album that this
/// device cannot play shows dimmed, tells a screen reader that it is not on this
/// device, and still opens.
pub struct GpuiArtistAlbumTile<'a> {
    /// The button, with [`GpuiArtistAlbumTile::name`] as its label.
    pub control: Control,
    pub entry: &'a BridgeAlbumAppearance,
    pub theme: GpuiTheme,
}

impl GpuiArtistAlbumTile<'_> {
    /// What the button of `entry`'s tile is named.
    pub fn name(entry: &BridgeAlbumAppearance, strings: &Strings) -> SharedString {
        let mut parts = vec![entry.album.title.clone()];
        parts.extend(detail_line(entry, strings));
        parts.join(&text!(strings, Core, "core.label.list_separator")).into()
    }

    /// The tile with its cover loaded from `images`, decoded at
    /// `decode_side`. A press runs `open`.
    #[expect(clippy::too_many_arguments, reason = "what the cover loads with, and the action")]
    pub fn load<H: ImageCore>(
        self,
        decode_side: Pixels,
        turn: BridgePictureTurn,
        images: &ImageStore<H>,
        strings: &Strings,
        open: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let source: Option<ImageContent> = self
            .entry
            .album
            .cover
            .clone()
            .map(|image| BridgeCoverImageSource::Library { image }.into());
        let cover = self.artwork(decode_side).load(
            SharedString::from(format!("{}-cover", self.control.id)),
            source,
            turn,
            images,
            strings,
            window,
            cx,
        );
        self.element(cover, strings, open, cx)
    }

    /// The place of a tile whose album the caller has not loaded: as tall as
    /// a tile at its width, and it draws nothing.
    pub(crate) fn place() -> AnyElement {
        let under_cover = ThemeSpace::COMPACT * 2.
            + line_height(GpuiThemeTextStyle::ROW_TITLE)
            + line_height(GpuiThemeTextStyle::DETAIL);
        div().w_full().pb(under_cover).child(div().w_full().aspect_ratio(1.)).into_any_element()
    }

    /// The square the cover is drawn in, as wide as the tile.
    pub fn artwork(&self, decode_side: Pixels) -> Artwork {
        Artwork {
            fills_width: true,
            dimmed: self.entry.primary_release_unplayable,
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(decode_side, self.theme)
        }
    }

    /// The tile around `cover`, which the caller draws in
    /// [`GpuiArtistAlbumTile::artwork`].
    pub fn element(
        self,
        cover: AnyElement,
        strings: &Strings,
        open: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let line = |style: GpuiThemeTextStyle, color| {
            style.styled_div(true).w_full().truncate().text_color(self.theme.color(color))
        };
        let dimmed = |line: Div| {
            line.when(self.entry.primary_release_unplayable, |line| {
                line.opacity(ThemeOpacity::DIMMED)
            })
        };
        let title = line(GpuiThemeTextStyle::ROW_TITLE, GpuiThemeColor::TEXT_PRIMARY)
            .child(shown_text(self.entry.album.title.clone(), cx));
        // The line keeps its height when the album has no artist line or year.
        let detail = line(GpuiThemeTextStyle::DETAIL, GpuiThemeColor::TEXT_SECONDARY)
            .h(line_height(GpuiThemeTextStyle::DETAIL))
            .children(detail_line(self.entry, strings).map(|detail| shown_text(detail, cx)));
        let column = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .child(cover)
            .child(dimmed(title))
            .child(dimmed(detail));
        let view = self
            .control
            .element(
                div().w_full().rounded(ThemeRadius::ARTWORK).child(column),
                Role::Button,
                self.theme,
            )
            .when(self.entry.primary_release_unplayable, |view| {
                view.aria_description(text!(strings, Localizable, "Not on this device"))
            });
        let button = self.control.action(view, OnReturn::PressItself, open);
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(self.control.label.to_string());
        semantics.enabled = self.control.enabled;
        shot_button(button, semantics, &self.control.focus, cx)
    }
}

/// How tall one line of `style` is.
fn line_height(style: GpuiThemeTextStyle) -> Pixels {
    style.line_height.expect("the tile's text styles specify a line height")
}

/// The artists and the year, or the one of the two that the album has.
fn detail_line(entry: &BridgeAlbumAppearance, strings: &Strings) -> Option<String> {
    let artists = entry.display_artist_line.as_ref().map(|line| line.text(strings));
    let year = entry.album.year.map(|year| PressingText::year(year, strings));
    let parts: Vec<String> = artists.into_iter().chain(year).collect();
    (!parts.is_empty()).then(|| parts.join(&text!(strings, Core, "core.label.list_separator")))
}
