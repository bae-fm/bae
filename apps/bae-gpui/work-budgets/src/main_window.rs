//! Work limits for what a person does on the main window.

use crate::WorkBudget;

/// A press on one of the title bar's section tabs.
pub fn show_section() -> WorkBudget {
    WorkBudget::discrete("show_section")
}

/// A section's shortcut, which the menu bar takes.
pub fn section_shortcut() -> WorkBudget {
    WorkBudget::discrete("section_shortcut")
}

/// A press that opens the person's menu or a menu of the menu bar.
pub fn open_main_window_menu() -> WorkBudget {
    WorkBudget::discrete("open_main_window_menu")
}

/// A press on *Playlists* in the person's menu, which opens the side pane on the list.
pub fn playlists_from_person_menu() -> WorkBudget {
    WorkBudget::discrete("playlists_from_person_menu")
        .allow_draws(3, "GPUI draws the press, the release and the playlists core answers with")
}

/// A press on *Add device…* in the person's menu, which opens the sheet on the pairing's code.
pub fn add_device_from_person_menu() -> WorkBudget {
    WorkBudget::discrete("add_device_from_person_menu")
        .allow_draws(3, "GPUI draws the press, the release and the code core answers with")
}

/// A press on *Done* of the sheet that the person's menu opened, which ends the pairing.
pub fn done_on_add_device_from_person_menu() -> WorkBudget {
    WorkBudget::discrete("done_on_add_device_from_person_menu")
        .allow_draws(4, "GPUI draws the press, the release, the closed sheet and the ended pairing")
}

/// A press on the Activity button, which opens its panel.
pub fn open_activity_from_title_bar() -> WorkBudget {
    WorkBudget::discrete("open_activity_from_title_bar")
}

/// A press on *Toggle queue*, which opens the side pane.
pub fn toggle_queue_from_view_menu() -> WorkBudget {
    WorkBudget::discrete("toggle_queue_from_view_menu").allow_draws(
        4,
        "GPUI draws the press, the release, the pane's first frame and the queue core answers with",
    )
}

/// A press on *Full-width library*, which core answers with the new setting.
pub fn full_width_from_view_menu() -> WorkBudget {
    WorkBudget::discrete("full_width_from_view_menu").allow_draws(
        6,
        "GPUI draws the press, the release, the closed menu, core's answer to the write, the new \
         setting and the grid's new layout",
    )
}

/// A press on *Artists* in the View menu.
pub fn artists_from_view_menu() -> WorkBudget {
    WorkBudget::discrete("artists_from_view_menu").allow_draws(
        5,
        "GPUI draws the press, the release, the switch to Artists, its count and its rows",
    )
}

/// A press on *Shuffle library* in the Playback menu.
pub fn shuffle_from_playback_menu() -> WorkBudget {
    WorkBudget::discrete("shuffle_from_playback_menu")
        .allow_draws(3, "GPUI draws the press, the release and core's answer to the play")
}

/// Core saying that playback failed, which opens the alert.
pub fn show_playback_failure() -> WorkBudget {
    WorkBudget::discrete("show_playback_failure").allow_draws(1, "One draw shows the alert")
}

/// A press on an answer of a playback alert.
pub fn answer_playback_alert() -> WorkBudget {
    WorkBudget::discrete("answer_playback_alert")
        .allow_draws(3, "GPUI draws the press, the release and the closed alert")
}

/// A press on *Pair again…*, which casts to the receiver that then refuses it.
pub fn pair_again_refused() -> WorkBudget {
    WorkBudget::discrete("pair_again_refused").allow_draws(
        5,
        "GPUI draws the press, the release, the closed alert, the cast's start and the refusal",
    )
}

/// The shortcut of *Toggle queue*, which opens the side pane.
pub fn toggle_queue_shortcut() -> WorkBudget {
    WorkBudget::discrete("toggle_queue_shortcut").allow_draws(
        3,
        "GPUI draws the key, the pane's first frame and the queue core answers with",
    )
}

