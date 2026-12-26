use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeFastValueChange, BridgeLibrarySetup,
    FastValueStream, SetupLine,
};
use bae_gpui_bae_kit_store::{FastStream, LatestFeed, LatestSource, LatestStream};
use gpui::App;

/// The bridge's setup object, which a setup call is handed and writes its steps into.
pub trait LibrarySetupObject: Send + Sync + 'static {
    type Steps: FastStream<Change = BridgeFastValueChange>;

    fn feed_setup_steps(&self) -> Arc<Self::Steps>;
}

impl LibrarySetupObject for BridgeLibrarySetup {
    type Steps = FastValueStream;

    fn feed_setup_steps(&self) -> Arc<Self::Steps> {
        BridgeLibrarySetup::feed_setup_steps(self)
    }
}

/// One setup call as the app follows it: the steps the bridge's setup writes, for the view that
/// draws them. The call is handed the setup itself. Make one for each call; the steps stop being
/// read when it is dropped.
pub struct LibrarySetupSteps {
    steps: LatestSource<SetupLine>,
    _feed: LatestFeed<SetupLine>,
}

impl LibrarySetupSteps {
    pub fn new(
        setup: &impl LibrarySetupObject,
        reporter: BugReports,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> Self {
        let (stream, feed) =
            LatestStream::setup_lines(setup.feed_setup_steps(), reporter, on_error, cx);
        Self { steps: stream.only(), _feed: feed }
    }

    pub fn steps(&self) -> &LatestSource<SetupLine> {
        &self.steps
    }
}
