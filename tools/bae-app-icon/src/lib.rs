//! The icon of bae's Linux and Windows apps, as the design system's AppIcon component draws it
//! there: the sheep centred in a square with no tile, and at 32 px and below the component's
//! SmallSheep, which is drawn pixel by pixel.

use resvg::{tiny_skia, usvg};

/// The largest size that AppIcon draws with SmallSheep.
const SMALL_SHEEP_MAX: u32 = 32;

/// The two drawings of the sheep in the design system's assets/Logos.
pub struct AppIcon {
    sheep: usvg::Tree,
    small_sheep: usvg::Tree,
}

impl AppIcon {
    /// The icon of the SVG sources of the sheep and of SmallSheep's 32 px drawing.
    pub fn new(sheep: &str, small_sheep: &str) -> Result<Self, String> {
        let parse = |svg| {
            usvg::Tree::from_str(svg, &usvg::Options::default())
                .map_err(|error| format!("reading a drawing of the sheep: {error}"))
        };
        Ok(Self { sheep: parse(sheep)?, small_sheep: parse(small_sheep)? })
    }

    /// A PNG of the icon, `size` pixels square, clear around the sheep.
    pub fn png(&self, size: u32) -> Result<Vec<u8>, String> {
        let drawing = if size <= SMALL_SHEEP_MAX { &self.small_sheep } else { &self.sheep };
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_square_with_the_sheep_in_it_and_clear_corners() {
        let icon = AppIcon::new(
            include_str!("../../../design/system/assets/Logos/bae-sheep.svg"),
            include_str!("../../../design/system/assets/Logos/bae-favicon-32.svg"),
        )
        .unwrap();
        for size in [32, 256] {
            let drawn = tiny_skia::Pixmap::decode_png(&icon.png(size).unwrap()).unwrap();
            assert_eq!((drawn.width(), drawn.height()), (size, size));
            let alpha = |x, y| drawn.pixel(x, y).unwrap().alpha();
            let last = size - 1;
            for (x, y) in [(0, 0), (last, 0), (0, last), (last, last)] {
                assert_eq!(alpha(x, y), 0, "a corner of the {size} px icon");
            }
            assert_eq!(alpha(size / 2, size / 2), 255, "the middle of the {size} px icon");
        }
    }
}
