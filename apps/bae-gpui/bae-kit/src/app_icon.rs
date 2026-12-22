use std::sync::Arc;

use gpui::{size, App, DevicePixels, RenderImage, SvgSize};

/// The Windows and Linux app icon without a tile.
pub fn app_icon(side: DevicePixels, cx: &App) -> Arc<RenderImage> {
    let bytes =
        include_bytes!(concat!("../../../../generated/gpui/assets/Logos/", "bae-sheep.svg"));
    let renderer = cx.svg_renderer();
    let svg = renderer.parse_svg(bytes).expect("the bundled app icon is valid SVG");
    renderer
        .render_parsed(&svg, SvgSize::Size(size(side, side)))
        .expect("the bundled app icon renders")
}
