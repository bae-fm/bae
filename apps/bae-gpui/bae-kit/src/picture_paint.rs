//! Paints a picture into its window.

use std::sync::Arc;

use gpui::{App, Bounds, Corners, Pixels, RenderImage, Window};

/// Set on a test's app, fails each paint of a picture, as a window does that cannot upload it.
#[cfg(feature = "test-utils")]
pub struct FailingPicturePaint;

#[cfg(feature = "test-utils")]
impl gpui::Global for FailingPicturePaint {}

/// Paint `image` over `bounds`, clipped to `visible`.
pub fn paint_picture(
    window: &mut Window,
    cx: &App,
    visible: Bounds<Pixels>,
    bounds: Bounds<Pixels>,
    image: Arc<RenderImage>,
) -> gpui::Result<()> {
    #[cfg(feature = "test-utils")]
    if cx.has_global::<FailingPicturePaint>() {
        return Err(std::io::Error::other("a test failed the paint").into());
    }
    window.paint_image(visible, bounds, Corners::default(), image, 0, false)
}
