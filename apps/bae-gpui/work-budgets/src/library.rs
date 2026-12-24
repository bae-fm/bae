//! Work limits for the Library section.

use crate::WorkBudget;

/// A press in the Library that changes what it shows: GPUI draws the press and the release,
/// then each answer the window shows once.
pub fn library_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// The save of a sort that the view under the Library's heading doesn't show, which only the
/// heading reads.
pub fn library_unshown_sort_saved() -> WorkBudget {
    WorkBudget::discrete("library-unshown-sort-saved").allow_draws(1, "GPUI draws the heading once")
}
