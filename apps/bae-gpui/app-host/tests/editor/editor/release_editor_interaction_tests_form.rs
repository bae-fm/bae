//! What a person does in the release editor's album picker, shown alone over the fake form, and in
//! a field of the release's facts, which sends what they typed when they press Return.

use std::time::Duration;

use bae_gpui_bae_kit::{BridgeAlbumPick, BridgeDraftAlbum};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_work_budgets::album_pick;
use gpui::TestAppContext;

use super::{
    album_fixtures::{open, untitled, AlbumFixture, FOUND_TITLE, RECORDS_TITLE},
    release_editor_interaction_tests_pressing::{commits_text, sent_field},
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
    // Choose another album…, then the text of its title.
    fixture.window.input.click("album-picker");
    fixture.window.app.settle().unwrap();
    fixture.window.input.click("menu-line-2");
    fixture.window.app.settle().unwrap();
    for character in FOUND_TITLE.chars() {
        fixture.window.input.type_text(&character.to_string());
    }
    fixture.window.app.cx.executor().advance_clock(Duration::from_millis(200));
    fixture.window.app.settle().unwrap();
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
    let sent = sent_field(bae_gpui_bae_kit::BridgeCandidateEditField::PressingYear, "2004");
    commits_text("release-year", "2004", sent).await;
}
