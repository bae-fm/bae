//! Who draws a window's frame, and the corners that the app rounds where it does.

use bae_gpui_bae_kit::theme::ThemeRadius;
use gpui::{prelude::FluentBuilder, Decorations, Styled, Tiling, Window};

#[derive(Clone, Copy)]
pub enum WindowFrame {
    Server,
    Client { maximized: bool, tiling: Tiling, resizable: bool, minimizable: bool },
}

impl WindowFrame {
    pub fn for_window(window: &Window) -> Self {
        if window.is_fullscreen() {
            return Self::Server;
        }
        let tiling = match window.window_decorations() {
            Decorations::Client { tiling } => tiling,
            Decorations::Server if cfg!(target_os = "windows") => Tiling::default(),
            Decorations::Server => return Self::Server,
        };
        Self::Client {
            maximized: window.is_maximized(),
            tiling,
            resizable: window.is_resizable(),
            minimizable: window.is_minimizable(),
        }
    }

    /// Whether the app rounds the window's corners: it draws the frame, and the window is not
    /// maximized. A part that paints into a corner rounds that corner of what it paints.
    pub fn rounds_corners(self) -> bool {
        matches!(self, Self::Client { maximized: false, .. })
    }

    /// Rounds `view`, which covers the whole window, where the window's corners are rounded.
    pub fn round<V: Styled + FluentBuilder>(self, view: V) -> V {
        view.when(self.rounds_corners(), |view| view.rounded(ThemeRadius::WINDOW))
    }
}
