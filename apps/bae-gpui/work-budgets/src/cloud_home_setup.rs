//! Work limits for what core answers the cloud home setup sheet.

use crate::WorkBudget;

/// Core connecting a new cloud home's storage, which fades the setup sheet to the restore code.
pub fn cloud_home_setup_connected() -> WorkBudget {
    WorkBudget::discrete("Core connects the cloud home").allow_draws(
        3,
        "GPUI draws the storage the library records, its sync status and the restore code's screen",
    )
}

/// Core answering with the restore code that the setup sheet waits for.
pub fn cloud_home_setup_restore_code() -> WorkBudget {
    WorkBudget::discrete("Core answers with the restore code")
        .allow_draws(1, "GPUI draws the code once")
}

/// Core answering a sign-in from the setup sheet, which then reads the folders.
pub fn cloud_home_setup_signed_in() -> WorkBudget {
    WorkBudget::discrete("Core answers the sign-in")
        .allow_draws(2, "GPUI draws the reading of the folders and then the folders")
}

/// Core answering the setup sheet's read of the folders or its making of one.
pub fn cloud_home_setup_folders() -> WorkBudget {
    WorkBudget::discrete("Core answers with the folders")
        .allow_draws(1, "GPUI draws the folders once")
}

/// Core ending a cancelled setup, which brings the step's fields back.
pub fn cloud_home_setup_cancelled() -> WorkBudget {
    WorkBudget::discrete("Core ends the cancelled setup").allow_draws(1, "GPUI draws the form once")
}

/// An answer that core gives after the setup sheet closed.
pub fn cloud_home_setup_late_answer() -> WorkBudget {
    WorkBudget::discrete("Core answers a closed setup sheet")
        .allow_draws(0, "the closed sheet has no view to draw")
}
