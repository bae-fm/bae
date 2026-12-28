use std::time::Duration;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{progress_indicator, shot_elements::shown_text};
use gpui::{
    canvas, div, fill, point, px, size, svg, AnyElement, App, AvailableSpace, Bounds, ContentMask,
    Div, Easing, ElementId, IntoElement, ParentElement, Pixels, Rgba, SharedString, Size, Styled,
    TimedTransformation, Transformation, Window,
};

/// How long the pill of a track of unknown length takes across it.
const SWEEP: Duration = Duration::from_millis(1400);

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
    /// A pill that crosses the track again and again.
    Marching,
    Counted(f32),
}

/// The width of the pill on a track of unknown length.
fn pill_width(width: Pixels, height: Pixels) -> Pixels {
    (width * 0.3).max(height)
}

impl TrackFill {
    pub(crate) fn edges(
        self,
        width: Pixels,
        height: Pixels,
        scale: f32,
    ) -> Option<(Pixels, Pixels)> {
        let snap = |edge: Pixels| px((f32::from(edge) * scale).round() / scale);
        let (start, end) = match self {
            Self::Empty | Self::Marching => return None,
            Self::Still => (width * 0.38, width * 0.38 + pill_width(width, height)),
            Self::Counted(fraction) => (px(0.), width * fraction),
        };
        let (start, end) = (snap(start), snap(end));
        (end > px(0.) && start < width && end > start).then_some((start, end))
    }
}

/// The crossing pill of a track of `track`'s size, as a picture that the window moves without
/// drawing its view again.
fn marching_pill(track: Size<Pixels>, color: Rgba) -> AnyElement {
    let (width, height) = (f32::from(track.width), f32::from(track.height));
    let pill = f32::from(pill_width(track.width, track.height));
    // The picture is a pill wider than the track, with the pill at its left end. It starts with
    // the pill just before the track and the rest of the box over all of the track: GPUI orders a
    // moving picture by the box it starts in, so what is painted over any of the track covers it.
    let travel = width + pill;
    let radius = height / 2.;
    let bytes = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{travel}" height="{height}"><rect width="{pill}" height="{height}" rx="{radius}"/></svg>"#
    );
    svg()
        .data(bytes.as_bytes())
        .w(px(travel))
        .h(track.height)
        .text_color(color)
        .with_timed_transformation(
            TimedTransformation::new(SWEEP)
                .to(Transformation::translate(point(px(travel), px(0.))))
                .with_translation_easing(Easing::EaseInOut),
        )
        .into_any_element()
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
            move |bar, window, cx| {
                (progress == TrackFill::Marching).then(|| {
                    let mut pill = marching_pill(bar.size, accent);
                    let before = pill_width(bar.size.width, bar.size.height);
                    let space = size(bar.size.width + before, bar.size.height);
                    let origin = bar.origin - point(before, px(0.));
                    pill.prepaint_as_root(origin, space.map(AvailableSpace::Definite), window, cx);
                    pill
                })
            },
            move |bar, pill, window, cx| {
                let radius = bar.size.height / 2.;
                window.paint_quad(fill(bar, track).corner_radii(radius));
                window.with_content_mask(Some(ContentMask { bounds: bar }), |window| {
                    if let Some(mut pill) = pill {
                        pill.paint(window, cx);
                    }
                    if let Some((start, end)) =
                        progress.edges(bar.size.width, bar.size.height, window.scale_factor())
                    {
                        let fill_bounds = Bounds::new(
                            bar.origin + point(start, px(0.)),
                            size(end - start, bar.size.height),
                        );
                        window.paint_quad(fill(fill_bounds, accent).corner_radii(radius));
                    }
                });
                on_paint(bar, window, cx);
            },
        )
        .w_full()
        .h(ThemeSpace::INLINE);
        progress_indicator(id, label, fraction, bar, cx)
    }
}
