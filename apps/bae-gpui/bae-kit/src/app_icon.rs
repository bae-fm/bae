use std::sync::Arc;

use gpui::{Image, ImageFormat};

/// The Windows and Linux app icon without a tile.
pub fn app_icon() -> Arc<Image> {
    let bytes =
        include_bytes!(concat!("../../../../generated/gpui/assets/Logos/", "bae-sheep.svg"));
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}
