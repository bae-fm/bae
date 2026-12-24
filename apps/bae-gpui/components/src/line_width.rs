use bae_gpui_bae_kit_views::shaped_width;
use gpui::{Font, Pixels, SharedString, Window};

/// The width `text` takes written in `font` at `size` on one line, rounded up to a whole point.
pub fn line_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    shaped_width(text, font, size, window).ceil()
}
