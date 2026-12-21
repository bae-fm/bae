//! bae's Windows and Linux app, drawn with GPUI. It opens one window titled
//! "bae", whose root view draws nothing.

use gpui::{div, App, AppContext, Context, IntoElement, Render, Task, Window, WindowHandle};

/// The title of the app's window.
const WINDOW_TITLE: &str = "bae";

/// The view at the root of the app's window. It draws nothing, so the window
/// shows its default background.
pub struct RootView;

impl Render for RootView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Opens the app's window with its root view. The task ends with the window,
/// or with the platform's reason it could not open one.
pub fn open_window(cx: &mut App) -> Task<gpui::Result<WindowHandle<RootView>>> {
    cx.open_window(Default::default(), |window, cx| {
        // The title goes through the window, not the window options: GPUI's
        // test windows record only a title set this way.
        window.set_window_title(WINDOW_TITLE);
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
