//! Work limits for the Settings and Storage Manager windows and the sheet that renames the
//! library.

use crate::WorkBudget;

/// A key in a window, which GPUI draws for the press and for what it changes.
pub fn companion_key(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// *Rename library…*, which opens its sheet once core answers the name.
pub fn rename_library_opens(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2, "The sheet opens, and its field takes the keys")
}

/// A companion window opens: its first frame, then each answer to its library's reads.
pub fn companion_opens(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "The window's first frame and its reads' answers")
}

/// A request for a window that is open brings it to the front.
pub fn companion_activates(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(2, "The window takes and the main one gives up")
}

/// A companion window closes, which draws nothing but the press.
pub fn companion_closes(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A press in Settings on a Sync fix that closes the library.
pub fn sync_fix_closes_library() -> WorkBudget {
    WorkBudget::discrete("sync-fix").allow_draws(
        8,
        "The main window draws five times as it closes the library and opens the restore \
         screen, and Settings three times as it replaces the page",
    )
}

/// Another library opens in place of the open one.
pub fn library_replaced(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        11,
        "Each window shows the new library, and draws again as each of its reads answers: the \
         main window four times, Settings three and the Storage Manager four",
    )
}
