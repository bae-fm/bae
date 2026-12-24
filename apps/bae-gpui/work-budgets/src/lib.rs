//! Work limits for GPUI interactions.

/// The visible answer in `image_loading::image_store_tests::concurrent_requests_share_load`.
#[cfg(debug_assertions)]
pub const RETARGETED_COVER_DELIVERY_DRAWS: usize = 1;

#[cfg(debug_assertions)]
mod budgets {
    use std::collections::{BTreeMap, HashMap};

    use bae_gpui_bae_kit_views::view_work_counter::WindowWork;
    use bae_gpui_work_budget_table::DISCRETE_INPUT_DRAWS;

    pub use bae_gpui_work_budget_table::{
        FLIPPED_RESIZE_DRAWS, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS,
        HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS, HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS, PLAYBACK_FILL_DRAWS,
        REDUCED_PLAYBACK_FILL_DRAWS, TICKING_LABEL_FONT_LOSS_DRAWS, TICKING_LABEL_TEXT_DRAWS,
        TICKING_LABEL_WIDTH_DRAWS,
    };

    pub struct WorkBudget {
        interaction: &'static str,
        draws: usize,
        draw_reason: &'static str,
        renders: BTreeMap<&'static str, (usize, &'static str)>,
    }

    impl WorkBudget {
        pub fn discrete(interaction: &'static str) -> Self {
            Self {
                interaction,
                draws: DISCRETE_INPUT_DRAWS,
                draw_reason: "GPUI handles the press and the release",
                renders: BTreeMap::new(),
            }
        }

        pub fn allow_draws(mut self, limit: usize, reason: &'static str) -> Self {
            assert!(!reason.is_empty());
            self.draws = limit;
            self.draw_reason = reason;
            self
        }

        pub fn allow_renders(
            mut self,
            view: &'static str,
            limit: usize,
            reason: &'static str,
        ) -> Self {
            assert!(!reason.is_empty());
            assert!(self.renders.insert(view, (limit, reason)).is_none());
            self
        }

        pub fn check<K: std::fmt::Debug>(
            &self,
            windows: &HashMap<K, WindowWork>,
        ) -> Result<(), String> {
            let draws: usize = windows.values().map(|window| window.draws).sum();
            let mut failures = Vec::new();
            if draws > self.draws {
                failures
                    .push(format!("{draws} draws exceed {} ({})", self.draws, self.draw_reason));
            }
            for (window, work) in windows {
                for (view, instances) in &work.renders {
                    let (limit, reason) = self
                        .renders
                        .get(view)
                        .copied()
                        .unwrap_or((work.draws, "each instance renders once per draw"));
                    let total: usize = instances.values().sum();
                    if total > limit * instances.len()
                        || instances.values().any(|&count| count > limit)
                    {
                        failures.push(format!("{window:?} {view} rendered {instances:?}, limit {limit} per instance ({reason})"));
                    }
                }
                for (view, count) in &work.repeated_renders {
                    failures.push(format!(
                        "{window:?} {view} recorded {count} extra renders within a draw"
                    ));
                }
            }
            if failures.is_empty() {
                Ok(())
            } else {
                Err(format!("{}: {}\n{windows:#?}", self.interaction, failures.join("\n")))
            }
        }
    }
}

#[cfg(debug_assertions)]
pub use budgets::{
    WorkBudget, FLIPPED_RESIZE_DRAWS, GLIDE_AT_120_HZ_DRAWS, GLIDE_AT_60_HZ_DRAWS,
    HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS, HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS, PLAYBACK_FILL_DRAWS,
    REDUCED_PLAYBACK_FILL_DRAWS, TICKING_LABEL_FONT_LOSS_DRAWS, TICKING_LABEL_TEXT_DRAWS,
    TICKING_LABEL_WIDTH_DRAWS,
};

#[cfg(debug_assertions)]
pub use bae_gpui_work_budget_table::{
    REUSED_FILE_SLOT_GLIDE_AT_120_HZ_DRAWS, REUSED_FILE_SLOT_GLIDE_AT_60_HZ_DRAWS,
};

