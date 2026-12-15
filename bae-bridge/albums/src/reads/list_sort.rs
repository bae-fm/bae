//! A list's sort as its compiled statements bind it: the person's criteria in
//! the order they stack, at most one for each field the list sorts by.

use bae_bridge_shared::BridgeSortDirection;

/// A field a list sorts by, as the list's statements name it.
pub(crate) trait ListSortField: Copy + PartialEq {
    /// The names, which a sort of no criteria leads with, ascending.
    const NAME: Self;

    /// What the statements call the field's term running `direction`.
    fn term(self, direction: BridgeSortDirection) -> &'static str;
}

/// A sort of up to `N` criteria, in the order they stack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ListSort<F, const N: usize> {
    criteria: [Option<(F, BridgeSortDirection)>; N],
}

impl<F: ListSortField, const N: usize> ListSort<F, N> {
    /// The sort by `criteria`, the first foremost. A field named again orders
    /// no two rows its first naming left tied, so only that one counts, and a
    /// list with `N` fields has a place for each.
    pub(crate) fn of(criteria: impl IntoIterator<Item = (F, BridgeSortDirection)>) -> Self {
        let mut sort = [None; N];
        let mut stacked = 0;
        for (field, direction) in criteria {
            if sort.iter().flatten().any(|(held, _)| *held == field) {
                continue;
            }
            sort[stacked] = Some((field, direction));
            stacked += 1;
        }
        Self { criteria: sort }
    }

    /// The field and direction the sort leads with.
    pub(crate) fn first(&self) -> (F, BridgeSortDirection) {
        self.criteria[0].unwrap_or((F::NAME, BridgeSortDirection::Ascending))
    }

    /// The term of the criterion at `place`, `None` past the last criterion.
    pub(crate) fn later(&self, place: usize) -> Option<String> {
        self.criteria[place].map(|(field, direction)| field.term(direction).to_string())
    }
}
