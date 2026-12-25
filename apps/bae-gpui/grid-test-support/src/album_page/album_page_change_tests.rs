//! Changing the library from an album's page: the primary release, and deleting a release or
//! the album.

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_work_budgets::{album_page_in_grid, album_page_press};
use gpui::TestAppContext;

use super::stage::{page, tracks, PageStage};
use crate::grid_fixture::Albums;

/// The releases of album 4, of which the first is primary.
const RELEASES: [&str; 2] = ["release-4", "release-4b"];

/// The grid of six albums with the page of album 4 open on `shown`, one of `RELEASES`.
async fn open_on(shown: &str) -> PageStage {
    let mut stage = PageStage::open(Albums::flat(6), |_| {}).await;
    stage.open_page(4, &page(4, &RELEASES, RELEASES[0]));
    if shown != RELEASES[0] {
        stage.grid.window.click(shown.to_owned().leak());
        stage.answer_page(&page(4, &RELEASES, shown));
    }
    stage
}

/// Album 4 once only its second release is left.
fn second_release_alone() -> AlbumDetail {
    let mut alone = page(4, &RELEASES[1..], RELEASES[1]);
    alone.track_list = tracks(4, 1, 2);
    alone
}

#[gpui::test]
async fn setting_the_primary_release(_cx: &mut TestAppContext) {
    let mut stage = open_on(RELEASES[1]).await;

    // Shuffle, Play next, Add to queue, a divider, Edit…, Manage storage…, Export…, Save
    // as…, a divider, Set as primary release.
    stage.choose("menu-line-9", 0);
    assert_eq!(stage.calls("set_primary_release"), ["album-4, release-4b"]);
    // Core lists the release first from now on.
    let primary = [RELEASES[1], RELEASES[0]];
    stage.within(album_page_press("Show the new primary release", 1), |stage| {
        stage.answer_page(&page(4, &primary, RELEASES[1]));
    });
    assert!(
        stage.grid.bounds("release-4b").unwrap().left()
            < stage.grid.bounds("release-4").unwrap().left()
    );
    // The release that moved to the front stays the chosen one.
    stage.grid.window.activate_accessibility();
    stage.grid.settle();
    let chosen = stage.grid.window.accessible_node("RadioButton", "Edition release-4b");
    assert_eq!(chosen["aria"]["toggled"], "True", "{chosen}");

    stage.open_options();
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Delete release"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Set as primary release"), "{words:?}");
    stage.grid.escape();
    stage.finish();
}

#[gpui::test]
async fn deleting_a_release(_cx: &mut TestAppContext) {
    let mut stage = open_on(RELEASES[0]).await;

    // Delete release, under the lines from Shuffle to Save as… and a divider.
    stage.choose("menu-line-9", 0);
    stage.within(album_page_in_grid("Confirm the delete", 1), |stage| {
        stage.grid.click("alert-answer-0");
    });

    assert_eq!(stage.calls("delete_release"), ["release-4"]);
    assert_eq!(stage.grid.open_album(), None);
    stage.open_page(4, &second_release_alone());
    let words = stage.words();
    assert!(words.iter().any(|word| word == "Album 4 Track 1-02"), "{words:?}");
    assert!(!words.iter().any(|word| word == "Album 4 Track 1-03"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn deleting_the_album(_cx: &mut TestAppContext) {
    let mut stage = open_on(RELEASES[0]).await;

    stage.choose("menu-line-10", 0);
    stage.within(album_page_in_grid("Confirm the delete", 1), |stage| {
        stage.grid.click("alert-answer-0");
    });
    assert_eq!(stage.calls("delete_album"), ["album-4"]);
    let mut left = Albums::flat(6);
    left.flat.remove(3);
    stage.grid.change(left);

    assert_eq!(stage.grid.open_album(), None);
    assert!(stage.grid.bounds(stage.grid.card_ids[3]).is_none());
    stage.finish();
}

/// Refuse `call`, the delete that the line `line` asks for, once the page has closed.
async fn refuse_after_close(line: &'static str, call: &str, argument: &str) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        let refusal =
            BridgeError::diagnostic(BridgeErrorCategory::Database, "the delete was refused");
        library.album_writes.write = Some(Err(refusal));
    })
    .await;
    stage.open_page(4, &page(4, &RELEASES, RELEASES[0]));
    stage.grid.line.hold(call);
    stage.choose(line, 0);
    stage.within(album_page_in_grid("Confirm the delete", 0), |stage| {
        stage.grid.click("alert-answer-0");
    });
    assert_eq!(stage.calls(call), [argument]);
    stage.within(album_page_in_grid("Close the page", 0), |stage| {
        stage.grid.click("album-panel-close");
    });
    assert_eq!(stage.grid.open_album(), None);

    stage.within(album_page_press("Show why the delete failed", 1), |stage| {
        stage.grid.line.release(call);
        stage.grid.settle();
    });

    assert_eq!(stage.alert_title().as_deref(), Some("Delete failed"));
    stage.finish();
}

mod failing_a_delete_after_the_page_closed {
    use super::*;

    #[gpui::test]
    async fn for_a_release(_cx: &mut TestAppContext) {
        refuse_after_close("menu-line-9", "delete_release", "release-4").await;
    }

    #[gpui::test]
    async fn for_the_album(_cx: &mut TestAppContext) {
        refuse_after_close("menu-line-10", "delete_album", "album-4").await;
    }
}

#[gpui::test]
async fn finishing_a_release_delete_over_another_album(_cx: &mut TestAppContext) {
    let mut stage = open_on(RELEASES[0]).await;
    stage.grid.line.hold("delete_release");
    stage.choose("menu-line-9", 0);
    stage.grid.click("alert-answer-0");
    stage.open_page(5, &page(5, &["release-5"], "release-5"));

    stage.within(album_page_press("Answer the delete", 0), |stage| {
        stage.grid.line.release("delete_release");
        stage.grid.settle();
    });

    assert_eq!(stage.grid.open_album().as_deref(), Some("album-5"));
    stage.finish();
}
