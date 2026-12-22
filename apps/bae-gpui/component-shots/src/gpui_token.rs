use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use bae_gpui_components::GpuiToken;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.token.value", |_, cx| draw("Artist", cx)),
    component("gpui.component.token.longer-value", |_, cx| draw("Catalog number", cx)),
];

fn draw(name: &'static str, cx: &App) -> AnyElement {
    preview(GpuiToken::new(name).element(
        "token",
        BaeShotLook::COMPONENT.theme(),
        GpuiThemeTextStyle::BODY,
        cx,
    ))
}