#[cfg(debug_assertions)]
pub fn activity_bar_glide_at_60_hz() -> WorkBudget {
    WorkBudget::discrete("activity_bar_glides_at_60_hz")
        .allow_draws(GLIDE_AT_60_HZ_DRAWS, "A quarter-second glide includes its endpoints")
}

#[cfg(debug_assertions)]
pub fn activity_bar_glide_at_120_hz() -> WorkBudget {
    WorkBudget::discrete("activity_bar_glides_at_120_hz")
        .allow_draws(GLIDE_AT_120_HZ_DRAWS, "A quarter-second glide includes its endpoints")
}

/// One value core pushes while the Activity button or its panel shows.
#[cfg(debug_assertions)]
pub fn activity_push(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "One draw shows the value")
}

/// A press on a control, a track's row or a menu line of the album page: GPUI draws the press and
/// the release, then each answer the window shows once.
#[cfg(debug_assertions)]
pub fn album_page_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// A press on a control, a menu line or an alert's answer of the album page in the library's
/// grid, after which the window shows each of `answers`.
#[cfg(debug_assertions)]
pub fn album_page_in_grid(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        3 + answers,
        "GPUI draws the focus moving on the press, then the release, what the press changes and \
         each answer",
    )
}

/// A press on the album's ⋯ in the library's grid, which opens its menu.
#[cfg(debug_assertions)]
pub fn album_options_open() -> WorkBudget {
    WorkBudget::discrete("Open the album's options").allow_draws(
        4,
        "GPUI draws the focus moving on the press, then the release, the menu and the menu \
         taking the focus",
    )
}

/// A press that opens a sheet or the lightbox over the album page in the library's grid, whose
/// reads answer `answers` times.
#[cfg(debug_assertions)]
pub fn album_page_sheet(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        4 + answers,
        "GPUI draws the focus moving on the press, then the release, the sheet, the sheet taking \
         the focus and each answer",
    )
}

/// The work limit of a press that opens a detail on the grid's spring, or moves the open one
/// to another card, at 60 Hz.
#[cfg(debug_assertions)]
pub fn spring_opening_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(38, "the press, core's place and a draw on each frame of the spring")
}

/// The work limit of a press that closes a detail on the spring, at 60 Hz.
#[cfg(debug_assertions)]
pub fn spring_closing_budget(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(34, "the press and a draw on each frame of the spring")
}

/// A press on a card that opens the album page on the grid's spring, below its row or in place
/// of one open in another row, in a window that shows 60 frames a second.
#[cfg(debug_assertions)]
pub fn album_page_opening_at_60_hz() -> WorkBudget {
    spring_opening_budget("Move the album page on the spring")
}

/// As [`album_page_opening_at_60_hz`], in a window that shows 120 frames a second.
#[cfg(debug_assertions)]
pub fn album_page_opening_at_120_hz() -> WorkBudget {
    album_page_spring(69)
}

/// A press on the open album's card, which closes its page on the grid's spring, in a window
/// that shows 60 frames a second.
#[cfg(debug_assertions)]
pub fn album_page_closing_at_60_hz() -> WorkBudget {
    spring_closing_budget("Move the album page on the spring")
}

/// As [`album_page_closing_at_60_hz`], in a window that shows 120 frames a second.
#[cfg(debug_assertions)]
pub fn album_page_closing_at_120_hz() -> WorkBudget {
    album_page_spring(65)
}

#[cfg(debug_assertions)]
fn album_page_spring(draws: usize) -> WorkBudget {
    WorkBudget::discrete("Move the album page on the spring")
        .allow_draws(draws, "the press, core's answers and a draw on each frame of the spring")
}

/// A press on the card beside the open one, whose page of the same height takes the open
/// page's place without motion.
#[cfg(debug_assertions)]
pub fn album_page_replaced() -> WorkBudget {
    WorkBudget::discrete("Replace the album page in its row").allow_draws(
        7,
        "the press's four draws, core's place of the new page's card, the list's rows and the \
         new page once it has read what it shows",
    )
}

/// A press, a choice or a Return in the release's fields that sends a change, which the form
/// answers once.
#[cfg(debug_assertions)]
pub fn release_field_change(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the form's answer")
}

