use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, IntoElement, Window};

use crate::{
    scenes::{component, preview_slot, ComponentDraw},
    welcome_stage::{welcome_window, welcome_window_without_menu_bar},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.welcome-window.window", draw),
    component("gpui.component.welcome-window.no-menu-bar", draw_without_menu_bar),
];

fn draw(_: &mut Window, cx: &mut App) -> AnyElement {
    // The slot's words stand for the window's content, which a shot does not compare.
    welcome_window(preview_slot("", cx), cx).into_any_element()
}

fn draw_without_menu_bar(_: &mut Window, cx: &mut App) -> AnyElement {
    welcome_window_without_menu_bar(preview_slot("", cx), cx).into_any_element()
}
