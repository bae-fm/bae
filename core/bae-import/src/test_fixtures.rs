//! The fixtures the tests of this crate and the crates above it use: the
//! audio and tagged copies of it from bae-import-base, the stored candidates
//! of bae-import-tables, and the artwork analyzer the import service's tests
//! register.

mod analyzer;
pub use analyzer::{folder_barcode, PerFolderBarcodeAnalyzer};
pub use bae_import_tables::test_fixtures::*;
