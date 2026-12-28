use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{
    line_width,
    shot_elements::{shown_painted_text, shown_text},
    TickingLabel,
};
use gpui::{
    div, px, App, Entity, IntoElement, ParentElement, Pixels, SharedString, Styled, Window,
};

const TRACK_MINIMUM: Pixels = px(48.);

/// Where a progress line shows, which decides its text's size, its width and what follows its
/// bar.
pub enum ProgressLineForm {
    /// One of a list row's: the detail size, as wide as its container.
    Row,
    /// A line `width` wide, with the count of the work when the line has room for it. The count's
    /// label is as wide as the widest words it can show, so the bar keeps its width as the count
    /// ticks.
    Sized { width: Pixels, count: Option<Entity<TickingLabel>> },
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
        cx: &mut App,
    ) -> impl IntoElement {
        let Self { phase, form } = self;
        let style = match form {
            ProgressLineForm::Row => GpuiThemeTextStyle::DETAIL,
            ProgressLineForm::Sized { .. } => GpuiThemeTextStyle::BODY,
        };
        let phase_width = || {
            let line = phase.split('\n').next().expect("a split yields its first line");
            line_width(line.to_owned().into(), style.font(), style.size, window)
        };
        let (line, count) = match form {
            ProgressLineForm::Row => (style.styled_div(true).flex().w_full(), None),
            ProgressLineForm::Sized { width, count } => {
                let count = count.filter(|count| {
                    let count_width = count.update(cx, |count, _| count.width(window));
                    phase_width() + count_width + TRACK_MINIMUM + ThemeSpace::RELATED * 2. <= width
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
                    .child(shown_text(phase, cx)),
            )
            .child(div().flex_1().min_w(TRACK_MINIMUM).child(bar))
            .children(count.map(|count| {
                let words = count.read(cx).text().clone();
                div().flex_none().child(shown_painted_text(count, words, cx))
            }))
    }
}
