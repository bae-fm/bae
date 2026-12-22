use bae_gpui_album_grid::{AlbumGridMetrics, GpuiAlbumTile};
use bae_gpui_bae_kit::{text, theme::ThemeSpace};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled, Window};

use crate::scenes::{board_picture, component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum Row {
    Resting,
    Unplayable,
    Hover,
    Open,
    Selected,
    NoCover,
    NoYear,
    NoArtists,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 8] = [
    component("gpui.component.album-tile.resting", |window, cx| draw(Row::Resting, window, cx)),
    component("gpui.component.album-tile.unplayable", |window, cx| {
        draw(Row::Unplayable, window, cx)
    }),
    component("gpui.component.album-tile.hover", |window, cx| draw(Row::Hover, window, cx)),
    component("gpui.component.album-tile.open", |window, cx| draw(Row::Open, window, cx)),
    component("gpui.component.album-tile.selected", |window, cx| draw(Row::Selected, window, cx)),
    component("gpui.component.album-tile.no-cover", |window, cx| draw(Row::NoCover, window, cx)),
    component("gpui.component.album-tile.no-year", |window, cx| draw(Row::NoYear, window, cx)),
    component("gpui.component.album-tile.no-artists", |window, cx| {
        draw(Row::NoArtists, window, cx)
    }),
];

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let width = px(AlbumGridMetrics::new(842., true).card_width as f32);
    let tile = GpuiAlbumTile {
        title: "Low Tide Hours".into(),
        artist: (!matches!(row, Row::NoArtists)).then(|| "Mara Quill".into()),
        year: (!matches!(row, Row::NoYear)).then(|| "1992".into()),
        cover: (!matches!(row, Row::NoCover))
            .then(|| board_picture("Low Tide Hours", GpuiAlbumTile::cover_side(width), window, cx)),
        open: matches!(row, Row::Open),
        selected: matches!(row, Row::Selected),
        unplayable: matches!(row, Row::Unplayable),
    };
    let options = GpuiAlbumTile::options_button(
        Control::new(
            "album-options",
            text!(&strings, Localizable, "Album options"),
            &cx.focus_handle(),
        ),
        matches!(row, Row::Hover),
        width,
        theme,
        |_, _| {},
        window,
        cx,
    );
    preview(div().pl(ThemeSpace::EDGE).pb(ThemeSpace::EDGE).child(tile.element(
        width,
        theme,
        strings.locales().translation().into(),
        Some(options),
    )))
}
