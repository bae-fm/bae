//! A playlist's page while its playlist is deleted, from the page or elsewhere.

use bae_gpui_bae_kit::bridge_words::LocalizedFailure;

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

/// The list's rows once the person's own playlist has left the library.
fn rows_left() -> Vec<BridgePlaylistListRow> {
    vec![BridgePlaylistListRow { playlist: card(2, BridgeSharing::Household), yours: false }]
}

#[gpui::test]
async fn deleting_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = asking_to_delete().await;
    let line = stage.window.app.host.line.clone();
    let reads = stage.reads.clone();
    assert!(stage.calls("delete").is_empty(), "nothing is deleted before the person says so");
    line.change_on_next_write("delete", move || {
        reads.answer_rows(Ok(rows_left()));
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
async fn a_playlist_that_leaves_returns_to_the_list(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.reads.answer_rows(Ok(rows_left()));
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    assert!(!stage.shows(OWN), "{:?}", stage.words());
    assert!(stage.calls("delete").is_empty());
    stage.finish();
}

#[gpui::test]
async fn a_playlist_that_leaves_returns_to_the_list_on_its_entries_answer(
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
async fn a_playlist_that_leaves_closes_its_editor(_cx: &mut TestAppContext) {
    let mut stage = editing().await;
    stage.reads.answer_head("playlist-1", None);
    stage.settle();
    assert!(!stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.sheets().is_empty(), "{:?}", stage.sheets());
    assert!(stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

mod a_playlist_that_leaves_closes_its_delete_question {
    use super::*;

    #[gpui::test]
    async fn when_its_read_ends(_cx: &mut TestAppContext) {
        let mut stage = asking_to_delete().await;
        assert!(stage.shows("alert"), "{:?}", stage.words());
        stage.reads.answer_head("playlist-1", None);
        stage.settle();
        assert!(!stage.shows("alert"), "{:?}", stage.words());
        assert!(stage.shows(THEIRS), "{:?}", stage.words());
        assert!(stage.calls("delete").is_empty());
        stage.finish();
    }

    #[gpui::test]
    async fn when_its_page_closes(_cx: &mut TestAppContext) {
        let mut stage = asking_to_delete().await;
        assert!(stage.shows("alert"), "{:?}", stage.words());
        let ui = stage.ui.clone();
        stage.window.app.cx.update(|cx| ui.update(cx, |ui, cx| ui.close_playlist(cx)));
        stage.settle();
        assert!(!stage.shows("alert"), "{:?}", stage.words());
        assert!(stage.shows(THEIRS), "{:?}", stage.words());
        assert!(stage.calls("delete").is_empty());
        stage.finish();
    }
}

#[gpui::test]
async fn a_failed_edit_after_the_playlist_leaves_shows_an_alert(_cx: &mut TestAppContext) {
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
    let line = busy().localized_line(&english()).expect("a refusal has a line");
    assert_eq!(stage.shown_error(), Some(line), "{:?}", stage.words());
    stage.finish();
}
