//! The only place a screen subscription is built. Every value a screen shows
//! comes from a coven live query (core's typed wrappers over one), from
//! coven's byte watch beside the catalog image cache's changes (what a
//! device keeps), or from a `FastValueStream`, and reaches the app by pull: the app awaits each
//! value's `next()`. Nothing here takes a channel or a closure loop.
//!
//! This file holds the pulls of the bridge's own watches and the live queries a
//! screen follows whole, each a
//! [`pulled_read!`](bae_bridge_shared::pulled_read) object; the submodules hold the reads whose request a screen changes on the same live
//! query (lists, searches, details, the Storage Manager, the queue's tail) and
//! the streams (fast values, and the steps of an open, a setup
//! call or a close). `AppHandle`'s `subscribe_*` and `feed_*` calls hand out
//! the pull objects this file and its submodules build, and no other code
//! builds one.

use bae_store::live_query::LiveValues;

mod closing;
mod lists;
mod setup;
mod streams;

pub use closing::*;
pub use lists::*;
pub use setup::*;
pub(crate) use streams::*;
pub use streams::{BridgeFastValueChange, FastValueStream};

pulled_read! {
    /// What sync is doing, what it waits on, and why a start failed.
    SyncStatusSubscription:
        LiveValues<crate::types::BridgeSyncStatusSnapshot> => crate::types::BridgeSyncStatusSnapshot,
    converted by std::convert::identity,
    built by sync_status
}

pulled_read! {
    /// What the activity indicator shows: sync's failure, whether it spins
    /// and whether it shows the pause symbol.
    SyncIndicatorSubscription:
        LiveValues<crate::types::BridgeSyncIndicator> => crate::types::BridgeSyncIndicator,
    converted by std::convert::identity,
    built by sync_indicator
}

pulled_read! {
    /// Whether coven's sync state is syncing, which the Activity panel's
    /// Syncing changes line shows.
    SyncingSubscription:
        LiveValues<crate::types::BridgeSyncing> => crate::types::BridgeSyncing,
    converted by std::convert::identity,
    built by syncing
}

pulled_read! {
    /// The Activity panel's Uploading line, none while its batch holds no
    /// release.
    UploadingLineSubscription:
        LiveValues<Option<crate::types::BridgeUploadQueueActivity>>
            => Option<crate::types::BridgeUploadQueueActivity>,
    converted by std::convert::identity,
    built by uploading_line
}

pulled_read! {
    /// The Activity panel's Pinning line, none while its batch holds no
    /// release.
    PinningLineSubscription:
        LiveValues<Option<crate::types::BridgeDownloadQueueActivity>>
            => Option<crate::types::BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by pinning_line
}

pulled_read! {
    /// The Activity panel's Moving to this device line, none while its batch
    /// holds no release.
    MovingToThisDeviceLineSubscription:
        LiveValues<Option<crate::types::BridgeDownloadQueueActivity>>
            => Option<crate::types::BridgeDownloadQueueActivity>,
    converted by std::convert::identity,
    built by moving_to_this_device_line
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
