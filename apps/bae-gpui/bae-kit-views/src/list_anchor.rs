//! Keeping the top row of a list where it is as rows come or go above it, in a
//! list whose rows are the items from one item on.

use bae_gpui_bae_kit_services::ListAnchor;
use gpui::{ListOffset, ListState, Pixels};

/// The row of the top item of `items`, as the anchor of its list's reads, where
/// item `first` has the list's first row and `has_row` says whether the list
/// has the row at a position. None while the top item is above `first` or the
/// list has no row there.
pub fn top_anchor(
    items: &ListState,
    first: usize,
    has_row: impl FnOnce(usize) -> bool,
) -> Option<ListAnchor> {
    let top = items.logical_scroll_top();
    let position = top.item_ix.checked_sub(first)?;
    has_row(position).then_some(ListAnchor { position, offset: -top.offset_in_item })
}

/// Scroll `items` so that the anchor's row, now at `position`, is at `offset`
/// from the top, where it was.
pub fn keep_anchor(items: &ListState, first: usize, (position, offset): (usize, Pixels)) {
    items.scroll_to(ListOffset { item_ix: first + position, offset_in_item: -offset });
}
