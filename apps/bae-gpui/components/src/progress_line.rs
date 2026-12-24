use std::sync::Arc;

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, px, App, Font, FontFeatures, IntoElement, ParentElement, Pixels, SharedString, Styled,
    TextRun, Window,
};

const TRACK_MINIMUM: Pixels = px(48.);

/// Where a progress line shows, which decides its text's size, its width and what follows its
/// bar.
pub enum ProgressLineForm {
    /// One of a list row's: the detail size, as wide as its container, read in `direction`.
    Row { direction: TextDirection },
    /// A line `width` wide, with the count of the work when the line has room for it.
    Sized { width: Pixels, count: Option<SharedString> },
}

/// Show the phase and track, with the count when the line has room for it.
pub struct GpuiProgressLine {
    pub phase: SharedString,
    pub form: ProgressLineForm,
}

impl GpuiProgressLine {
    pub fn element(
        self,
        bar: impl IntoElement,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let Self { phase, form } = self;
        let style = match form {
            ProgressLineForm::Row { .. } => GpuiThemeTextStyle::DETAIL,
            ProgressLineForm::Sized { .. } => GpuiThemeTextStyle::BODY,
        };
        let phase_font = style.font();
        let mut count_font = phase_font.clone();
        count_font.features = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        let measure = |text: &SharedString, font: &Font| {
            let text: SharedString =
                text.split('\n').next().expect("a split yields its first line").to_owned().into();
            let run = TextRun { len: text.len(), font: font.clone(), ..TextRun::default() };
            window.text_system().shape_line(text, style.size, &[run], None).width
        };
        let (line, count) = match form {
            ProgressLineForm::Row { direction } => {
                (direction.row(style.styled_div(true)).w_full(), None)
            }
            ProgressLineForm::Sized { width, count } => {
                let count = count.filter(|count| {
                    measure(&phase, &phase_font)
                        + measure(count, &count_font)
                        + TRACK_MINIMUM
                        + ThemeSpace::RELATED * 2.
                        <= width
                });
                (style.styled_div(true).w(width).flex(), count)
            }
        };
        line.items_center()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(shot_text(phase, cx)),
            )
            .child(div().flex_1().min_w(TRACK_MINIMUM).child(bar))
            .children(count.map(|count| {
                div().flex_none().whitespace_nowrap().font(count_font).child(shot_text(count, cx))
            }))
    }
}
