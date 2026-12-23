use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeClosingProgress, BridgeError, BugReporter};
use bae_gpui_bae_kit_store::{LatestFeed, LatestSource, LatestStream};
use gpui::App;

use crate::LibraryClosing;

/// One close of a library as the app follows it: the steps the bridge's closing writes, for the
/// view that draws them. The close is handed the closing itself. Make one for each close the app
/// shows; the steps stop being read when it is dropped.
pub struct LibraryClosingSteps {
    steps: LatestSource<BridgeClosingProgress>,
    _feed: LatestFeed<BridgeClosingProgress>,
}

impl LibraryClosingSteps {
    pub fn new(
        closing: &impl LibraryClosing,
        reporter: Arc<dyn BugReporter>,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let (stream, feed) =
            LatestStream::closing_steps(closing.feed_closing_steps(), reporter, on_error, cx);
        Self { steps: stream.only(), _feed: feed }
    }

    pub fn steps(&self) -> &LatestSource<BridgeClosingProgress> {
        &self.steps
    }
}
