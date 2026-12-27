use gpui::{ListAlignment, ListOffset, ListState, Pixels};

use crate::{list_splice::in_order, splice_changed};

/// A virtual list and the rows it shows.
pub struct VirtualRows<R> {
    list: ListState,
    rows: Vec<R>,
}

impl<R: PartialEq> VirtualRows<R> {
    /// An empty list that builds rows as far as `overdraw` beyond its viewport.
    pub fn new(overdraw: Pixels) -> Self {
        Self { list: ListState::new(0, ListAlignment::Top, overdraw), rows: Vec::new() }
    }

    pub fn list(&self) -> &ListState {
        &self.list
    }

    pub fn rows(&self) -> &[R] {
        &self.rows
    }

    /// Give the list `rows`, keeping its place and the rows that did not change. When rows only
    /// left and the row on top is one of them, the list stays at its offset.
    pub fn lay_out(&mut self, rows: Vec<R>) {
        let top = self.list.logical_scroll_top().item_ix;
        let top_left = self.rows.get(top).is_some_and(|row| !rows.contains(row))
            && in_order(&rows, &self.rows);
        let offset = offset(&self.list);
        splice_changed(&self.list, 0, &self.rows, &rows);
        self.rows = rows;
        if top_left {
            scroll_to_offset(&self.list, offset);
        }
    }
}

/// How far down its items `list` stands, as far as it has measured those above its top.
fn offset(list: &ListState) -> Pixels {
    -list.scroll_px_offset_for_scrollbar().y
}

/// Scroll `list`, whose top is at or above `to`, down to `to`, and name as its top item the one
/// that `to` is in, as far as the items have been measured.
fn scroll_to_offset(list: &ListState, to: Pixels) {
    let mut top = list.logical_scroll_top();
    top.offset_in_item += to - offset(list);
    list.scroll_to(top);
    while let Some(item) =
        list.bounds_for_item(top.item_ix).filter(|item| item.size.height <= top.offset_in_item)
    {
        top = ListOffset {
            item_ix: top.item_ix + 1,
            offset_in_item: top.offset_in_item - item.size.height,
        };
    }
    list.scroll_to(top);
}
