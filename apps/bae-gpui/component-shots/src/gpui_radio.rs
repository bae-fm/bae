use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_bae_kit_views::control::Control;
use bae_gpui_components::GpuiRadio;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.radio.checked", |_, cx| {
        draw(true, Some("A shared folder in your Dropbox"), cx)
    }),
    component("gpui.component.radio.unchecked", |_, cx| {
        draw(false, Some("A shared folder in your Dropbox"), cx)
    }),
    component("gpui.component.radio.no-note", |_, cx| draw(true, None, cx)),
];

fn draw(checked: bool, note: Option<&str>, cx: &App) -> AnyElement {
    preview(GpuiRadio::element(
        Control::new("dropbox", "Dropbox", &cx.focus_handle()),
        note,
        checked,
        TextDirection::LeftToRight,
        BaeShotLook::COMPONENT.theme(),
        |_, _| {},
        cx,
    ))
}
