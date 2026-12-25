use bae_gpui_bae_kit::{
    bridge_words::DisplayError, BridgeDraftAlbum, BridgeError, BridgeErrorCategory, BridgeListRows,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::album_fixtures::{found, open, untitled, AlbumFixture, FOUND_TITLE};
use crate::test_strings::strings_in;

const CAUSE: &str = "The album read stopped";

/// The picker with its search open on [`FOUND_TITLE`], whose read then failed, and the line that
/// says so.
async fn failed_search(cx: &mut TestAppContext) -> (AlbumFixture, String) {
    let mut fixture = open(BridgeDraftAlbum::New).await;
    fixture.search(FOUND_TITLE);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, CAUSE);
    let strings = cx.update(|cx| strings_in("en-US").into_entity(cx));
    let line = cx.read(|cx| DisplayError::from_error(&error, strings.read(cx)));
    let read = fixture.reads.borrow()[0].clone();
    read.owe(Err(error));
    fixture.window.app.settle().unwrap();
    (fixture, line.expect("a failure to show").line)
}

#[gpui::test]
async fn a_search_that_answers_after_a_failure_shows_its_albums(cx: &mut TestAppContext) {
    let (mut fixture, line) = failed_search(cx).await;
    assert!(fixture.window.input.painted_words().contains(&line));
    assert!(fixture.window.input.visual.debug_bounds("album-result-album-1").is_none());

    let read = fixture.reads.borrow()[0].clone();
    read.owe(Ok(BridgeListRows::SearchAlbums { rows: vec![found()] }));
    fixture.window.app.settle().unwrap();

    assert!(!fixture.window.input.painted_words().contains(&line));
    assert!(fixture.window.input.visual.debug_bounds("album-result-album-1").is_some());
    // Closing the search ends its read.
    fixture.window.input.shortcut("escape");
    fixture.window.app.settle().unwrap();
    fixture.window.finish();
}

#[gpui::test]
async fn a_failed_search_opens_its_details(cx: &mut TestAppContext) {
    let (mut fixture, line) = failed_search(cx).await;

    let budget = WorkBudget::discrete("Open a failed album search's details")
        .allow_draws(3, "GPUI draws the press, the closing search and the alert");
    fixture.window.counted(budget, |window| window.click("album-search-failure-details"));

    // The alert keeps the last two words of each line together with a space that does not break.
    let words = fixture.window.input.painted_words();
    let painted: Vec<_> = words.iter().map(|words| words.replace('\u{a0}', " ")).collect();
    for shown in [line.as_str(), CAUSE, "OK"] {
        assert!(painted.iter().any(|painted| painted == shown), "{shown}: {painted:?}");
    }
    fixture.window.finish();
}

/// What the pop-up of a release filed under an untitled album shows.
async fn shows(artist: Option<&str>, words: &str) {
    let mut fixture = open(untitled(artist)).await;
    let painted = fixture.window.input.painted_words();
    assert!(painted.iter().any(|painted| painted == words), "{painted:?}");
    fixture.window.finish();
}

#[gpui::test]
async fn untitled_album_has_label(_cx: &mut TestAppContext) {
    shows(None, "Untitled album").await;
}

#[gpui::test]
async fn untitled_album_includes_artist(_cx: &mut TestAppContext) {
    shows(Some("Artist Name"), "Untitled album · Artist Name").await;
}
