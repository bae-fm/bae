use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeIdentifierKind, BridgePressing};
use bae_gpui_release_editing::{GpuiPressingTable, PressingActions, PressingColumns};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, preview_slot, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.pressing-table.identifier-columns", |window, cx| {
        draw(&[BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode], window, cx)
    }),
    component("gpui.component.pressing-table.no-identifier-columns", |window, cx| {
        draw(&[], window, cx)
    }),
];

/// The preview's table, with a slot where the rows go.
fn draw(kinds: &[BridgeIdentifierKind], window: &mut Window, cx: &mut App) -> AnyElement {
    let slot = preview_slot("Pressing rows", cx);
    table(kinds, &[], |_, _, _| vec![slot], window, cx)
}

/// What the previews' rows do when pressed: nothing.
pub(super) fn actions(window: &mut Window, cx: &mut App) -> PressingActions {
    let strings = window
        .use_keyed_state("pressing-strings", cx, |_, cx| {
            cx.new(|_| BaeShotLook::COMPONENT.strings())
        })
        .read(cx)
        .clone();
    PressingActions {
        pick: Rc::new(|_, _, _| {}),
        retry_unread: None,
        open_link: Rc::new(|_, _, _| {}),
        stack: stack(window, cx),
        strings,
    }
}

/// A preview's 900 point table of `albums`, its columns measured for `pressings`.
pub(super) fn table(
    kinds: &[BridgeIdentifierKind],
    pressings: &[BridgePressing],
    albums: impl FnOnce(&PressingColumns, &mut Window, &mut App) -> Vec<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let strings = look.strings();
    let columns = PressingColumns::measure(kinds, pressings, &strings, window);
    let albums = albums(&columns, window, cx);
    let table =
        GpuiPressingTable { columns: &columns, theme: look.theme() }.element(albums, &strings, cx);
    preview(div().flex_none().w(px(900.)).child(table))
}
