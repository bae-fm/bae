use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeTrackBuffered, BridgeTrackBufferedChange, TrackBufferedStream,
};
use gpui::App;

use crate::{FastStream, LatestFeed, LatestStream};

impl FastStream for TrackBufferedStream {
    type Change = BridgeTrackBufferedChange;

    fn next(
        self: Arc<Self>,
    ) -> impl Future<Output = Result<Vec<Self::Change>, BridgeError>> + Send {
        TrackBufferedStream::next(self)
    }

    fn cancel(&self) {
        TrackBufferedStream::cancel(self);
    }
}

pub fn follow_track_buffered(
    source: Arc<impl FastStream<Change = BridgeTrackBufferedChange>>,
    on_error: impl FnMut(BridgeError, &mut App) + 'static,
    cx: &App,
) -> (LatestStream<BridgeTrackBuffered>, LatestFeed<BridgeTrackBuffered>) {
    LatestStream::feed(source, |change| (change.key, change.value), on_error, cx)
}
