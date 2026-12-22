use bae_gpui_bae_kit::theme::ThemeRadius;
use bae_gpui_bae_kit_views::shot_elements::{observed, Role, Semantics};
use bae_gpui_components::GpuiPlaceholderLine;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, size, AnyElement, App, Pixels};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.placeholder-line.line", |_, cx| {
        placeholder(140., 12., ThemeRadius::BAR, cx)
    }),
    component("gpui.component.placeholder-line.short-line", |_, cx| {
        placeholder(90., 10., ThemeRadius::BAR, cx)
    }),
    component("gpui.component.placeholder-line.table-cell", |_, cx| {
        placeholder(180., 14., ThemeRadius::BAR, cx)
    }),
    component("gpui.component.placeholder-line.picture", |_, cx| {
        placeholder(44., 44., ThemeRadius::ARTWORK, cx)
    }),
    component("gpui.component.placeholder-line.fixed", |_, cx| {
        placeholder(140., 12., ThemeRadius::BAR, cx)
    }),
];

fn placeholder(width: f32, height: f32, radius: Pixels, cx: &App) -> AnyElement {
    preview(observed(
        GpuiPlaceholderLine { size: size(px(width), px(height)), radius }
            .element(BaeShotLook::COMPONENT.theme()),
        Semantics::new(Role::Other, "Placeholder"),
        cx,
    ))
}