/// A click on a row of the artists or composers list, which picks the person and shows their
/// page beside the list.
#[cfg(debug_assertions)]
pub fn pick_person_in_list(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A click on Back over a picked person's page, which clears the pick.
#[cfg(debug_assertions)]
pub fn clear_person_pick() -> WorkBudget {
    WorkBudget::discrete("go_back_to_artist_list")
}

/// A click on Retry over an artists or composers list whose first read failed.
#[cfg(debug_assertions)]
pub fn retry_person_list() -> WorkBudget {
    WorkBudget::discrete("retry_person_list").allow_draws(
        5,
        "GPUI draws the press, the release, the count, the rows and the rows the list then reads",
    )
}

/// A turn of the wheel over the artists or composers list.
#[cfg(debug_assertions)]
pub fn scroll_person_list() -> WorkBudget {
    WorkBudget::discrete("scroll_person_list")
        .allow_draws(2, "GPUI draws the scrolled rows and then the rows the list reads")
}

/// A drag that makes the window shorter under the artists or composers list, `draws` of them in
/// all.
#[cfg(debug_assertions)]
pub fn resize_person_list(draws: usize) -> WorkBudget {
    WorkBudget::discrete("resize_person_list")
        .allow_draws(draws, "GPUI draws each size and each change of the rows in view")
}

/// A press on See all, or on the Back over the whole list: the card fills with the other view,
/// the Back button's title and the list's rows arrive, and a list opened again answers its count
/// too.
#[cfg(debug_assertions)]
pub fn person_see_all(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the press, the release and each of up to three answers")
}

/// A press on a person's page that opens what it names, or shows the rest of the bio: no read
/// answers it.
#[cfg(debug_assertions)]
pub fn person_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and what the press changed")
}

/// Core connecting a new cloud home's storage, which fades the setup sheet to the restore code.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_connected() -> WorkBudget {
    WorkBudget::discrete("Core connects the cloud home").allow_draws(
        3,
        "GPUI draws the storage the library records, its sync status and the restore code's screen",
    )
}

/// Core answering with the restore code that the setup sheet waits for.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_restore_code() -> WorkBudget {
    WorkBudget::discrete("Core answers with the restore code")
        .allow_draws(1, "GPUI draws the code once")
}

/// Core answering a sign-in from the setup sheet, which then reads the folders.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_signed_in() -> WorkBudget {
    WorkBudget::discrete("Core answers the sign-in")
        .allow_draws(2, "GPUI draws the reading of the folders and then the folders")
}

/// Core answering the setup sheet's read of the folders or its making of one.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_folders() -> WorkBudget {
    WorkBudget::discrete("Core answers with the folders")
        .allow_draws(1, "GPUI draws the folders once")
}

/// Core ending a cancelled setup, which brings the step's fields back.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_cancelled() -> WorkBudget {
    WorkBudget::discrete("Core ends the cancelled setup").allow_draws(1, "GPUI draws the form once")
}

/// An answer that core gives after the setup sheet closed.
#[cfg(debug_assertions)]
pub fn cloud_home_setup_late_answer() -> WorkBudget {
    WorkBudget::discrete("Core answers a closed setup sheet")
        .allow_draws(0, "the closed sheet has no view to draw")
}

/// A press on Retry under a section whose first read failed: the list's count and rows answer,
/// and the rows the view then shows answer again.
#[cfg(debug_assertions)]
pub fn person_retry() -> WorkBudget {
    WorkBudget::discrete("person-section-retry").allow_draws(
        6,
        "GPUI draws the press, the release, the cleared failure, the count and the rows twice",
    )
}

/// *Merge…* in the page's menu: the sheet opens and the finder's count and rows answer.
#[cfg(debug_assertions)]
pub fn person_merge_open() -> WorkBudget {
    WorkBudget::discrete("person-merge-open")
        .allow_draws(4, "GPUI draws the press, the release, the count and the rows")
}

/// The `keys` typed into the merge finder's field, whose list's count and rows answer once
/// typing pauses.
#[cfg(debug_assertions)]
pub fn person_merge_find(keys: usize) -> WorkBudget {
    WorkBudget::discrete("person-merge-find")
        .allow_draws(2 * keys + 2, "Two draws for each key, then the count and the rows")
}

/// A press in the merge sheet that no read answers: a found person, or one of the two names.
#[cfg(debug_assertions)]
pub fn person_merge_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(2, "GPUI draws the press and the release")
}

