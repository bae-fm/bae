use bae_gpui_components::GpuiWindow;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, IntoElement, Window};

use crate::scenes::{component, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.window.window", frame)];

fn frame(_: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    GpuiWindow::frame(look.theme(), &look.strings(), cx).into_any_element()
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
