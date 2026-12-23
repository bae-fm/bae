use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use gpui::{Pixels, SharedString, TextRun, Window};

/// The width `text` takes written in `style` on one line, rounded up to a whole point.
pub(crate) fn line_width(text: SharedString, style: GpuiThemeTextStyle, window: &Window) -> Pixels {
    let run = TextRun { len: text.len(), font: style.font(), ..TextRun::default() };
    window.text_system().shape_line(text, style.size, &[run], None).width().ceil()
}
