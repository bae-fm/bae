//! The rows the grid asks its list for.

use super::GridFixture;

impl GridFixture {
    /// Check that the grid has asked for rows since the library's call number `since`, and for
    /// no more than `most` at once.
    pub(crate) fn assert_asked_for_at_most(&self, since: usize, most: usize) {
        let mut calls = self.line.calls().split_off(since);
        calls.retain(|call| call.name == "albums_list_view.set_visible");
        assert!(!calls.is_empty(), "the grid asked for no rows");
        for call in calls {
            let (first, last) = call.arguments.split_once(", ").expect("a first and a last row");
            let rows = last.parse::<usize>().unwrap() - first.parse::<usize>().unwrap() + 1;
            assert!(rows <= most, "the grid asked for rows {}", call.arguments);
        }
    }
}
