//! Work limits for what core answers the Sync page.

use crate::WorkBudget;

/// The next second of the Sync page's countdown.
pub fn sync_page_countdown_second() -> WorkBudget {
    WorkBudget::discrete("A second of the Sync page's countdown passes")
        .allow_draws(1, "GPUI draws the second once")
}

/// Core answering the Sync page's read of the restore code.
pub fn sync_page_restore_code() -> WorkBudget {
    WorkBudget::discrete("Core answers the Sync page's restore code")
        .allow_draws(1, "GPUI draws the code once")
}

/// Core answering the restore code after the person left the Library pane.
pub fn sync_page_late_restore_code() -> WorkBudget {
    WorkBudget::discrete("Core answers a left Sync page")
        .allow_draws(0, "the left page has no view to draw")
}

/// Core refusing the S3 key, which brings the sheet's fields back.
pub fn sync_page_key_refused() -> WorkBudget {
    WorkBudget::discrete("Core refuses the S3 key").allow_draws(1, "GPUI draws the fields once")
}
