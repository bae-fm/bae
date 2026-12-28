//! The stroke of a ring that fills clockwise as work gets done.

use std::f32::consts::TAU;

use gpui::{point, px, Background, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Window};

/// Paints `share` of a circle's outline, clockwise from its top, as `stroke` says.
pub(crate) fn paint_arc(
    center: Point<Pixels>,
    radius: Pixels,
    share: f32,
    stroke: StrokeOptions,
    color: impl Into<Background>,
    window: &mut Window,
) {
    let at = |part: f32| {
        let angle = TAU * part;
        center + point(radius * angle.sin(), -(radius * angle.cos()))
    };
    let radii = point(radius, radius);
    let mut path = PathBuilder::default().with_style(PathStyle::Stroke(stroke));
    path.move_to(at(0.));
    // An arc that ends where it starts draws nothing, so a whole circle is two halves.
    if share >= 1. {
        path.arc_to(radii, px(0.), false, true, at(0.5));
        path.arc_to(radii, px(0.), false, true, at(1.));
    } else {
        path.arc_to(radii, px(0.), share > 0.5, true, at(share));
    }
    window.paint_path(path.build().expect("an arc with two ends forms a path"), color);
}
