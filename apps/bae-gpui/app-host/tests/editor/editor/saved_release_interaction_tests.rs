//! What a person does in a saved release's editor: the sheet, its commands and its search.

use std::time::Duration;

use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeCatalog, BridgeCatalogApplyStep, BridgeDiscogsDetail, BridgeError,
    BridgeErrorCategory, BridgeReleaseRecord, BridgeSearchQuery, BridgeSheetBindingOffer,
    BridgeTrackTableRun, BridgeValidationReason,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::{
    FakePeopleFixtures, FakeReleaseEdit, FakeReleaseEditSnapshot, ReleaseEditPart,
};
use bae_gpui_test_support::logged;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, Modifiers, Pixels, Point, TestAppContext};

use super::{
    album_fixtures::untitled,
    host::change_album_people,
    release_editor_interaction_tests_pressing::{menu_line, stepper_up},
    release_table_fixtures::{change_track, one_side, track_row},
    saved_release_stage::{
        changed, error_line, reason_line, saved, Fixtures, SavedEditor, Shown, ALBUM, ALERT_CANCEL,
        ALERT_SAVE, CANCEL, RELEASE, SAVE,
    },
    sheet_caption_part::{container, offer, one_line_sheet},
};
use bae_gpui_app_host::credit_fixtures::{catalogs_find, field_of, library_finds, picked, typed};
use bae_gpui_app_host::{editor_fixtures::owe_search_reads, list_parts::counted};

pub(super) const SEARCH: &str = "release-editor-identify-search";
pub(super) const ROW: &str = "pressing:MusicBrainz:hr-1042-mb";

/// The saved release with one catalog record linked.
fn linked_form() -> FakeReleaseEditSnapshot {
    let mut linked = form();
    let record = BridgeReleaseRecord {
        catalog: BridgeCatalog::MusicBrainz,
        url: "https://example.com/release".parse().expect("a valid address"),
    };
    linked.head.as_mut().expect("a saved release has a head").records = Some(vec![record]);
    linked
}

fn form() -> FakeReleaseEditSnapshot {
    saved(one_side(vec![track_row(1)]))
}

/// The sheet over a form that any change makes differ from the saved release.
async fn open() -> SavedEditor {
    SavedEditor::open(form(), changed).await
}

#[gpui::test]
async fn opens_edit_release(_cx: &mut TestAppContext) {
    let mut credited = form();
    credited.album_artists = field_of(&[typed("Guest One")]);
    let mut editor = SavedEditor::open(credited, changed).await;
    assert!(editor.is_open());
    assert_eq!(editor.calls("open_release_edit"), [RELEASE]);
    assert!(editor.window.shows("album-title") && editor.window.shows(SAVE));
    // The album's title stands under the sheet's heading.
    let texts = editor.window.input.painted_texts();
    let heading = texts.iter().position(|(text, _)| text == "Edit release");
    let heading = heading.expect("the sheet has its heading");
    let ((_, heading_at), (name, name_at)) = (&texts[heading], &texts[heading + 1]);
    assert_eq!(name, "Harbor Songs", "{texts:?}");
    assert!(
        name_at.top() >= heading_at.bottom() && name_at.left() == heading_at.left(),
        "{texts:?}"
    );
    assert!(editor.field_reads("Northern Sound") && editor.paints("Guest One"));
    editor.finish();
}

#[gpui::test]
async fn closes_edit_release(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press("Close", "release-edit-close");
    assert!(!editor.is_open());
    assert_eq!(editor.calls("save_release_edit"), Vec::<String>::new());
    editor.finish();
}

#[gpui::test]
async fn escape_closes_edit_release(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.window.input("Press Escape", |input| input.shortcut("escape"));
    assert!(!editor.is_open());
    editor.finish();
}

