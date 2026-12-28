//! The windows that screenshot scenes draw: a component's window and the main window.

#[cfg(all(debug_assertions, target_os = "linux"))]
mod main_window;

#[cfg(all(debug_assertions, target_os = "linux"))]
pub use main_window::MainWindowStage;

use bae_gpui_bae_kit_views::shot_elements::shot_root;
use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Window};

/// A component window that reports each paint to the shot recorder.
pub struct ShotStaging {
    draw: fn(&mut Window, &mut App) -> gpui::AnyElement,
}

impl ShotStaging {
    pub fn open_component(
        cx: &mut App,
        draw: fn(&mut Window, &mut App) -> gpui::AnyElement,
    ) -> Entity<Self> {
        cx.new(|_| Self { draw })
    }
}

impl Render for ShotStaging {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        shot_root((self.draw)(window, cx), cx)
    }
}
