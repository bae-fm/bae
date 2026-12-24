//! Paints a picture into its window.

use std::sync::Arc;

use gpui::{App, Bounds, Corners, Pixels, RenderImage, Window};

/// Set on a test's app, fails each paint of a picture, as a window does that cannot upload it.
/// A build without `test-utils` never reads it.
pub struct FailingPicturePaint;

impl gpui::Global for FailingPicturePaint {}

/// Paint `image` over `bounds`, clipped to `visible`.
pub fn paint_picture(
    window: &mut Window,
    cx: &App,
    visible: Bounds<Pixels>,
    bounds: Bounds<Pixels>,
    image: Arc<RenderImage>,
) -> gpui::Result<()> {
    if cfg!(feature = "test-utils") && cx.has_global::<FailingPicturePaint>() {
        return Err(std::io::Error::other("a test failed the paint").into());
    }
    window.paint_image(visible, bounds, Corners::default(), image, 0, false)
}
