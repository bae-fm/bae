use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use bae_gpui_form_fields::GpuiToken;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.token.value", |window, _| draw("Artist", window)),
    component("gpui.component.token.longer-value", |window, _| draw("Catalog number", window)),
];

fn draw(name: &'static str, window: &Window) -> AnyElement {
    let accent = BaeShotLook::COMPONENT.theme().accent();
    let font = GpuiThemeTextStyle::BODY.font();
    preview(GpuiToken::new(name.into(), font, accent, window).element())
}
