//! The keys of a row of tabs.

use gpui::{App, FocusHandle, KeyDownEvent, Window};

/// Answers Left and Right on a row of tabs whose focus handles are `stops`, in reading order:
/// the keys move to the next tab, wrapping at the ends, and `choose` hears its place in the row.
pub fn tab_row_keys(
    stops: Vec<FocusHandle>,
    rtl: bool,
    choose: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let step: isize = match event.keystroke.key.as_str() {
            "left" if rtl => 1,
            "right" if rtl => -1,
            "left" => -1,
            "right" => 1,
            _ => return,
        };
        let Some(index) = stops.iter().position(|focus| focus.is_focused(window)) else {
            return;
        };
        let next = (index as isize + step).rem_euclid(stops.len() as isize) as usize;
        window.focus(&stops[next], cx);
        choose(next, window, cx);
        cx.stop_propagation();
    }
}
