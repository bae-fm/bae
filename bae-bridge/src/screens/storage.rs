//! What the Storage Manager pulls beside its list's view and count: its selection, and each transfer queue holding work.

use crate::types::BridgeError;

/// The Storage Manager's answer for a selection of releases. Mirrors
/// `StorageSelection`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeStorageSelection {
    /// The release ids the app last asked about, held or not, so the app can
    /// tell which request this answers.
    pub asked: Vec<String>,
    /// The asked releases the list holds; `None` when it holds none of them.
    pub held: Option<BridgeHeldStorageSelection>,
}

/// The selected releases the Storage Manager list holds, in a window or not,
/// and what the storage actions may do to them. Mirrors
/// `HeldStorageSelection`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeHeldStorageSelection {
    pub release_ids: Vec<String>,
    /// The one release the list holds among those asked about, when it holds
    /// exactly one, with its album's title.
    pub sole: Option<BridgeStorageSoleRelease>,
    /// The storage actions every held release allows.
    pub actions: Vec<crate::types::BridgeReleaseStorageAction>,
    /// Whether a held release is mid-transition or its move failed: the
    /// selection offers only cancelling.
    pub cancel_only: bool,
}

/// The one release the Storage Manager list holds among the selected ones:
/// the release the inspector shows, and its album's title, which the Unpin
/// alert names. Mirrors `StorageSoleRelease`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageSoleRelease {
    pub release_id: String,
    pub album_title: String,
}

/// The upload queue while it holds files. Mirrors `UploadQueueRun`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeUploadQueueRun {
    /// What holds the queue back.
    pub wait: Option<crate::types::BridgeUploadQueueWait>,
}

/// A one-release-at-a-time queue while it holds work. Mirrors
/// `ReleaseQueueRun`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeReleaseQueueRun {
    /// What holds the queue back.
    pub wait: Option<crate::types::BridgeQueueWait>,
    pub active: Option<String>,
}

impl BridgeUploadQueueRun {
    fn from_core(run: bae_views::UploadQueueRun) -> Self {
        Self { wait: run.wait.map(crate::types::BridgeUploadQueueWait::from_core) }
    }
}

impl BridgeReleaseQueueRun {
    fn from_core(run: bae_views::ReleaseQueueRun) -> Self {
        Self { wait: run.wait.map(crate::types::BridgeQueueWait::from_core), active: run.active }
    }
}

impl BridgeStorageSelection {
    fn from_core(selection: bae_views::StorageSelection) -> Self {
        Self {
            asked: selection.asked,
            held: selection.held.map(BridgeHeldStorageSelection::from_core),
        }
    }
}

impl BridgeHeldStorageSelection {
    fn from_core(held: bae_views::HeldStorageSelection) -> Self {
        Self {
            release_ids: held.release_ids,
            sole: held.sole.map(|sole| BridgeStorageSoleRelease {
                release_id: sole.release_id,
                album_title: sole.album_title,
            }),
            actions: held
                .actions
                .into_iter()
                .map(crate::types::BridgeReleaseStorageAction::from_core)
                .collect(),
            cancel_only: held.cancel_only,
        }
    }
}

pulled_read! {
    /// The selected releases the Storage Manager list holds, read
    /// live. `set_selected` changes the selection without opening a new read,
    /// and the selection starts empty.
    StorageSelectionSubscription:
        bae_app::live_reads::LiveStorageSelection => BridgeStorageSelection,
    converted by BridgeStorageSelection::from_core,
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
        bae_store::live_query::LiveValues<Option<bae_views::UploadQueueRun>>
            => Option<BridgeUploadQueueRun>,
    converted by |run: Option<bae_views::UploadQueueRun>| run.map(BridgeUploadQueueRun::from_core),
    built by storage_upload_queue
}

pulled_read! {
    /// The download queue the Storage Manager shows, read live: a value while
    /// the queue holds work, none otherwise.
    StorageDownloadQueueSubscription:
        bae_store::live_query::LiveValues<Option<bae_views::ReleaseQueueRun>>
            => Option<BridgeReleaseQueueRun>,
    converted by |run: Option<bae_views::ReleaseQueueRun>| run.map(BridgeReleaseQueueRun::from_core),
    built by storage_download_queue
}

pulled_read! {
    /// The export and save queue the Storage Manager shows, read live: a value
    /// while the queue holds work, none otherwise.
    StorageOutputQueueSubscription:
        bae_store::live_query::LiveValues<Option<bae_views::ReleaseQueueRun>>
            => Option<BridgeReleaseQueueRun>,
    converted by |run: Option<bae_views::ReleaseQueueRun>| run.map(BridgeReleaseQueueRun::from_core),
    built by storage_output_queue
}

/// Which releases the phones' Releases page keeps. Mirrors
/// `PhoneReleaseFilter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePhoneReleaseFilter {
    All,
    /// The releases this phone keeps whole.
    Pinned,
    /// Every other release.
    NotPinned,
}

/// Where a release's files are on this phone. Mirrors `PhoneReleasePlace`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePhoneReleasePlace {
    Pinned,
    Pinning,
    InCloud,
    OnAnotherDevice,
}

mirror_enum! {
    BridgePhoneReleaseFilter = bae_views::PhoneReleaseFilter,
    into_core: pub(crate) fn,
    variants: { All, Pinned, NotPinned },
}

mirror_enum! {
    BridgePhoneReleasePlace = bae_views::PhoneReleasePlace,
    from_core: pub(crate) fn,
    variants: { Pinned, Pinning, InCloud, OnAnotherDevice },
}

/// One release of the phones' Releases page. Mirrors `PhoneReleaseRow`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgePhoneReleaseRow {
    pub release_id: String,
    /// The release's album title.
    pub title: String,
    /// The album's credits.
    pub artist_line: crate::types::BridgeCreditLine,
    /// The total size in bytes of the release's files. The UI formats it.
    pub total_size: u64,
    pub place: BridgePhoneReleasePlace,
    /// Reference to the album's cover, or `None`. The UI fetches the bytes by
    /// id and caches under `(id, version)`.
    pub cover: Option<crate::types::BridgeImageRef>,
}

impl BridgePhoneReleaseRow {
    pub(crate) fn from_core(row: bae_views::PhoneReleaseRow) -> Self {
        Self {
            release_id: row.release_id,
            title: row.title,
            artist_line: crate::types::BridgeCreditLine::from_core(row.artist_line),
            total_size: row.total_size,
            place: BridgePhoneReleasePlace::from_core(row.place),
            cover: row.cover.map(crate::types::BridgeImageRef::from_core),
        }
    }
}
