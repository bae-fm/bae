//! The icon of bae's Linux and Windows apps, as the design system's AppIcon component draws it
//! there: the sheep centred in a square with no tile, and at 32 px and below the component's
//! SmallSheep, which is drawn pixel by pixel, once for 16 px and once for 32 px.

use image::{
    codecs::ico::{IcoEncoder, IcoFrame},
    ExtendedColorType,
};
use resvg::{tiny_skia, usvg};

/// The largest size that AppIcon draws with SmallSheep's 16 px drawing.
const SMALLEST_SHEEP_MAX: u32 = 16;
/// The largest size that AppIcon draws with SmallSheep.
const SMALL_SHEEP_MAX: u32 = 32;

/// The three drawings of the sheep in the design system's assets/Logos.
pub struct AppIcon {
    sheep: usvg::Tree,
    small_sheep: usvg::Tree,
    smallest_sheep: usvg::Tree,
}

impl AppIcon {
    /// The icon of the SVG sources of the sheep and of SmallSheep's 32 px and 16 px drawings.
    pub fn new(sheep: &str, small_sheep: &str, smallest_sheep: &str) -> Result<Self, String> {
        let parse = |svg| {
            usvg::Tree::from_str(svg, &usvg::Options::default())
                .map_err(|error| format!("reading a drawing of the sheep: {error}"))
        };
        Ok(Self {
            sheep: parse(sheep)?,
            small_sheep: parse(small_sheep)?,
            smallest_sheep: parse(smallest_sheep)?,
        })
    }

    /// A PNG of the icon, `size` pixels square, clear around the sheep.
    pub fn png(&self, size: u32) -> Result<Vec<u8>, String> {
        let drawing = if size <= SMALLEST_SHEEP_MAX {
            &self.smallest_sheep
        } else if size <= SMALL_SHEEP_MAX {
            &self.small_sheep
        } else {
            &self.sheep
        };
        let (width, height) = (drawing.size().width(), drawing.size().height());
        let side = size as f32;
        let scale = side / width.max(height);
        let centred = tiny_skia::Transform::from_row(
            scale,
            0.0,
            0.0,
            scale,
            (side - width * scale) / 2.0,
            (side - height * scale) / 2.0,
        );
        let mut pixels = tiny_skia::Pixmap::new(size, size)
            .ok_or_else(|| format!("{size} px is no size for an icon"))?;
        resvg::render(drawing, centred, &mut pixels.as_mut());
        pixels.encode_png().map_err(|error| format!("writing the {size} px PNG: {error}"))
    }

    /// A Windows `.ico` file with the icon at each of `sizes`, each as a PNG. An `.ico` file has
    /// sizes from 1 to 256 px.
    pub fn ico(&self, sizes: &[u32]) -> Result<Vec<u8>, String> {
        let frames = sizes
            .iter()
            .map(|&size| {
                IcoFrame::with_encoded(self.png(size)?, size, size, ExtendedColorType::Rgba8)
                    .map_err(|error| format!("adding the {size} px icon to the .ico: {error}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut bytes = Vec::new();
        IcoEncoder::new(&mut bytes)
            .encode_images(&frames)
            .map_err(|error| format!("writing the .ico: {error}"))?;
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon() -> AppIcon {
        AppIcon::new(
            include_str!("../../../design/system/assets/Logos/bae-sheep.svg"),
            include_str!("../../../design/system/assets/Logos/bae-favicon-32.svg"),
            include_str!("../../../design/system/assets/Logos/bae-favicon-16.svg"),
        )
        .unwrap()
    }

    fn pixels(png: &[u8]) -> tiny_skia::Pixmap {
        tiny_skia::Pixmap::decode_png(png).unwrap()
    }

    #[test]
    fn the_icon_is_a_square_with_the_sheep_in_it_and_clear_corners() {
        let icon = icon();
        for size in [16, 32, 256] {
            let drawn = pixels(&icon.png(size).unwrap());
            assert_eq!((drawn.width(), drawn.height()), (size, size));
            let alpha = |x, y| drawn.pixel(x, y).unwrap().alpha();
            let last = size - 1;
            for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
                assert_eq!(alpha(x, y), 0, "a corner of the {size} px icon");
            }
            assert_eq!(alpha(size / 2, size / 2), 255, "the middle of the {size} px icon");
        }
    }

    #[test]
    fn the_windows_icon_has_each_size_as_its_own_drawing() {
        let icon = icon();
        let sizes = [256, 48, 32, 16];
        let ico = icon.ico(&sizes).unwrap();
        // ICONDIR: a reserved word, the type (1, an icon) and the count, then one 16-byte entry
        // for each image, whose last two fields are the image's length and offset.
        assert_eq!(ico[..6], [0, 0, 1, 0, 4, 0]);
        for (index, size) in sizes.into_iter().enumerate() {
            let entry = &ico[6 + 16 * index..][..16];
            // A width of 0 means 256.
            assert_eq!(entry[0], if size == 256 { 0 } else { size as u8 });
            let field = |at| u32::from_le_bytes(entry[at..at + 4].try_into().unwrap()) as usize;
            let image = &ico[field(12)..][..field(8)];
            assert_eq!(image, icon.png(size).unwrap(), "the {size} px image");
        }
    }
}