/// A press on Retry after the merge finder's read failed: the list's count and rows answer.
#[cfg(debug_assertions)]
pub fn person_merge_retry() -> WorkBudget {
    WorkBudget::discrete("person-merge-find-failed").allow_draws(
        5,
        "GPUI draws the press, the release, the cleared failure, the count and the rows",
    )
}

/// A press on the merge sheet's *Merge…*, which the read of the preview answers.
#[cfg(debug_assertions)]
pub fn person_merge_preview() -> WorkBudget {
    WorkBudget::discrete("person-merge-preview")
        .allow_draws(3, "GPUI draws the press, the release and the preview")
}

/// A press on the merge sheet's *Merge*: the write closes the sheet, and the page's read of its
/// person answers.
#[cfg(debug_assertions)]
pub fn person_merge_commit() -> WorkBudget {
    WorkBudget::discrete("person-merge-commit")
        .allow_draws(4, "GPUI draws the press, the release, the closed sheet and the merged person")
}

/// One turn of the wheel over a person's page, which brings no new section into view.
#[cfg(debug_assertions)]
pub fn person_scroll() -> WorkBudget {
    WorkBudget::discrete("person-scroll")
        .allow_draws(2, "GPUI draws the scroll, and the window of rows it asks for")
}

/// A drag of the window's edge over a person's page by `steps` points: each step draws the
/// window once, each of `column_changes` changes of a tile count draws the columns, and each of
/// `answers` reads of the sections for them draws once more.
#[cfg(debug_assertions)]
pub fn person_drag(steps: usize, answers: usize) -> WorkBudget {
    WorkBudget::discrete("person-drag").allow_draws(
        steps + 2 + answers,
        "A resize draws the window once, and a change of the tile count twice more",
    )
}

/// *Edit…* on a person's page: the menu's choice opens the editor, whose text and kept pictures
/// reads answer.
#[cfg(debug_assertions)]
pub fn person_edit_open() -> WorkBudget {
    WorkBudget::discrete("person-edit-open").allow_draws(
        4,
        "GPUI draws the press, the editor it opens, and the answers of the text and the pictures",
    )
}

/// A press in the person editor that no read answers.
#[cfg(debug_assertions)]
pub fn person_edit_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and what the press changed")
}

/// A press in the person editor that opens a menu or a sheet, which a read then fills.
#[cfg(debug_assertions)]
pub fn person_edit_read(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, what it opens and the read's answer")
}

/// *Link* in a person's Link sheet: the write closes the sheet and publishes the person's head.
#[cfg(debug_assertions)]
pub fn person_edit_link() -> WorkBudget {
    WorkBudget::discrete("person-edit-link").allow_draws(
        4,
        "GPUI draws the press, the release, the closed sheet and the new record in the editor",
    )
}

/// *Save* in the person editor: the write closes the editor and publishes the person's head.
#[cfg(debug_assertions)]
pub fn person_edit_save() -> WorkBudget {
    WorkBudget::discrete("person-edit-save").allow_draws(
        4,
        "GPUI draws the press, the release, the closed editor and the new head on the page",
    )
}

/// A press on History's choice of whose plays, which opens its menu.
#[cfg(debug_assertions)]
pub fn history_press() -> WorkBudget {
    WorkBudget::discrete("history_press").allow_draws(2, "GPUI draws the press and the release")
}

/// A Ctrl-click that picks a play, which then shows as picked.
#[cfg(debug_assertions)]
pub fn history_pick() -> WorkBudget {
    WorkBudget::discrete("history_pick")
        .allow_draws(3, "GPUI draws the press, the release and the picked row")
}

/// A press on a person in History's choice, whose menu closes over the rows.
#[cfg(debug_assertions)]
pub fn history_choice() -> WorkBudget {
    WorkBudget::discrete("history_choice").allow_draws(
        5,
        "GPUI draws the press, the release, the row the closed menu leaves under the pointer, \
         the new count and the new plays",
    )
}

/// The plays of the last person chosen arriving under History's page.
#[cfg(debug_assertions)]
pub fn history_chosen_answers() -> WorkBudget {
    WorkBudget::discrete("history_chosen_answers").allow_draws(
        3,
        "GPUI draws the new count, the new plays and the row that appears under the pointer",
    )
}

