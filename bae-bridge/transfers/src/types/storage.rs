//! What the Storage Manager sorts, filters and shows in its rows.

use bae_bridge_shared::BridgeSortDirection;

/// Column the Storage Manager can sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageSortField {
    AlbumTitle,
    ArtistNames,
    Media,
    FileCount,
    TotalSize,
    /// Ascending: a failed download or move, and an original that the
    /// computer keeping the library can't read, then uploading, pinning,
    /// local, pinned, then in the cloud only.
    Storage,
    /// When the release was added, oldest first ascending.
    DateAdded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageSort {
    pub field: BridgeStorageSortField,
    pub direction: BridgeSortDirection,
}

/// A release of the Storage Manager list and where the list shows it, the
/// first release at 0.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageListRelease {
    pub release_id: String,
    pub position: u64,
}

/// What Shift with an arrow key changes in the Storage Manager's selection: the
/// release the key picks, the releases from the one picked last without Shift
/// to it, and the release the key leaves on its way back toward that one.
#[cfg(desktop)]
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeStorageListExtension {
    pub release: BridgeStorageListRelease,
    pub range: Vec<String>,
    pub left: Option<String>,
}

/// Filter applied to the Storage Manager list: every release, the uploaded
/// ones, or the local ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeStorageFilter {
    All,
    Remote,
    Local,
}
