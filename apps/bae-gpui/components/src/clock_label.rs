//! The label that reads one clock of a playback line.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::TickingLabel;
use gpui::{App, AppContext, Context, Entity, Hsla, TextAlign};

/// The color a clock reads in.
pub fn clock_color(theme: &Entity<GpuiWindowTheme>, cx: &App) -> Hsla {
    theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY).into()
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
    report_bug: &Rc<dyn Fn(&str)>,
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
