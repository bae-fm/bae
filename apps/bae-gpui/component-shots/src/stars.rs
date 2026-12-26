use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::BridgeStars;
use bae_gpui_bae_kit_views::Stars;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.stars.rated", |_, cx| {
        draw(Stars::Scale(Some(BridgeStars::Four)), cx)
    }),
    component("gpui.component.stars.not-rated", |_, cx| draw(Stars::Scale(None), cx)),
    component("gpui.component.stars.number-and-one-star", |_, cx| {
        draw(Stars::Number(BridgeStars::Four), cx)
    }),
];

fn draw(stars: Stars, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    preview(stars.element(px(16.), look.theme(), &look.strings(), cx))
}