/// The device moving to another time zone under History's page.
#[cfg(debug_assertions)]
pub fn history_zone() -> WorkBudget {
    WorkBudget::discrete("history_zone")
        .allow_draws(1, "The page words its headings and its rows' times again")
}

/// A press on History's Retry, whose plays appear where the button was.
#[cfg(debug_assertions)]
pub fn history_retry() -> WorkBudget {
    WorkBudget::discrete("history_retry").allow_draws(
        5,
        "GPUI draws the press, the release, the count, the plays and the row that appears \
         under the pointer",
    )
}

/// A right press on a play, whose menu opens over the rows.
#[cfg(debug_assertions)]
pub fn history_menu_open() -> WorkBudget {
    WorkBudget::discrete("history_menu_open").allow_draws(
        3,
        "GPUI draws the press, the release and the row that the menu takes the hover from",
    )
}

/// A press on a line of a play's menu, or of History's choice while the new plays have not
/// arrived, which closes over the rows.
#[cfg(debug_assertions)]
pub fn history_menu_line() -> WorkBudget {
    WorkBudget::discrete("history_menu_line").allow_draws(
        3,
        "GPUI draws the press, the release and the row the closed menu leaves under the pointer",
    )
}

/// Two presses on a play, which open its album.
#[cfg(debug_assertions)]
pub fn history_double_click() -> WorkBudget {
    WorkBudget::discrete("history_double_click")
        .allow_draws(4, "GPUI draws each of the two presses and releases")
}

/// A press on a tab of the side pane, whose content replaces the last tab's once core has given
/// its `answers`.
#[cfg(debug_assertions)]
pub fn side_pane_tab(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each answer")
}

/// A press on the side pane's Close, which takes the pane off the window.
#[cfg(debug_assertions)]
pub fn side_pane_close() -> WorkBudget {
    WorkBudget::discrete("side_pane_close")
        .allow_draws(3, "GPUI draws the press, the release and the window without the pane")
}

/// The window bar's *Queue* button putting the side pane on the window or taking it off, which
/// core answers with `answers` values that each show apart.
#[cfg(debug_assertions)]
pub fn side_pane_queue_button(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(1 + answers, "GPUI draws the changed window and each of core's answers")
}

/// A press on the queue's card or its Play and Pause, which core answers with `answers` values.
#[cfg(debug_assertions)]
pub fn side_pane_card_press(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each of core's answers")
}

/// Core's answers to reads whose tab the person has left.
#[cfg(debug_assertions)]
pub fn side_pane_left_tab_answers() -> WorkBudget {
    WorkBudget::discrete("side_pane_left_tab_answers")
        .allow_draws(0, "Nothing on screen shows what a left tab read")
}

/// Core's answer that puts a heart on a queued track in the side pane.
#[cfg(debug_assertions)]
pub fn side_pane_queue_heart() -> WorkBudget {
    WorkBudget::discrete("side_pane_queue_heart").allow_draws(1, "one draw for core's answer")
}

/// A play arriving in core's history while the side pane shows the queue.
#[cfg(debug_assertions)]
pub fn side_pane_history_change() -> WorkBudget {
    WorkBudget::discrete("side_pane_history_change")
        .allow_draws(0, "The queue shows nothing of history")
}

/// Local midnight passing under History's page.
#[cfg(debug_assertions)]
pub fn history_midnight() -> WorkBudget {
    WorkBudget::discrete("history_midnight").allow_draws(1, "The page words its day headings again")
}

/// A drag that shortens History's window by `draws` steps and changes of the rows in view.
#[cfg(debug_assertions)]
pub fn resize_history(draws: usize) -> WorkBudget {
    WorkBudget::discrete("resize_history")
        .allow_draws(draws, "GPUI draws each size and each change of the rows in view")
}

/// A press that opens a work's page in place of the page shown: the card empties, the reads of
/// the work answer together, and the Back button's title in one more.
#[cfg(debug_assertions)]
pub fn work_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "GPUI draws the press, the release, the empty card, the work and Back's title",
    )
}