#[gpui::test]
async fn cancels_release_edits(_cx: &mut TestAppContext) {
    // No track rows, so that the release's artist field is the one artist field.
    let mut credited = saved(one_side(Vec::new()));
    credited.album_artists =
        field_of(&[typed("Guest One"), typed("Guest Two"), typed("Guest Three")]);
    let mut editor = SavedEditor::open(credited, |before, edit| match edit {
        FakeReleaseEdit::Change(change @ ReleaseFormChange::AlbumPeople(_)) => {
            let mut after = changed(before, edit)?;
            change_album_people(&mut after, change);
            after.changed_parts = [ReleaseEditPart::AlbumArtists].into();
            Ok(after)
        }
        _ => changed(before, edit),
    })
    .await;
    editor.retitle("Edited title");
    editor.leave_title();
    editor.press_answering("Open the artist field", "album-artist-field", 1);
    editor.press_answering("Remove a release artist", "people-credit-2-remove", 2);
    assert!(!editor.paints("Guest Three"));
    editor.window.input("Close the artist field", |input| input.shortcut("escape"));
    editor.press_answering("Cancel", CANCEL, 3);
    assert_eq!(editor.calls("open_release_edit"), [RELEASE, RELEASE]);
    assert!(editor.field_reads("Northern Sound") && editor.paints("Guest Three"));
    assert!(editor.calls("save_release_edit").is_empty());
    // Nothing differs any more, so Cancel is off.
    editor.window.input.click(CANCEL);
    editor.window.app.settle().unwrap();
    assert_eq!(editor.calls("open_release_edit"), [RELEASE, RELEASE]);
    editor.finish();
}

#[gpui::test]
async fn cancels_dropping_track_data(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|_, _| Err(track_data_lost()))
    })
    .await;
    editor.retitle("Kept title");
    editor.press_answering("Save", SAVE, 2);
    editor.press("Keep the tracks", ALERT_CANCEL);
    assert!(!editor.window.shows(ALERT_SAVE));
    assert_eq!(editor.calls("save_release_edit"), [format!("{RELEASE}, false")]);
    assert!(editor.is_open() && editor.field_reads("Kept title"));
    editor.finish();
}

fn track_data_lost() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::TrackDataWouldBeLost, "1 track")
}

#[gpui::test]
async fn a_refused_save_with_permission_keeps_the_draft(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|_, accepts| match accepts {
            false => Err(track_data_lost()),
            true => Err(BridgeError::config("The disk is full".to_owned())),
        })
    })
    .await;
    editor.retitle("Kept title");
    editor.press_answering("Save", SAVE, 2);
    editor.press_answering("Accept the loss", ALERT_SAVE, 2);
    assert!(editor.is_open() && editor.field_reads("Kept title"));
    assert!(editor.paints("Save failed: Something went wrong"));
    editor.finish();
}

#[gpui::test]
async fn resets_to_file_metadata(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open(linked_form(), |before, edit| {
        assert!(matches!(edit, FakeReleaseEdit::FileTags), "{edit:?}");
        assert_eq!(before.values.album_title, "Northern Sound");
        let mut after = before.clone();
        after.values.album_title = "From the files".into();
        after.changed = true;
        Ok(after)
    })
    .await;
    editor.ask_metadata_command("menu-line-0");
    assert!(editor.calls("apply_release_edit_file_tags").is_empty());
    editor.accept_metadata_command(2);
    assert_eq!(editor.calls("apply_release_edit_file_tags"), [format!("{RELEASE}, FileTags")]);
    assert!(editor.field_reads("From the files"));
    assert!(editor.window.shows("release-editor-unlink"));
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

#[gpui::test]
async fn refuses_to_reset_missing_file_metadata(_cx: &mut TestAppContext) {
    let missing = BridgeError::diagnostic(
        BridgeErrorCategory::Import,
        "track-1.flac is not on this device, so bae can't read its tags",
    );
    let line = error_line(&missing);
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.file_tags_failure.replace(Some(missing));
    })
    .await;
    editor.run_metadata_command("menu-line-0", 2);
    assert!(editor.paints(&line) && editor.field_reads("Northern Sound"));
    assert_eq!(editor.calls("apply_release_edit_file_tags"), [RELEASE]);
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

/// A form that Clear metadata leaves with its files and no metadata, so without a title it can't
/// be saved.
fn cleared(
    before: &FakeReleaseEditSnapshot,
    edit: &FakeReleaseEdit,
) -> Result<FakeReleaseEditSnapshot, BridgeError> {
    assert!(matches!(edit, FakeReleaseEdit::Clear), "{edit:?}");
    assert_eq!(before.values.album_title, "Northern Sound");
    let mut after = before.clone();
    after.values.album_title.clear();
    after.values.album_year.clear();
    let pressing = &mut after.values.pressing;
    pressing.year.clear();
    pressing.labels.clear();
    pressing.barcodes.clear();
    pressing.facts.area = None;
    pressing.facts.media.clear();
    pressing.media_is_empty = true;
    after.album_artists = field_of(&[]);
    let sides = after.tracks.iter_mut().flatten();
    for run in sides.flat_map(|side| &mut side.runs) {
        if let BridgeTrackTableRun::Track { row } = run {
            row.track.title.clear();
        }
    }
    after.changed_parts = [ReleaseEditPart::AlbumArtists, ReleaseEditPart::Tracks].into();
    after.changed = true;
    after.invalid = Some(BridgeValidationReason::EmptyAlbumTitle);
    Ok(after)
}