/// A press on *Rename library…* in the File menu, which opens its sheet once core answers the
/// name.
pub fn rename_library_from_file_menu() -> WorkBudget {
    WorkBudget::discrete("rename_library_from_file_menu").allow_draws(
        5,
        "GPUI draws the press, the release, the closed menu, the sheet and its field taking the \
         keys",
    )
}

/// The Storage Manager window opening from a press in the main window.
pub fn storage_manager_opens_from_main_window(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        7,
        "The main window draws the press and the release, and the Storage Manager its first \
             frame and the answers to its reads",
    )
}

/// Core saying that a preview starts or ends, which shows or removes its card.
pub fn preview_changes() -> WorkBudget {
    WorkBudget::discrete("preview_changes")
}

/// A folder dragged onto the Library section and dropped, which goes to Import and adds it.
pub fn folder_drop_on_library() -> WorkBudget {
    WorkBudget::discrete("drop a folder on the Library section").allow_draws(
        4,
        "GPUI draws the drag's entry, the drop, the switch to Import and core's answer to the add",
    )
}

/// A folder dragged onto the Import section and dropped there.
pub fn folder_drop_on_import() -> WorkBudget {
    WorkBudget::discrete("drop a folder on the Import section")
        .allow_draws(3, "GPUI draws the drag's entry, the drop and core's answer to the add")
}

/// Core saying that playback failed while a sheet is open, which opens the alert over it.
pub fn playback_failure_over_a_sheet() -> WorkBudget {
    WorkBudget::discrete("playback_failure_over_a_sheet").allow_draws(1, "One draw shows the alert")
}

/// Another library chosen, which closes this one and shows the next one's main window.
pub fn switch_from_main_window() -> WorkBudget {
    WorkBudget::discrete("switch_from_main_window").allow_draws(
        10,
        "The app draws the next library's opening, its main window, and each of that window's \
         first answers from the next library",
    )
}

/// Another library chosen that does not open, which the Activity button then says.
pub fn failed_switch_from_main_window() -> WorkBudget {
    WorkBudget::discrete("failed_switch_from_main_window")
        .allow_draws(3, "The app draws the opening, its failure and the Activity button")
}

/// Core saying that the playing track stands elsewhere, which the playback bar shows.
pub fn playback_position_changes() -> WorkBudget {
    WorkBudget::discrete("playback_position_changes")
}

/// A press on a sheet's *Cancel* in the main window, which closes the sheet.
pub fn cancel_sheet_in_main_window() -> WorkBudget {
    WorkBudget::discrete("cancel_sheet_in_main_window")
        .allow_draws(3, "GPUI draws the press, the release and the closed sheet")
}

/// A press on *Previous* in the playback bar, which core answers later.
pub fn press_previous() -> WorkBudget {
    WorkBudget::discrete("press_previous")
}

/// A press on a track's *Play* in the release editor, which core answers later.
pub fn play_track_in_editor() -> WorkBudget {
    WorkBudget::discrete("play_track_in_editor")
}

/// Core saying that another track is paused, and where it stands.
pub fn playing_track_changes() -> WorkBudget {
    WorkBudget::discrete("playing_track_changes")
        .allow_draws(2, "GPUI draws the other track and where it stands")
}

/// A press on the artist's name on an album's page, which opens the artist's page.
pub fn open_artist_from_album() -> WorkBudget {
    WorkBudget::discrete("open_artist_from_album").allow_draws(
        8,
        "GPUI draws the press, the release, the empty page, what core answers and Back's title",
    )
}

/// A press on the artist's name in an album's Details, which closes the sheet and opens the
/// artist's page.
pub fn open_artist_from_details() -> WorkBudget {
    WorkBudget::discrete("open_artist_from_details").allow_draws(
        7,
        "GPUI draws the press, the release, the empty page as the sheet closes, what core \
         answers and Back's title",
    )
}

