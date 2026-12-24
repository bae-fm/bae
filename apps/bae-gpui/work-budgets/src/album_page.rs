//! Work limits for the album page in the library's grid.

use crate::WorkBudget;

/// A press on a control, a track's row or a menu line of the album page: GPUI draws the press and
/// the release, then each answer the window shows once.
pub fn album_page_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// A press on a control, a menu line or an alert's answer of the album page in the library's
/// grid, after which the window shows each of `answers`.
pub fn album_page_in_grid(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        3 + answers,
        "GPUI draws the focus moving on the press, then the release, what the press changes and \
         each answer",
    )
}

/// A live read of the album page that answers again after it failed, with no press.
pub fn album_page_read_again() -> WorkBudget {
    WorkBudget::discrete("Show the page again").allow_draws(1, "GPUI draws the page again")
}

/// A press on the album's ⋯ in the library's grid, which opens its menu.
pub fn album_options_open() -> WorkBudget {
    WorkBudget::discrete("Open the album's options").allow_draws(
        4,
        "GPUI draws the focus moving on the press, then the release, the menu and the menu \
         taking the focus",
    )
}

/// A press that opens a sheet or the lightbox over the album page in the library's grid, whose
/// reads answer `answers` times.
pub fn album_page_sheet(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        4 + answers,
        "GPUI draws the focus moving on the press, then the release, the sheet, the sheet taking \
         the focus and each answer",
    )
}

/// The work limit of a press that opens a detail on the grid's spring, or moves the open one
/// to another card, at 60 Hz.
pub fn spring_opening_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(38, "the press, core's place and a draw on each frame of the spring")
}

/// The work limit of a press that closes a detail on the spring, at 60 Hz.
pub fn spring_closing_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(34, "the press and a draw on each frame of the spring")
}

/// A press on a card that opens the album page on the grid's spring, below its row or in place
/// of one open in another row, in a window that shows 60 frames a second.
pub fn album_page_opening_at_60_hz() -> WorkBudget {
    spring_opening_budget("Move the album page on the spring")
}

/// As [`album_page_opening_at_60_hz`], in a window that shows 120 frames a second.
pub fn album_page_opening_at_120_hz() -> WorkBudget {
    album_page_spring(69)
}

/// A press on the open album's card, which closes its page on the grid's spring, in a window
/// that shows 60 frames a second.
pub fn album_page_closing_at_60_hz() -> WorkBudget {
    spring_closing_budget("Move the album page on the spring")
}

/// As [`album_page_closing_at_60_hz`], in a window that shows 120 frames a second.
pub fn album_page_closing_at_120_hz() -> WorkBudget {
    album_page_spring(65)
}

fn album_page_spring(draws: usize) -> WorkBudget {
    WorkBudget::discrete("Move the album page on the spring")
        .allow_draws(draws, "the press, core's answers and a draw on each frame of the spring")
}

/// A press on the card beside the open one, whose page of the same height takes the open
/// page's place without motion.
pub fn album_page_replaced() -> WorkBudget {
    WorkBudget::discrete("Replace the album page in its row").allow_draws(
        7,
        "the press's four draws, core's place of the new page's card, the list's rows and the \
         new page once it has read what it shows",
    )
}
