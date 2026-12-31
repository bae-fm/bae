//! What the Storage Manager pulls beside its list's view and count: its selection, and each transfer queue holding work.

use bae_bridge_shared::{BridgeError, BridgeOtherDevice};

/// The Storage Manager's answer for a selection of releases.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeStorageSelection {
    /// The release ids the app last asked about, held or not, so the app can
    /// tell which request this answers.
    pub asked: Vec<String>,
    /// The asked releases the list holds; `None` when it holds none of them.
    pub held: Option<crate::types::BridgeHeldStorageSelection>,
}

/// The one release the Storage Manager list holds among the selected ones, and
/// its album's title, which the Unpin alert names.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageSoleRelease {
    pub release_id: String,
    pub album_title: String,
}

pulled_read! {
    /// The selected releases the Storage Manager list holds, read
    /// live. `set_selected` changes the selection without opening a new read,
    /// and the selection starts empty.
    StorageSelectionSubscription:
        crate::live_reads::LiveStorageSelection => BridgeStorageSelection,
    converted by |selection| selection,
    built by storage_selection
}

#[uniffi::export]
impl StorageSelectionSubscription {
    /// Read which of the `selected` releases the list holds from now on.
    pub fn set_selected(&self, selected: Vec<String>) -> Result<(), BridgeError> {
        self.inner
            .set(selected.into_iter().collect())
            .map(|_revision| ())
            .map_err(BridgeError::from)
    }
}

pulled_read! {
    /// The upload queue the Storage Manager shows, read live: a value while the
    /// queue holds a file, none otherwise.
    StorageUploadQueueSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgeUploadQueueRun>>
            => Option<crate::types::BridgeUploadQueueRun>,
    converted by |run| run,
    built by storage_upload_queue
}

pulled_read! {
    /// The download queue the Storage Manager shows, read live: a value while
    /// the queue holds work, none otherwise.
    StorageDownloadQueueSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgeReleaseQueueRun>>
            => Option<crate::types::BridgeReleaseQueueRun>,
    converted by |run| run,
    built by storage_download_queue
}

pulled_read! {
    /// The export and save queue the Storage Manager shows, read live: a value
    /// while the queue holds work, none otherwise.
    StorageOutputQueueSubscription:
        bae_store::live_query::LiveValues<Option<crate::types::BridgeReleaseQueueRun>>
            => Option<crate::types::BridgeReleaseQueueRun>,
    converted by |run| run,
    built by storage_output_queue
}

/// Which releases the phones' Releases page keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePhoneReleaseFilter {
    All,
    /// The releases this phone keeps whole.
    Pinned,
    /// Every other release.
    NotPinned,
}

/// Where a release's files are on this phone.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePhoneReleasePlace {
    Pinned,
    Pinning,
    /// No other device alone has an audio file of the release.
    InCloud,
    /// `device` alone has an audio file of the release, so this phone can't
    /// play it.
    OnAnotherDevice {
        device: BridgeOtherDevice,
    },
}
