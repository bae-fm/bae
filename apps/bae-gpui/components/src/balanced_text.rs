use bae_gpui_bae_kit_views::{wrapped_text, GpuiMeasuredText, TextFit, WrappedText};
use gpui::{size, IntoElement, Pixels, SharedString, Size, TextStyle, Window};

/// Wrapping text no wider than `max_width` or the space its parent offers, at the narrowest
/// width that keeps its number of lines, so the lines come out near equal.
#[derive(Clone)]
pub struct GpuiBalancedText {
    pub text: SharedString,
    pub max_width: Pixels,
}

impl IntoElement for GpuiBalancedText {
    type Element = GpuiMeasuredText<Self>;

    fn into_element(self) -> Self::Element {
        GpuiMeasuredText(self)
    }
}

impl TextFit for GpuiBalancedText {
    fn size(
        &self,
        offered: Option<Pixels>,
        style: &TextStyle,
        window: &mut Window,
    ) -> Size<Pixels> {
        let widest = offered.map_or(self.max_width, |width| width.min(self.max_width));
        balanced_size(&self.text, style, widest, window)
    }

    fn words(&self, _: Pixels, _: &TextStyle, _: &mut Window) -> SharedString {
        self.text.clone()
    }
}

/// The text's size at the narrowest width, within half a point, at which it wraps into as
/// many lines as at `widest`; text of one line takes its own width.
fn balanced_size(
    text: &SharedString,
    style: &TextStyle,
    widest: Pixels,
    window: &mut Window,
) -> Size<Pixels> {
    let WrappedText { lines, longest, line_height } =
        wrapped_text(text, style, Some(widest), window);
    let height = line_height * lines as f32;
    if lines == 1 {
        return size(longest, height);
    }
    let mut narrow = Pixels::ZERO;
    let mut wide = widest;
    while wide - narrow > gpui::px(0.5) {
        let middle = (narrow + wide) / 2.;
        if wrapped_text(text, style, Some(middle), window).lines > lines {
            narrow = middle;
        } else {
            wide = middle;
        }
    }
    size(wide, height)
}
