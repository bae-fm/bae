use gpui::{px, Font, Hsla, Pixels, ShapedLine, SharedString, TextRun, TextStyle, Window};

/// `text` shaped on one line, written in `font` at `size` in `color`.
pub fn shaped_line(
    text: SharedString,
    font: Font,
    size: Pixels,
    color: Hsla,
    window: &Window,
) -> ShapedLine {
    let run = TextRun { len: text.len(), font, color, ..TextRun::default() };
    window.text_system().shape_line(text, size, &[run], None)
}

/// The width the glyphs of `text` take written in `font` at `size` on one line, unrounded.
pub fn shaped_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    shaped_line(text, font, size, Hsla::default(), window).width()
}

/// The width of the box GPUI gives `text` written in `font` at `size` on one line: that of its
/// glyphs, rounded up to a device pixel.
pub fn line_width(text: SharedString, font: Font, size: Pixels, window: &Window) -> Pixels {
    let scale = window.scale_factor();
    px((shaped_width(text, font, size, window).as_f32() * scale).ceil() / scale)
}

/// How text wraps at a width.
pub struct WrappedText {
    pub lines: usize,
    /// The width of the longest line.
    pub longest: Pixels,
    pub line_height: Pixels,
}

/// How `text` in `style` wraps at `width`, or breaks at its newlines alone with none.
pub fn wrapped_text(
    text: &SharedString,
    style: &TextStyle,
    width: Option<Pixels>,
    window: &mut Window,
) -> WrappedText {
    let font_size = style.font_size.to_pixels(window.rem_size());
    let line_height =
        window.pixel_snap(style.line_height.to_pixels(font_size.into(), window.rem_size()));
    let run = style.to_run(text.len());
    let shaped = window
        .text_system()
        .shape_text(text.clone(), font_size, std::slice::from_ref(&run), width, None)
        .expect("shaping the text succeeds");
    WrappedText {
        lines: shaped.iter().map(|line| line.wrap_boundaries().len() + 1).sum(),
        longest: shaped.iter().map(|line| line.width()).fold(Pixels::ZERO, Pixels::max),
        line_height,
    }
}
