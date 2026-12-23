//! What the Storage Manager sorts, filters and shows in its rows.

use bae_bridge_shared::BridgeSortDirection;

/// What a Storage Manager row's storage state shows: where its files are, in
/// the order the list sorts by storage, or the download queue's entry for it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageRowStatus {
    /// The download queue holds a pin of it failed, with the error.
    DownloadFailed {
        error: String,
    },
    /// Its move to the cloud failed because this file's original changed
    /// since import; cancelling the release's transition ends the move.
    MoveFailed {
        file_name: String,
    },
    /// The download queue holds a move-to-this-device of it failed, with the error.
    MoveToThisDeviceFailed {
        error: String,
    },
    /// Files of it are in this device's upload queue.
    Uploading {
        step: super::BridgeUploadStep,
    },
    Pinning {
        step: BridgeDownloadEntryStep,
    },
    /// The download queue holds a move-to-this-device of it, waiting or downloading.
    MovingToThisDevice {
        step: BridgeDownloadEntryStep,
    },
    OnOneDevice,
    Pinned,
    InStorage,
}

/// Where a release stands in the download queue while its files are coming to
/// this device or into a folder.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeDownloadEntryStep {
    /// Waiting its turn.
    Queued,
    /// Downloading.
    Running,
}

/// Column the Storage Manager can sort by.
#[derive(Debug, Clone, Copy, uniffi::Enum)]
pub enum BridgeStorageSortField {
    AlbumTitle,
    ArtistNames,
    Media,
    FileCount,
    TotalSize,
    /// Uploading, pinning, local, pinned, then in the cloud only, ascending.
    Storage,
    /// When the release was added, oldest first ascending.
    DateAdded,
}

#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct BridgeStorageSort {
    pub field: BridgeStorageSortField,
    pub direction: BridgeSortDirection,
}

/// Filter applied to the Storage Manager list: every release, the uploaded
/// ones, or the local ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageFilter {
    All,
    Remote,
    Local,
}
