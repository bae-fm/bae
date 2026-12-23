//! Reading a QR code out of a camera's picture.

use rxing::{
    common::HybridBinarizer, qrcode::QRCodeReader, BinaryBitmap, DecodeHints, Exceptions,
    Luma8Source, Reader,
};

use crate::scanner_camera::CameraFrame;

/// The text of the QR code `frame` shows, or `None` when it shows no code that
/// reads.
pub fn qr_payload(frame: &CameraFrame) -> Result<Option<String>, Exceptions> {
    let picture = frame.picture();
    let size = picture.size(0);
    let pixels = picture.as_bytes(0).expect("a camera's picture has one frame");
    let luma = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .map(|&[blue, green, red, _]| {
            ((299 * u32::from(red) + 587 * u32::from(green) + 114 * u32::from(blue)) / 1000) as u8
        })
        .collect();
    let source = Luma8Source::new(luma, size.width.0 as u32, size.height.0 as u32)?;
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
        Err(error) => Err(error),
    }
}
