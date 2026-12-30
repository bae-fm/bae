use super::*;

// =========================================================================
// Desktop-only: artwork analysis
// =========================================================================

#[cfg(desktop)]
#[uniffi::export]
impl AppHandle {
    /// Register the platform artwork analyzer, which extraction reads
    /// barcodes and text off a release's pictures with. Each desktop app calls
    /// this once, as soon as the library is open: until it does, the checks of
    /// stored answers against their pictures wait, and so does identifying a
    /// library release again.
    pub fn register_artwork_analyzer(
        &self,
        analyzer: Box<dyn crate::types::ArtworkAnalyzerCallback>,
    ) {
        let adapter = std::sync::Arc::new(crate::signals::ArtworkAnalyzerAdapter::new(analyzer));
        self.library.import().register_artwork_analyzer(adapter);
    }
}
