//! Text whose lines keep their last two words together.

use gpui::{size, IntoElement, Pixels, SharedString, Size, TextStyle, Window};

use crate::{shaped_width, wrapped_text, GpuiMeasuredText, TextFit};

/// Wrapping text, in the text style around it, that keeps the last two words of each of its lines
/// together where the two fit on one line.
#[derive(Clone)]
pub struct GpuiKeptLineEndings {
    pub text: SharedString,
}

impl GpuiKeptLineEndings {
    /// The text with a no-break space between the last two words of each line, where the two fit
    /// in `width`. GPUI breaks a pair wider than its line before whichever glyph overflows, the
    /// no-break space included, so a pair that does not fit keeps its space.
    fn words_at(&self, width: Option<Pixels>, style: &TextStyle, window: &Window) -> SharedString {
        let size = style.font_size.to_pixels(window.rem_size());
        let lines = self.text.split('\n').map(|line| {
            let end = line.trim_end_matches([' ', '\t']).len();
            let Some(space) = line[..end].rfind(' ') else { return line.to_owned() };
            let head = &line[..space];
            let Some(before) = head.rsplit([' ', '\t']).next().filter(|word| !word.is_empty())
            else {
                return line.to_owned();
            };
            let last = &line[space + 1..];
            let pair = format!("{before}\u{a0}{}", &line[space + 1..end]);
            if width
                .is_some_and(|width| shaped_width(pair.into(), style.font(), size, window) > width)
            {
                return line.to_owned();
            }
            format!("{head}\u{a0}{last}")
        });
        lines.collect::<Vec<_>>().join("\n").into()
    }
}

impl IntoElement for GpuiKeptLineEndings {
    type Element = GpuiMeasuredText<Self>;

    fn into_element(self) -> Self::Element {
        GpuiMeasuredText(self)
    }
}

impl TextFit for GpuiKeptLineEndings {
    fn size(
        &self,
        offered: Option<Pixels>,
        style: &TextStyle,
        window: &mut Window,
    ) -> Size<Pixels> {
        let kept = self.words_at(offered, style, window);
        let wrapped = wrapped_text(&kept, style, offered, window);
        size(wrapped.longest.ceil(), wrapped.line_height * wrapped.lines as f32)
    }

    fn words(&self, width: Pixels, style: &TextStyle, window: &mut Window) -> SharedString {
        self.words_at(Some(width), style, window)
    }
}
