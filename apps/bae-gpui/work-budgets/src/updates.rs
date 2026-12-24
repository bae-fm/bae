//! Work limits for the controls that check for an update.

use crate::WorkBudget;

/// *Check for updates…* pressed, which opens the notice.
pub fn check_for_updates() -> WorkBudget {
    WorkBudget::discrete("Check for updates")
        .allow_draws(3, "GPUI draws the press, the release and the new notice")
}

/// *Restart now* pressed, which saves playback, closes the library and the main window.
pub fn restart_for_update() -> WorkBudget {
    WorkBudget::discrete("Restart for an update").allow_draws(
        4,
        "GPUI draws the press and the release, the main window closing and Settings without its \
         library",
    )
}

/// *Retry* pressed after a failed check.
pub fn retry_update_check() -> WorkBudget {
    WorkBudget::discrete("Retry the update check")
        .allow_draws(3, "GPUI draws the press, the release and the check's answer")
}

/// *Details* pressed, which shows the causes of a failed check.
pub fn update_failure_details() -> WorkBudget {
    WorkBudget::discrete("Show why the update check failed")
}

/// *Later* pressed, which closes the notice.
pub fn update_later() -> WorkBudget {
    WorkBudget::discrete("Install the update later")
}
