use std::rc::Rc;

use bae_gpui_bae_kit_views::{
    control::Control, GpuiPopUpButton, MenuEntry, MenuKind, Presentations,
};
use bae_gpui_components::{GpuiSavePanelFormat, FORMAT_POP_UP_WIDTH};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Entity, IntoElement, ParentElement, Pixels, Styled};

use crate::{
    gpui_menu::{checked, face, item},
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.save-panel-format.closed", |window, cx| {
        format_row(stack(window, cx), None, cx)
    }),
    component("gpui.component.save-panel-format.open", |window, cx| {
        let entries = vec![
            checked("FLAC"),
            item("MP3"),
            item("Phone"),
            MenuEntry::Divider,
            item("Edit formats…"),
        ];
        format_row(stack(window, cx), Some((entries, 0, px(0.), px(120.))), cx)
    }),
    component("gpui.component.save-panel-format.new-format-chosen", |window, cx| {
        let entries = vec![
            item("FLAC"),
            item("MP3"),
            item("Phone"),
            checked("FLAC (2)"),
            MenuEntry::Divider,
            item("Edit formats…"),
        ];
        format_row(stack(window, cx), Some((entries, 3, px(80.), px(70.))), cx)
    }),
];

/// The format line, with the choices open over it and the room they take above
/// and below.
#[expect(
    clippy::disallowed_methods,
    reason = "the preview places its parts from the left, as its board does"
)]
fn format_row(
    stack: Entity<Presentations>,
    open: Option<(Vec<MenuEntry>, usize, Pixels, Pixels)>,
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let button = GpuiPopUpButton {
        control: Control::new("format", "Format", &cx.focus_handle()),
        value: "FLAC".into(),
        entries: Rc::new(|_| Vec::new()),
        native: true,
        width: Some(FORMAT_POP_UP_WIDTH),
        stack,
        theme,
    };
    let (mut above, mut below) = (px(0.), px(0.));
    let menu = open.map(|(entries, chosen, top, bottom)| {
        (above, below) = (top, bottom);
        let menu = face(entries, Some(chosen), MenuKind::PopUp, cx);
        // The chosen line lies over the button.
        div().absolute().top(px(-6. - chosen as f32 * 24.)).left(px(-19.)).child(menu)
    });
    let pop_up = div().relative().flex().child(button).children(menu).into_any_element();
    preview(div().w_full().pt(above).pb(below).child(GpuiSavePanelFormat {
        label: "Format:".into(),
        pop_up,
        theme,
    }))
    .into_any_element()
}