#[gpui::test]
async fn clears_metadata(_cx: &mut TestAppContext) {
    let mut credited = linked_form();
    credited.album_artists = field_of(&[typed("Guest One")]);
    let mut editor = SavedEditor::open(credited, cleared).await;
    let placeholders = editor.painted("Album artist");
    editor.ask_metadata_command("menu-line-1");
    assert!(editor.calls("clear_release_edit").is_empty());
    editor.accept_metadata_command(5);
    assert_eq!(editor.calls("clear_release_edit"), [format!("{RELEASE}, Clear")]);
    assert!(!editor.field_reads("Northern Sound"));
    assert!(editor.window.shows("release-editor-unlink"));
    assert!(editor.paints(&reason_line(BridgeValidationReason::EmptyAlbumTitle)));
    assert!(!editor.paints("Guest One"));
    assert_eq!(editor.painted("Album artist"), placeholders + 1);
    assert!(editor.paints("track-1.flac"));
    let names = editor.window.input.painted_elements().into_iter().map(|(_, name, _)| name);
    let names: Vec<_> = names.collect();
    assert!(names.iter().any(|name| name == "Add medium"), "{names:?}");
    assert!(!names.iter().any(|name| name == "Remove CD"), "{names:?}");
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

#[gpui::test]
async fn refuses_to_save_cleared_metadata(_cx: &mut TestAppContext) {
    let refusal = || {
        BridgeError::diagnostic(
            BridgeErrorCategory::InvalidEdit { reason: BridgeValidationReason::EmptyAlbumTitle },
            "The album has no title.",
        )
    };
    let mut editor = SavedEditor::open_answering(form(), cleared, move |editing| {
        editing.answer_saves(move |_, _| Err(refusal()))
    })
    .await;
    editor.run_metadata_command("menu-line-1", 4);
    editor.press_answering("Save", SAVE, 1);
    assert_eq!(editor.calls("save_release_edit"), [format!("{RELEASE}, false")]);
    assert!(editor.is_open() && editor.paints(&error_line(&refusal())));
    editor.finish();
}

#[gpui::test]
async fn refuses_to_save_changed_release(_cx: &mut TestAppContext) {
    let stale = || {
        BridgeError::diagnostic(
            BridgeErrorCategory::ReleaseChangedSinceOpened,
            "The release changed after the editor opened.",
        )
    };
    let mut editor = SavedEditor::open_answering(form(), changed, move |editing| {
        editing.answer_saves(move |_, _| Err(stale()))
    })
    .await;
    editor.retitle("Stale title");
    editor.press_answering("Save", SAVE, 3);
    assert!(editor.is_open() && editor.field_reads("Stale title"));
    assert!(editor.paints(&error_line(&stale())));
    assert_eq!(editor.calls("save_release_edit").len(), 1);
    editor.finish();
}

#[gpui::test]
async fn a_save_that_the_close_ends_logs_no_error(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|_, _| Err(BridgeError::ShuttingDown))
    })
    .await;
    editor.retitle("Saved title");

    let ((), events) = logged(|| editor.press_answering("Save", SAVE, 2));

    assert!(!events.iter().any(|event| event.contains("ShuttingDown")), "{events:?}");
    assert_eq!(editor.calls("save_release_edit").len(), 1);
    assert!(editor.is_open() && editor.field_reads("Saved title"));
    assert!(!editor.paints("Save failed"));
    assert_eq!(editor.alert_message(), None);
    editor.finish();
}

#[gpui::test]
async fn a_replace_that_the_close_ends_logs_no_error(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open(form(), |_, _| Err(BridgeError::ShuttingDown)).await;
    editor.ask_metadata_command("menu-line-1");

    let ((), events) = logged(|| editor.accept_metadata_command(1));

    assert!(!events.iter().any(|event| event.contains("ShuttingDown")), "{events:?}");
    assert_eq!(editor.calls("clear_release_edit"), [format!("{RELEASE}, Clear")]);
    assert!(editor.is_open());
    assert_eq!(editor.alert_message(), None);
    editor.finish();
}

