//! A row's place in a list as a screen drew it.

/// A row's place in a list as a screen drew it: the row, and the list's
/// [`top_row_moved_by`](crate::PaginatedList::top_row_moved_by) then. Core moves
/// the row it follows further down the list, so the place is as far down as the
/// sum grew since.
#[derive(Clone, Copy)]
pub struct DrawnListPlace {
    pub row: usize,
    pub moved_since: i64,
}

impl DrawnListPlace {
    /// Where the place is once the list's sum is `moved`. Core's move is of the
    /// one row it follows, and the screen may show a row above that one on top
    /// by now, so the move can reach past the list's start, where no row is.
    pub fn row_moved_by(self, moved: i64) -> usize {
        let since =
            isize::try_from(moved - self.moved_since).expect("a move within a list fits an isize");
        self.row.saturating_add_signed(since)
    }
}
