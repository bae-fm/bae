//! Work limits for people, the person editor and works.

use crate::WorkBudget;

/// A click on a row of the artists or composers list, which picks the person and shows their
/// page beside the list.
pub fn pick_person_in_list(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A click on Back over a picked person's page, which clears the pick.
pub fn clear_person_pick() -> WorkBudget {
    WorkBudget::discrete("go_back_to_artist_list")
}

/// A click on Retry over an artists or composers list whose first read failed.
pub fn retry_person_list() -> WorkBudget {
    WorkBudget::discrete("retry_person_list").allow_draws(
        5,
        "GPUI draws the press, the release, the count, the rows and the rows the list then reads",
    )
}

/// A turn of the wheel over the artists or composers list.
pub fn scroll_person_list() -> WorkBudget {
    WorkBudget::discrete("scroll_person_list")
        .allow_draws(2, "GPUI draws the scrolled rows and then the rows the list reads")
}

/// A drag that makes the window shorter under the artists or composers list, `draws` of them in
/// all.
pub fn resize_person_list(draws: usize) -> WorkBudget {
    WorkBudget::discrete("resize_person_list")
        .allow_draws(draws, "GPUI draws each size and each change of the rows in view")
}

/// Core's answer to the sources that a person's editor asks, which the open menu or pictures
/// sheet then shows.
pub fn person_sources_answer(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(1, "GPUI draws the one answer")
}

/// A press on See all, or on the Back over the whole list: the card fills with the other view,
/// the Back button's title and the list's rows arrive, and a list opened again answers its count
/// too.
pub fn person_see_all(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "GPUI draws the press, the release and each of up to three answers")
}

/// A press on a person's page that opens what it names, or shows the rest of the bio: no read
/// answers it.
pub fn person_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and what the press changed")
}

/// A press on Retry under a section whose first read failed: the list's count and rows answer,
/// and the rows the view then shows answer again.
pub fn person_retry() -> WorkBudget {
    WorkBudget::discrete("person-section-retry").allow_draws(
        6,
        "GPUI draws the press, the release, the cleared failure, the count and the rows twice",
    )
}

/// *Merge…* in the page's menu: the sheet opens and the finder's count and rows answer.
pub fn person_merge_open() -> WorkBudget {
    WorkBudget::discrete("person-merge-open")
        .allow_draws(4, "GPUI draws the press, the release, the count and the rows")
}

/// The `keys` typed into the merge finder's field, whose list's count and rows answer once
/// typing pauses.
pub fn person_merge_find(keys: usize) -> WorkBudget {
    WorkBudget::discrete("person-merge-find")
        .allow_draws(2 * keys + 2, "Two draws for each key, then the count and the rows")
}

/// A key typed into the merge finder's field over what an earlier text answered, which stays
/// until the new text's count and rows answer.
pub fn person_merge_find_again() -> WorkBudget {
    WorkBudget::discrete("person-merge-find-again").allow_draws(
        5,
        "Two draws for the key, one as the pause starts the new search, then the count and the rows",
    )
}

/// A press in the merge sheet that no read answers: a found person, or one of the two names.
pub fn person_merge_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(2, "GPUI draws the press and the release")
}

/// A press on Retry after the merge finder's read failed: the list's count and rows answer.
pub fn person_merge_retry() -> WorkBudget {
    WorkBudget::discrete("person-merge-find-failed").allow_draws(
        5,
        "GPUI draws the press, the release, the cleared failure, the count and the rows",
    )
}

/// The library publishes the page's person with another name, which the page's read of the
/// person and the read of Back's title each answer.
pub fn person_renamed() -> WorkBudget {
    WorkBudget::discrete("person-renamed").allow_draws(2, "GPUI draws each read's answer")
}

/// The library publishes the page's person with another name, or no longer has them, while the
/// merge finder is open.
pub fn person_merge_head(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
}

/// A press on the merge sheet's *Merge…*, which the read of the preview answers.
pub fn person_merge_preview() -> WorkBudget {
    WorkBudget::discrete("person-merge-preview")
        .allow_draws(3, "GPUI draws the press, the release and the preview")
}

/// A press on the merge sheet's *Merge*: the write closes the sheet, and the page's read of its
/// person answers.
pub fn person_merge_commit() -> WorkBudget {
    WorkBudget::discrete("person-merge-commit")
        .allow_draws(4, "GPUI draws the press, the release, the closed sheet and the merged person")
}

/// Rows arrive above the top row of a section of a person's page, or of its whole list: the page
/// keeps the top row in the draw that shows them.
pub fn person_rows_arrive() -> WorkBudget {
    WorkBudget::discrete("person-rows-arrive").allow_draws(2, "GPUI draws the count and the rows")
}

/// The sections and a section's list hear of one more row in a section that shows each of its
/// rows.
pub fn person_section_gains_row() -> WorkBudget {
    WorkBudget::discrete("person-section-gains-row").allow_draws(
        5,
        "GPUI draws the sections' answer, the count, the rows, and the rows the list reads for \
         the one more place in view",
    )
}

/// Rows arrive above the last row that a section of a person's page shows of its list, on top of
/// the page, which moves that row off the page.
pub fn person_row_leaves_preview() -> WorkBudget {
    WorkBudget::discrete("person-row-leaves-preview").allow_draws(
        3,
        "GPUI draws the count, the rows, and the rows the list reads once it keeps no row",
    )
}

/// The sections say that a person no longer has one that the page is scrolled into.
pub fn person_section_leaves() -> WorkBudget {
    WorkBudget::discrete("person-section-leaves").allow_draws(
        2,
        "GPUI draws the sections' answer and the rows that the next section's list reads as \
         they come into view",
    )
}

