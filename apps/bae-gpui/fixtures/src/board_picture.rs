use std::io::Cursor;

use gpui::{hsla, Rgba};
use image::{DynamicImage, ImageFormat, RgbaImage};

/// The file of the board picture named `name`.
#[expect(clippy::disallowed_methods, reason = "The shot reads a Bazel fixture outside the library")]
pub fn board_picture_bytes(name: &str) -> Vec<u8> {
    std::fs::read(board_picture_path(name)).expect("Bazel stages the board pictures")
}

/// The file of the board picture of `name`.
pub fn board_picture_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new("design/system/assets/Artwork").join(format!("{name}.jpg"))
}

/// The picture the board draws for a name with no picture file: a gradient from its top left
/// corner to its bottom right one, in the hue of the name.
pub fn stand_in_picture_bytes(name: &str) -> Vec<u8> {
    const SIDE: u32 = 120;
    let hue = name.encode_utf16().fold(0, |hue, unit| (hue * 31 + u32::from(unit)) % 360);
    let stop = |hue: u32, saturation, lightness| {
        Rgba::from(hsla((hue % 360) as f32 / 360., saturation, lightness, 1.))
    };
    let (from, to) = (stop(hue, 0.42, 0.52), stop(hue + 48, 0.46, 0.24));
    let picture = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
        let along = (x + y) as f32 / (2 * (SIDE - 1)) as f32;
        let mixed = |from: f32, to: f32| ((from + (to - from) * along) * 255.).round() as u8;
        image::Rgba([mixed(from.r, to.r), mixed(from.g, to.g), mixed(from.b, to.b), 255])
    });
    let mut bytes = Vec::new();
    DynamicImage::ImageRgba8(picture)
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("a PNG writes to memory");
    bytes
}
