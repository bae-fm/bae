//! The group header pinned over the top of the import list: the header of the group the row on
//! top is listed under. Each member carries its group's header and whether it is the last row
//! the list shows of the group, and each header whether the list shows no member under it, so
//! the header is known from the row on top alone, whichever rows the list holds.

use bae_gpui_bae_kit::{BridgeImportGroupHeader, BridgeImportListItem};

pub struct ImportListPinnedHeader {
    pub header: BridgeImportGroupHeader,
    /// Whether the row on top is the last row the list shows of its group: the pinned header
    /// then leaves with that row as it scrolls away.
    pub ends: bool,
}

impl ImportListPinnedHeader {
    /// The header pinned while `top` is the row on top: a header on top pins itself, and a
    /// release in no group, or a row that has not arrived, pins none.
    pub fn over(top: Option<&BridgeImportListItem>) -> Option<Self> {
        match top? {
            BridgeImportListItem::GroupHeader { header } => {
                Some(Self { header: header.clone(), ends: header.shows_no_member })
            }
            BridgeImportListItem::Candidate { group: Some(group), .. } => {
                Some(Self { header: group.header.clone(), ends: group.last })
            }
            BridgeImportListItem::Candidate { group: None, .. }
            | BridgeImportListItem::Invalid { .. } => None,
        }
    }
}