#[gpui::test]
async fn saving_goes_on_after_close(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|_, _| {
            let reason = BridgeValidationReason::EmptyAlbumTitle;
            Err(BridgeError::diagnostic(
                BridgeErrorCategory::InvalidEdit { reason },
                "The album has no title.",
            ))
        })
    })
    .await;
    editor.retitle("Saved title");
    editor.window.app.host.line.hold("save_release_edit");
    editor.press_answering("Save", SAVE, 1);
    editor.press("Close", "release-edit-close");
    assert!(!editor.is_open());

    editor.window.app.host.line.release("save_release_edit");
    editor.window.app.settle().unwrap();

    // The failure that arrives after the sheet closed opens the window's alert.
    let shown = editor.alert_message().expect("the alert states the failure");
    assert_eq!(shown, "Save failed: Album title is required");
    editor.finish();
}

/// The pane of a release with one track, where a change of the track's title owes the tracks read
/// a value, and a save stores the form it gets.
async fn open_over_tracks_that_show_title_changes() -> SavedEditor {
    SavedEditor::open_in(
        Shown::Pane,
        saved(one_side(vec![track_row(1)])),
        |before, edit| match edit {
            FakeReleaseEdit::Change(change @ ReleaseFormChange::Track { .. }) => {
                let mut after = changed(before, edit)?;
                change_track(&mut after, change);
                after.changed_parts = [ReleaseEditPart::Tracks].into();
                Ok(after)
            }
            _ => changed(before, edit),
        },
        |editing| editing.answer_saves(|form, _| Ok((ALBUM.into(), form.clone()))),
    )
    .await
}

/// A person changes a track's title and presses Save before the tracks read has delivered the
/// change: the field keeps the new title, and Save reaches core once the row shows it.
#[gpui::test]
async fn saves_track_title_once_its_row_shows_it(_cx: &mut TestAppContext) {
    let mut editor = open_over_tracks_that_show_title_changes().await;
    editor.press("Focus the title", "track-title-track-1");
    editor.window.input.shortcut("cmd-a");
    editor.window.input.shortcut("ctrl-a");
    editor.window.input.type_text("Changed Track");

    // `field_reads` settles, which would hand the read on.
    let shows_title = |editor: &mut SavedEditor| {
        editor.window.input.activate_accessibility();
        editor.window.app.cx.run_until_parked();
        let nodes = editor.window.input.read_in_order();
        nodes.iter().any(|node| node["aria"]["value"] == "Changed Track")
    };
    let budget = WorkBudget::discrete("Save over a track title on its way")
        .allow_draws(10, "GPUI draws each press, each release and each answer");
    counted(
        &mut editor,
        |editor| &mut editor.window.app,
        budget,
        |editor| {
            // Leaving the field sends the title, and neither press hands an answer on.
            editor.window.input.click("album-year");
            editor.window.input.click(SAVE);
            assert!(shows_title(editor));
            assert!(editor.calls("save_release_edit").is_empty());
            assert!(editor.field_reads("Changed Track"));
            assert_eq!(editor.calls("save_release_edit").len(), 1);
        },
    );
    editor.finish();
}

/// A person changes a track's title and presses Save while the wait for the tracks to show it has
/// not answered: Save doesn't reach core. When the wait fails, the change still stands, so the
/// editor shows the error and saves.
#[gpui::test]
async fn saves_after_the_wait_for_a_track_title_fails(_cx: &mut TestAppContext) {
    const WAIT: &str = "release_edit.Tracks.form_delivered";
    let failed = BridgeError::internal("The wait for the tracks failed.");
    let line = error_line(&failed);
    let mut editor = open_over_tracks_that_show_title_changes().await;
    editor.press("Focus the title", "track-title-track-1");
    editor.window.input.shortcut("cmd-a");
    editor.window.input.shortcut("ctrl-a");
    editor.window.input.type_text("Changed Track");

    editor.window.app.host.line.hold(WAIT);
    editor.window.app.host.line.refuse_next(WAIT, failed);
    editor.window.app.host.line.hold("save_release_edit");
    let budget = WorkBudget::discrete("Save over a track title whose wait fails")
        .allow_draws(11, "GPUI draws each press, each release, each answer and the failure");
    counted(
        &mut editor,
        |editor| &mut editor.window.app,
        budget,
        |editor| {
            editor.window.input.click("album-year");
            editor.window.input.click(SAVE);
            assert!(editor.field_reads("Changed Track"));
            assert_eq!(editor.calls(WAIT).len(), 1);
            assert!(editor.calls("save_release_edit").is_empty());

            editor.window.app.host.line.release(WAIT);
            editor.window.app.settle().unwrap();
            assert_eq!(editor.calls("save_release_edit").len(), 1);
            assert!(editor.paints(&line) && editor.field_reads("Changed Track"));
        },
    );
    editor.window.app.host.line.release("save_release_edit");
    editor.window.app.settle().unwrap();
    editor.finish();
}

