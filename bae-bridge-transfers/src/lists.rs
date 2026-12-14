//! The transfers area's long lists and what they deliver.

use bae_bridge_shared::lists::{values, view};
use bae_store::WindowRead;

pub type ListRows = BridgeTransfersListRows;
pub type ListReads = view::ListReads<ListRows>;
pub type ListViewHandle = view::ListViewHandle<ListRows>;
pub type ListWindowValue = values::ListWindowValue<ListRows>;
pub type LiveListWindow = values::LiveListWindow<ListRows>;

/// A transfers list a screen shows in a moving window.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeTransfersList {
    /// The download queue's entries, in the order queued.
    Downloads,
    /// The Storage Manager's releases under `sort`, `filter` and the search
    /// text `search`.
    Storage {
        sort: crate::types::BridgeStorageSort,
        filter: crate::types::BridgeStorageFilter,
        search: String,
    },
    /// The releases of the phones' Releases page under `filter`.
    PhoneReleases { filter: crate::screens::BridgePhoneReleaseFilter },
}

/// The rows of a transfers list's window.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTransfersListRows {
    /// The download queue's entries, each with its release.
    Downloads { rows: Vec<crate::types::BridgeDownloadOp> },
    /// The Storage Manager's rows, each a release beside its album.
    Storage { rows: Vec<crate::types::BridgeStorageRow> },
    /// The phones' Releases page's rows.
    PhoneReleases { rows: Vec<crate::types::BridgePhoneReleaseRow> },
}

#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeTransfersListCountExtra {
    None,
    /// The releases' files' total size, and whether a search narrows the
    /// list.
    Storage {
        total_size: u64,
        searching: bool,
    },
}

/// One delivery of a list's count: how many rows it has, which sizes its
/// scroll view, and what changes with them.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeTransfersListCount {
    pub rows: u64,
    /// How many distinct items the rows show: the row count.
    pub items: u64,
    pub extra: BridgeTransfersListCountExtra,
}

/// The Storage Manager list's count as the list shows it: its releases, their
/// files' total size, and whether a search narrows it.
pub(crate) fn resolve_storage_count(
    counts: crate::reads::storage_list::StorageCounts,
) -> BridgeTransfersListCount {
    BridgeTransfersListCount {
        rows: counts.rows,
        items: counts.rows,
        extra: BridgeTransfersListCountExtra::Storage {
            total_size: counts.total_size,
            searching: counts.searching,
        },
    }
}

/// One delivery of a Storage Manager window as the list shows it.
pub fn resolve_storage_window(read: WindowRead<crate::types::BridgeStorageRow>) -> ListWindowValue {
    ListWindowValue::of(read, |rows| ListRows::Storage { rows })
}

/// The phones' list's count as the list shows it: its releases and their
/// files' total size.
pub(crate) fn resolve_phone_release_count(
    counts: crate::reads::phone_releases::PhoneReleaseCounts,
) -> BridgeTransfersListCount {
    BridgeTransfersListCount {
        rows: counts.releases,
        items: counts.releases,
        extra: BridgeTransfersListCountExtra::Storage {
            total_size: counts.total_size,
            searching: false,
        },
    }
}
