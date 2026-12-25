//! Work limits for the Library section.

use crate::WorkBudget;

/// A press in the Library that changes what it shows: GPUI draws the press and the release,
/// then each answer the window shows once.
pub fn library_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// A press on *Cancel* of a question the Library asks, which closes the question.
pub fn library_question_cancelled() -> WorkBudget {
    WorkBudget::discrete("library-question-cancelled").allow_draws(
        3,
        "GPUI draws the focus moving on the press, then the release and the question closing",
    )
}

/// A Ctrl-click or Shift-click on a card of the Library's grid, which changes the picked albums.
pub fn library_albums_picked() -> WorkBudget {
    WorkBudget::discrete("library-albums-picked").allow_draws(
        5,
        "GPUI draws the focus moving and the drag it arms on the press, then the release, the \
         picks and core's answers about them",
    )
}

/// A sort of the albums from a line of the sort's menu that covers the grid's cards. The card
/// under the pointer shows its options button once the menu closes, and the sort puts another
/// card there.
pub fn library_albums_sorted_from_menu() -> WorkBudget {
    WorkBudget::discrete("library-albums-sorted-from-menu").allow_draws(
        7,
        "GPUI draws the test's look for the line, the press, the release, the hovered card, the \
         saved sort, the sorted albums and the card then hovered",
    )
}

/// The open album leaving the library with no press in this window: GPUI draws each answer that
/// the window shows once.
pub fn library_open_album_leaves() -> WorkBudget {
    WorkBudget::discrete("library-open-album-leaves").allow_draws(7, "GPUI draws each answer")
}

/// A write that adds, removes or moves albums of the grid, with no press in this window: GPUI
/// draws each answer that the window shows once.
pub fn library_albums_written() -> WorkBudget {
    WorkBudget::discrete("library-albums-written").allow_draws(7, "GPUI draws each answer")
}

/// The save of a sort that the view under the Library's heading doesn't show, which only the
/// heading reads.
pub fn library_unshown_sort_saved() -> WorkBudget {
    WorkBudget::discrete("library-unshown-sort-saved").allow_draws(1, "GPUI draws the heading once")
}

/// A turn of the wheel over the albums once the Library's heading has collapsed, which changes
/// nothing the heading shows.
pub fn scroll_under_collapsed_heading() -> WorkBudget {
    WorkBudget::discrete("library-scroll-under-collapsed-heading")
        .allow_draws(2, "GPUI draws the turn of the wheel and the cards it brings into view")
        .allow_renders(
            "bae_gpui_library_screen::library_heading_container::GpuiLibraryHeadingContainer",
            0,
            "the collapsed heading stays as it is",
        )
}

/// A press that closes the album detail on a grid scrolled past the Library's heading, which the
/// close opens again, at 60 Hz.
pub fn spring_closing_under_heading_budget() -> WorkBudget {
    WorkBudget::discrete("Close a scrolled detail under the Library's heading").allow_draws(
        48,
        "the press, a draw on each frame of the spring, and the heading's own draw after each \
         frame on which it moves, which a test's window makes at once",
    )
}
