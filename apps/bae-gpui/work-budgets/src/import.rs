//! Work limits for the import list, its panes and the search for a pressing.

use crate::WorkBudget;

/// A run that arrives in the view that draws it, with no input.
pub fn run_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the answer")
}

/// A read of Find online that fails, with no input.
pub fn read_failure(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the failure")
}

/// A press on the *Details* of a failure's notice, which opens the alert of its causes.
pub fn failure_details_open() -> WorkBudget {
    WorkBudget::discrete("Details")
        .allow_draws(3, "GPUI draws the press, the release and the alert")
}

/// A turn of the wheel over the results of a typed search.
pub fn scroll_search_results(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the scrolled lines")
}

/// What one read of a pressing hands to its row: a step, or how the read ended.
pub fn pressing_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// A press on a button of an import's banners, or on a line of the menu it opens.
pub fn import_banner_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A press on a watched folder's line in the import list's menu, which opens the folder's lines.
pub fn import_folder_lines(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the folder's lines")
}

/// A new share of a running import, which its row's bar shows.
pub fn import_step_line() -> WorkBudget {
    WorkBudget::discrete("A step of an import").allow_draws(1, "GPUI draws the new share once")
}

/// A press on a folder group's header of the import list, a right click on one of its rows, or a
/// line of the menu that the click opens.
pub fn import_list_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A change to the folders of the import list, which its count and its rows each answer. A
/// change that moves the rows in view, or how many fit, is read a second time for them, and one
/// that moves the release on top is answered with where that release sits now.
pub fn import_list_delivery() -> WorkBudget {
    WorkBudget::discrete("import_list_delivery").allow_draws(
        4,
        "GPUI draws the new count, the new rows, the release on top back in its place and the \
         rows read for the rows then in view",
    )
}

/// A press or a key that picks rows of the import list.
pub fn import_list_selection(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the rows picked")
}

/// Tab or Shift-Tab into or out of the import list.
pub fn import_list_focus(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the picked row taking the keyboard")
}

/// A Shift-click on a row of the import list, whose rows core reads before any shows as picked.
pub fn import_list_range(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the focus it moves and core's range")
}

/// A press on *Add Discogs key…* in the import list's empty state.
pub fn import_list_add_discogs_key() -> WorkBudget {
    WorkBudget::discrete("add a Discogs key")
        .allow_draws(3, "GPUI draws the press, the release and the focus it moves")
}

/// A press on *Import folder…* or *Add a folder…*, which asks for the folder picker.
pub fn import_list_add_folder() -> WorkBudget {
    WorkBudget::discrete("add a folder")
        .allow_draws(3, "GPUI draws the press, the release and the focus it moves")
}

/// A press on a tab of the import list.
pub fn import_list_tab(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "GPUI draws the press, the release, the list starting to read the tab, the tab's rows and \
         the rows read for the rows then in view",
    )
}

/// A press that asks for another view of the import list: a line of its menu, which picks an
/// order or an entry of Found's filter or folds every group, or a group's header.
pub fn import_list_view_change(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        7,
        "GPUI draws the press, the release, the choice, the list starting to read the view, the \
         view's rows, their count and place, and the rows read for the rows then in view",
    )
}

/// A character typed into the import list's filter.
pub fn import_list_typing(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        6,
        "GPUI draws the key, the character in the field, the list starting to read the text, the \
         text's rows, their count and place, and the rows read for the rows then in view",
    )
}

/// A turn of the wheel over the import list that leaves the same rows in view.
pub fn import_list_scroll() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll").allow_draws(1, "GPUI draws the scrolled rows")
}

/// A turn of the wheel while the import list reads another view, and the rows that land after it.
pub fn import_list_scroll_ahead_of_rows() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll_ahead_of_rows").allow_draws(
        6,
        "GPUI draws the scrolled rows, the view's count and rows, the list under that view, the \
         rows read for the rows then in view, the release on top back in its place and the rows \
         read there",
    )
}

/// A turn of the wheel that brings rows of the import list into view, which the list then reads.
pub fn import_list_scroll_to_new_rows() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll_to_new_rows")
        .allow_draws(2, "GPUI draws the scrolled rows and then the rows the list reads")
}

/// A move of the import split's divider.
pub fn import_split_drag() -> WorkBudget {
    WorkBudget::discrete("import_split_drag").allow_draws(1, "GPUI draws the moved divider")
}

/// A change of the width of the window the import split is in.
pub fn import_split_resize() -> WorkBudget {
    WorkBudget::discrete("import_split_resize").allow_draws(1, "GPUI draws the new size")
}