/// The shortcut of *Go to Now Playing*, which opens the playing track's album at its row.
pub fn go_to_now_playing_shortcut() -> WorkBudget {
    WorkBudget::discrete("go_to_now_playing_shortcut").allow_draws(
        11,
        "GPUI draws the key and then each answer: where the album stands in the grid, the \
             page's four reads, and the rows and places the grid reads as it scrolls there",
    )
}

/// Core removing the open album, which closes its page and its sheets, and then refusing the
/// cover change asked for from them.
pub fn cover_change_fails_after_the_page_closed() -> WorkBudget {
    WorkBudget::discrete("cover_change_fails_after_the_page_closed").allow_draws(
        5,
        "GPUI draws the page closing with its sheets, the grid's two answers as the page goes, \
             the refused change and the alert",
    )
}

/// A press on *Use as cover* while an earlier pick's save is unanswered, which sends no change
/// yet and leaves the sheet saving.
pub fn pick_cover_while_an_earlier_pick_saves() -> WorkBudget {
    WorkBudget::discrete("pick_cover_while_an_earlier_pick_saves")
        .allow_draws(3, "GPUI draws the press, the release and the saving sheet")
}

/// A press on the document viewer's *Done*, which closes it and gives back the keys.
pub fn close_document_in_main_window() -> WorkBudget {
    WorkBudget::discrete("close_document_in_main_window")
        .allow_draws(3, "GPUI draws the press, the release and the closed viewer")
}

/// A press on *Search* in the View menu, which gives the search field the keys.
pub fn focus_search_from_view_menu() -> WorkBudget {
    WorkBudget::discrete("focus_search_from_view_menu").allow_draws(
        3,
        "GPUI draws the press, the release that closes the menu and the field taking the keys",
    )
}

/// A press on the search field.
pub fn focus_search_by_click() -> WorkBudget {
    WorkBudget::discrete("focus_search_by_click")
}

/// `letters` typed into the search field, then core answering them.
pub fn search_typed(letters: usize) -> WorkBudget {
    WorkBudget::discrete("search_typed").allow_draws(
        letters + 2,
        "GPUI draws the turn from the pointer to the keys at the first key, each typed \
         letter and the card with core's answer",
    )
}

/// A space typed over the search field's whole text, which hides the results.
pub fn replace_search_with_space() -> WorkBudget {
    WorkBudget::discrete("replace_search_with_space")
}

/// A press in the search's card on no result, which keeps the results.
pub fn click_in_search_results() -> WorkBudget {
    WorkBudget::discrete("click_in_search_results")
}

/// A press on the search field while the card shows, which keeps the results.
pub fn click_search_field_with_results() -> WorkBudget {
    WorkBudget::discrete("click_search_field_with_results")
}

/// A press on an album or a track of the search's results, which opens it in the grid.
pub fn open_search_album() -> WorkBudget {
    WorkBudget::discrete("open_search_album").allow_draws(
        38,
        "the press, core's reads and the album page, within the grid's limit for an opening at \
         60 Hz",
    )
}

/// A press on an artist, composer or work of the search's results, which opens its page.
pub fn open_search_page() -> WorkBudget {
    WorkBudget::discrete("open_search_page").allow_draws(
        6,
        "GPUI draws the turn from the keys to the pointer, the press, the release, the empty \
         page, what core answers and Back's title",
    )
}

/// A Ctrl press on a found track, which picks it.
pub fn pick_search_track() -> WorkBudget {
    WorkBudget::discrete("pick_search_track")
}

/// A Shift press on a found track, which picks the run of tracks up to it.
pub fn extend_search_picks() -> WorkBudget {
    WorkBudget::discrete("extend_search_picks")
        .allow_draws(3, "GPUI draws the press, the release and the run that core reads")
}

/// A right press on a found track, which opens its menu.
pub fn open_search_track_menu() -> WorkBudget {
    WorkBudget::discrete("open_search_track_menu")
        .allow_draws(3, "GPUI draws the press, the release and the menu")
}

