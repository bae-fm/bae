//! The artwork analyzer the import service's tests register.

use super::image_name;

/// Reads a different barcode off the image of each numbered candidate folder,
/// where `barcode_candidate`-style folders write [`image_named`] their own
/// folder's name, so each folder asks its own lookup rather than hitting the
/// response cache.
pub struct PerFolderBarcodeAnalyzer;

impl crate::extraction::ArtworkAnalyzer for PerFolderBarcodeAnalyzer {
    fn analyze(
        &self,
        image: &[u8],
    ) -> Result<crate::extraction::ArtworkAnalysis, crate::extraction::ArtworkUnreadable> {
        let digits: String = image_name(image).chars().filter(|c| c.is_ascii_digit()).collect();
        let ordinal: u32 = digits.parse().expect("a numbered candidate folder");
        Ok(crate::extraction::ArtworkAnalysis {
            barcodes: vec![bae_types::barcode::with_check_digit(&format!("01234567{ordinal:04}"))],
            text_lines: Vec::new(),
        })
    }
}
