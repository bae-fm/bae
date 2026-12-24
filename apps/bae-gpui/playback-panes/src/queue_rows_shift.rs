//! How far the items of the queue's table are drawn from where the list laid
//! them out, while a removed row's place closes.

use gpui::Pixels;

/// How far the rows are from where the list laid them out, while a removed row's
/// place closes.
#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) struct RowsShift {
    /// The removed row's item.
    pub(crate) index: usize,
    /// How far down the items from `index` on are.
    pub(crate) from_index: Pixels,
    /// How far up the items before `index` are.
    pub(crate) before_index: Pixels,
}

impl RowsShift {
    /// How far down item `item` is drawn, which is negative for an item drawn up.
    pub(crate) fn down(self, item: usize) -> Pixels {
        if item >= self.index {
            self.from_index
        } else {
            -self.before_index
        }
    }
}
