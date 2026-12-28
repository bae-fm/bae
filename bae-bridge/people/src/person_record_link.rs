//! One link of a person to a catalog record as the sheet that asks for it
//! follows it: whether the sources' answers, which the link fetches before it
//! writes, wait on a busy MusicBrainz.

use std::sync::Arc;

use tokio::sync::watch;

/// The app asks for one for each link, subscribes to its wait, then hands it
/// to the link.
#[derive(uniffi::Object)]
pub struct BridgePersonRecordLink {
    waiting: watch::Sender<bool>,
}

impl BridgePersonRecordLink {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self { waiting: watch::Sender::new(false) })
    }

    /// Say whether MusicBrainz keeps the link waiting.
    pub(crate) fn say_waiting(&self, waiting: bool) {
        self.waiting.send_replace(waiting);
    }

    /// The pulls of whether the link waits, now and as it changes.
    pub(crate) fn watch(&self) -> crate::PersonRecordLinkWaitWatch {
        bae_bridge_shared::WatchedValues::new(
            self.waiting.subscribe(),
            bae_app_base::CancellationToken::new(),
            |waiting| Some(*waiting),
        )
    }
}
