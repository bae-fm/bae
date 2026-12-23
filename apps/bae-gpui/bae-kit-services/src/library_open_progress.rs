use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeOpenProgress, BugReporter};
use bae_gpui_bae_kit_store::{LatestFeed, LatestSource, LatestStream};
use gpui::App;

use crate::LibraryOpening;

/// One open of a library as the app follows it: the steps the bridge's opening writes, for the view
/// that draws them. The call that opens the library is handed the opening itself. Make one for each
/// call; the steps stop being read when it is dropped.
pub struct LibraryOpenProgress {
    steps: LatestSource<BridgeOpenProgress>,
    _feed: LatestFeed<BridgeOpenProgress>,
}

impl LibraryOpenProgress {
    pub fn new(
        opening: &impl LibraryOpening,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let (stream, feed) =
            LatestStream::open_progress(opening.feed_open_steps(), reporter, on_error, cx);
        Self { steps: stream.only(), _feed: feed }
    }

    pub fn steps(&self) -> &LatestSource<BridgeOpenProgress> {
        &self.steps
    }
}
