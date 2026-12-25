use std::rc::Rc;

use bae_gpui_album_grid::{GpuiAlbumTile, GpuiArtistGroupHeading};
use bae_gpui_bae_kit::{
    text, text_direction::TextDirection, theme::ThemeSpace, BridgeAlbumGridMetrics,
};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{board_picture, component, preview, ComponentDraw},
};

#[derive(Clone, Copy)]
enum Row {
    Default,
    NoImage,
    Pinned,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.artist-group-heading.default", |window, cx| {
        draw(Row::Default, window, cx)
    }),
    component("gpui.component.artist-group-heading.no-image", |window, cx| {
        draw(Row::NoImage, window, cx)
    }),
    component("gpui.component.artist-group-heading.pinned", |window, cx| {
        draw(Row::Pinned, window, cx)
    }),
];

fn heading(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let pinned = matches!(row, Row::Pinned);
    let art = GpuiArtistGroupHeading::artwork(pinned, theme);
    let image =
        (!matches!(row, Row::NoImage)).then(|| board_picture("Mara Quill", art.side, window, cx));
    GpuiArtistGroupHeading {
        control: Control::new("artist-group", "Mara Quill", &cx.focus_handle()),
        name: "Mara Quill".into(),
        picture: art.face(image, None, cx),
        pinned,
        theme,
    }
    .element(|_, _| {}, cx)
}

fn tile(title: &'static str, year: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    // The heading's preview has no body padding, which leaves its grid 874.
    let width = px(BridgeAlbumGridMetrics::new(874., true).card_width as f32);
    let cover = board_picture(title, GpuiAlbumTile::cover_side(width), window, cx);
    let options = GpuiAlbumTile::options_button(
        Control::new(
            "album-options",
            text!(&strings, Localizable, "Album options"),
            &cx.focus_handle(),
        ),
        false,
        stack(window, cx),
        Rc::new(|_| Vec::new()),
        theme,
        TextDirection::translated(&strings),
    );
    GpuiAlbumTile {
        title: title.into(),
        artist: None,
        year: Some(year.into()),
        cover: Some(cover),
        open: false,
        selected: false,
        unplayable: false,
    }
    .element(width, theme, strings.locales().translation().into(), Some(options))
    .into_any_element()
}

fn draw(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let heading = heading(row, window, cx);
    if matches!(row, Row::Pinned) {
        return preview(div().w_full().child(heading));
    }
    let first = tile("Low Tide Hours", "1992", window, cx);
    let second = tile("Northbound", "1974", window, cx);
    preview(
        div()
            .w_full()
            .px(ThemeSpace::EDGE)
            .pb(ThemeSpace::EDGE)
            .flex()
            .flex_col()
            .gap(ThemeSpace::PAGE)
            .child(div().mb(-ThemeSpace::EDGE).child(heading))
            .child(div().flex().gap(ThemeSpace::PAGE).child(first).child(second)),
    )
}
