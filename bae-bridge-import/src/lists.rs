//! What the import list reads and delivers to its screen: the items of its
//! window and its count.

use bae_bridge_shared::lists::{values, view};

pub type ListRows = Vec<bae_import::ImportListItem>;
pub type ListReads = view::ListReads<ListRows>;
pub type ListViewHandle = view::ListViewHandle<ListRows>;
pub type ListWindowValue = values::ListWindowValue<ListRows>;
pub type LiveListWindow = values::LiveListWindow<ListRows>;

/// One delivery of the list's count as core reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ListCount {
    pub rows: u64,
    /// How many of its tab's entries the filters keep while they narrow the
    /// list.
    pub narrowed: Option<bae_import::NarrowedCount>,
    pub tabs: bae_import::TriageTabCounts,
}

/// The list's counts and the values the screen shows beside them.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeImportListCount {
    /// The row count sizes the scroll view.
    pub rows: u64,
    /// How many of its tab's entries the filters keep, while they narrow the
    /// list.
    pub narrowed: Option<crate::types::BridgeNarrowedCount>,
    /// Every tab's count, which the tab bar shows.
    pub tabs: crate::types::BridgeTriageTabCounts,
}

impl BridgeImportListCount {
    pub(crate) fn from_core(count: ListCount) -> Self {
        let ListCount { rows, narrowed, tabs } = count;
        let bae_import::TriageTabCounts { pending, done, skipped } = tabs;
        Self {
            rows,
            narrowed: narrowed.map(crate::types::BridgeNarrowedCount::from_core),
            tabs: crate::types::BridgeTriageTabCounts { pending, done, skipped },
        }
    }
}
