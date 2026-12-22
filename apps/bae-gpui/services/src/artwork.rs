//! Offline barcode and text recognition for import and artwork selection.

use std::{
    fmt::Display,
    io::Cursor,
    sync::{Arc, OnceLock},
};

use bae_gpui_bae_kit::{ArtworkAnalyzerCallback, BridgeArtworkAnalysis, BridgeArtworkUnreadable};
use image::{imageops, DynamicImage, GrayImage, ImageDecoder, ImageReader};
use ocrs::{ImageSource, OcrEngine, OcrEngineParams};
pub use ocrs::{TextItem, TextLine};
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

#[derive(Clone)]
pub struct GpuiArtworkAnalyzer {
    engine: Arc<OnceLock<Result<OcrEngine, BridgeArtworkUnreadable>>>,
}

impl GpuiArtworkAnalyzer {
    pub fn new() -> Self {
        Self { engine: Arc::new(OnceLock::new()) }
    }

    /// Recognize lines in reading order, with word rectangles in the supplied raster's pixels.
    /// The lightbox supplies the raster it shows, and maps the rectangles to the viewport.
    pub fn recognize_text(
        &self,
        raster: &GrayImage,
    ) -> Result<Vec<TextLine>, BridgeArtworkUnreadable> {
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
