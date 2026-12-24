//! The filter row's ring of how much of the batch is identified.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use bae_gpui_components::paint_arc;
use gpui::{canvas, px, AnyElement, IntoElement, LineCap, StrokeOptions, Styled};

/// The board's 14-point drawing of a 16-unit ring 12 across and 2 wide.
const SIDE: f32 = 14.;
const RADIUS: f32 = 5.25;
const STROKE: f32 = 1.75;

/// The accent's arc from the top, clockwise, for `fraction` of a strong hairline's circle.
pub(crate) fn identification_ring(fraction: f32, theme: GpuiTheme) -> AnyElement {
    let track = theme.color(GpuiThemeColor::HAIRLINE_STRONG);
    let accent = theme.accent();
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let stroke = StrokeOptions {
                line_width: STROKE,
                line_cap: LineCap::Round,
                ..Default::default()
            };
            paint_arc(bounds.center(), px(RADIUS), 1., stroke, track, window);
            if fraction > 0. {
                paint_arc(bounds.center(), px(RADIUS), fraction, stroke, accent, window);
            }
        },
    )
    .size(px(SIDE))
    .into_any_element()
}