/// A press on Retry over a work whose read failed: the card empties, and the work's reads
/// answer together.
#[cfg(debug_assertions)]
pub fn work_retry() -> WorkBudget {
    WorkBudget::discrete("work-retry")
        .allow_draws(4, "GPUI draws the press, the release, the empty card and the work")
}

/// A choice of Credits in a recording's menu, whose popover draws the track's answer.
#[cfg(debug_assertions)]
pub fn work_credits() -> WorkBudget {
    WorkBudget::discrete("work-recording-credits")
        .allow_draws(3, "GPUI draws the press, the release and the Credits")
}

/// A press on Back over a work's page, which shows the page it was opened from and reads its
/// Back button's title.
#[cfg(debug_assertions)]
pub fn work_back() -> WorkBudget {
    WorkBudget::discrete("work-back")
        .allow_draws(4, "GPUI draws the press, the release, the page and Back's title")
}

/// A press on a tile of the pictures sheet: the viewer's picture and flag arrive in one answer,
/// and a source's picture in one more.
#[cfg(debug_assertions)]
pub fn picture_pick(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the flag and the picture")
}

/// A press on Use as main, whose write changes the kept pictures and the picked picture.
#[cfg(debug_assertions)]
pub fn picture_main(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the pictures and the picked picture")
}

/// A run that arrives in the view that draws it, with no input.
#[cfg(debug_assertions)]
pub fn run_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the answer")
}

/// A turn of the wheel over the results of a typed search.
#[cfg(debug_assertions)]
pub fn scroll_search_results(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the scrolled lines")
}

/// A press on a button of the pictures sheet, whose write or dialog answers once.
#[cfg(debug_assertions)]
pub fn picture_action(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the answer")
}

/// What one read of a pressing hands to its row: a step, or how the read ended.
#[cfg(debug_assertions)]
pub fn pressing_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// An input on the queue or the now playing bar, which core answers with `answers` values that
/// each show apart.
#[cfg(debug_assertions)]
pub fn answered_input(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(2 + answers, "GPUI draws the press, the release and each of core's answers")
}

/// One addition to the queue, from the badge's first frame until it has gone.
#[cfg(debug_assertions)]
pub fn queue_add_badge_at_60_hz() -> WorkBudget {
    WorkBudget::discrete("queue_add_badge_at_60_hz").allow_draws(
        29,
        "the badge pops up and goes in a fifth of a second each, and stands between",
    )
}

/// [`queue_add_badge_at_60_hz`] on a display that draws twice as often.
#[cfg(debug_assertions)]
pub fn queue_add_badge_at_120_hz() -> WorkBudget {
    WorkBudget::discrete("queue_add_badge_at_120_hz").allow_draws(
        53,
        "the badge pops up and goes in a fifth of a second each, and stands between",
    )
}

/// A press on Details, which opens the sheet and whose read answers once.
#[cfg(debug_assertions)]
pub fn release_details_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the release's answer")
}

/// A press in an artist field's dropdown, whose edit the form answers once.
#[cfg(debug_assertions)]
pub fn credits_edit(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the form's answer")
}

/// A press that picks the release's album, whose menu or search closes and whose change the form
/// answers once.
#[cfg(debug_assertions)]
pub fn album_pick(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the closing menu and the form's answer")
}

/// A press on a playlist's row, whose page's head and entries each arrive in an answer.
#[cfg(debug_assertions)]
pub fn playlist_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the head and the entries")
}

/// A press that sends a playlist's write or play, which core answers once.
#[cfg(debug_assertions)]
pub fn playlist_command(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and core's answer")
}

/// A press on an entry's Remove from playlist, after which core answers and the page's entries
/// arrive without it.
#[cfg(debug_assertions)]
pub fn playlist_remove(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, core's answer and the entries")
}

/// A press on the New playlist sheet's Create, after which the new playlist's page opens.
#[cfg(debug_assertions)]
pub fn playlist_create(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the press, the release, the new id, the head and the entries")
}

/// Two presses on an entry, then the answer to the play they ask for.
#[cfg(debug_assertions)]
pub fn playlist_entry_play(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws two presses, their releases and core's answer")
}

/// A press that takes hold of an entry or of tracks, and two moves of the pointer that drag them
/// over a playlist's page or list.
#[cfg(debug_assertions)]
pub fn playlist_drag(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press and each move of the pointer")
}

