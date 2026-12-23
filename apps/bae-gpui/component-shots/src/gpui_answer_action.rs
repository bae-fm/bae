use bae_gpui_release_editing::GpuiAnswerAction;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.answer-action.none-of-these", |_, cx| {
        draw("None of these", "Keep my info; it is not in the catalogs", false, cx)
    }),
    component("gpui.component.answer-action.keep-my-info", |_, cx| {
        draw("Keep my info", "It is not in the catalogs", false, cx)
    }),
    component("gpui.component.answer-action.not-sure", |_, cx| {
        draw("Not sure", "Use what these releases share; leave the rest as is", false, cx)
    }),
    component("gpui.component.answer-action.while-importing", |_, cx| {
        draw("None of these", "Keep my info; it is not in the catalogs", true, cx)
    }),
];

fn draw(title: &'static str, subtitle: &'static str, off: bool, cx: &App) -> AnyElement {
    preview(
        GpuiAnswerAction {
            id: "answer".into(),
            title: title.into(),
            subtitle: subtitle.into(),
            off,
            focus: &cx.focus_handle(),
        }
        .element(BaeShotLook::COMPONENT.theme(), |_, _| {}, cx),
    )
}
