//! Who draws a window's frame, and the corners that the app rounds where it does.

use bae_gpui_bae_kit::theme::ThemeRadius;
use gpui::{px, Corners, Decorations, Pixels, Styled, Tiling, Window};

use crate::corners::rounded;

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

    /// The radius of each of the window's corners. The app rounds a corner where it draws the
    /// frame, the window is not maximized and neither of the corner's two edges is tiled. A part
    /// that paints into a corner takes that corner's radius for what it paints.
    pub fn corner_radii(self) -> Corners<Pixels> {
        let Self::Client { maximized: false, tiling, .. } = self else {
            return Corners::default();
        };
        let radius = |tiled: bool| if tiled { px(0.) } else { ThemeRadius::WINDOW };
        Corners {
            top_left: radius(tiling.top || tiling.left),
            top_right: radius(tiling.top || tiling.right),
            bottom_right: radius(tiling.bottom || tiling.right),
            bottom_left: radius(tiling.bottom || tiling.left),
        }
    }

    /// Rounds `view`, which covers the whole window, as the window's corners are rounded.
    pub fn round<V: Styled>(self, view: V) -> V {
        rounded(view, self.corner_radii())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn framed(maximized: bool, tiling: Tiling) -> WindowFrame {
        WindowFrame::Client { maximized, tiling, resizable: true, minimizable: true }
    }

    #[test]
    fn an_untiled_window_rounds_its_four_corners() {
        let radii = framed(false, Tiling::default()).corner_radii();

        assert_eq!(radii, Corners::all(ThemeRadius::WINDOW));
    }

    #[test]
    fn a_window_tiled_left_squares_its_left_corners() {
        let radii = framed(false, Tiling { left: true, ..Tiling::default() }).corner_radii();

        assert_eq!(
            radii,
            Corners {
                top_left: px(0.),
                top_right: ThemeRadius::WINDOW,
                bottom_right: ThemeRadius::WINDOW,
                bottom_left: px(0.),
            }
        );
    }

    #[test]
    fn a_window_tiled_top_and_left_rounds_its_bottom_right_corner_alone() {
        let tiling = Tiling { top: true, left: true, ..Tiling::default() };

        let radii = framed(false, tiling).corner_radii();

        assert_eq!(radii, Corners { bottom_right: ThemeRadius::WINDOW, ..Corners::default() });
    }

    #[test]
    fn a_maximized_window_rounds_no_corner() {
        assert_eq!(framed(true, Tiling::default()).corner_radii(), Corners::default());
    }

    #[test]
    fn a_window_that_the_system_frames_rounds_no_corner() {
        assert_eq!(WindowFrame::Server.corner_radii(), Corners::default());
    }
}
