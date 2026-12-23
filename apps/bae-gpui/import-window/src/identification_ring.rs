//! The filter row's ring of how much of the batch is identified.

use std::f32::consts::TAU;

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use gpui::{
    canvas, point, px, AnyElement, Bounds, IntoElement, LineCap, PathBuilder, PathStyle, Pixels,
    Point, StrokeOptions, Styled, Window,
};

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
            paint_arc(bounds, 1., track.into(), window);
            if fraction > 0. {
                paint_arc(bounds, fraction, accent.into(), window);
            }
        },
    )
    .size(px(SIDE))
    .into_any_element()
}

fn paint_arc(bounds: Bounds<Pixels>, fraction: f32, color: gpui::Hsla, window: &mut Window) {
    let center = bounds.center();
    let at = |turn: f32| -> Point<Pixels> {
        let angle = turn * TAU;
        center + point(px(angle.sin() * RADIUS), px(-angle.cos() * RADIUS))
    };
    let radii = point(px(RADIUS), px(RADIUS));
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
        line_width: STROKE,
        line_cap: LineCap::Round,
        ..Default::default()
    }));
    path.move_to(at(0.));
    if fraction >= 1. {
        // An arc that ends where it starts draws nothing, so a whole circle is two halves.
        path.arc_to(radii, px(0.), false, true, at(0.5));
        path.arc_to(radii, px(0.), false, true, at(1.));
    } else {
        path.arc_to(radii, px(0.), fraction > 0.5, true, at(fraction));
    }
    window.paint_path(path.build().expect("the arc has two distinct points"), color);
}