/// The release of a drag over a playlist, after which core answers `answers` times.
#[cfg(debug_assertions)]
pub fn playlist_drop(interaction: &'static str, answers: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        2 + answers,
        "GPUI draws the release, the drag's end and each of core's answers",
    )
}

/// One move of the pointer during a drag of a playlist's entry.
#[cfg(debug_assertions)]
pub fn playlist_drag_step() -> WorkBudget {
    WorkBudget::discrete("Move the pointer a pixel")
        .allow_draws(1, "GPUI draws the move of the pointer")
}

/// A drag of the window's side edge that narrows a playlist's page in `steps` sizes.
#[cfg(debug_assertions)]
pub fn playlist_resize(steps: usize) -> WorkBudget {
    WorkBudget::discrete("Narrow a playlist's page").allow_draws(steps, "GPUI draws each size once")
}

/// A press on Edit playlist… in a page's menu, which closes and asks for the sheet.
#[cfg(debug_assertions)]
pub fn playlist_edit(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet asked for")
}

/// An arrow in the cover sheet: the gallery's answer and the preview's picture each arrive.
#[cfg(debug_assertions)]
pub fn cover_browse(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the key, its release, the gallery and the picture")
}

/// An arrow that scrolls the cover sheet's list, after which `pictures` pictures arrive, each
/// on its own.
#[cfg(debug_assertions)]
pub fn cover_step(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(pictures + 3, "GPUI draws the key, its release, the gallery and each picture")
}

/// A press on Retry after the sheet's first read failed, which shows `pictures` pictures: each
/// one's tile and the preview's arrive.
#[cfg(debug_assertions)]
pub fn cover_retry(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        pictures + 4,
        "GPUI draws the press, the release, the gallery and each picture",
    )
}

/// A press that saves the picture in view, whose answer closes the sheet.
#[cfg(debug_assertions)]
pub fn cover_save(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the key, its release and the save's answer")
}

/// A press that opens the cover sheet's lightbox, for which `images` pictures and thumbnails
/// arrive, each on its own.
#[cfg(debug_assertions)]
pub fn cover_lightbox_open(interaction: &'static str, images: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        images + 4,
        "GPUI draws the press, the release, the lightbox, each image and the picture's text",
    )
}

/// Two presses in a row on a tile, which open the lightbox, for which `images` pictures and
/// thumbnails arrive.
#[cfg(debug_assertions)]
pub fn cover_lightbox_double_press(interaction: &'static str, images: usize) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        images + 5,
        "GPUI draws the two presses and releases, the lightbox and each image",
    )
}

/// Two presses in a row on a tile that is off, which change nothing.
#[cfg(debug_assertions)]
pub fn cover_off_double_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(4, "GPUI draws the two presses and releases")
}

/// A press that closes the cover sheet's lightbox.
#[cfg(debug_assertions)]
pub fn cover_lightbox_close(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet again")
}

/// A new version of the picture in the cover sheet's lightbox, which reaches the lightbox, the
/// preview and the tile.
#[cfg(debug_assertions)]
pub fn cover_lightbox_update(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the gallery, then each new image as it arrives")
}

/// A drag that selects text in the cover sheet's lightbox.
#[cfg(debug_assertions)]
pub fn cover_lightbox_select(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the drag and the release")
}

/// A press on a button of an import's banners, or on a line of the menu it opens.
#[cfg(debug_assertions)]
pub fn import_banner_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A press on a button of the cover sheet that writes nothing to wait for.
#[cfg(debug_assertions)]
pub fn cover_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the answer")
}

/// A scroll of the cover sheet's list that brings `pictures` tiles into view, each of whose
/// pictures arrives on its own.
#[cfg(debug_assertions)]
pub fn cover_scroll(interaction: &'static str, pictures: usize) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(pictures + 2, "GPUI draws the wheel, then each picture as it arrives")
}

/// A press on a watched folder's line in the import list's menu, which opens the folder's lines.
#[cfg(debug_assertions)]
pub fn import_folder_lines(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the folder's lines")
}

/// What one read of the Storage sheet, or a push of its chip's progress, hands to the sheet.
#[cfg(debug_assertions)]
pub fn storage_sheet_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// A press on the Storage sheet that opens a sheet over it, which GPUI draws once more.
#[cfg(debug_assertions)]
pub fn storage_sheet_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the sheet it opens")
}

