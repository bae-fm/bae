//! Work limits for the controls that check for an update.

use crate::WorkBudget;

/// *Check for updates…* pressed, which opens the notice.
pub fn check_for_updates() -> WorkBudget {
    WorkBudget::discrete("Check for updates")
        .allow_draws(3, "GPUI draws the press, the release and the new notice")
}