/// Show the automatic identification's first answer, then a search already done.
pub(super) fn answer_search_reads(editor: &mut SavedEditor) {
    owe_search_reads(&editor.search);
    editor.window.app.settle().unwrap();
}

#[gpui::test]
async fn identifies_automatically(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Identify automatically", "release-editor-identify-automatic", 1);
    assert_eq!(editor.calls("auto_identify_release"), [format!("\"{RELEASE}\"")]);
    assert!(editor.window.shows("find-online-back"));
    editor.finish();
}

#[gpui::test]
async fn leaves_the_search(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    editor.press_answering("Back", "find-online-back", 1);
    assert!(!editor.window.shows("find-online-back") && editor.window.shows("album-title"));
    assert_eq!(editor.calls("end_release_identification"), [format!("\"{RELEASE}\"")]);
    assert!(editor.calls("release_edit.change").is_empty());
    editor.finish();
}

#[gpui::test]
async fn search_lists_the_catalogs_releases(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    // Search opens the form and starts nothing.
    assert!(editor.calls("start_candidate_search").is_empty());
    editor.press("Focus the artist", "search-artist");
    editor.window.type_keys("Type a character", "Harbor Kettle");

    let search = editor.search.clone();
    let budget = WorkBudget::discrete("Search the catalogs").allow_draws(
        5,
        "GPUI draws the key, the release, what was asked, the sources and the releases",
    );
    editor.window.counted(budget, |input| {
        input.shortcut("enter");
        input.visual.run_until_parked();
        owe_search_reads(&search);
    });

    let query = BridgeSearchQuery::General { artist: "Harbor Kettle".into(), album: String::new() };
    let started = editor.calls("start_candidate_search");
    assert!(started.len() == 1 && started[0].ends_with(&format!("{query:?}")), "{started:?}");
    assert!(editor.paints("Low Tide Hours"));
    editor.finish();
}

#[gpui::test]
async fn search_opens_on_the_searches_already_done(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    assert!(editor.window.shows(ROW) && editor.paints("Low Tide Hours"));
    editor.finish();
}

#[gpui::test]
async fn picks_a_pressing(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open(form(), |before, edit| {
        assert!(matches!(edit, FakeReleaseEdit::Catalog(_)), "{edit:?}");
        let mut after = before.clone();
        after.values.album_title = "From the catalog".into();
        after.changed = true;
        Ok(after)
    })
    .await;
    // The field with the focus takes the applied value too.
    editor.press("Focus the album's title", "album-title");
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    editor.press_answering("Pick the pressing", ROW, 3);
    assert_eq!(editor.calls("apply_release_edit_catalog").len(), 1);
    assert_eq!(editor.calls("end_release_identification"), [format!("\"{RELEASE}\"")]);
    assert!(!editor.window.shows("find-online-back") && editor.field_reads("From the catalog"));
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

#[gpui::test]
async fn applying_follows_its_steps(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    editor.window.app.host.line.hold("apply_release_edit_catalog");
    editor.press_answering("Pick the pressing", ROW, 2);
    assert_eq!(editor.spinners(), 0);

    let catalog = BridgeCatalog::MusicBrainz;
    editor.editing.publish_apply_step(BridgeCatalogApplyStep::ReadingRelease { catalog });
    editor.window.app.settle().unwrap();
    assert_eq!(editor.spinners(), 1);
    assert!(editor.paints("MusicBrainz"));

    editor.window.app.host.line.release("apply_release_edit_catalog");
    editor.window.app.settle().unwrap();
    assert_eq!(editor.spinners(), 0);
    editor.finish();
}

#[gpui::test]
async fn applying_says_musicbrainz_is_busy(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    editor.window.app.host.line.hold("apply_release_edit_catalog");
    editor.press_answering("Pick the pressing", ROW, 2);

    let editing = editor.editing.clone();
    editor.window.app.counted(WorkBudget::discrete("The read finds MusicBrainz busy"), |_| {
        editing.publish_apply_step(BridgeCatalogApplyStep::MusicBrainzBusy)
    });
    assert_eq!(editor.spinners(), 1);
    assert!(editor.paints("MusicBrainz is busy. Waiting…"));

    let catalog = BridgeCatalog::MusicBrainz;
    editor.window.app.counted(WorkBudget::discrete("A step of the read arrives"), |_| {
        editing.publish_apply_step(BridgeCatalogApplyStep::ReadingRelease { catalog })
    });
    assert!(!editor.paints("MusicBrainz is busy"));
    assert!(editor.paints("Reading the release from MusicBrainz…"));

    editor.window.app.host.line.release("apply_release_edit_catalog");
    editor.window.app.settle().unwrap();
    editor.finish();
}

#[gpui::test]
async fn saving_says_musicbrainz_is_busy(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|_, _| Err(BridgeError::internal("The stopped save wrote")))
    })
    .await;
    editor.retitle("Saved title");
    editor.window.app.host.line.hold("save_release_edit");
    editor.press_answering("Save", SAVE, 1);

    let editing = editor.editing.clone();
    editor.window.app.counted(WorkBudget::discrete("The save finds MusicBrainz busy"), |_| {
        editing.publish_save_wait(true)
    });
    assert_eq!(editor.spinners(), 1);
    assert!(editor.paints("MusicBrainz is busy. Waiting…"));

    // The stopped save answers, and the row takes its end.
    editor.press_answering("Cancel the waiting save", CANCEL, 2);
    editor.window.app.settle().unwrap();
    assert_eq!(editor.calls("release_save.stop").len(), 1);
    assert!(!editor.paints("MusicBrainz is busy"));
    assert!(editor.is_open() && editor.field_reads("Saved title"));
    editor.finish();
}

