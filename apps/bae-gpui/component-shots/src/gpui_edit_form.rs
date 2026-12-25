use bae_gpui_bae_kit::theme::ThemeSpace;
use bae_gpui_library_browse::GpuiEditForm;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::scenes::{component, preview, stand_in, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.edit-form.fields", draw)];

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    // The stand-ins take the form's text, as its fields would.
    let rows = ["Name", "Language", "Bio"]
        .map(|label| stand_in(div().py(ThemeSpace::GROUP), label, cx))
        .into();
    let form = GpuiEditForm { rows, theme: BaeShotLook::COMPONENT.theme() };
    preview(div().w(px(700.)).child(form.into_any_element()))
}
