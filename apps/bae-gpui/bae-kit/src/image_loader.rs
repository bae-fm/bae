use std::{io::Cursor, sync::Arc};

use gpui::RenderImage;
use image::{
    imageops::sample_bilinear, DynamicImage, Frame, ImageDecoder, ImageError, ImageReader,
    RgbaImage,
};

/// How a square slot shows a picture that is not square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PictureFit {
    /// The picture fills the slot, which crops what passes its sides.
    Cover,
    /// The whole picture is inside the slot.
    Contain,
}

impl PictureFit {
    /// The length of the picture's side that the slot's side bounds.
    fn bounded_side(self, width: u32, height: u32) -> u32 {
        match self {
            Self::Cover => width.min(height),
            Self::Contain => width.max(height),
        }
    }
}

pub struct ImageLoader;

impl ImageLoader {
    /// Decode the upright first frame on an image decode worker, shrunk for a slot `edge`
    /// pixels wide that shows it as `fit` says.
    pub fn decode(
        bytes: &[u8],
        edge: u32,
        fit: PictureFit,
    ) -> Result<Arc<RenderImage>, ImageError> {
        let mut decoder =
            ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        let pixels = if fit.bounded_side(image.width(), image.height()) > edge {
            Self::shrink(image, edge, fit)
        } else {
            image.into_rgba8()
        };
        Ok(Self::render(pixels))
    }

    /// The longer side to ask a copy for, when the copy in `bytes`, asked for `edge` pixels on
    /// its longer side, is shorter than `edge` on its short side and the slot shows it as
    /// `PictureFit::Cover`.
    pub fn longer_copy_edge(
        bytes: &[u8],
        edge: u32,
        fit: PictureFit,
    ) -> Result<Option<u32>, ImageError> {
        if fit == PictureFit::Contain {
            return Ok(None);
        }
        let (width, height) =
            ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.into_dimensions()?;
        let (short, long) = (width.min(height), width.max(height));
        // A copy shorter than `edge` on its longer side is the whole picture.
        if short == 0 || short >= edge || long < edge {
            return Ok(None);
        }
        let longer = (u64::from(edge) * u64::from(long)).div_ceil(u64::from(short));
        Ok(Some(longer.min(u32::MAX.into()) as u32))
    }

    /// Shrink a picture as a browser draws it, until its short side for `PictureFit::Cover`,
    /// or its long side for `PictureFit::Contain`, is `edge` long: halve it, by averaging
    /// blocks of two by two pixels, while that side of the result is at least `edge` long,
    /// then blend the four pixels nearest the centre of each pixel. A filter that weighs more
    /// pixels draws the picture softer than a browser does.
    fn shrink(mut image: DynamicImage, edge: u32, fit: PictureFit) -> RgbaImage {
        let halvings = (fit.bounded_side(image.width(), image.height()) / edge).ilog2();
        if halvings > 0 {
            // Halving that many times averages blocks of this many pixels. `thumbnail_exact`
            // moves the picture unless each output pixel covers a whole number of source
            // pixels, so the columns and rows past the last block go.
            let block = 1 << halvings;
            let (width, height) = ((image.width() / block).max(1), (image.height() / block).max(1));
            image =
                image.crop_imm(0, 0, width * block, height * block).thumbnail_exact(width, height);
        }
        let source = image.into_rgba8();
        let scale = f64::from(edge) / f64::from(fit.bounded_side(source.width(), source.height()));
        let scaled = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
        let (width, height) = (scaled(source.width()), scaled(source.height()));
        RgbaImage::from_fn(width, height, |x, y| {
            sample_bilinear(
                &source,
                (x as f32 + 0.5) / width as f32,
                (y as f32 + 0.5) / height as f32,
            )
            .expect("a pixel's centre is inside the picture")
        })
    }

    /// The image GPUI draws from RGBA pixels, which it takes blue first.
    pub fn render(mut pixels: RgbaImage) -> Arc<RenderImage> {
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }
        Arc::new(RenderImage::new([Frame::new(pixels)]))
    }

    pub fn decoded_byte_cost(image: &RenderImage) -> Option<usize> {
        let size = image.size(0);
        Self::byte_cost(size.width.0 as u32, size.height.0 as u32)
    }

    pub fn byte_cost(width: u32, height: u32) -> Option<usize> {
        (width as usize).checked_mul(height as usize)?.checked_mul(4)
    }
}
