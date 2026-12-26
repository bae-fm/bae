//! The label that reads one clock of a playback line.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    strings::Strings,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::{shot_elements::shown_painted_text, TickingLabel};
use gpui::{
    App, AppContext, Context, Div, Entity, Hsla, IntoElement, ParentElement, SharedString, Styled,
    TextAlign,
};

/// The color a clock reads in.
pub fn clock_color(theme: &Entity<GpuiWindowTheme>, cx: &App) -> Hsla {
    theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY).into()
}

/// A `clock` that reads `text`, in the clock's type and color. A shot records the words in the
/// text style around them.
pub fn clock_words(
    clock: impl IntoElement,
    text: SharedString,
    theme: &Entity<GpuiWindowTheme>,
    cx: &App,
) -> Div {
    GpuiThemeTextStyle::FINE
        .styled_div(true)
        .flex_none()
        .text_color(clock_color(theme, cx))
        .child(shown_painted_text(clock, text, cx))
}

/// Size the clock `label` to the widest it can read in the person's language.
pub fn measure_clock(
    label: &Entity<TickingLabel>,
    counts_down: bool,
    strings: &Entity<Strings>,
    cx: &mut App,
) {
    let widest = strings.read(cx).widest_duration_clock(counts_down).into();
    label.update(cx, |label, cx| {
        label.measure(widest, Some(GpuiThemeTextStyle::FINE.tabular_font()), cx)
    });
}

/// A clock as wide as the widest it can read in the person's language.
pub fn clock_label<T>(
    counts_down: bool,
    align: TextAlign,
    strings: &Entity<Strings>,
    theme: &Entity<GpuiWindowTheme>,
    report_bug: &Rc<dyn Fn(AppBug)>,
    cx: &mut Context<T>,
) -> Entity<TickingLabel> {
    let widest = strings.read(cx).widest_duration_clock(counts_down).into();
    let color = clock_color(theme, cx);
    let report_bug = report_bug.clone();
    let style = GpuiThemeTextStyle::FINE;
    cx.new(|_| {
        TickingLabel::new(
            widest,
            style.tabular_font(),
            style.size,
            style.line_height.expect("fine line height"),
            color,
            align,
            move |bug| report_bug(bug),
        )
    })
}
