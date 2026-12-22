use bae_gpui_bae_kit_views::GpuiErrorLine;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.error-line.error", |_, cx| {
        draw("The file name pattern is empty.", cx)
    }),
    component("gpui.component.error-line.long-error", |_, cx| {
        draw("The file name pattern is empty. Type part of the file name or add a value such as Title.", cx)
    }),
];

fn draw(message: &str, cx: &App) -> AnyElement {
    preview(GpuiErrorLine::element(
        "file-name-error",
        message.to_owned(),
        BaeShotLook::COMPONENT.theme(),
        cx,
    ))
}
