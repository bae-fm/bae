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

/// *Update…* on the Sync page, which opens the notice.
pub fn sync_page_update() -> WorkBudget {
    WorkBudget::discrete("Check for updates from Sync").allow_draws(
        4,
        "GPUI draws the press, the release, and the new notice as it opens and takes the keys",
    )
}

/// Core refusing the S3 key, which brings the sheet's fields back.
pub fn sync_page_key_refused() -> WorkBudget {
    WorkBudget::discrete("Core refuses the S3 key").allow_draws(1, "GPUI draws the fields once")
}

/// *Reset from cloud…* on the Sync page, which brings the main window forward on the reset
/// screen.
pub fn sync_page_reset_screen() -> WorkBudget {
    WorkBudget::discrete("Reset from cloud on the Sync page opens the reset screen").allow_draws(
        4,
        "GPUI draws Settings for the press and the release, and the main window for coming \
         forward and for the reset screen",
    )
}

/// *Reset* in the alert, which closes the library, resets its copy and opens what the reset made.
pub fn sync_page_reset() -> WorkBudget {
    WorkBudget::discrete("Reset from cloud closes, resets and reopens the library").allow_draws(
        18,
        "The main window draws fourteen times as GPUI handles the press and the release, the library \
         closes and resets, and each of the reopened library's first answers arrives, and Settings \
         four times: once with no library and three times as it shows the reopened one",
    )
}

/// *Cancel* on the restore screen, which opens the library again.
pub fn sync_page_restore_cancel() -> WorkBudget {
    WorkBudget::discrete("Cancel on the restore screen opens the library again").allow_draws(
        14,
        "The main window draws eleven times for the press, the release, the loading screen and each \
         of the library's first answers, and Settings three times as it shows the opened library",
    )
}

/// Core connecting the storage after the person signed in again.
pub fn sync_page_signed_in() -> WorkBudget {
    WorkBudget::discrete("Core connects the signed-in storage")
        .allow_draws(2, "GPUI draws the ended sign-in and the connected status")
}

/// Core naming the setup that a sign-in runs, which takes the sign-in's button.
pub fn sync_page_setting_up() -> WorkBudget {
    WorkBudget::discrete("Core names the setup a sign-in runs")
        .allow_draws(1, "GPUI draws the status once, with the sign-in's steps under it")
}

/// Core failing the sign-in.
pub fn sync_page_sign_in_failed() -> WorkBudget {
    WorkBudget::discrete("Core fails the sign-in").allow_draws(1, "GPUI draws the failure once")
}

/// Core answering a key check that *Cancel* ended.
pub fn sync_page_cancelled_key_check() -> WorkBudget {
    WorkBudget::discrete("Core answers a cancelled key check")
        .allow_draws(0, "the closed sheet has no view to draw")
}
