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
    /// Uploading, pinning, local, pinned, then in the cloud only, ascending.
    Storage,
    /// When the release was added, oldest first ascending.
    DateAdded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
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
