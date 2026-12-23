use bae_gpui_settings_window::{GpuiPageHeading, PageBack};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, IntoElement};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.page-heading.pane", |_, cx| draw("Library", None, cx)),
    component("gpui.component.page-heading.page-in-a-pane", |_, cx| {
        draw("Sync", Some("Library"), cx)
    }),
];

fn draw(title: &'static str, destination: Option<&'static str>, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let back = destination.map(|destination| PageBack {
        destination: destination.into(),
        focus: cx.focus_handle(),
        back: std::rc::Rc::new(|_, _| {}),
    });
    preview(GpuiPageHeading { title: title.into(), back }.element(
        look.theme(),
        &look.strings(),
        cx,
    ))
    .into_any_element()
}
