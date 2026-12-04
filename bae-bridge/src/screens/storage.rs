//! What the Storage Manager pulls beside its list's view and count: the rows of its selection, and the transfer queues holding work.

use crate::types::{BridgeError, BridgeStorageRow};

/// The rows of the selected releases the Storage Manager list holds, in a
/// window or not, the storage actions every one of them allows, and whether
/// Cancel is the only action one of them offers.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeStorageSelection {
    /// The release ids the app last asked about, held or not, so the app can
    /// tell which request this answers.
    pub asked: Vec<String>,
    pub selected: Vec<BridgeStorageRow>,
    /// The one release the list holds among those asked about, when it holds
    /// exactly one, with its album's title.
    pub sole: Option<BridgeStorageSoleRelease>,
    pub selection_actions: Vec<crate::types::BridgeReleaseStorageAction>,
    /// Whether a selected release is mid-transition or its move failed: the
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

/// The transfer queues holding files waiting or on the move, each with
/// whether it is paused; the download queue (pins and moves-to-this-device) and the
/// output queue name the release they run. Mirrors `StorageQueues`.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageQueues {
    pub uploads: Option<BridgeUploadQueueRun>,
    pub downloads: Option<BridgeReleaseQueueRun>,
    pub outputs: Option<BridgeReleaseQueueRun>,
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

impl BridgeStorageQueues {
    fn from_core(queues: bae_views::StorageQueues) -> Self {
        let release = |run: bae_views::ReleaseQueueRun| BridgeReleaseQueueRun {
            wait: run.wait.map(crate::types::BridgeQueueWait::from_core),
            active: run.active,
        };
        Self {
            uploads: queues.uploads.map(|run| BridgeUploadQueueRun {
                wait: run.wait.map(crate::types::BridgeUploadQueueWait::from_core),
            }),
            downloads: queues.downloads.map(release),
            outputs: queues.outputs.map(release),
        }
    }
}

impl BridgeStorageSelection {
    fn from_core(selection: bae_views::StorageSelection) -> Self {
        Self {
            asked: selection.asked,
            selected: selection.selected.into_iter().map(BridgeStorageRow::from_core).collect(),
            sole: selection.sole.map(|sole| BridgeStorageSoleRelease {
                release_id: sole.release_id,
                album_title: sole.album_title,
            }),
            selection_actions: selection
                .selection_actions
                .into_iter()
                .map(crate::types::BridgeReleaseStorageAction::from_core)
                .collect(),
            cancel_only: selection.cancel_only,
        }
    }
}

pulled_read! {
    /// The rows of the selected releases the Storage Manager list holds, read
    /// live. `set_selected` changes the selection without opening a new read,
    /// and the selection starts empty.
    StorageSelectionSubscription:
        bae_app::live_reads::LiveStorageSelection => BridgeStorageSelection,
    converted by BridgeStorageSelection::from_core,
    built by storage_selection
}

#[uniffi::export]
impl StorageSelectionSubscription {
    /// Read the rows of the `selected` releases the list holds from now on.
    pub fn set_selected(&self, selected: Vec<String>) -> Result<(), BridgeError> {
        self.inner
            .set(selected.into_iter().collect())
            .map(|_revision| ())
            .map_err(BridgeError::from)
    }
}

pulled_read! {
    /// The transfer queues holding work, as the Storage Manager shows them,
    /// read live.
    StorageQueuesSubscription:
        bae_store::live_query::LiveValues<bae_views::StorageQueues> => BridgeStorageQueues,
    converted by BridgeStorageQueues::from_core,
    built by storage_queues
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

/// How many releases the phones' Releases page shows and their files' total
/// size in bytes. Mirrors `PhoneReleaseCounts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgePhoneReleaseCounts {
    pub releases: u64,
    pub total_size: u64,
}

impl BridgePhoneReleaseRow {
    fn from_core(row: bae_views::PhoneReleaseRow) -> Self {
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

pulled_read! {
    /// The releases of the phones' Releases page under one filter, by album
    /// title, read live.
    PhoneReleasesSubscription:
        bae_store::live_query::LiveValues<Vec<bae_views::PhoneReleaseRow>>
            => Vec<BridgePhoneReleaseRow>,
    converted by |rows: Vec<bae_views::PhoneReleaseRow>| {
        rows.into_iter().map(BridgePhoneReleaseRow::from_core).collect()
    },
    built by phone_releases
}

pulled_read! {
    /// How many releases the phones' Releases page shows under one filter,
    /// and their files' total size, read live.
    PhoneReleaseCountsSubscription:
        bae_store::live_query::LiveValues<bae_views::PhoneReleaseCounts>
            => BridgePhoneReleaseCounts,
    converted by |counts: bae_views::PhoneReleaseCounts| BridgePhoneReleaseCounts {
        releases: counts.releases,
        total_size: counts.total_size,
    },
    built by phone_release_counts
}
