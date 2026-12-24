//! Playing and queuing an album from its page.

use bae_gpui_bae_kit::BridgeCurrentTrackState;
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_work_budgets::{album_page_in_grid, album_page_press};
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::Albums;

/// The page of album 4, whose track `number` is in `state`.
fn playing(number: usize, state: BridgeCurrentTrackState) -> AlbumDetail {
    let mut playing = page(4, &["release-4"], "release-4");
    playing.track_list.track_groups[0].tracks[number - 1].current = Some(state);
    playing
}

async fn open() -> PageStage {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    stage
}

/// The four tracks of album 4, as a call that names them lists them.
fn tracks() -> String {
    let ids: Vec<_> = (1..=4).map(|number| format!("track-4-1-{number}")).collect();
    format!("{ids:?}")
}

#[gpui::test]
async fn play_plays_the_album(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    stage.within(album_page_in_grid("Play the album", 0), |stage| {
        stage.grid.click("album-header-play");
    });
    assert_eq!(stage.calls("play_release"), ["release-4, None, false"]);
    stage.within(album_page_press("Show the track playing", 1), |stage| {
        stage.answer_page(&playing(1, BridgeCurrentTrackState::Playing));
    });

    assert!(stage.labels().iter().any(|label| label == "Now playing"));
    stage.finish();
}

#[gpui::test]
async fn shuffle_plays_the_album_shuffled(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    stage.choose("menu-line-0", 0);

    assert_eq!(stage.calls("play_release"), ["release-4, None, true"]);
    stage.finish();
}

#[gpui::test]
async fn pause_marks_the_row_paused(_cx: &mut TestAppContext) {
    let mut stage = open().await;
    stage.answer_page(&playing(3, BridgeCurrentTrackState::Playing));
    stage.grid.point_at("album-track-track-4-1-3");
    // The row's controls show once the pointer has rested on it.
    stage.grid.pass_the_springs();
    stage.grid.frame();

    stage.within(album_page_in_grid("Pause", 0), |stage| {
        stage.grid.click("track-play");
    });
    assert_eq!(stage.calls("pause").len(), 1);
    stage.within(album_page_press("Show the track paused", 1), |stage| {
        stage.answer_page(&playing(3, BridgeCurrentTrackState::Paused));
    });

    // The row under the pointer shows its button in place of its mark.
    stage.grid.point_at("album-panel-cover");
    let labels = stage.labels();
    assert!(labels.iter().any(|label| label == "Paused"), "{labels:?}");
    assert!(!labels.iter().any(|label| label == "Now playing"), "{labels:?}");
    stage.finish();
}

#[gpui::test]
async fn play_next_puts_the_album_first(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    stage.choose("menu-line-1", 0);

    assert_eq!(stage.calls("add_next"), [tracks()]);
    stage.finish();
}

#[gpui::test]
async fn add_to_queue_puts_the_album_last(_cx: &mut TestAppContext) {
    let mut stage = open().await;

    stage.choose("menu-line-2", 0);

    assert_eq!(stage.calls("add_to_queue"), [tracks()]);
    stage.finish();
}
