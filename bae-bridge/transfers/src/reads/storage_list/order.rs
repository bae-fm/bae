//! Which Storage Manager list a read is of: the sort, which picks a compiled
//! statement, and what the list keeps; and the keys that say where a row is in
//! it.

use crate::types::{BridgeStorageFilter, BridgeStorageSort, BridgeStorageSortField};
use bae_bridge_shared::BridgeSortDirection;
use bae_store::list_windows::{OrderKey, SortValue};
use bae_store::DbError;
use bae_util::search_text::search_pattern;

// The Storage Manager's sort, a field one way, with the column of
// `release_listing` that sorts it.
coven::choice!(StorageLead {
    Title = album_title_sort_key,
    TitleBack = sort_title_back,
    Artist = sort_artist,
    ArtistBack = sort_artist_back,
    Media = sort_media,
    MediaBack = sort_media_back,
    Files = file_count,
    FilesBack = sort_files_back,
    Size = total_size,
    SizeBack = sort_size_back,
    Storage = storage_order,
    StorageBack = sort_storage_back,
    Added = created_at,
    AddedBack = sort_added_back
});

// The sorts by storage, each with its column of
// [`super::reads::StorageOrdered`].
#[cfg(desktop)]
coven::choice!(StorageOrder { Storage = storage_order, StorageBack = sort_storage_back });

// The sorts by anything but storage, each with its column of `release_listing`.
#[cfg(desktop)]
coven::choice!(ListingOrder {
    Title = album_title_sort_key,
    TitleBack = sort_title_back,
    Artist = sort_artist,
    ArtistBack = sort_artist_back,
    Media = sort_media,
    MediaBack = sort_media_back,
    Files = file_count,
    FilesBack = sort_files_back,
    Size = total_size,
    SizeBack = sort_size_back,
    Added = created_at,
    AddedBack = sort_added_back
});

/// A sort, by which of the two arrow-key reads has the list in its order.
#[cfg(desktop)]
pub(super) enum BesideOrder {
    Listing(ListingOrder),
    Storage(StorageOrder),
}

impl StorageLead {
    /// Whether the sort is by storage, one way or the other.
    pub(crate) fn is_storage(self) -> bool {
        matches!(self, Self::Storage | Self::StorageBack)
    }

    /// The sort as the arrow-key reads take it.
    #[cfg(desktop)]
    pub(super) fn beside(self) -> BesideOrder {
        use BesideOrder::{Listing, Storage};
        match self {
            Self::Storage => Storage(StorageOrder::Storage),
            Self::StorageBack => Storage(StorageOrder::StorageBack),
            Self::Title => Listing(ListingOrder::Title),
            Self::TitleBack => Listing(ListingOrder::TitleBack),
            Self::Artist => Listing(ListingOrder::Artist),
            Self::ArtistBack => Listing(ListingOrder::ArtistBack),
            Self::Media => Listing(ListingOrder::Media),
            Self::MediaBack => Listing(ListingOrder::MediaBack),
            Self::Files => Listing(ListingOrder::Files),
            Self::FilesBack => Listing(ListingOrder::FilesBack),
            Self::Size => Listing(ListingOrder::Size),
            Self::SizeBack => Listing(ListingOrder::SizeBack),
            Self::Added => Listing(ListingOrder::Added),
            Self::AddedBack => Listing(ListingOrder::AddedBack),
        }
    }

    fn of(sort: &BridgeStorageSort) -> Self {
        use BridgeSortDirection::{Ascending, Descending};
        use BridgeStorageSortField::{
            AlbumTitle, ArtistNames, DateAdded, FileCount, Media, Storage, TotalSize,
        };
        match (sort.field, sort.direction) {
            (AlbumTitle, Ascending) => Self::Title,
            (AlbumTitle, Descending) => Self::TitleBack,
            (ArtistNames, Ascending) => Self::Artist,
            (ArtistNames, Descending) => Self::ArtistBack,
            (Media, Ascending) => Self::Media,
            (Media, Descending) => Self::MediaBack,
            (FileCount, Ascending) => Self::Files,
            (FileCount, Descending) => Self::FilesBack,
            (TotalSize, Ascending) => Self::Size,
            (TotalSize, Descending) => Self::SizeBack,
            (Storage, Ascending) => Self::Storage,
            (Storage, Descending) => Self::StorageBack,
            (DateAdded, Ascending) => Self::Added,
            (DateAdded, Descending) => Self::AddedBack,
        }
    }
}

/// Which releases a Storage Manager list keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StorageScope {
    /// Every release.
    All,
    /// The releases the Local or Uploaded filter keeps, by their `stored`.
    Kept(i64),
    /// The releases whose album the search finds, under a filter or none.
    Found { pattern: String, stored: Option<i64> },
}

impl StorageScope {
    /// What the list under `filter` and the `search` text keeps. Blank text
    /// narrows nothing.
    pub(crate) fn new(filter: BridgeStorageFilter, search: &str) -> Self {
        let stored = stored_value(filter);
        match bae_views::LibrarySearchQuery::parse(search) {
            Some(query) => Self::Found { pattern: search_pattern(query.as_str()), stored },
            None => stored.map_or(Self::All, Self::Kept),
        }
    }

    /// The `stored` value and the search pattern the scope keeps releases by,
    /// each `None` when it keeps every one: what a statement for any scope
    /// binds.
    pub(crate) fn bound(&self) -> (Option<i64>, Option<String>) {
        match self {
            Self::All => (None, None),
            Self::Kept(stored) => (Some(*stored), None),
            Self::Found { pattern, stored } => (*stored, Some(pattern.clone())),
        }
    }
}

/// The value of `stored` a filter keeps (1 for uploaded, 0 for local), or
/// `None` when it keeps both.
fn stored_value(filter: BridgeStorageFilter) -> Option<i64> {
    match filter {
        BridgeStorageFilter::All => None,
        BridgeStorageFilter::Remote => Some(1),
        BridgeStorageFilter::Local => Some(0),
    }
}

/// One Storage Manager list: its sort and what it keeps. Every sort goes on
/// with the album title, when the release was added and the release id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StorageList {
    pub(crate) lead: StorageLead,
    pub(crate) scope: StorageScope,
}

impl StorageList {
    pub(crate) fn new(sort: &BridgeStorageSort, filter: BridgeStorageFilter, search: &str) -> Self {
        Self { lead: StorageLead::of(sort), scope: StorageScope::new(filter, search) }
    }

    /// The values `key` names. Only the list's own reads make its keys.
    pub(crate) fn values_of<const N: usize>(key: &OrderKey) -> Result<[SortValue; N], DbError> {
        key.values_array()
            .ok_or_else(|| DbError::unreadable("a storage list key", key.values().len()))
    }
}
