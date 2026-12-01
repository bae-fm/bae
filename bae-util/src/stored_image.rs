//! The image file bae stores for a cover, an artist picture or an avatar: a
//! JPEG at most 600 pixels on its longer side. A JPEG that fits is kept as it
//! is; any other image is decoded and downscaled once.

use std::io::Cursor;

use image::ImageReader;
use tracing::debug;

use crate::content_type::ContentType;

/// The longest side, in pixels, of an image bae stores.
pub const STORED_MAX_EDGE: u32 = 600;
/// The longest side, in pixels, of an image bae decodes: a camera's photo
/// fits (a 48-megapixel one is 8064 by 6048).
const MAX_DECODE_DIMENSION: u32 = 8_192;
/// The most a decode may allocate: the largest image the dimension limit
/// admits, at 8-bit RGBA, so every JPEG, GIF and WebP within that limit
/// decodes. A 16-bit PNG takes twice that per pixel, so one is refused past
/// about 5,800 pixels square.
const MAX_DECODE_ALLOC_BYTES: u64 = MAX_DECODE_DIMENSION as u64 * MAX_DECODE_DIMENSION as u64 * 4;

/// The format of the image in `data`, from its header and its end: no pixel is
/// decoded, so a download is checked for being an image of a format bae can
/// store, of a size it can decode, and whole, without paying a decode. A body
/// damaged between a whole header and a whole end is for the decoder that
/// draws it to report.
pub fn inspect_image(data: &[u8]) -> Result<ContentType, String> {
    let reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| format!("Failed to read image: {}", e))?;
    let format = reader.format().ok_or_else(|| "Unrecognized image format".to_string())?;
    let content_type = ContentType::from_mime(format.to_mime_type());
    if !content_type.is_supported_cover() {
        return Err(format!("Image format {format:?} is not supported"));
    }
    let (width, height) =
        reader.into_dimensions().map_err(|e| format!("Failed to read image size: {}", e))?;
    if width > MAX_DECODE_DIMENSION || height > MAX_DECODE_DIMENSION {
        return Err(format!(
            "Image is {width} by {height} pixels, over the limit of {MAX_DECODE_DIMENSION}"
        ));
    }
    if !has_its_end(&content_type, data) {
        return Err(format!("The {} image is cut off before its end", content_type.as_str()));
    }
    Ok(content_type)
}

/// The longer side of the image in `data`, in pixels, from its header alone.
pub fn longer_side(data: &[u8]) -> Result<u32, String> {
    let reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| format!("Failed to read image: {}", e))?;
    let (width, height) =
        reader.into_dimensions().map_err(|e| format!("Failed to read image size: {}", e))?;
    Ok(width.max(height))
}

/// How far from the end of a file the end marker of its format may be:
/// encoders and servers add padding after it.
const END_SEARCH_LEN: usize = 1024;

/// Whether `data` holds its format's end: a JPEG's end-of-image marker, a PNG's
/// IEND chunk, a GIF's trailer and a WebP's whole RIFF length, each near the
/// end of the bytes.
fn has_its_end(content_type: &ContentType, data: &[u8]) -> bool {
    let tail = &data[data.len().saturating_sub(END_SEARCH_LEN)..];
    match content_type {
        ContentType::Jpeg => tail.windows(2).any(|pair| pair == [0xFF, 0xD9]),
        ContentType::Png => tail.windows(4).any(|chunk| chunk == b"IEND"),
        ContentType::Gif => {
            let end = tail.iter().rposition(|&byte| byte != 0).map_or(0, |last| last + 1);
            tail[..end].last() == Some(&0x3B)
        }
        ContentType::Webp => {
            let declared =
                data.get(4..8).map(|size| u32::from_le_bytes([size[0], size[1], size[2], size[3]]));
            declared.is_some_and(|size| u64::from(size) + 8 <= data.len() as u64)
        }
        _ => true,
    }
}

/// Decode the first image using the formats and resource limits shared by
/// remote validation and [`stored_jpeg`]. A JPEG decodes at the largest 1/2,
/// 1/4 or 1/8 scale whose longer side is still at least [`STORED_MAX_EDGE`]
/// pixels, so the decoded size, and the memory it takes, depend on the stored
/// size and not on the photo's size.
pub fn decode_image(data: &[u8]) -> Result<(image::DynamicImage, ContentType), String> {
    decode(data).map(|decoded| (decoded.image, decoded.content_type))
}

