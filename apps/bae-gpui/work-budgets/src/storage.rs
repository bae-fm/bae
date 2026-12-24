//! Work limits for the Storage sheet and the Storage Manager.

use crate::WorkBudget;

/// What one read of the Storage sheet, or a push of its chip's progress, hands to the sheet.
pub fn storage_sheet_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// A press on the Storage sheet that opens a sheet over it, which GPUI draws once more.
pub fn storage_sheet_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet it opens")
}

/// A key that moves the Storage Manager's selection, which GPUI draws as each answer arrives.
pub fn storage_manager_arrow(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "The press, the release, the one read core answers with the pick and, with Shift, its \
         range, the rows scrolled to and the selection",
    )
}

/// The Menu key or Shift-F10 in the Storage Manager, which opens a menu once core answers which
/// release it is on.
pub fn storage_manager_menu_key(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        4,
        "The press, the release, the rows scrolled to with the menu and the selection's answer",
    )
}
