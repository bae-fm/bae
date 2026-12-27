//! Reading a QR code out of a camera's picture.

use rxing::{
    common::HybridBinarizer, qrcode::QRCodeReader, BinaryBitmap, DecodeHints, Exceptions,
    Luma8Source, Reader,
};

use crate::{artwork::luma, scanner_camera::CameraFrame};
use bae_gpui_bae_kit::{error_kind, ErrorFields, TypedError};

/// Why the decoder failed on a camera's picture.
#[derive(Debug)]
pub struct QrDecodeError(Exceptions);

impl std::fmt::Display for QrDecodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for QrDecodeError {}

impl From<Exceptions> for QrDecodeError {
    fn from(error: Exceptions) -> Self {
        Self(error)
    }
}

impl TypedError for QrDecodeError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(name QrDecodeError));
    }
}

/// The text of the QR code `frame` shows, or `None` when it shows no code that
/// reads.
pub fn qr_payload(frame: &CameraFrame) -> Result<Option<String>, QrDecodeError> {
    let picture = frame.picture();
    let size = picture.size(0);
    let pixels = picture.as_bytes(0).expect("a camera's picture has one frame");
    let gray = pixels.as_chunks::<4>().0.iter().map(luma).collect();
    let source = Luma8Source::new(gray, size.width.0 as u32, size.height.0 as u32)?;
    let mut bitmap = BinaryBitmap::new(HybridBinarizer::new(source));
    let hints = DecodeHints { TryHarder: Some(true), ..Default::default() };
    match QRCodeReader::new().decode_with_hints(&mut bitmap, &hints) {
        Ok(result) => Ok(Some(result.getText().to_owned())),
        // A picture with no code, or with one too blurred or cut off to read.
        Err(
            Exceptions::NotFoundException(_)
            | Exceptions::FormatException(_)
            | Exceptions::ChecksumException(_),
        ) => Ok(None),
        Err(error) => Err(error.into()),
    }
}
