use bae_gpui_bae_kit::theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace};
use bae_gpui_components::{GpuiWindow, WindowFrame};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, IntoElement, ParentElement, Styled, Tiling};

use crate::scenes::{component, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.window.window", |_, cx| frame(false, cx)),
    component("gpui.component.window.maximized", |_, cx| frame(true, cx)),
];

fn frame(maximized: bool, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let content = div().flex_1().flex().items_center().justify_center().child(
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .p(ThemeSpace::GROUP)
            .rounded(ThemeRadius::CARD)
            .border_1()
            .border_dashed()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE_STRONG))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child("Window content"),
    );
    GpuiWindow::new(cx)
        .frame(
            WindowFrame::Client {
                maximized,
                tiling: Tiling::default(),
                resizable: true,
                minimizable: true,
            },
            content,
            None,
            theme,
            &look.strings(),
            cx,
        )
        .into_any_element()
}

#[cfg(test)]
#[test]
fn gpui_window_scene_uses_the_preview_row_name() {
    use bae_gpui_shots_harness::{BoardSize, CapturePlan, Shard};

    let name = "gpui.component.window.window";
    let scenes = crate::registry().collect::<Vec<_>>();
    let selection = format!("={name}");
    let sizes = format!("{name}@480x240");
    let plan = CapturePlan::new(&scenes, &selection, &sizes, Shard::new(0, 1).unwrap()).unwrap();
    let scenes: Vec<_> = plan.scenes().map(|(scene, size)| (scene.name, size)).collect();
    assert_eq!(scenes, [(name, BoardSize { width: 480., height: 240. })]);
}
