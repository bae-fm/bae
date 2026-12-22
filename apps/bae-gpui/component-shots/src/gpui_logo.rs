use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit_views::Logo;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.logo.pair", |window, cx| draw(false, window, cx)),
    component("gpui.component.logo.no-kind", |window, cx| draw(false, window, cx)),
    component("gpui.component.logo.pair-bob-and-glow", |window, cx| draw(true, window, cx)),
];

fn draw(glow: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    preview(
        Logo { side: px(120.), bob: glow, glow, theme: BaeShotLook::COMPONENT.theme() }.element(
            "component-logo".into(),
            window,
            cx,
        ),
    )
}