#[gpui::test]
async fn saving_shows_no_spinner(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open_answering(form(), changed, |editing| {
        editing.answer_saves(|form, _| Ok((ALBUM.into(), form.clone())))
    })
    .await;
    editor.retitle("Saved title");
    editor.window.app.host.line.hold("save_release_edit");
    editor.press_answering("Save", SAVE, 1);
    assert_eq!(editor.spinners(), 0);
    editor.window.app.host.line.release("save_release_edit");
    editor.window.app.settle().unwrap();
    assert!(!editor.is_open());
    editor.finish();
}

#[gpui::test]
async fn cancel_stays_visible(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    assert!(editor.window.shows(CANCEL));
    editor.press("Cancel while nothing differs", CANCEL);
    assert_eq!(editor.calls("open_release_edit"), [RELEASE]);
    editor.finish();
}

#[gpui::test]
async fn unlink_describes_what_it_does(_cx: &mut TestAppContext) {
    let mut editor =
        SavedEditor::open(linked_form(), |_, edit| panic!("nothing changes, not {edit:?}")).await;
    editor.window.input.activate_accessibility();
    editor.window.app.settle().unwrap();
    let unlink = editor.window.input.accessible_node("Button", "Unlink");
    assert_eq!(
        unlink["aria"]["description"],
        "Stop linking the release to these catalog records. The metadata stays as it is.",
        "{unlink}"
    );
    editor.finish();
}

#[gpui::test]
async fn unlinks_records(_cx: &mut TestAppContext) {
    let mut editor = SavedEditor::open(linked_form(), |before, edit| {
        assert!(matches!(edit, FakeReleaseEdit::Change(ReleaseFormChange::Unlinked)), "{edit:?}");
        let mut after = before.clone();
        after.head.as_mut().expect("the release has a head").records = None;
        after.changed_parts = [ReleaseEditPart::Head].into();
        after.changed = true;
        Ok(after)
    })
    .await;
    // The form, the records read, and the keys leaving the button that goes.
    editor.press_answering("Unlink", "release-editor-unlink", 3);
    assert!(!editor.window.shows("release-editor-unlink"));
    assert!(editor.field_reads("Northern Sound"));
    let unlinked = format!("{:?}", ReleaseFormChange::Unlinked);
    assert_eq!(editor.calls("release_edit.change"), [unlinked]);
    assert!(editor.calls("save_release_edit").is_empty());
    editor.finish();
}

/// The Mac's card and the board put the record's row a divider's line and a related space under
/// the divider's top.
#[gpui::test]
async fn the_record_row_stands_close_under_its_divider(_cx: &mut TestAppContext) {
    let mut editor =
        SavedEditor::open(linked_form(), |_, edit| panic!("nothing is edited: {edit:?}")).await;
    let unlink = editor.window.input.visual.debug_bounds("release-editor-unlink");
    let row_top = unlink.expect("the record's row shows").top();
    let divider_top = row_top - ThemeSpace::RELATED - ThemeSpace::HAIRLINE;
    let divided = editor.window.input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let (top, line) = (divider_top.scale(scale), ThemeSpace::HAIRLINE.scale(scale));
        let quads = window.painted_quads();
        quads.iter().any(|quad| quad.bounds.origin.y == top && quad.bounds.size.height == line)
    });
    assert!(divided, "no divider at {divider_top}");
    editor.finish();
}