/// A decoded image.
struct Decoded {
    image: image::DynamicImage,
    content_type: ContentType,
    /// What only a JPEG source has.
    jpeg: Option<JpegSource>,
    /// The colour profile of the source, when it has one.
    icc_profile: Option<Vec<u8>>,
}

/// What a JPEG source has besides its pixels.
struct JpegSource {
    /// Whether the JPEG is in greyscale or RGB, which every device's decoder
    /// reads, so it can be stored as it is.
    storable_as_written: bool,
}

fn decode(data: &[u8]) -> Result<Decoded, String> {
    let reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|e| format!("Failed to read image: {}", e))?;
    let format = reader.format().ok_or_else(|| "Unrecognized image format".to_string())?;
    let content_type = ContentType::from_mime(format.to_mime_type());
    if !content_type.is_supported_cover() {
        return Err(format!("Image format {format:?} is not supported"));
    }

    if format == image::ImageFormat::Jpeg {
        return decode_jpeg_scaled(data).map(|(image, jpeg, icc_profile)| Decoded {
            image,
            content_type,
            jpeg: Some(jpeg),
            icc_profile,
        });
    }

    let mut limits = image::Limits::default();
    limits.max_image_width = Some(MAX_DECODE_DIMENSION);
    limits.max_image_height = Some(MAX_DECODE_DIMENSION);
    limits.max_alloc = Some(MAX_DECODE_ALLOC_BYTES);
    let failed = |e: image::ImageError| format!("Failed to decode image: {}", e);
    let mut decoder = reader.into_decoder().map_err(failed)?;
    // The decoder's limits cover the dimensions; the allocation is reserved
    // here, before the pixels are read, as the reader's own decode does.
    let mut allocation = limits.clone();
    image::ImageDecoder::set_limits(&mut decoder, limits).map_err(failed)?;
    allocation.reserve(image::ImageDecoder::total_bytes(&decoder)).map_err(failed)?;
    let icc_profile = image::ImageDecoder::icc_profile(&mut decoder).map_err(failed)?;
    let image = image::DynamicImage::from_decoder(decoder).map_err(failed)?;
    Ok(Decoded { image, content_type, jpeg: None, icc_profile })
}

/// Decode a JPEG with the decoder's scaled decode, which skips the inverse
/// transform's detail for the scale instead of decoding every pixel and
/// shrinking afterward. The dimension limit applies to the photo's own size.
fn decode_jpeg_scaled(
    data: &[u8],
) -> Result<(image::DynamicImage, JpegSource, Option<Vec<u8>>), String> {
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(data));
    decoder.read_info().map_err(|e| format!("Failed to decode image: {}", e))?;
    let info =
        decoder.info().ok_or_else(|| "Failed to decode image: no JPEG header".to_string())?;
    if u32::from(info.width) > MAX_DECODE_DIMENSION || u32::from(info.height) > MAX_DECODE_DIMENSION
    {
        return Err(format!(
            "Failed to decode image: {}x{} is over the {MAX_DECODE_DIMENSION} pixel limit",
            info.width, info.height
        ));
    }
    let edge = STORED_MAX_EDGE as u16;
    let (width, height) =
        decoder.scale(edge, edge).map_err(|e| format!("Failed to decode image: {}", e))?;
    let pixels = decoder.decode().map_err(|e| format!("Failed to decode image: {}", e))?;
    let info =
        decoder.info().ok_or_else(|| "Failed to decode image: no JPEG header".to_string())?;
    let (width, height) = (u32::from(width), u32::from(height));
    let bad_buffer =
        || "Failed to decode image: the decoded pixels do not fit their size".to_string();
    let storable_as_written = matches!(
        info.pixel_format,
        jpeg_decoder::PixelFormat::L8 | jpeg_decoder::PixelFormat::RGB24
    );
    let image = match info.pixel_format {
        jpeg_decoder::PixelFormat::L8 => image::GrayImage::from_raw(width, height, pixels)
            .map(image::DynamicImage::ImageLuma8)
            .ok_or_else(bad_buffer),
        jpeg_decoder::PixelFormat::L16 => {
            Err("Failed to decode image: 16-bit JPEG is not supported".to_string())
        }
        jpeg_decoder::PixelFormat::RGB24 => image::RgbImage::from_raw(width, height, pixels)
            .map(image::DynamicImage::ImageRgb8)
            .ok_or_else(bad_buffer),
        jpeg_decoder::PixelFormat::CMYK32 => {
            let rgb = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|&[cyan, magenta, yellow, black]| {
                    // The decoder reports ink amounts, 255 being full ink.
                    let light = 255 - u32::from(black);
                    [cyan, magenta, yellow].map(|ink| ((255 - u32::from(ink)) * light / 255) as u8)
                })
                .collect();
            image::RgbImage::from_raw(width, height, rgb)
                .map(image::DynamicImage::ImageRgb8)
                .ok_or_else(bad_buffer)
        }
    }?;
    Ok((image, JpegSource { storable_as_written }, decoder.icc_profile()))
}

