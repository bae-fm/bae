use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit_views::Heart;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.heart.hearted", |_, cx| draw(true, cx)),
    component("gpui.component.heart.not-hearted", |_, cx| draw(false, cx)),
];

fn draw(on: bool, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(Heart::element(on, px(16.), look.theme(), &look.strings(), cx))
}
