use bae_gpui_library_browse::GpuiEditForm;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, preview_slot, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.edit-form.fields", draw)];

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    let rows = ["Name", "Language", "Bio"].map(|label| preview_slot(label, cx)).into();
    let form = GpuiEditForm { rows, theme: BaeShotLook::COMPONENT.theme() };
    preview(div().w(px(700.)).child(form.into_any_element()))
}
