//! The Windows and Linux app icon, the sheep with no tile.

use bae_gpui_bae_kit::app_icon::app_icon;
use bae_gpui_bae_kit_views::shot_elements::labelled_image;
use bae_gpui_shots_harness::Scene;
use gpui::{div, img, px, AnyElement, App, DevicePixels, ParentElement, Pixels, Styled, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.app-icon.windows", draw),
    component("gpui.component.app-icon.linux", draw),
];

/// The side of the preview's icon.
const SIDE: Pixels = px(128.);

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let pixels = DevicePixels((f32::from(SIDE) * window.scale_factor()).round() as i32);
    let icon = app_icon(pixels, cx);
    let height = SIDE * (icon.size(0).height.0 as f32 / icon.size(0).width.0 as f32);
    let sheep = img(icon).w(SIDE).h(height);
    let icon = div().size(SIDE).flex().items_center().justify_center().child(sheep);
    preview(labelled_image("app-icon", "bae".into(), icon, cx))
}
