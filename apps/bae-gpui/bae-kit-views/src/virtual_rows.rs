use gpui::{ListAlignment, ListState, Pixels};

use crate::splice_changed;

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

    /// Give the list `rows`, keeping its place and the rows that did not change.
    pub fn lay_out(&mut self, rows: Vec<R>) {
        splice_changed(&self.list, 0, &self.rows, &rows);
        self.rows = rows;
    }
}
