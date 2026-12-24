//! *Delete album…* from a card's menu.

use bae_gpui_work_budgets::library_press;
use gpui::TestAppContext;

use super::stage::{Fixture, LibraryStage};

/// Ask to delete album 38 from its card's menu.
fn ask_to_delete(stage: &mut LibraryStage) {
    stage.right_click("album-card-album-38-");
    // Play, Add to queue, Add next, a divider, Delete album….
    stage.click("menu-line-4");
    assert!(stage.shows("alert-answer-0"), "{:?}", stage.words());
}

#[gpui::test]
async fn delete_takes_the_album_from_the_grid(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    ask_to_delete(&mut stage);

    stage.within(library_press("Delete an album", 4), |stage| {
        stage.click("alert-answer-0");
        stage.change_albums((1..=40).filter(|&number| number != 38).collect());
    });

    assert_eq!(stage.calls("delete_album"), ["album-38"]);
    assert!(!stage.shows("album-card-album-38-"));
    assert!(stage.shows("album-card-album-39-"));
    stage.close();
}

#[gpui::test]
async fn a_failed_delete_keeps_the_album_open(cx: &mut TestAppContext) {
    let fixture = Fixture { delete_fails: true, ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    stage.click_opening("album-card-album-38-");
    stage.answer_album_page(38);
    ask_to_delete(&mut stage);

    stage.within(library_press("Delete an album that cannot be", 2), |stage| {
        stage.click("alert-answer-0");
    });

    assert_eq!(stage.calls("delete_album"), ["album-38"]);
    assert_eq!(stage.alert_title().as_deref(), Some("Delete failed"));
    // The album's card and its open page stay.
    assert!(stage.shows("album-card-album-38-"));
    assert!(stage.paints("Album 38 Track 1-01"), "{:?}", stage.words());
    stage.close();
}
