use std::ops::Range;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use gpui::{
    canvas, fill, point, px, size, AnyElement, App, Bounds, Div, ElementId, IntoElement,
    ParentElement, Pixels, SharedString, Styled, Window,
};

use bae_gpui_bae_kit_views::{progress_indicator, shot_elements::shot_text};

pub enum ProgressFill {
    Counted(f32),
    Sweeping(Range<f32>),
}

pub struct GpuiProgress;

impl GpuiProgress {
    pub fn labelled(label: SharedString, bar: impl IntoElement, theme: GpuiTheme, cx: &App) -> Div {
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(shot_text(label, cx))
            .child(bar)
    }

    pub fn bar(
        id: impl Into<ElementId>,
        label: SharedString,
        progress: ProgressFill,
        theme: GpuiTheme,
        on_paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let (range, fraction) = match progress {
            ProgressFill::Counted(fraction) => (0. ..fraction, Some(fraction)),
            ProgressFill::Sweeping(range) => (range, None),
        };
        let track = theme.color(GpuiThemeColor::HAIRLINE);
        let accent = theme.accent();
        let bar = canvas(
            |_, _, _| (),
            move |bar, (), window, cx| {
                let radius = bar.size.height / 2.;
                window.paint_quad(fill(bar, track).corner_radii(radius));
                if range.end > range.start {
                    let fill_bounds = Bounds::new(
                        bar.origin + point(bar.size.width * range.start, px(0.)),
                        size(bar.size.width * (range.end - range.start), bar.size.height),
                    );
                    window.paint_quad(fill(fill_bounds, accent).corner_radii(radius));
                }
                on_paint(bar, window, cx);
            },
        )
        .w_full()
        .h(ThemeSpace::INLINE);
        progress_indicator(id, label, fraction, bar, cx)
    }
}
