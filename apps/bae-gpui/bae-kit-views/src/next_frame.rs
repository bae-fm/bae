//! Work that runs on a window's next frame.

use gpui::{App, Window};

/// Run `callback` on the window's next frame. An interaction test waits for the
/// frame.
#[cfg(debug_assertions)]
pub fn on_next_frame(
    window: &Window,
    cx: &App,
    key: &'static str,
    callback: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    crate::test_work::TestWork::next_frame(window, cx, key, callback);
}

/// Run `callback` on the window's next frame.
#[cfg(not(debug_assertions))]
pub fn on_next_frame(
    window: &Window,
    _: &App,
    _: &'static str,
    callback: impl FnOnce(&mut Window, &mut App) + 'static,
) {
    window.on_next_frame(callback);
}