/// The JPEG bae stores for `data`. A JPEG within 600 pixels on each side that
/// the decoder reads in full is stored as it is, minus its EXIF, XMP and
/// comment segments (see [`crate::jpeg_metadata`]), so a small JPEG loses no
/// quality. Any other image is decoded, turned upright by its JPEG's
/// orientation, downscaled to fit within 600 pixels on each side, never
/// upscaled, and encoded once as a JPEG that keeps the source's colour profile, whatever its format.
/// A CMYK JPEG is always encoded again, as RGB, which every device's decoder reads.
pub fn stored_jpeg(data: &[u8]) -> Result<Vec<u8>, String> {
    let decoded = decode(data)?;
    if decoded.jpeg.is_some() {
        let longer_side = longer_side(data)?;
        if longer_side <= STORED_MAX_EDGE {
            if let Some(jpeg) = written_from(data, &decoded, longer_side)? {
                return Ok(jpeg.bytes);
            }
        }
    }
    let Decoded { mut image, jpeg, icc_profile, .. } = decoded;
    if jpeg.is_some() {
        let orientation = crate::jpeg_metadata::orientation(data)?
            .and_then(|value| u8::try_from(value).ok())
            .and_then(image::metadata::Orientation::from_exif);
        if let Some(orientation) = orientation {
            image.apply_orientation(orientation);
        }
    }
    let (w, h) = (image.width(), image.height());

    let image = if w > STORED_MAX_EDGE || h > STORED_MAX_EDGE {
        debug!("Resizing image from {}x{} to fit {}x{}", w, h, STORED_MAX_EDGE, STORED_MAX_EDGE);
        image.resize(STORED_MAX_EDGE, STORED_MAX_EDGE, image::imageops::FilterType::Lanczos3)
    } else {
        image
    };

    let mut buf = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, ENCODE_QUALITY);
    if let Some(profile) = icc_profile {
        image::ImageEncoder::set_icc_profile(&mut encoder, profile)
            .map_err(|e| format!("Failed to encode image as JPEG: {}", e))?;
    }
    image
        .write_with_encoder(encoder)
        .map_err(|e| format!("Failed to encode image as JPEG: {}", e))?;
    Ok(buf)
}

/// A JPEG stored as the source wrote it.
pub struct JpegAsWritten {
    /// The source's bytes without its EXIF, XMP and comment segments (see
    /// [`crate::jpeg_metadata`]).
    pub bytes: Vec<u8>,
    /// The longer side of the picture, in pixels.
    pub longer_side: u32,
}

/// `data` as a JPEG that is stored as the source wrote it, or none when `data`
/// is another format, is longer than `max_edge` pixels on its longer side, or
/// is a JPEG that is not greyscale or RGB. A JPEG that does not decode in full
/// is refused.
pub fn jpeg_as_written(data: &[u8], max_edge: u32) -> Result<Option<JpegAsWritten>, String> {
    if !data.starts_with(&[0xFF, 0xD8]) {
        return Ok(None);
    }
    let longer_side = longer_side(data)?;
    if longer_side > max_edge {
        return Ok(None);
    }
    written_from(data, &decode(data)?, longer_side)
}

/// `data` as a JPEG stored as written, from its decode, when it is one.
fn written_from(
    data: &[u8],
    decoded: &Decoded,
    longer_side: u32,
) -> Result<Option<JpegAsWritten>, String> {
    match &decoded.jpeg {
        Some(jpeg) if jpeg.storable_as_written => {
            let bytes = crate::jpeg_metadata::without_metadata(data)?;
            Ok(Some(JpegAsWritten { bytes, longer_side }))
        }
        _ => Ok(None),
    }
}

/// The JPEG quality of an image bae encodes.
const ENCODE_QUALITY: u8 = 75;

#[cfg(test)]
#[path = "stored_image_tests.rs"]
mod tests;
