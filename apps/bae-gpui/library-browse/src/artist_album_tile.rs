use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, PressingText},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeOpacity, ThemeRadius, ThemeSpace},
    BridgeAlbumAppearance, BridgeCoverImageSource, BridgeLackedItem, BridgePictureTurn,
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

/// What a tile shows of an album, one the library holds or lacks.
pub struct AlbumTileFace {
    cover: Option<ImageContent>,
    title: String,
    /// The artists and the year, or the one of the two that the album has.
    detail: Option<String>,
    /// This device cannot play the album.
    unplayable: bool,
    /// The library lacks the album.
    not_in_library: bool,
}

impl AlbumTileFace {
    /// The face of an album the library holds.
    pub fn held(entry: &BridgeAlbumAppearance, strings: &Strings) -> Self {
        let artists = entry.display_artist_line.as_ref().map(|line| line.text(strings));
        let cover = entry.album.cover.clone();
        Self {
            cover: cover.map(|image| BridgeCoverImageSource::Library { image }.into()),
            title: entry.album.title.clone(),
            detail: detail_line(artists, entry.album.year, strings),
            unplayable: entry.primary_release_unplayable,
            not_in_library: false,
        }
    }

    /// The face of an album a catalog lists that the library lacks, whose line names who it is
    /// credited to where core gives a credit.
    pub fn lacked(item: &BridgeLackedItem, strings: &Strings) -> Self {
        let artists = item.credit.clone();
        let year = item.year.map(|year| year as i32);
        Self {
            cover: item.cover_url.clone().map(|url| ImageContent::CatalogCover { url }),
            title: item.title.clone(),
            detail: detail_line(artists, year, strings),
            unplayable: false,
            not_in_library: true,
        }
    }

    /// What the button of the tile is named.
    pub fn name(&self, strings: &Strings) -> SharedString {
        let mut parts = vec![self.title.clone()];
        parts.extend(self.detail.clone());
        if self.not_in_library {
            parts.push(text!(strings, Person, "Not in your library").into_owned());
        }
        parts.join(&text!(strings, Core, "core.label.list_separator")).into()
    }

    fn dimmed(&self) -> bool {
        self.unplayable || self.not_in_library
    }
}

/// One album on a person's page: the cover over the title and the line of
/// artists and year, in one button that opens the album. The album that this
/// device cannot play, or that the library lacks, shows dimmed and tells a screen
/// reader why.
pub struct GpuiArtistAlbumTile {
    /// The button, with [`AlbumTileFace::name`] as its label.
    pub control: Control,
    pub face: AlbumTileFace,
    pub theme: GpuiTheme,
}

impl GpuiArtistAlbumTile {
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
        let source = self.face.cover.clone();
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
            dimmed: self.face.dimmed(),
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
        let dimmed =
            |line: Div| line.when(self.face.dimmed(), |line| line.opacity(ThemeOpacity::DIMMED));
        let title = line(GpuiThemeTextStyle::ROW_TITLE, GpuiThemeColor::TEXT_PRIMARY)
            .child(shown_text(self.face.title.clone(), cx));
        // The line keeps its height when the album has no artist line or year.
        let detail = line(GpuiThemeTextStyle::DETAIL, GpuiThemeColor::TEXT_SECONDARY)
            .h(line_height(GpuiThemeTextStyle::DETAIL))
            .children(self.face.detail.clone().map(|detail| shown_text(detail, cx)));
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
            .when(self.face.unplayable, |view| {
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
fn detail_line(artists: Option<String>, year: Option<i32>, strings: &Strings) -> Option<String> {
    let year = year.map(|year| PressingText::year(year, strings));
    let parts: Vec<String> = artists.into_iter().chain(year).collect();
    (!parts.is_empty()).then(|| parts.join(&text!(strings, Core, "core.label.list_separator")))
}
