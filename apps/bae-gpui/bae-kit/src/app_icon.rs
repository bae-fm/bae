use std::sync::Arc;

use gpui::{size, App, DevicePixels, RenderImage, SvgSize};

/// The width of the sheep's drawing for each unit of its height.
pub const SHEEP_ASPECT_RATIO: f32 = 584. / 545.;

/// The Windows and Linux app icon without a tile.
pub fn app_icon(width: DevicePixels, cx: &App) -> Arc<RenderImage> {
    let bytes =
        include_bytes!(concat!("../../../../generated/gpui/assets/Logos/", "bae-sheep.svg"));
    let renderer = cx.svg_renderer();
    let svg = renderer.parse_svg(bytes).expect("the bundled app icon is valid SVG");
    // Round up to keep the final row when the SVG's height falls between device pixels.
    let height = DevicePixels((width.0 as f32 / SHEEP_ASPECT_RATIO).ceil() as i32);
    renderer
        .render_parsed(&svg, SvgSize::ExactSize(size(width, height)))
        .expect("the bundled app icon renders")
}
