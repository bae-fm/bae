use gpui::{Font, Pixels, SharedString, TextRun, Window};

/// The width `text` takes written in `font` at `size` on one line, rounded up to a whole point.
pub fn line_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    shaped_width(text, font, size, window).ceil()
}

/// The width the glyphs of `text` take written in `font` at `size` on one line, unrounded.
pub(crate) fn shaped_width(
    text: SharedString,
    font: Font,
    size: Pixels,
    window: &Window,
) -> Pixels {
    let run = TextRun { len: text.len(), font, ..TextRun::default() };
    window.text_system().shape_line(text, size, &[run], None).width()
}