/// The tests of Discogs' data notice under the release's catalog records.
mod discogs {
    use super::*;

    const WORDS: &str = "Data provided by Discogs.";
    const NOTICE: &str = "release-editor-discogs-data-notice";
    const PAGE: &str = "https://www.discogs.com/release/7";

    #[gpui::test]
    async fn the_discogs_notice_opens_the_page_with_the_data(_cx: &mut TestAppContext) {
        let mut editor =
            SavedEditor::open(linked_form(), |_, edit| panic!("nothing is edited: {edit:?}")).await;
        assert_eq!(editor.painted(WORDS), 0);
        let mut head = linked_form().head.expect("a saved release has a head");
        head.discogs_page = Some(PAGE.parse().expect("a catalog's page is a web address"));
        editor.editing.publish_head(head);
        editor.window.app.settle().unwrap();
        assert_eq!(editor.painted(WORDS), 1);

        editor.press("Open the Discogs page", NOTICE);

        assert_eq!(*editor.opened_pages.borrow(), [PAGE]);
        editor.finish();
    }

    #[gpui::test]
    async fn the_editor_takes_back_the_keys_of_a_discogs_notice_that_leaves(
        _cx: &mut TestAppContext,
    ) {
        let mut editor =
            SavedEditor::open(linked_form(), |_, edit| panic!("nothing is edited: {edit:?}")).await;
        let mut head = linked_form().head.expect("a saved release has a head");
        head.discogs_page = Some(PAGE.parse().expect("a catalog's page is a web address"));
        editor.editing.publish_head(head.clone());
        editor.window.app.settle().unwrap();
        editor.press("Open the Discogs page", NOTICE);
        editor.window.input.activate_accessibility();
        assert_eq!(editor.window.input.focused_aria()["label"], WORDS);

        head.discogs_page = None;
        editor.editing.publish_head(head);
        editor.window.app.settle().unwrap();
        editor.window.input("Tab after the notice left", |input| input.shortcut("tab"));

        let focused = editor.window.input.focused_aria();
        assert!(focused["label"].is_string(), "Tab reaches no control: {focused}");
        editor.finish();
    }
}

impl SavedEditor {
    /// Click at `position` and let the app settle.
    fn click_at(&mut self, position: Point<Pixels>) {
        self.window.input.visual.simulate_click(position, Modifiers::none());
        self.window.app.settle().unwrap();
    }

    /// Open the menu of the control `menu` and pick its line `title`.
    fn pick_from(&mut self, menu: &'static str, title: &str) {
        self.click(menu);
        let line = menu_line(&mut self.window, title);
        self.click_at(line);
    }
}

/// The pressing's part tests edit its fields in a window with no save.
#[gpui::test]
async fn pressing_edits_save_nothing(_cx: &mut TestAppContext) {
    let mut detailed = form();
    let pressing = &mut detailed.values.pressing;
    pressing.facts.discogs_details = vec![BridgeDiscogsDetail::Remastered];
    pressing.discogs_details_are_empty = false;
    // The fake keeps the pressing's values, so that each edit finds the same card.
    let mut editor = SavedEditor::open(detailed, changed).await;

    let up = stepper_up(&mut editor.window);
    editor.click_at(up);
    editor.assert_unsaved(1);
    editor.click("remove-medium-0");
    editor.assert_unsaved(2);
    editor.click("remove-detail-0");
    editor.assert_unsaved(3);
    editor.click("add-label");
    editor.assert_unsaved(4);
    editor.click("remove-label-1");
    editor.assert_unsaved(5);
    editor.click("add-barcode");
    editor.assert_unsaved(6);
    editor.click("remove-barcode-0");
    editor.assert_unsaved(7);

    editor.click("country");
    // Japan is below the menu's first screenful: typing its name brings its line into view.
    for character in "japan".chars() {
        editor.window.input.shortcut(&character.to_string());
    }
    editor.window.app.settle().unwrap();
    let japan = menu_line(&mut editor.window, "Japan");
    editor.click_at(japan);
    editor.assert_unsaved(8);
    editor.pick_from("packaging", "Digipak");
    editor.assert_unsaved(9);
    editor.pick_from("status", "Official");
    editor.assert_unsaved(10);
    editor.pick_from("add-medium", "Cassette");
    editor.assert_unsaved(11);
    editor.pick_from("add-detail", "Remastered");
    editor.assert_unsaved(12);

    editor.commit("label-name-0", "New Imprint");
    editor.assert_unsaved(13);
    editor.commit("barcode-0", "001234567890");
    editor.assert_unsaved(14);
    editor.finish();
}

