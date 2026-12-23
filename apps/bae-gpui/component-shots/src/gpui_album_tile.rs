use std::rc::Rc;

use bae_gpui_album_grid::{AlbumGridMetrics, GpuiAlbumTile};
use bae_gpui_bae_kit::{text, theme::ThemeSpace};
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, FocusHandle, Keystroke, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{board_picture, component, preview, ComponentDraw},
};

#[derive(Clone, Copy)]
enum Row {
    Resting,
    Unplayable,
    Hover,
    Focused,
    Open,
    Selected,
    NoCover,
    NoYear,
    NoArtists,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.album-tile.resting", |window, cx| draw(Row::Resting, window, cx)),
    component("gpui.component.album-tile.unplayable", |window, cx| {
        draw(Row::Unplayable, window, cx)
    }),
    component("gpui.component.album-tile.hover", |window, cx| draw(Row::Hover, window, cx)),
    component("gpui.component.album-tile.focused", |window, cx| draw(Row::Focused, window, cx)),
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
    let focus = match row {
        Row::Focused => keyboard_focus(window, cx),
        _ => cx.focus_handle(),
    };
    let options = GpuiAlbumTile::options_button(
        Control::new("album-options", text!(&strings, Localizable, "Album options"), &focus),
        matches!(row, Row::Hover),
        stack(window, cx),
        Rc::new(|_| Vec::new()),
        theme,
    );
    preview(div().pl(ThemeSpace::EDGE).pb(ThemeSpace::EDGE).child(tile.element(
        width,
        theme,
        strings.locales().translation().into(),
        Some(options),
    )))
}

/// A focus handle the keyboard has moved to, so that the control it belongs
/// to draws its focus ring. A capture moves the pointer off the window before
/// it takes the picture, which ends the ring, so each draw that finds no key
/// pressed last presses one again.
fn keyboard_focus(window: &mut Window, cx: &mut App) -> FocusHandle {
    let focus = window.use_keyed_state("keyboard-focus", cx, |_, cx| cx.focus_handle());
    let focus = focus.read(cx).clone();
    if !window.last_input_was_keyboard() {
        let focus = focus.clone();
        window.defer(cx, move |window, cx| {
            focus.focus(window, cx);
            let key = Keystroke::parse("f19").expect("a key the keymap leaves alone");
            window.dispatch_keystroke(key, cx);
        });
    }
    focus
}