/// A new share of a running import, which its row's bar shows.
#[cfg(debug_assertions)]
pub fn import_step_line() -> WorkBudget {
    WorkBudget::discrete("A step of an import").allow_draws(1, "GPUI draws the new share once")
}

/// A press on a folder group's header of the import list, a right click on one of its rows, or a
/// line of the menu that the click opens.
#[cfg(debug_assertions)]
pub fn import_list_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A change to the folders of the import list, which its count and its rows each answer. A
/// change that moves the rows in view, or how many fit, is read a second time for them, and one
/// that moves the release on top is answered with where that release sits now.
#[cfg(debug_assertions)]
pub fn import_list_delivery() -> WorkBudget {
    WorkBudget::discrete("import_list_delivery").allow_draws(
        4,
        "GPUI draws the new count, the new rows, the release on top back in its place and the \
         rows read for the rows then in view",
    )
}

/// A press or a key that picks rows of the import list.
#[cfg(debug_assertions)]
pub fn import_list_selection(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the rows picked")
}

/// A Shift-click on a row of the import list, whose rows core reads before any shows as picked.
#[cfg(debug_assertions)]
pub fn import_list_range(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the focus it moves and core's range")
}

/// A press on *Add Discogs key…* in the import list's empty state.
#[cfg(debug_assertions)]
pub fn import_list_add_discogs_key() -> WorkBudget {
    WorkBudget::discrete("add a Discogs key")
        .allow_draws(3, "GPUI draws the press, the release and the focus it moves")
}

/// A press on *Import folder…* or *Add a folder…*, which asks for the folder picker.
#[cfg(debug_assertions)]
pub fn import_list_add_folder() -> WorkBudget {
    WorkBudget::discrete("add a folder")
        .allow_draws(3, "GPUI draws the press, the release and the focus it moves")
}

/// A press on a tab of the import list.
#[cfg(debug_assertions)]
pub fn import_list_tab(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "GPUI draws the press, the release, the list starting to read the tab, the tab's rows and \
         the rows read for the rows then in view",
    )
}

/// A press that asks for another view of the import list: a line of its menu, which picks an
/// order or an entry of Found's filter or folds every group, or a group's header.
#[cfg(debug_assertions)]
pub fn import_list_view_change(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        7,
        "GPUI draws the press, the release, the choice, the list starting to read the view, the \
         view's rows, their count and place, and the rows read for the rows then in view",
    )
}

/// A character typed into the import list's filter.
#[cfg(debug_assertions)]
pub fn import_list_typing(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        6,
        "GPUI draws the key, the character in the field, the list starting to read the text, the \
         text's rows, their count and place, and the rows read for the rows then in view",
    )
}

/// A turn of the wheel over the import list that leaves the same rows in view.
#[cfg(debug_assertions)]
pub fn import_list_scroll() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll").allow_draws(1, "GPUI draws the scrolled rows")
}

/// A turn of the wheel while the import list reads another view, and the rows that land after it.
#[cfg(debug_assertions)]
pub fn import_list_scroll_ahead_of_rows() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll_ahead_of_rows").allow_draws(
        6,
        "GPUI draws the scrolled rows, the view's count and rows, the list under that view, the \
         rows read for the rows then in view, the release on top back in its place and the rows \
         read there",
    )
}

/// A turn of the wheel that brings rows of the import list into view, which the list then reads.
#[cfg(debug_assertions)]
pub fn import_list_scroll_to_new_rows() -> WorkBudget {
    WorkBudget::discrete("import_list_scroll_to_new_rows")
        .allow_draws(2, "GPUI draws the scrolled rows and then the rows the list reads")
}

/// A move of the import split's divider.
#[cfg(debug_assertions)]
pub fn import_split_drag() -> WorkBudget {
    WorkBudget::discrete("import_split_drag").allow_draws(1, "GPUI draws the moved divider")
}

/// A change of the width of the window the import split is in.
#[cfg(debug_assertions)]
pub fn import_split_resize() -> WorkBudget {
    WorkBudget::discrete("import_split_resize").allow_draws(1, "GPUI draws the new size")
}