/// *Add to queue* in a found track's menu.
pub fn add_search_picks_to_queue() -> WorkBudget {
    WorkBudget::discrete("add_search_picks_to_queue").allow_draws(
        4,
        "GPUI draws the press, the release, the closed menu and the queue's badge with core's \
         answer",
    )
}

/// *OK* in an alert that stands over the search's card or its field.
pub fn close_search_alert() -> WorkBudget {
    WorkBudget::discrete("close_search_alert")
        .allow_draws(3, "GPUI draws the press, the release and the window without the alert")
}

/// A press on *Edit* in the menu bar while the search field has the keys.
pub fn open_edit_menu_over_search() -> WorkBudget {
    WorkBudget::discrete("open_edit_menu_over_search")
        .allow_draws(3, "GPUI draws the press, the release and the menu taking the field's keys")
}

/// A line of the Edit menu, which acts on the search field's text.
pub fn choose_edit_line() -> WorkBudget {
    WorkBudget::discrete("choose_edit_line")
        .allow_draws(3, "GPUI draws the press, the release and the field's change")
}

/// A press or a turn of the wheel outside the search's results, which hides them.
pub fn dismiss_search() -> WorkBudget {
    WorkBudget::discrete("dismiss_search")
}

/// A press outside the search's results and field, which hides the results and takes the
/// keys from the field.
pub fn dismiss_search_from_field() -> WorkBudget {
    WorkBudget::discrete("dismiss_search_from_field").allow_draws(
        3,
        "GPUI draws the press, the release and the window with the card gone and the keys out \
         of the field",
    )
}

/// A press on the search field with the pointer coming back from outside the search's
/// results, which shows them again.
pub fn click_back_into_search() -> WorkBudget {
    WorkBudget::discrete("click_back_into_search").allow_draws(
        3,
        "GPUI draws the pointer's move back to the field, the press and the release",
    )
}

/// Core's answer to a search whose card the person dismissed, which shows nothing.
pub fn answer_dismissed_search() -> WorkBudget {
    WorkBudget::discrete("answer_dismissed_search")
        .allow_draws(0, "the answer is stored, and no card shows it")
}

/// *Close library*, which closes the open library for the welcome screen.
pub fn close_library() -> WorkBudget {
    WorkBudget::discrete("close_library").allow_draws(
        5,
        "GPUI draws the closing screen, its step, the welcome and the welcome's reads",
    )
}

/// A quit, which saves playback, closes the library and closes each window.
pub fn quit() -> WorkBudget {
    WorkBudget::discrete("quit")
        .allow_draws(4, "GPUI draws the closing screen and each step of the close")
}

/// A quit whose library does not close, which the welcome then says.
pub fn quit_that_cannot_close() -> WorkBudget {
    WorkBudget::discrete("quit_that_cannot_close").allow_draws(
        6,
        "The saved playing place, the closing screen, its step, the welcome with its alert and \
         the welcome's two reads",
    )
}

/// The Settings window's close, with the main window open.
pub fn close_settings() -> WorkBudget {
    WorkBudget::discrete("close_settings")
}

/// The pointer coming over a button of the main window, which draws the window.
pub fn hover_main_window_button() -> WorkBudget {
    WorkBudget::discrete("hover_main_window_button")
        .allow_draws(1, "GPUI draws the button as hovered")
        .allow_renders(
            "bae_gpui::menu_bar::GpuiMenuBarContainer",
            0,
            "nothing that the menu bar shows changed",
        )
}

/// Core deciding that this copy is behind, which closes the library, resets it and opens it.
pub fn reset_behind_copy() -> WorkBudget {
    WorkBudget::discrete("reset_behind_copy").allow_draws(
        14,
        "The closing, reset and opening screens with their steps, then each of the library's \
         first answers and the notice",
    )
}