/// Rows arrive above the top row of a section of a person's page, which moves that row past the
/// rows the page had laid out of the section: the list's answer lays it out and keeps it.
pub fn person_rows_reach_kept_row() -> WorkBudget {
    WorkBudget::discrete("person-rows-reach-kept-row").allow_draws(
        4,
        "GPUI draws the count and the rows, then each of two lists' answers for the positions then \
         on screen",
    )
}

/// One turn of the wheel over a person's page, which brings no new section into view, and after
/// which each of `sections` sections asks for a window of its rows.
pub fn person_scroll(sections: usize) -> WorkBudget {
    WorkBudget::discrete("person-scroll").allow_draws(
        1 + sections,
        "GPUI draws the scroll, and the window of rows that each section asks for",
    )
}

/// A drag of the window's edge over a person's page by `steps` points: each step draws the
/// window once, each of `column_changes` changes of a tile count draws the columns, and each of
/// `answers` reads of the sections for them draws once more.
pub fn person_drag(steps: usize, answers: usize) -> WorkBudget {
    WorkBudget::discrete("person-drag").allow_draws(
        steps + 2 + answers,
        "A resize draws the window once, and a change of the tile count twice more",
    )
}

/// *Edit…* on a person's page: the menu's choice opens the editor, whose text and kept pictures
/// reads answer.
pub fn person_edit_open() -> WorkBudget {
    WorkBudget::discrete("person-edit-open").allow_draws(
        4,
        "GPUI draws the press, the editor it opens, and the answers of the text and the pictures",
    )
}

/// A press in the person editor that no read answers.
pub fn person_edit_press(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and what the press changed")
}

/// A press in the person editor that opens a menu or a sheet, which a read then fills.
pub fn person_edit_read(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, what it opens and the read's answer")
}

/// *Link* in a person's Link sheet: the write closes the sheet and publishes the person's head.
pub fn person_edit_link() -> WorkBudget {
    WorkBudget::discrete("person-edit-link").allow_draws(
        4,
        "GPUI draws the press, the release, the closed sheet and the new record in the editor",
    )
}

/// A write of a person's kept pictures from the editor, after which the pictures' read answers.
pub fn person_edit_picture_write(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(3, "GPUI draws the press, the release and the kept pictures the write changed")
}

/// The picture dialog's file, which the library keeps: the pictures' read answers with it.
pub fn person_edit_picture_kept() -> WorkBudget {
    WorkBudget::discrete("person-edit-picture-kept")
        .allow_draws(1, "GPUI draws the kept pictures with the new one")
}

/// *Save* in the person editor: the write closes the editor and publishes the person's head.
pub fn person_edit_save() -> WorkBudget {
    WorkBudget::discrete("person-edit-save").allow_draws(
        4,
        "GPUI draws the press, the release, the closed editor and the new head on the page",
    )
}

/// Core refusing a save of a person after their editor closed: the window's alert opens.
pub fn person_save_failed() -> WorkBudget {
    WorkBudget::discrete("person-save-failed").allow_draws(1, "GPUI draws the alert")
}

/// A press that opens a work's page in place of the page shown: the card empties, the reads of
/// the work answer together, and the Back button's title in one more.
pub fn work_open(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction).allow_draws(
        5,
        "GPUI draws the press, the release, the empty card, the work and Back's title",
    )
}

/// A press on Retry over a work whose read failed: the card empties, and the work's reads
/// answer together.
pub fn work_retry() -> WorkBudget {
    WorkBudget::discrete("work-retry")
        .allow_draws(4, "GPUI draws the press, the release, the empty card and the work")
}

/// A choice of Credits in a recording's menu, whose popover draws the track's answer.
pub fn work_credits() -> WorkBudget {
    WorkBudget::discrete("work-recording-credits")
        .allow_draws(3, "GPUI draws the press, the release and the Credits")
}

/// A press on Back over a work's page, which shows the page it was opened from and reads its
/// Back button's title.
pub fn work_back() -> WorkBudget {
    WorkBudget::discrete("work-back")
        .allow_draws(4, "GPUI draws the press, the release, the page and Back's title")
}

/// A press on *Retry* in the People page's centred notice of a failed first read: the read
/// answers, and the page's lists take the notice's place.
pub fn retry_first_people_read() -> WorkBudget {
    WorkBudget::discrete("retry_first_people_read").allow_draws(
        5,
        "the Settings window draws the press, the release and the answers, and the app's window \
         draws once",
    )
}

/// A press on *Retry* in Your devices' centred notice of a failed first read: the read answers,
/// and the devices take the notice's place.
pub fn retry_first_devices_read() -> WorkBudget {
    WorkBudget::discrete("retry_first_devices_read")
        .allow_draws(4, "GPUI draws the press, the release and the answers")
}

/// A press on the round picture of a person's page: the lightbox opens, core's read answers, then `images` pictures and thumbnails arrive, each on its own.
pub fn person_lightbox_open(images: usize) -> WorkBudget {
    WorkBudget::discrete("person-lightbox-open").allow_draws(
        images + 4,
        "GPUI draws the press, the release, the lightbox, the answer and each image",
    )
}

/// An arrow key in a person's lightbox: the next picture shows and its image arrives.
pub fn person_lightbox_step() -> WorkBudget {
    WorkBudget::discrete("person-lightbox-step")
        .allow_draws(3, "GPUI draws the key, its release and the picture")
}

/// Escape in a person's lightbox, which closes it.
pub fn person_lightbox_close() -> WorkBudget {
    WorkBudget::discrete("person-lightbox-close")
        .allow_draws(2, "GPUI draws the key and its release")
}
