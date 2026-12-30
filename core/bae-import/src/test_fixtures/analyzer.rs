//! The artwork analyzer the import service's tests register.

use super::image_name;

/// The barcode of its own that the numbered candidate folder `folder` has, so
/// each folder asks its own lookup rather than hitting the response cache.
pub fn folder_barcode(folder: &str) -> String {
    let digits: String = folder.chars().filter(char::is_ascii_digit).collect();
    let ordinal: u32 = digits.parse().expect("a numbered candidate folder");
    bae_types::barcode::with_check_digit(&format!("01234567{ordinal:04}"))
}

/// Reads [`folder_barcode`] off the image of each numbered candidate folder,
/// which [`image_named`] its own folder's name.
pub struct PerFolderBarcodeAnalyzer;

impl crate::extraction::ArtworkAnalyzer for PerFolderBarcodeAnalyzer {
    fn analyze(
        &self,
        image: &[u8],
    ) -> Result<crate::extraction::ArtworkAnalysis, crate::extraction::ArtworkUnreadable> {
        Ok(crate::extraction::ArtworkAnalysis {
            barcodes: vec![folder_barcode(&image_name(image))],
            text_lines: Vec::new(),
        })
    }
}
