use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit_views::Logo;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.logo.pair", |_, cx| draw(false, cx)),
    component("gpui.component.logo.no-kind", |_, cx| draw(false, cx)),
    component("gpui.component.logo.pair-bob-and-glow", |_, cx| draw(true, cx)),
];

fn draw(glow: bool, cx: &mut App) -> AnyElement {
    preview(
        Logo { side: px(120.), bob: glow, glow, theme: BaeShotLook::COMPONENT.theme() }
            .element("component-logo".into(), cx),
    )
}
