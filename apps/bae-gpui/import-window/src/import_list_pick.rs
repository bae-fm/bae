//! The edit of the selection that a press or an arrow key on a row makes.
//!
//! The list's rows arrive by position, so a gesture names positions and core's selection keeps
//! keys. [`ImportListSelectionRequest`] turns the one into the other, from the positions the
//! selection would hold after the gesture.

use std::collections::BTreeSet;

use bae_gpui_bae_kit::BridgeImportListItem;
use bae_gpui_services::{
    import_list_selection_request::{
        ImportListSelectionRequest, SelectionAnswer, SelectionGesture,
    },
    import_list_slot::ImportRows,
};

/// The key a row is selected by; a header has none.
pub(crate) fn selection_key(row: &BridgeImportListItem) -> Option<&[u8]> {
    match row {
        BridgeImportListItem::Candidate { row, .. } => Some(&row.candidate_key),
        BridgeImportListItem::Invalid { invalid_candidate, .. } => {
            Some(&invalid_candidate.candidate_key)
        }
        BridgeImportListItem::GroupHeader { .. } => None,
    }
}

/// What `gesture` on the row at `position` of `rows` does to the selection of `selected`, which
/// a range starts from at `anchor`.
pub(crate) fn pick_answer(
    rows: &ImportRows,
    selected: &BTreeSet<Vec<u8>>,
    anchor: Option<&[u8]>,
    position: usize,
    gesture: SelectionGesture,
) -> SelectionAnswer {
    let current: BTreeSet<usize> = rows
        .loaded()
        .filter(|(_, row)| selection_key(row).is_some_and(|key| selected.contains(key)))
        .map(|(position, _)| position)
        .collect();
    let proposed = match gesture {
        SelectionGesture::Replace => BTreeSet::from([position]),
        SelectionGesture::Toggle => {
            current.symmetric_difference(&BTreeSet::from([position])).copied().collect()
        }
        SelectionGesture::Extend => {
            let start = rows
                .loaded()
                .find(|(_, row)| anchor.is_some() && selection_key(row) == anchor)
                .map(|(position, _)| position);
            match start {
                // The run of selected rows around the anchor gives way to the new one.
                Some(start) => {
                    let after = (start..).take_while(|at| current.contains(at));
                    let before = (0..start).rev().take_while(|at| current.contains(at));
                    let run: BTreeSet<usize> = after.chain(before).collect();
                    let range = start.min(position)..=start.max(position);
                    current.difference(&run).copied().chain(range).collect()
                }
                // The anchor's row has not arrived, so core reads the range from its key.
                None => current.iter().copied().chain([position]).collect(),
            }
        }
    };
    ImportListSelectionRequest {
        proposed: &proposed,
        current: &current,
        gesture,
        target: Some(position),
        anchor,
    }
    .answer(|position| rows.row(position).and_then(selection_key).map(<[u8]>::to_vec))
}
