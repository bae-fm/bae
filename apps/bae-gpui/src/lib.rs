//! bae's Windows and Linux app, drawn with GPUI. It opens one window titled
//! "bae" and draws the background for the window's appearance.

/// The design tokens Bazel generates for the app.
pub mod theme {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/theme.rs"));
}

use gpui::{
    div, App, AppContext, Context, IntoElement, Render, Styled, Task, Window, WindowHandle,
};

use theme::{SurfaceTone, ThemeSpace};

/// The title of the app's window.
const WINDOW_TITLE: &str = "bae";

/// The background and content area of the app's window.
pub struct RootView;

impl Render for RootView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let surfaces = SurfaceTone::STANDARD.surfaces(window.appearance());
        div().size_full().bg(surfaces.background).p(ThemeSpace::EDGE)
    }
}

/// Opens the app's window with its root view. The task ends with the window,
/// or with the platform's reason it could not open one.
pub fn open_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<RootView>>> {
    cx.open_window(Default::default(), |window, cx| {
        // The title goes through the window, not the window options: GPUI's
        // test windows record only a title set this way.
        window.set_window_title(WINDOW_TITLE);
        window.observe_window_appearance(|window, _| window.refresh()).detach();
        cx.new(|_| RootView)
    })
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, VisualTestContext};

    use super::{open_window, WINDOW_TITLE};

    #[gpui::test]
    async fn the_window_opens_with_the_root_view_and_the_title_bae(cx: &mut TestAppContext) {
        let window = cx.update(open_window).await.expect("the test platform opens the window");
        let mut cx = VisualTestContext::from_window(window.into(), cx);

        window.root(&mut cx).expect("the window has its root view");
        assert_eq!(cx.window_title().as_deref(), Some(WINDOW_TITLE));
    }
}
