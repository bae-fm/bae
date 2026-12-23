//! Offline barcode and text recognition for import and artwork selection.

use std::{
    fmt::Display,
    io::Cursor,
    sync::{Arc, OnceLock},
};

use bae_gpui_bae_kit::{ArtworkAnalyzerCallback, BridgeArtworkAnalysis, BridgeArtworkUnreadable};
use gpui::{point, size, Bounds, DevicePixels, RenderImage, Size};
pub use image::GrayImage;
use image::{imageops, DynamicImage, ImageDecoder, ImageReader, Luma};
use ocrs::{ImageSource, OcrEngine, OcrEngineParams, TextItem, TextLine};
use rten::Model;
use rxing::{
    common::HybridBinarizer,
    multi::{GenericMultipleBarcodeReader, MultipleBarcodeReader},
    BarcodeFormat, BinaryBitmap, DecodeHints, Exceptions, Luma8Source, MultiUseMultiFormatReader,
};
use unicode_segmentation::UnicodeSegmentation;

const DETECTION_MODEL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/text-detection.onnx"));
const RECOGNITION_MODEL: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/text-recognition.onnx"));
const IMPORT_LONG_SIDE: u32 = 800;
const UNSHARP_RADIUS: f32 = 1.0;
const UNSHARP_INTENSITY: f32 = 0.8;

/// A line of a picture's text: each character and where it stands in the raster read.
pub type ReadLine = Vec<(char, Bounds<DevicePixels>)>;

/// Reads the text of a picture's pixels.
pub trait PictureTextReader: Send + Sync {
    /// The lines of text in `raster`, in reading order.
    fn read_picture_text(
        &self,
        raster: &GrayImage,
    ) -> Result<Vec<ReadLine>, BridgeArtworkUnreadable>;
}

#[derive(Clone)]
pub struct GpuiArtworkAnalyzer {
    engine: Arc<OnceLock<Result<OcrEngine, BridgeArtworkUnreadable>>>,
}

impl GpuiArtworkAnalyzer {
    pub fn new() -> Self {
        Self { engine: Arc::new(OnceLock::new()) }
    }

    /// Recognize lines in reading order, with their rectangles in the supplied raster's pixels.
    fn recognize_text(&self, raster: &GrayImage) -> Result<Vec<TextLine>, BridgeArtworkUnreadable> {
        let engine = self
            .engine
            .get_or_init(|| load_models(DETECTION_MODEL, RECOGNITION_MODEL))
            .as_ref()
            .map_err(|BridgeArtworkUnreadable::Unreadable { detail }| {
                BridgeArtworkUnreadable::Unreadable { detail: detail.clone() }
            })?;
        let source =
            ImageSource::from_bytes(raster.as_raw(), raster.dimensions()).map_err(|error| {
                unreadable("Could not prepare the artwork for text recognition", error)
            })?;
        let recognize = || {
            let input = engine.prepare_input(source)?;
            let words = engine.detect_words(&input)?;
            let lines = engine.find_text_lines(&input, &words);
            Ok::<_, ocrs::OcrError>(
                engine.recognize_text(&input, &lines)?.into_iter().flatten().collect(),
            )
        };
        recognize().map_err(|error| {
            unreadable("Could not recognize text in the artwork image", format_args!("{error:#}"))
        })
    }
}

impl PictureTextReader for GpuiArtworkAnalyzer {
    fn read_picture_text(
        &self,
        raster: &GrayImage,
    ) -> Result<Vec<ReadLine>, BridgeArtworkUnreadable> {
        let lines = self.recognize_text(raster)?;
        let placed = |line: TextLine| {
            line.chars()
                .iter()
                .map(|read| {
                    let rect = read.rect;
                    let origin = point(DevicePixels(rect.left()), DevicePixels(rect.top()));
                    let area = size(DevicePixels(rect.width()), DevicePixels(rect.height()));
                    (read.char, Bounds::new(origin, area))
                })
                .collect()
        };
        Ok(lines.into_iter().map(placed).collect())
    }
}

impl ArtworkAnalyzerCallback for GpuiArtworkAnalyzer {
    fn analyze(&self, image: Vec<u8>) -> Result<BridgeArtworkAnalysis, BridgeArtworkUnreadable> {
        let pixels = prepare_for_import(decode_upright(&image)?);
        let barcodes = read_barcodes(&pixels)?;
        let text_lines = self
            .recognize_text(&pixels)?
            .into_iter()
            .filter_map(|line| import_line(&line.to_string()))
            .collect();
        Ok(BridgeArtworkAnalysis { barcodes, text_lines })
    }
}

fn load_models(
    detection: &'static [u8],
    recognition: &'static [u8],
) -> Result<OcrEngine, BridgeArtworkUnreadable> {
    let detection_model = Model::load_static_slice(detection)
        .map_err(|error| unreadable("Could not load the artwork text detection model", error))?;
    let recognition_model = Model::load_static_slice(recognition)
        .map_err(|error| unreadable("Could not load the artwork text recognition model", error))?;
    OcrEngine::new(OcrEngineParams {
        detection_model: Some(detection_model),
        recognition_model: Some(recognition_model),
        ..Default::default()
    })
    .map_err(|error| unreadable("Could not start artwork text recognition", error))
}

