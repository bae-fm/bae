//! A playlist's page while its playlist is deleted, from the page or elsewhere.

use super::*;

/// The page of the person's own playlist, with the alert that asks before its delete.
async fn asking_to_delete() -> Stage {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(WorkBudget::discrete("Delete playlist…"), "menu-line-2");
    stage
}

/// The page of the person's own playlist, with its *Edit playlist* sheet open.
async fn editing() -> Stage {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
    stage
}

/// Whether `window`'s last frame has the header and the entries of the page of the person's
/// own playlist. It reads the frame's bounds and draws none, which a budget would count.
fn draws_own_page(window: &mut HarnessWindow) -> bool {
    ["playlist-options"].iter().chain(&ENTRIES).all(|&id| window.visual.debug_bounds(id).is_some())
}

#[gpui::test]
async fn deleting_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = asking_to_delete().await;
    let line = stage.window.app.host.line.clone();
    let reads = stage.reads.clone();
    assert!(stage.calls("delete").is_empty(), "nothing is deleted before the person says so");
    line.change_on_next_write("delete", move || {
        let kept =
            BridgePlaylistListRow { playlist: card(2, BridgeSharing::Household), yours: false };
        reads.answer_rows(Ok(vec![kept]));
        reads.answer_entries("playlist-1", None);
        reads.answer_head("playlist-1", None);
    });
    let budget = playlist_command("Delete")
        .allow_draws(4, "GPUI draws the press, the release, the list's rows and core's answer");
    stage.window.counted(budget, |window| {
        window.click("alert-answer-0");
        window.visual.run_until_parked();
        // The delete makes its change, and answers after the reads.
        assert!(line.hand_on("delete"), "the delete was not asked for");
        for read in ["subscribe_playlist_entries", "subscribe_playlist_head"] {
            window.visual.run_until_parked();
            assert!(line.hand_on(read), "{read} owes no answer");
            window.visual.run_until_parked();
            assert!(draws_own_page(window), "{read}: {:?}", window.painted_words());
        }
    });
    assert_eq!(stage.calls("delete"), ["playlist-1"]);
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    assert!(!stage.shows(OWN), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_failed_delete_shows_what_the_reads_answered_meanwhile(_cx: &mut TestAppContext) {
    let mut stage = asking_to_delete().await;
    let line = stage.window.app.host.line.clone();
    let reads = stage.reads.clone();
    line.refuse_next("delete", busy());
    stage.window.counted(playlist_command("Delete that fails"), |window| {
        window.click("alert-answer-0");
        window.visual.run_until_parked();
        // Another device takes an entry off while the delete runs.
        reads.answer_entries("playlist-1", Some(vec![entry(1), entry(3)]));
        assert!(line.hand_on("subscribe_playlist_entries"), "the entries owe no answer");
        window.visual.run_until_parked();
        assert!(draws_own_page(window), "{:?}", window.painted_words());
    });
    assert!(!stage.shows("entry-position-2"), "{:?}", stage.words());
    assert!(stage.shows("entry-position-1") && stage.shows("entry-position-3"));
    assert!(stage.shown_error().is_some());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_opened_again_while_its_delete_runs_shows_its_page(_cx: &mut TestAppContext) {
    let mut stage = asking_to_delete().await;
    let line = stage.window.app.host.line.clone();
    line.hold("delete");
    stage.click(playlist_command("Delete"), "alert-answer-0");
    stage.click(WorkBudget::discrete("Back to Playlists"), "playlists-back");
    stage.click(playlist_open("Open a playlist"), OWN);
    assert!(draws_own_page(&mut stage.window.input), "{:?}", stage.words());
    stage.window.counted(playlist_command("The delete returns"), |_| line.release("delete"));
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_deleted_elsewhere_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_deleted_elsewhere_returns_to_the_list_on_its_entries_answer(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_entries("playlist-1", None);
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn the_editor_closes_as_its_playlist_is_deleted_elsewhere(_cx: &mut TestAppContext) {
    let mut stage = editing().await;
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert!(!stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.sheets().is_empty(), "{:?}", stage.sheets());
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn an_edit_that_fails_after_its_playlist_is_gone_shows_an_alert(_cx: &mut TestAppContext) {
    let mut stage = editing().await;
    let line = stage.window.app.host.line.clone();
    line.hold("edit");
    line.refuse_next("edit", busy());
    stage.confirm(playlist_command("Save"));
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert!(!stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.shown_error().is_none(), "the save has not failed yet");
    line.release("edit");
    stage.settle();
    assert!(stage.shown_error().is_some(), "{:?}", stage.words());
    stage.finish();
}
