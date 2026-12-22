use bae_gpui_components::{FieldNote, GpuiFormField};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.form-field.default", |_, cx| draw(None, cx)),
    component("gpui.component.form-field.note", |_, cx| {
        draw(Some("Only you see this playlist."), cx)
    }),
];

fn draw(note: Option<&'static str>, cx: &App) -> AnyElement {
    preview(div().w(px(388.)).child(GpuiFormField::element(
        "visibility-form-field",
        "Who sees it",
        div().flex().child(preview_slot("Control", cx)),
        note.map(|note| FieldNote::Note(note.into())),
        BaeShotLook::COMPONENT.theme(),
        cx,
    )))
}
