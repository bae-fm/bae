use bae_gpui_bae_kit_store::{LatestSource, LatestStream};

/// The percent each exporting release has reached, which the stream hands to whatever draws that
/// release's export.
pub struct OutputStore {
    percents: LatestStream<u8>,
}

impl OutputStore {
    pub fn new(percents: LatestStream<u8>) -> Self {
        Self { percents }
    }

    /// The percent of an exporting release.
    pub fn export_progress(&self, release: &str) -> LatestSource<u8> {
        self.percents.source(release)
    }
}
