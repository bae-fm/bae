use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{progress_indicator, shot_elements::shown_text};
use gpui::{
    canvas, div, fill, point, px, size, AnyElement, App, Bounds, ContentMask, Div, ElementId,
    IntoElement, ParentElement, Pixels, SharedString, Styled, Window,
};

#[derive(Clone, Copy, PartialEq)]
pub enum ProgressFill {
    Empty,
    Indeterminate,
    Counted(f32),
}

impl ProgressFill {
    pub(crate) fn fraction(self) -> Option<f32> {
        match self {
            Self::Counted(fraction) => Some(fraction),
            Self::Empty | Self::Indeterminate => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum TrackFill {
    Empty,
    Still,
    Marching(f32),
    Counted(f32),
}

impl TrackFill {
    pub(crate) fn edges(
        self,
        width: Pixels,
        height: Pixels,
        scale: f32,
    ) -> Option<(Pixels, Pixels)> {
        let snap = |edge: Pixels| px((f32::from(edge) * scale).round() / scale);
        let pill = (width * 0.3).max(height);
        let (start, end) = match self {
            Self::Empty => return None,
            Self::Still => (width * 0.38, width * 0.38 + pill),
            Self::Marching(phase) => {
                let start = (width + pill) * phase - pill;
                (start, start + pill)
            }
            Self::Counted(fraction) => (px(0.), width * fraction),
        };
        let (start, end) = (snap(start), snap(end));
        (end > px(0.) && start < width && end > start).then_some((start, end))
    }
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
            .child(
                div()
                    .min_w_0()
                    .whitespace_nowrap()
                    .overflow_hidden()
                    .text_ellipsis()
                    .child(shown_text(label, cx)),
            )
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
        let fill = match progress {
            ProgressFill::Empty => TrackFill::Empty,
            ProgressFill::Indeterminate => TrackFill::Still,
            ProgressFill::Counted(value) => TrackFill::Counted(value),
        };
        Self::sampled_bar(id, label, fill, theme, on_paint, cx)
    }

    pub(crate) fn sampled_bar(
        id: impl Into<ElementId>,
        label: SharedString,
        progress: TrackFill,
        theme: GpuiTheme,
        on_paint: impl FnOnce(Bounds<Pixels>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> AnyElement {
        let fraction = match progress {
            TrackFill::Counted(fraction) => Some(fraction),
            _ => None,
        };
        let track = theme.color(GpuiThemeColor::HAIRLINE);
        let accent = theme.accent();
        let bar = canvas(
            |_, _, _| (),
            move |bar, (), window, cx| {
                let radius = bar.size.height / 2.;
                window.paint_quad(fill(bar, track).corner_radii(radius));
                if let Some((start, end)) =
                    progress.edges(bar.size.width, bar.size.height, window.scale_factor())
                {
                    let fill_bounds = Bounds::new(
                        bar.origin + point(start, px(0.)),
                        size(end - start, bar.size.height),
                    );
                    window.with_content_mask(Some(ContentMask { bounds: bar }), |window| {
                        window.paint_quad(fill(fill_bounds, accent).corner_radii(radius));
                    });
                }
                on_paint(bar, window, cx);
            },
        )
        .w_full()
        .h(ThemeSpace::INLINE);
        progress_indicator(id, label, fraction, bar, cx)
    }
}
