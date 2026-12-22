use std::sync::Arc;

use gpui::{App, RenderImage};

/// The Windows and Linux app icon without a tile.
pub fn app_icon(cx: &App) -> Arc<RenderImage> {
    let bytes =
        include_bytes!(concat!("../../../../generated/gpui/assets/Logos/", "bae-sheep.svg"));
    cx.svg_renderer().render_single_frame(bytes, 1.0).expect("the bundled app icon renders")
}