/// A release with three album artists, a filed album, a track on a file of its own, and a CUE
/// sheet that offers a second file and one it refuses.
fn card_and_tracks() -> FakeReleaseEditSnapshot {
    let options = vec![
        offer("disc.flac", "Disc audio.flac", BridgeSheetBindingOffer::Offered),
        offer("disc-rip.flac", "Disc audio (rip).flac", BridgeSheetBindingOffer::Offered),
        offer("short.flac", "Short clip.flac", BridgeSheetBindingOffer::RefusedTiming),
    ];
    let sheet = one_line_sheet(container("disc.flac", "Disc audio.flac"), options);
    let mut sides = one_side(vec![track_row(1)]);
    sides[0].runs.push(BridgeTrackTableRun::Sheet { sheet, rows: Vec::new() });
    let mut form = saved(sides);
    form.album_artists =
        field_of(&[picked("Guest One"), picked("Guest Two"), picked("Guest Three")]);
    form.filed_album = Some(untitled(None));
    form
}

impl SavedEditor {
    /// Click `id` and let the app settle.
    fn click(&mut self, id: &'static str) {
        self.window.input.click(id);
        self.window.app.settle().unwrap();
    }

    /// Open the artist field a screen reader calls `name`.
    fn open_artist_field(&mut self, name: &str) {
        self.window.input.activate_accessibility();
        self.window.app.settle().unwrap();
        self.window.input.screen_reader_click("Button", name);
        self.window.app.settle().unwrap();
    }

    /// Type `text` over what the field `id` shows and press Return.
    fn commit(&mut self, id: &'static str, text: &str) {
        self.window.input.click(id);
        self.window.input.shortcut("ctrl-a");
        self.window.input.type_text(text);
        self.window.input.shortcut("enter");
        self.window.app.settle().unwrap();
    }

    /// The form has taken `changes` changes, and the editor has saved none of them.
    fn assert_unsaved(&self, changes: usize) {
        assert_eq!(self.calls("release_edit.change").len(), changes);
        assert_eq!(self.calls("save_release_edit"), Vec::<String>::new());
    }
}

/// The parts that send these edits are tested in windows of their own, which have no save.
#[gpui::test]
async fn edits_of_the_card_and_the_tracks_save_nothing(_cx: &mut TestAppContext) {
    let mut people = FakePeopleFixtures::default();
    for name in ["Guest One", "Guest Four"] {
        library_finds(&mut people, name, &[]);
        catalogs_find(&mut people, name, &[], None);
    }
    let fixtures = Fixtures { people, ..Default::default() };
    let mut editor = SavedEditor::open_with(card_and_tracks(), fixtures, changed, |_| {}).await;
    // Tall enough that the table below the card draws.
    editor.window.input.resize(size(px(1200.), px(1600.)));
    editor.window.app.settle().unwrap();

    editor.click("sheet-audio-disc.cue");
    // The refused file sends nothing and leaves the menu open.
    editor.click("menu-line-2");
    editor.assert_unsaved(0);
    editor.click("menu-line-1");
    editor.assert_unsaved(1);

    editor.open_artist_field("Guest One, Guest Two, and Guest Three");
    editor.click("people-credit-2-remove");
    editor.assert_unsaved(2);
    editor.window.type_keys_then_pass("Guest Four", Duration::from_millis(500));
    editor.click("pick-list-add");
    editor.assert_unsaved(3);

    // The track's artist field, which credits the album artist until it has its own.
    editor.open_artist_field("Album artist");
    editor.window.type_keys_then_pass("Guest One", Duration::from_millis(500));
    editor.click("pick-list-add");
    editor.assert_unsaved(4);

    editor.commit("album-year", "1989");
    editor.assert_unsaved(5);
    editor.commit("release-year", "2004");
    editor.assert_unsaved(6);

    // *New album* and a found album are lines of one picker with one action.
    editor.click("album-picker");
    editor.click("menu-line-1");
    editor.assert_unsaved(7);

    editor.commit("track-title-track-1", "Harbor");
    editor.assert_unsaved(8);
    editor.commit("album-title", "Harbor Lights");
    editor.assert_unsaved(9);
    assert!(editor.is_open());
    editor.finish();
}
