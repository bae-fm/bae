use bae_gpui_bae_kit::text_direction::TextDirection;
use bae_gpui_release_editing::GpuiPressingNote;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.pressing-note.warning", |_, cx| draw(true, cx)),
    component("gpui.component.pressing-note.quiet", |_, cx| draw(false, cx)),
];

fn draw(warning: bool, cx: &App) -> AnyElement {
    let note = GpuiPressingNote { text: "The release lists no tracks.".into(), warning };
    preview(note.element(BaeShotLook::COMPONENT.theme(), TextDirection::LeftToRight, cx))
}
