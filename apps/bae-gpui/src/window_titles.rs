//! The title of each of the app's windows, which GPUI reads back on macOS alone.

use std::collections::HashMap;

use gpui::{App, Global, SharedString, Window, WindowId};

#[derive(Default)]
struct WindowTitles(HashMap<WindowId, SharedString>);

impl Global for WindowTitles {}

/// Give `window` its title, which the *Window* menu names it by.
pub fn set_window_title(window: &mut Window, title: impl Into<SharedString>, cx: &mut App) {
    let title = title.into();
    window.set_window_title(&title);
    let id = window.window_handle().window_id();
    cx.default_global::<WindowTitles>().0.insert(id, title);
}

/// The title the app gave the window `id`.
pub(crate) fn window_title(id: WindowId, cx: &App) -> Option<SharedString> {
    cx.try_global::<WindowTitles>()?.0.get(&id).cloned()
}
