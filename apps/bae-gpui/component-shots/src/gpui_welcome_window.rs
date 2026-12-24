use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, IntoElement, Window};

use crate::{
    scenes::{component, preview_slot, ComponentDraw},
    welcome_stage::welcome_window,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.welcome-window.window", draw)];

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    // The slot's words stand for the window's content, which a shot does not compare.
    welcome_window(preview_slot("", cx), cx).into_any_element()
}
