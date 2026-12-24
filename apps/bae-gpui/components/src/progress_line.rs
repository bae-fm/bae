use std::sync::Arc;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, prelude::FluentBuilder, px, App, Font, FontFeatures, IntoElement, ParentElement, Pixels,
    SharedString, Styled, TextRun, Window,
};

const TRACK_MINIMUM: Pixels = px(48.);

/// Show the phase and track, with the count when the line has room for it.
pub struct GpuiProgressLine {
    pub phase: SharedString,
    pub count: Option<SharedString>,
    /// Whether the line is one of a list row's, whose text is the detail size.
    pub inline: bool,
}

impl GpuiProgressLine {
    /// `width` is the line's, which the count's room is measured against. A line with none
    /// fills its container and has no count.
    pub fn element(
        self,
        width: Option<Pixels>,
        bar: impl IntoElement,
        theme: GpuiTheme,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement {
        let style = if self.inline { GpuiThemeTextStyle::DETAIL } else { GpuiThemeTextStyle::BODY };
        let phase_font = style.font();
        let mut count_font = phase_font.clone();
        count_font.features = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
        let measure = |text: &SharedString, font: &Font| {
            let text: SharedString =
                text.split('\n').next().expect("a split yields its first line").to_owned().into();
            let run = TextRun { len: text.len(), font: font.clone(), ..TextRun::default() };
            window.text_system().shape_line(text, style.size, &[run], None).width
        };
        let count = self.count.filter(|count| {
            let width = width.expect("a line with a count says how wide it is");
            measure(&self.phase, &phase_font)
                + measure(count, &count_font)
                + TRACK_MINIMUM
                + ThemeSpace::RELATED * 2.
                <= width
        });
        style
            .styled_div(true)
            .map(|line| match width {
                Some(width) => line.w(width),
                None => line.w_full(),
            })
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(shot_text(self.phase, cx)),
            )
            .child(div().flex_1().min_w(TRACK_MINIMUM).child(bar))
            .children(count.map(|count| {
                div().flex_none().whitespace_nowrap().font(count_font).child(shot_text(count, cx))
            }))
    }
}
