use bae_gpui_bae_kit_store::{LatestSource, LatestStream};

/// The percent each exporting release has reached, which the stream hands to whatever draws that
/// release's export.
#[derive(Default)]
pub struct OutputStore {
    percents: LatestStream<u8>,
}

impl OutputStore {
    /// Each exporting release's percent, which a feed fills.
    pub fn percents(&self) -> &LatestStream<u8> {
        &self.percents
    }

    /// The percent of an exporting release.
    pub fn export_progress(&self, release: &str) -> LatestSource<u8> {
        self.percents.source(release)
    }
}
