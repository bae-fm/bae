use std::{io::Cursor, sync::Arc};

use gpui::RenderImage;
use image::{
    imageops::FilterType, DynamicImage, Frame, ImageDecoder, ImageError, ImageReader, RgbaImage,
};

pub struct ImageLoader;

impl ImageLoader {
    /// Decode the upright first frame on an image decode worker.
    pub fn decode(bytes: &[u8], max_edge: u32) -> Result<Arc<RenderImage>, ImageError> {
        let mut decoder =
            ImageReader::new(Cursor::new(bytes)).with_guessed_format()?.into_decoder()?;
        let orientation = decoder.orientation()?;
        let mut image = DynamicImage::from_decoder(decoder)?;
        image.apply_orientation(orientation);
        if image.width().max(image.height()) > max_edge {
            // `thumbnail` averages from the source pixel after each output
            // pixel's edge, which moves the picture up and left.
            image = image.resize(max_edge, max_edge, FilterType::Triangle);
        }
        Ok(Self::render(image.into_rgba8()))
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
