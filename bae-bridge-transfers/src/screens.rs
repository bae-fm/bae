//! The only place a transfers subscription is built. Every value a screen
//! shows comes from a coven live query or a fast value stream, and reaches the
//! app by pull.

use bae_store::live_query::LiveValues;

#[cfg(desktop)]
mod detail;
mod lists;
mod storage;
mod streams;

#[cfg(desktop)]
pub use detail::*;
pub use lists::*;
pub use storage::*;
pub use streams::BridgeTransfersFastValueChange;
pub use streams::TransfersFastValueStream;
pub(crate) use streams::*;

pulled_read! {
    /// How many downloads are in each phase, and whether the queue is paused.
    DownloadCountsSubscription:
        LiveValues<crate::types::BridgeDownloadCounts> => crate::types::BridgeDownloadCounts,
    converted by std::convert::identity,
    built by download_counts
}

pulled_read! {
    /// Whether the person paused uploads.
    UploadsPausedSubscription: LiveValues<bool> => bool,
    converted by |paused: bool| paused,
    built by uploads_paused
}

pulled_read! {
    /// Whether files move only on unmetered networks.
    UnmeteredOnlySubscription: LiveValues<bool> => bool,
    converted by |unmetered_only: bool| unmetered_only,
    built by unmetered_only
}
