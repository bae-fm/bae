use gpui::{px, Font, Pixels, SharedString, TextRun, Window};

/// The width the glyphs of `text` take written in `font` at `size` on one line, unrounded.
pub fn shaped_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    let run = TextRun { len: text.len(), font, ..TextRun::default() };
    window.text_system().shape_line(text, size, &[run], None).width()
}

/// The width of the box GPUI gives `text` written in `font` at `size` on one line: that of its
/// glyphs, rounded up to a device pixel.
pub fn line_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    let scale = window.scale_factor();
    px((shaped_width(text, font, size, window).as_f32() * scale).ceil() / scale)
}