/// The luma of a BGRA pixel, the order of a `RenderImage`'s pixels.
pub(crate) fn luma(&[blue, green, red, _]: &[u8; 4]) -> u8 {
    ((299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue)) / 1000) as u8
}

/// What the screen shows of a picture as a gray raster of `raster` pixels: each layer's decoded
/// image scaled into its place there, the later over the earlier.
pub fn compose(
    raster: Size<DevicePixels>,
    layers: &[(Bounds<DevicePixels>, Arc<RenderImage>)],
) -> GrayImage {
    let mut composed = GrayImage::new(raster.width.0 as u32, raster.height.0 as u32);
    let whole = Bounds::new(Default::default(), raster);
    for (place, image) in layers {
        let shown = place.intersect(&whole);
        if shown.size.width.0 <= 0 || shown.size.height.0 <= 0 {
            continue;
        }
        let source = image.size(0);
        let pixels = image.as_bytes(0).expect("a decoded picture has a frame").as_chunks::<4>().0;
        // The image's pixels that land on `length` pixels from `from` of a place `placed` long.
        let span = |from: i32, length: i32, placed: i32, source: i32| {
            let scale = f64::from(source) / f64::from(placed);
            let start = (f64::from(from) * scale) as i32;
            let end = (f64::from(from + length) * scale).ceil() as i32;
            (start as u32, (end.min(source) - start).max(1) as u32)
        };
        let (left, width) = span(
            shown.origin.x.0 - place.origin.x.0,
            shown.size.width.0,
            place.size.width.0,
            source.width.0,
        );
        let (top, height) = span(
            shown.origin.y.0 - place.origin.y.0,
            shown.size.height.0,
            place.size.height.0,
            source.height.0,
        );
        let part = GrayImage::from_fn(width, height, |x, y| {
            let at = ((top + y) * source.width.0 as u32 + left + x) as usize;
            Luma([luma(&pixels[at])])
        });
        let part = imageops::resize(
            &part,
            shown.size.width.0 as u32,
            shown.size.height.0 as u32,
            imageops::FilterType::Triangle,
        );
        imageops::replace(
            &mut composed,
            &part,
            i64::from(shown.origin.x.0),
            i64::from(shown.origin.y.0),
        );
    }
    composed
}

fn decode_upright(bytes: &[u8]) -> Result<GrayImage, BridgeArtworkUnreadable> {
    let decode = || {
        let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        #[cfg(test)]
        tests::record_decode();
        let mut pixels = DynamicImage::from_decoder(decoder)?;
        pixels.apply_orientation(orientation);
        Ok::<_, image::ImageError>(pixels.into_luma8())
    };
    decode().map_err(|error| unreadable("Could not decode the artwork image", error))
}

fn prepare_for_import(pixels: GrayImage) -> GrayImage {
    let (width, height) = pixels.dimensions();
    let long_side = width.max(height);
    let mut pixels = if long_side < IMPORT_LONG_SIDE {
        let scale = f64::from(IMPORT_LONG_SIDE) / f64::from(long_side);
        let scaled = |side| (f64::from(side) * scale).round().max(1.0) as u32;
        imageops::resize(&pixels, scaled(width), scaled(height), imageops::FilterType::Lanczos3)
    } else {
        pixels
    };
    let blurred = imageops::blur(&pixels, UNSHARP_RADIUS);
    for (pixel, blur) in pixels.pixels_mut().zip(blurred.pixels()) {
        let original = f32::from(pixel[0]);
        pixel[0] = (original + UNSHARP_INTENSITY * (original - f32::from(blur[0])))
            .round()
            .clamp(0.0, 255.0) as u8;
    }
    pixels
}

fn read_barcodes(pixels: &GrayImage) -> Result<Vec<String>, BridgeArtworkUnreadable> {
    let (width, height) = pixels.dimensions();
    let source = Luma8Source::new_with_slice(pixels.as_raw(), width, height)
        .map_err(|error| unreadable("Could not prepare the artwork for barcode reading", error))?;
    let mut image = BinaryBitmap::new(HybridBinarizer::new(source));
    let hints = DecodeHints {
        // EAN-13 represents UPC-A with its leading zero.
        PossibleFormats: Some(
            [BarcodeFormat::EAN_8, BarcodeFormat::EAN_13, BarcodeFormat::UPC_E].into(),
        ),
        TryHarder: Some(true),
        ..Default::default()
    };
    let mut reader = GenericMultipleBarcodeReader::new(MultiUseMultiFormatReader::default());
    let mut barcodes: Vec<_> = match reader.decode_multiple_with_hints(&mut image, &hints) {
        Ok(results) => results.into_iter().map(|result| result.getText().to_owned()).collect(),
        Err(Exceptions::NotFoundException(_)) => Vec::new(),
        Err(error) => {
            return Err(unreadable("Could not read barcodes in the artwork image", error))
        }
    };
    barcodes.sort_unstable();
    barcodes.dedup();
    Ok(barcodes)
}

fn import_line(text: &str) -> Option<String> {
    let text = text.trim();
    (3..=80).contains(&text.graphemes(true).count()).then(|| text.to_owned())
}

fn unreadable(action: &str, cause: impl Display) -> BridgeArtworkUnreadable {
    BridgeArtworkUnreadable::Unreadable { detail: format!("{action}: {cause}") }
}

#[cfg(test)]
#[path = "artwork_tests.rs"]
mod tests;
