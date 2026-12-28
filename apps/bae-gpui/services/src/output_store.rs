use bae_gpui_bae_kit_store::{LatestSource, LatestStream};

/// How far the writing of files has got: the percent each exporting release has reached and the
/// share of each running save of one track, which the streams hand to whatever draws them.
#[derive(Default)]
pub struct OutputStore {
    percents: LatestStream<u8>,
    track_saves: LatestStream<f64>,
}

impl OutputStore {
    /// Each exporting release's percent, which a feed fills.
    pub fn percents(&self) -> &LatestStream<u8> {
        &self.percents
    }

    /// The share each running save of one track has written, by track id, which a feed fills.
    pub fn track_saves(&self) -> &LatestStream<f64> {
        &self.track_saves
    }

    /// The percent of an exporting release.
    pub fn export_progress(&self, release: &str) -> LatestSource<u8> {
        self.percents.source(release)
    }
}
