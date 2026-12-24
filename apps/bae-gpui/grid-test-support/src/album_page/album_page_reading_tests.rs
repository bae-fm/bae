//! What the page shows while it reads, when a read fails, as another album takes its place,
//! and what closing it drops.

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_work_budgets::{album_page_in_grid, album_page_read_again};
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::Albums;

#[gpui::test]
async fn retargets_during_an_answer_closes_and_opens_again(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    let fourth = page(4, &["release-4"], "release-4");
    let fifth = page(5, &["release-5"], "release-5");
    stage.grid.window.click(stage.grid.card_ids[3]);
    stage.grid.answer_before_any_frame();
    let asked_of_fourth = stage.request();
    // Nothing shows until the reads answer.
    assert!(stage.grid.bounds("album-panel-close").is_none());

    stage.grid.window.click(stage.grid.card_ids[4]);
    stage.grid.answer_before_any_frame();
    // An answer for the album the page left changes nothing.
    stage.answer_album(asked_of_fourth, &fourth);
    assert!(stage.grid.bounds("album-panel-close").is_none());
    stage.answer_page(&fifth);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 5 Track 1-01"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Album 4 Track 1-01"), "{words:?}");

    stage.within(album_page_in_grid("Close the page", 0), |stage| {
        stage.grid.click("album-panel-close");
    });
    assert_eq!(stage.grid.open_album(), None);
    stage.open_page(4, &fourth);
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-01"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_shows_its_error_and_retry_reads_again(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.grid.window.click(stage.grid.card_ids[3]);
    stage.grid.answer_before_any_frame();
    let answered = page(4, &["release-4"], "release-4");
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    stage.fail_page(&answered, failure);
    assert!(stage.grid.bounds("album-panel-read-failure-retry").is_some());

    stage.grid.window.click("album-panel-read-failure-retry");
    stage.answer_page(&answered);

    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-01"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn a_failed_read_of_a_picked_release_shows_its_error(_cx: &mut TestAppContext) {
    let releases = ["release-4", "release-4b"];
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &releases, releases[0]));
    let picked = page(4, &releases, releases[1]);

    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    stage.within(album_page_in_grid("Pick a release whose read fails", 2), |stage| {
        stage.grid.window.click("release-4b");
        stage.fail_page(&picked, failure);
    });
    assert!(stage.grid.bounds("album-panel-read-failure-retry").is_some());

    stage.within(album_page_in_grid("Retry the failed read", 1), |stage| {
        stage.grid.window.click("album-panel-read-failure-retry");
        stage.answer_page(&picked);
    });

    assert!(stage.grid.bounds("album-panel-read-failure-retry").is_none());
    let request = stage.calls("subscribe_album_track_list.set_id");
    assert!(request.last().unwrap().contains("release-4b"), "{request:?}");
    stage.finish();
}

#[gpui::test]
async fn a_read_that_answers_after_it_failed_shows_the_page_again(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    let answered = page(4, &["release-4"], "release-4");
    stage.open_page(4, &answered);
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    stage.fail_release_read(failure);
    assert!(stage.grid.bounds("album-panel-read-failure-retry").is_some());

    // The read's next answer is the one it gave before it failed.
    stage.within(album_page_read_again(), |stage| {
        stage.answer_release_read(&answered);
    });

    assert!(stage.grid.bounds("album-panel-read-failure-retry").is_none());
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-01"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn closing_the_page_drops_the_task_of_edit(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    let asked = "edit release-4 Edition release-4 album-4";
    // Shuffle, Play next, Add to queue, a divider, Edit….
    stage.choose("menu-line-4", 0);
    assert_eq!(*stage.asked.borrow(), [asked]);
    stage.choose("menu-line-4", 0);
    assert_eq!(*stage.asked.borrow(), [asked, asked, "edit dropped"]);

    stage.close_elsewhere();

    assert_eq!(*stage.asked.borrow(), [asked, asked, "edit dropped", "edit dropped"]);
    stage.finish();
}

/// The role and name of the control that has the focus.
fn focused(stage: &mut PageStage) -> (String, String) {
    let aria = stage.grid.window.focused_aria();
    let text = |name: &str| aria[name].as_str().unwrap_or_default().to_owned();
    (text("role"), text("label"))
}

#[gpui::test]
async fn a_screen_reader_and_tab_reach_close_before_the_albums_controls(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    let order = [
        "album-panel-close",
        "album-header-title",
        "album-header-play",
        "album-header-details",
        "album-header-options",
    ];

    assert_eq!(stage.grid.read_order(&order), order);

    // Closing Details gives the focus back to its button.
    stage.grid.click("album-header-details");
    stage.grid.escape();
    stage.grid.settle();
    assert_eq!(focused(&mut stage), ("Button".into(), "Details".into()));
    stage.grid.tab();
    assert_eq!(focused(&mut stage).1, "Album options");
    for (role, name) in
        [("Button", "Details"), ("Button", "Play"), ("Link", "Mara Quill"), ("Button", "Close")]
    {
        stage.grid.tab_back();
        stage.grid.settle();
        assert_eq!(focused(&mut stage), (role.into(), name.into()));
    }
    stage.finish();
}
