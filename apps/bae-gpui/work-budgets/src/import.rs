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

/// Core saying that MusicBrainz starts or stops keeping a candidate's lookups waiting.
pub fn musicbrainz_wait_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// Core's answer to a command that the app cancelled, which changes nothing.
pub fn cancelled_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(0, "the cancelled command's answer shows nothing")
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

/// The first show of the import list, as the person opens the Import section: the list, whose rows
/// the open library has read, asks where the release on top sits among them.
pub fn import_list_open() -> WorkBudget {
    WorkBudget::discrete("open the Import section")
        .allow_draws(3, "GPUI draws the press, the release and the place of the release on top")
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

/// Shift with an arrow key on the import list.
pub fn import_list_shift_arrow(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        3,
        "GPUI draws the press, the release and the rows picked, which one read of core answers \
         with the range",
    )
}

/// Tab or Shift-Tab into or out of the import list.
pub fn import_list_focus(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the picked row taking the keyboard")
}

/// A Shift-click on a row of the import list, whose rows core reads before any shows as picked,
/// with the pane for several folders beside the list.
pub fn import_list_range(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "GPUI draws the press, the release, the focus it moves, core's range and the summary of \
         the range that the pane shows",
    )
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

/// A press on a watched folder's *Show in file manager* in the list's menu.
pub fn import_list_reveal_folder() -> WorkBudget {
    WorkBudget::discrete("reveal a watched folder").allow_draws(
        3,
        "GPUI draws the press, the release that closes the menu and the keys going back to its \
         button",
    )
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
    WorkBudget::resize("import_split_resize")
}

/// *Automatic* in a folder's pane, which opens Find online and reads what identification found.
pub fn import_pane_identify() -> WorkBudget {
    WorkBudget::discrete("identify automatically")
        .allow_draws(7, "GPUI draws the press, the release and each of core's five answers")
}

/// Return in the typed search, which the catalogs' answer and its releases follow.
pub fn import_pane_search() -> WorkBudget {
    WorkBudget::discrete("search the catalogs").allow_draws(
        5,
        "GPUI draws the key, the release, what was asked, the sources and the releases",
    )
}

/// A press on a pressing Find online lists, whose pane then returns to the draft.
pub fn import_pane_pick() -> WorkBudget {
    WorkBudget::discrete("pick a pressing").allow_draws(
        5,
        "GPUI draws the press, the release, the row's spinner, core's answer to the pick and the \
         draft the answer leaves",
    )
}

/// Return in a field of a folder's draft, which core then stores.
pub fn import_pane_commit_field() -> WorkBudget {
    WorkBudget::discrete("commit a field")
        .allow_draws(3, "GPUI draws the key, the release and the draft core stored")
}

/// *Metadata* pressed from a typed field of a folder's draft, whose text core then stores.
pub fn import_pane_leave_field_for_metadata_menu() -> WorkBudget {
    WorkBudget::discrete("Open the Metadata menu")
        .allow_draws(3, "GPUI draws the press, the release and the draft core stores")
}

/// Another write removes the label above the one being typed in, which the person then leaves.
pub fn import_pane_leave_moved_label() -> WorkBudget {
    WorkBudget::discrete("leave a label after the one above it is removed").allow_draws(
        5,
        "GPUI draws the other write's draft, the press, the release, the draft core stores and \
         core's answer",
    )
}

/// Another write removes the label being typed in, whose text core then refuses.
pub fn import_pane_remove_typed_label() -> WorkBudget {
    WorkBudget::discrete("remove the label being typed in")
        .allow_draws(2, "GPUI draws the other write's draft and core's refusal")
}

/// Another write takes the track whose title the person is typing, and core refuses the text.
pub fn import_pane_remove_typed_track() -> WorkBudget {
    WorkBudget::discrete("remove the track being typed in")
        .allow_draws(2, "GPUI draws the other write's tracks and core's refusal")
}

/// *Import* in a folder's pane, which then shows the import's progress.
pub fn import_pane_start_import() -> WorkBudget {
    WorkBudget::discrete("start an import").allow_draws(
        4,
        "GPUI draws the press, the release, the import's progress and its card once measured",
    )
}

/// Core refuses a change that a command over the selected folders waits for, which then selects
/// the one folder it refused.
pub fn import_selection_show_refused_folder() -> WorkBudget {
    WorkBudget::discrete("core refuses one folder's change").allow_draws(
        3,
        "GPUI draws core's refusal, the move to the folder's pane and that pane's first answers",
    )
}

/// Core refuses the changes of several folders that a command over them waits for, which then
/// says so in an alert.
pub fn import_selection_show_refused_folders() -> WorkBudget {
    WorkBudget::discrete("core refuses two folders' changes")
        .allow_draws(1, "GPUI draws the pane of the selected folders once core has refused both")
}

/// Core answers or refuses the last call that the test of a command in the import section holds.
pub fn import_command_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// *Use as cover* in the *Change cover* sheet of a folder.
pub fn import_pane_use_cover() -> WorkBudget {
    WorkBudget::discrete("use as cover").allow_draws(
        5,
        "GPUI draws the press, the release, the sheet's leaving, the draft core stored and its \
         cover's picture",
    )
}

/// Folders and files dragged from another program onto the Import section and let go there.
pub fn import_section_drop() -> WorkBudget {
    WorkBudget::discrete("drop folders on the section")
        .allow_draws(3, "GPUI draws the drag's entry, the drop and the refusal of a file")
}

/// Folders dragged onto the Import section and off it again.
pub fn import_section_drag_away() -> WorkBudget {
    WorkBudget::discrete("drag folders over the section and away")
        .allow_draws(3, "GPUI draws the drag's entry, its move over the section and its leaving")
}

/// Another folder picked, then *Keep as separate releases* on the pane of the folder before,
/// ahead of core's answer for the pick.
pub fn import_pane_separate_unpicked() -> WorkBudget {
    WorkBudget::discrete("press keep as separate releases on a folder no longer picked")
        .allow_draws(4, "GPUI draws the button turning off, the press, the release and the answer")
}

/// The *Skipped* link of a broken folder's pane, which has core reveal the folder under Skipped.
pub fn import_pane_follow_skipped() -> WorkBudget {
    WorkBudget::discrete("follow the Skipped link").allow_draws(
        4,
        "GPUI draws the press, the release, the list starting to read the Skipped tab and the tab's \
         rows",
    )
}

/// [`import_step_line`] of the folder the Import section's pane shows, which leaves the list and
/// the combined folders above the pane as they were drawn.
pub fn import_pane_step() -> WorkBudget {
    import_step_line()
        .allow_renders(
            "bae_gpui_import_window::gpui_import_sidebar::GpuiImportSidebar",
            0,
            "a step of the shown import draws nothing of the list",
        )
        .allow_renders(
            "bae_gpui_import_window::import_combined_source_view::ImportCombinedSourceView",
            0,
            "a step of the shown import changes nothing of the combined folders",
        )
}

/// *Retry* on the pane of an imported release whose read failed, which then reads the release
/// and draws its editor.
pub fn import_pane_retry_imported() -> WorkBudget {
    WorkBudget::discrete("read the imported release again").allow_draws(
        12,
        "GPUI draws the press, the release, the release's form, each read of its editor, the \
         editor's card once measured and its pictures",
    )
}
