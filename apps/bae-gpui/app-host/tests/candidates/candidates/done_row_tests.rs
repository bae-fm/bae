use bae_gpui_app_host::import_fixtures::live;
use bae_gpui_bae_kit::{
    BridgeImportedRelease, BridgeInternalFailure, BridgeTriagePlacement, BridgeTriageRow,
    BridgeTriageStateLine,
};
use bae_gpui_import_window::{imported_release, reading_album, ImportCandidateTableLayout};
use bae_gpui_release_editing::ImportReleaseSummary;
use gpui::{px, TestAppContext};

use super::import_rows::{done_from_tags_row, done_imported_row, line, prefilled_row, ImportRows};
use crate::test_strings::english;

fn draws_its_found_row(done: BridgeTriageRow) {
    let strings = english();
    let mut found = done.clone();
    found.placement = BridgeTriagePlacement::Pending;
    found.import_status = None;
    let drawn =
        |row| reading_album(row).map(|album| ImportReleaseSummary::from_album(album, &strings));
    let (drawn_done, drawn_found) = (drawn(&done.reading), drawn(&found.reading));
    assert_eq!(
        drawn_done.as_ref().map(|summary| (&summary.title, &summary.artist)),
        drawn_found.as_ref().map(|summary| (&summary.title, &summary.artist)),
    );
}

mod a_done_row_draws_its_found_row {
    use super::*;

    #[test]
    fn from_a_catalog() {
        draws_its_found_row(done_imported_row());
    }

    #[test]
    fn from_tags() {
        draws_its_found_row(done_from_tags_row());
    }
}

#[test]
fn a_done_row_names_its_release() {
    assert_eq!(
        imported_release(&done_imported_row()),
        Some(&BridgeImportedRelease {
            release_id: "preview-release".into(),
            album_id: "preview-album".into(),
        })
    );
    assert_eq!(imported_release(&prefilled_row()), None);
}

fn failure(detail: &str) -> BridgeTriageStateLine {
    BridgeTriageStateLine::Error { failure: BridgeInternalFailure { detail: detail.into() } }
}

fn reserves_room_for(state: BridgeTriageStateLine) {
    let mut row = done_imported_row();
    let without = ImportCandidateTableLayout::height_for_row(&row);
    row.live = live(line(state));
    assert!(ImportCandidateTableLayout::height_for_row(&row) > without);
}

mod rows_with_status_reserve_room {
    use super::*;

    #[test]
    fn queued_to_upload() {
        reserves_room_for(BridgeTriageStateLine::QueuedToUpload);
    }

    #[test]
    fn with_a_failure() {
        reserves_room_for(failure("Failed to store a lookup result"));
    }
}

/// The arrow of a catalog's record is taller than the title's words, so a row that has it and
/// three lines is taller too, as the import row's board draws it.
#[test]
fn a_three_line_row_is_tall_enough_for_the_record_arrow() {
    let mut row = done_imported_row();
    row.live = live(line(BridgeTriageStateLine::QueuedToUpload));
    assert_eq!(ImportCandidateTableLayout::height_for_row(&row), px(64.));
    row.reading = prefilled_row().reading;
    assert_eq!(ImportCandidateTableLayout::height_for_row(&row), px(60.));
}

/// A folder group's chevron is taller than its name's line, so the group's header is tall enough
/// for the chevron, as the group header's board draws it.
#[test]
fn a_group_header_is_tall_enough_for_its_chevron() {
    assert_eq!(ImportCandidateTableLayout::header_row_height(), px(29.));
}

/// The chain is for the folder's pane, which shows it with Retry; the row says only that bae
/// broke.
#[gpui::test]
async fn internal_failure_line_is_not_the_error_chain(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    let mut row = prefilled_row();
    row.live = live(line(failure("Failed to store a lookup result: disk I/O error")));
    rows.row(row);
    let words = rows.input.painted_words();
    assert!(words.iter().any(|word| word == "Something went wrong."), "{words:?}");
    assert!(!words.iter().any(|word| word.contains("disk I/O")), "{words:?}");
    rows.finish();
}
