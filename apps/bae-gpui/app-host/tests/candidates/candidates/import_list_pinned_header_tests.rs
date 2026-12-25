//! The header pinned over the top of the import list is the header of the group the row on top is
//! listed under, which that row has, and the row on top says whether the group ends with it.

use bae_gpui_bae_kit::{BridgeImportGroupHeader, BridgeImportGroupMember, BridgeImportListItem};
use bae_gpui_import_window::ImportListPinnedHeader;

use super::table_stage::{group_header, member, release};

/// The pinned header, and whether it leaves with the row on top. The header is its `Debug` text,
/// which has each of its fields: the bridge record has no `PartialEq`.
fn over(top: Option<&BridgeImportListItem>) -> Option<(String, bool)> {
    ImportListPinnedHeader::over(top).map(|pinned| (format!("{:?}", pinned.header), pinned.ends))
}

fn pinned(header: &BridgeImportGroupHeader, ends: bool) -> Option<(String, bool)> {
    Some((format!("{header:?}"), ends))
}

/// The group's header at 0, its 79 members under it, and a release in no group after them.
fn list() -> Vec<BridgeImportListItem> {
    let header = group_header(0);
    let members = (1..80).map(|index| {
        let group = BridgeImportGroupMember { header: header.clone(), last: index == 79 };
        member(index, Some(group))
    });
    std::iter::once(BridgeImportListItem::GroupHeader { header: header.clone() })
        .chain(members)
        .chain([release(80)])
        .collect()
}

#[test]
fn member_pins_its_header() {
    assert_eq!(over(Some(&list()[60])), pinned(&group_header(0), false));
}

#[test]
fn loose_release_pins_nothing() {
    assert_eq!(over(Some(&list()[80])), None);
}

#[test]
fn unlanded_row_pins_nothing() {
    assert_eq!(over(None), None);
}

#[test]
fn header_on_top_pins_itself() {
    assert_eq!(over(Some(&list()[0])), pinned(&group_header(0), false));
}

#[test]
fn folded_header_ends_its_group() {
    let header =
        BridgeImportGroupHeader { expanded: false, shows_no_member: true, ..group_header(0) };
    let top = BridgeImportListItem::GroupHeader { header: header.clone() };

    assert_eq!(over(Some(&top)), pinned(&header, true));
}

#[test]
fn last_member_on_top_ends_the_group() {
    assert_eq!(over(Some(&list()[79])), pinned(&group_header(0), true));
    assert_eq!(over(Some(&list()[60])), pinned(&group_header(0), false));
}
