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
        // Halving or more averages whole blocks of source pixels, which keeps the picture as
        // sharp as a browser draws it. A triangle filter alone blends each block with its
        // neighbours.
        let block = image.width().max(image.height()) / max_edge;
        if block > 1 {
            // `thumbnail_exact` moves the picture unless each output pixel covers a whole
            // number of source pixels, so the columns and rows past the last block go.
            let (width, height) = ((image.width() / block).max(1), (image.height() / block).max(1));
            image =
                image.crop_imm(0, 0, width * block, height * block).thumbnail_exact(width, height);
        }
        if image.width().max(image.height()) > max_edge {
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
