use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_welcome_screen::GpuiWelcomeActions;
use gpui::{AnyElement, App, Window};

use crate::{
    scenes::{component, preview, ComponentDraw},
    welcome_stage::{choose, strings},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.welcome-actions.resting", draw)];

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let (strings, theme) = (strings(window, cx), BaeShotLook::COMPONENT.theme());
    preview(GpuiWelcomeActions { disabled: false, choose: choose(), theme, strings })
}
