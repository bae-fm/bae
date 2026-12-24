//! Work limits for the release editor.

use crate::WorkBudget;

/// A press, a choice or a Return in the release's fields that sends a change, which the form
/// answers once.
pub fn release_field_change(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the form's answer")
}

/// A press on Details, which opens the sheet and whose read answers once.
pub fn release_details_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the release's answer")
}

/// A press in an artist field's dropdown, whose edit the form answers once.
pub fn credits_edit(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the form's answer")
}

/// A press that picks the release's album, whose menu or search closes and whose change the form
/// answers once.
pub fn album_pick(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the closing menu and the form's answer")
}
