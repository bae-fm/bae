//! What a person does in the release editor's album picker, shown alone over the fake form, and in
//! a field of the release's facts, which sends what they typed when they press Return.

use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeAlbumPick, BridgeCandidateEditField, BridgeCreditsEdit, BridgeDraftAlbum,
    BridgeTrackAudition, BridgeTrackChange,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_fake_core::FakePeopleFixtures;
use bae_gpui_work_budgets::{album_pick, credits_edit, WorkBudget};
use gpui::{px, TestAppContext};

use super::{
    album_fixtures::{open, untitled, AlbumFixture, FOUND_TITLE, RECORDS_TITLE},
    people_fixtures::{catalogs_find, library_finds, typed},
    release_editor_interaction_tests_pressing::{commits_text, sent_field, types_and_commits},
    release_table_fixtures::{one_side, open_header, open_table, played, track_row, TableWindow},
};

fn assert_picked(fixture: &mut AlbumFixture, pick: BridgeAlbumPick, shown: &str) {
    let calls = fixture.window.app.host.line.calls().into_iter();
    let changes: Vec<_> = calls
        .filter(|call| call.name == "release_edit.change")
        .map(|call| call.arguments)
        .collect();
    assert_eq!(changes, [format!("{:?}", ReleaseFormChange::Album(pick))]);
    let painted = fixture.window.input.painted_words();
    assert!(painted.iter().any(|painted| painted == shown), "{painted:?}");
}

#[gpui::test]
async fn picks_existing_album(_cx: &mut TestAppContext) {
    let mut fixture = open(BridgeDraftAlbum::New).await;
    fixture.search(FOUND_TITLE);
    assert_eq!(*fixture.searched.borrow(), [FOUND_TITLE]);

    fixture.window.counted(album_pick("Pick an existing album"), |window| {
        window.click("album-result-album-1")
    });

    let pick = BridgeAlbumPick::Album { album_id: "album-1".into() };
    assert_picked(&mut fixture, pick, "Album Title One · Artist Name");
    fixture.window.finish();
}

#[gpui::test]
async fn picks_the_releases_album_again(_cx: &mut TestAppContext) {
    let mut fixture = open(BridgeDraftAlbum::PickedNew).await;
    fixture.window.input.click("album-picker");
    fixture.window.app.settle().unwrap();

    fixture
        .window
        .counted(album_pick("Use the release's album"), |window| window.click("menu-line-1"));

    assert_picked(&mut fixture, BridgeAlbumPick::Records, RECORDS_TITLE);
    fixture.window.finish();
}

#[gpui::test]
async fn picks_new_album(_cx: &mut TestAppContext) {
    let mut fixture = open(untitled(None)).await;
    fixture.window.input.click("album-picker");
    fixture.window.app.settle().unwrap();

    fixture.window.counted(album_pick("Pick a new album"), |window| window.click("menu-line-1"));

    assert_picked(&mut fixture, BridgeAlbumPick::New, "New album");
    fixture.window.finish();
}

#[gpui::test]
async fn commits_pressing_year(_cx: &mut TestAppContext) {
    let sent = sent_field(BridgeCandidateEditField::PressingYear, "2004");
    commits_text("release-year", "2004", sent).await;
}

#[gpui::test]
async fn commits_album_year(_cx: &mut TestAppContext) {
    let mut window = open_header().await;
    let sent = sent_field(BridgeCandidateEditField::AlbumYear, "1989");
    types_and_commits(&mut window, "album-year", "1989", sent);
    window.finish();
}

/// The changes the table's form took.
fn changes(window: &TableWindow) -> Vec<String> {
    window.calls("release_edit.change")
}

#[gpui::test]
async fn commits_track_title(_cx: &mut TestAppContext) {
    let row = track_row(1);
    let mut window =
        open_table(one_side(vec![row.clone()]), px(560.), FakePeopleFixtures::default()).await;
    let change = BridgeTrackChange::Title { title: "Harbor".into() };
    let (id, file) = (row.track.id, row.track.file);
    let sent = format!("{:?}", ReleaseFormChange::Track { id, file, change });
    types_and_commits(&mut window, "track-title-track-1", "Harbor", sent);
    window.finish();
}

#[gpui::test]
async fn credits_track_artist(_cx: &mut TestAppContext) {
    let mut fixtures = FakePeopleFixtures::default();
    library_finds(&mut fixtures, "Guest One", &[]);
    catalogs_find(&mut fixtures, "Guest One", &[], None);
    let row = track_row(1);
    let mut window = open_table(one_side(vec![row.clone()]), px(560.), fixtures).await;
    window.input.click("album-artist-field");
    window.app.settle().unwrap();
    for character in "Guest One".chars() {
        window.input.type_text(&character.to_string());
    }
    window.app.cx.executor().advance_clock(Duration::from_millis(500));
    window.app.settle().unwrap();

    window.counted(credits_edit("Credit a track's artist"), |window| window.click("pick-list-add"));

    let edit = BridgeCreditsEdit::Add { credit: typed("Guest One") };
    let change = BridgeTrackChange::Artists { edit };
    let (id, file) = (row.track.id, row.track.file);
    assert_eq!(changes(&window), [format!("{:?}", ReleaseFormChange::Track { id, file, change })]);
    assert!(window.input.painted_words().iter().any(|word| word == "Guest One"));
    window.finish();
}

#[gpui::test]
async fn plays_track_in_editor(_cx: &mut TestAppContext) {
    let mut row = track_row(1);
    row.audition = BridgeTrackAudition::LibraryTrack;
    let mut window = open_table(one_side(vec![row]), px(560.), FakePeopleFixtures::default()).await;

    window.input("Play the track", |window| window.click("track-audition-track-1"));

    assert_eq!(played(&mut window), ["play track-1"]);
    assert!(changes(&window).is_empty());
    window.finish();
}

/// A track a save adds takes only its title, so its artist field opens no picker.
#[gpui::test]
async fn an_added_tracks_artist_opens_no_picker(_cx: &mut TestAppContext) {
    let mut row = track_row(1);
    row.audition = BridgeTrackAudition::Unsaved;
    row.artist_editable = false;
    let mut window = open_table(one_side(vec![row]), px(560.), FakePeopleFixtures::default()).await;

    window.counted(WorkBudget::discrete("Press the artist"), |window| {
        window.click("album-artist-field")
    });

    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let names: Vec<_> =
        window.input.read_aria().into_iter().map(|aria| aria["label"].clone()).collect();
    assert!(names.iter().any(|name| name == "Album artist"), "{names:?}");
    assert!(!names.iter().any(|name| name == "Person"), "{names:?}");
    assert!(changes(&window).is_empty());
    window.finish();
}