/// Core deciding that this copy is behind while bae quits, and the quit's save failing, which
/// then closes the library, resets it and opens it.
pub fn reset_behind_copy_after_failed_quit() -> WorkBudget {
    WorkBudget::discrete("reset_behind_copy_after_failed_quit").allow_draws(
        16,
        "The alert of the failed save, then the closing, reset and opening screens with their \
         steps, each of the library's first answers and the notice",
    )
}

/// Core deciding that this copy is behind while bae quits, and picking the open library, which
/// cancels the quit, closes the library, resets it and opens it.
pub fn reset_behind_copy_after_cancelled_quit() -> WorkBudget {
    WorkBudget::discrete("reset_behind_copy_after_cancelled_quit").allow_draws(
        16,
        "The closing, reset and opening screens with their steps, then each of the library's \
         first answers and the notice",
    )
}

/// Core deciding that this copy is behind while bae quits, and a switch whose open fails, which
/// cancels the quit, then closes the library, resets it and opens it.
pub fn reset_behind_copy_after_failed_switch() -> WorkBudget {
    WorkBudget::discrete("reset_behind_copy_after_failed_switch").allow_draws(
        18,
        "The other library's opening and failure, then the closing, reset and opening screens \
         with their steps, each of the library's first answers and the notice",
    )
}

/// A switch that cancels a quit from a copy that is behind, which opens the other library.
pub fn switch_over_a_quit_from_a_behind_copy() -> WorkBudget {
    WorkBudget::discrete("switch_over_a_quit_from_a_behind_copy")
        .allow_draws(16, "The other library's opening, then each of its first answers")
}

/// Core deciding that this copy is behind, and the reset failing.
pub fn failed_reset_behind_copy() -> WorkBudget {
    WorkBudget::discrete("failed_reset_behind_copy")
        .allow_draws(4, "The closing, reset and failure screens")
}

/// An answer to the wait for a copy reset that resets nothing.
pub fn copy_reset_after_close() -> WorkBudget {
    WorkBudget::discrete("copy_reset_after_close")
}

/// *Open library folder* in the File menu, which hands the folder to the file manager.
pub fn open_library_folder() -> WorkBudget {
    WorkBudget::discrete("open_library_folder")
}

/// *Open library folder* when the file manager does not show the folder, which opens the alert
/// that says why.
pub fn open_library_folder_refused() -> WorkBudget {
    WorkBudget::discrete("open_library_folder_refused")
        .allow_draws(4, "the press, the release and the alert opening")
}

/// *About bae* in the Help menu, which opens Settings on its About page.
pub fn about_from_help_menu() -> WorkBudget {
    WorkBudget::discrete("about_from_help_menu")
        .allow_draws(4, "The window's first frame and its reads' answers")
}

/// A key that opens a listed library from the welcome.
pub fn open_listed_library_from_welcome() -> WorkBudget {
    WorkBudget::discrete("open_listed_library_from_welcome").allow_draws(
        17,
        "The opening screen, then the library's main window draws again as each of its reads \
         answers",
    )
}

/// A command that opens the sheet that adds a library over the open one.
pub fn add_library_sheet_opens() -> WorkBudget {
    WorkBudget::discrete("add_library_sheet_opens").allow_draws(
        5,
        "GPUI draws the sheet, then the welcome's answers to its reads of the libraries and of \
         what is under way",
    )
}

/// Escape on the sheet that adds a library.
pub fn add_library_sheet_closes() -> WorkBudget {
    WorkBudget::discrete("add_library_sheet_closes")
}

/// A command that the welcome runs, with no library open.
pub fn add_library_from_welcome() -> WorkBudget {
    WorkBudget::discrete("add_library_from_welcome")
        .allow_draws(4, "The step's first frame and its reads' answers")
}

/// *Create* in the sheet's name step, which makes the library and opens it.
pub fn create_library_from_sheet() -> WorkBudget {
    WorkBudget::discrete("create_library_from_sheet").allow_draws(
        17,
        "The create and the open show their steps, then each of the library's first answers",
    )
}
