//! What the Storage Manager shows beside its list's windows, count and
//! positions: its selection and, apart, each transfer queue holding work.

/// The Storage Manager's answer for a selection of releases.
#[derive(Debug, Clone)]
pub struct StorageSelection {
    /// The release ids the caller asked about, held or not, so the caller can
    /// tell which request this answers.
    pub asked: Vec<String>,
    /// The asked releases the list holds; `None` when it holds none of them.
    pub held: Option<HeldStorageSelection>,
}

/// The selected releases the Storage Manager list holds, wherever in it they
/// sit, and what the storage actions may do to them. A selected release the
/// list no longer holds is absent, so the inspector never shows, and the
/// storage actions never act on, a release the list doesn't.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldStorageSelection {
    pub release_ids: Vec<String>,
    /// The one release the list holds among those asked about, when it holds
    /// exactly one: the release the inspector shows and the Unpin alert
    /// names.
    pub sole: Option<StorageSoleRelease>,
    /// The storage actions every held release allows.
    pub actions: Vec<bae_types::release_storage::ReleaseStorageAction>,
    /// Whether some held release is mid-transition or its move failed: the
    /// selection offers only cancelling, which ends those.
    pub cancel_only: bool,
}

/// The one release the Storage Manager list holds among the selected ones,
/// with its album's title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageSoleRelease {
    pub release_id: String,
    pub album_title: String,
}

/// The upload queue while it holds files, and what holds it back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UploadQueueRun {
    pub wait: Option<bae_records::UploadQueueWait>,
}

/// A queue that works through one release at a time, while it holds work:
/// what holds it back, and the release it runs, if any; how fast that goes,
/// or how far, arrives apart, keyed by the release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseQueueRun {
    pub wait: Option<bae_transfers::QueueWait>,
    pub active: Option<String>,
}
