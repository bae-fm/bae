//! Work limits for the Storage sheet.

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
