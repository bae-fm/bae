//! Work limits for playlists.

use crate::WorkBudget;

/// A press on a playlist's row, whose page's head and entries each arrive in an answer.
pub fn playlist_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the head and the entries")
}

/// A press that sends a playlist's write or play, which core answers once.
pub fn playlist_command(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and core's answer")
}

/// A press on an entry's Remove from playlist, after which core answers and the page's entries
/// arrive without it.
pub fn playlist_remove(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, core's answer and the entries")
}

/// A press on the New playlist sheet's Create, after which the new playlist's page opens.
pub fn playlist_create(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the press, the release, the new id, the head and the entries")
}

/// Two presses on an entry, then the answer to the play they ask for.
pub fn playlist_entry_play(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws two presses, their releases and core's answer")
}

/// A press that takes hold of an entry or of tracks, and two moves of the pointer that drag them
/// over a playlist's page or list.
pub fn playlist_drag(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press and each move of the pointer")
}

/// The release of a drag over a playlist, after which core answers `answers` times.
pub fn playlist_drop(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        2 + answers,
        "GPUI draws the release, the drag's end and each of core's answers",
    )
}

/// One move of the pointer during a drag of a playlist's entry.
pub fn playlist_drag_step() -> WorkBudget {
    WorkBudget::discrete("Move the pointer a pixel")
        .allow_draws(1, "GPUI draws the move of the pointer")
}

/// A drag of the window's side edge that narrows a playlist's page in `steps` sizes.
pub fn playlist_resize(steps: usize) -> WorkBudget {
    WorkBudget::discrete("Narrow a playlist's page").allow_draws(steps, "GPUI draws each size once")
}

/// A press on Edit playlist… in a page's menu, which closes and asks for the sheet.
pub fn playlist_edit(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet asked for")
}
