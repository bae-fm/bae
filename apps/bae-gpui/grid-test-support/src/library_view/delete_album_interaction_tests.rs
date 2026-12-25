//! *Delete album…* from a card's menu.

use bae_gpui_work_budgets::{library_open_album_leaves, library_press, library_question_cancelled};
use gpui::{px, size, Pixels, TestAppContext};

use super::stage::{Fixture, LibraryStage};
use crate::grid_fixture::columns_budget;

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

    assert!(!stage.shows("alert-answer-0"));
    assert_eq!(stage.calls("delete_album"), ["album-38"]);
    assert!(!stage.shows("album-card-album-38-"));
    assert!(stage.shows("album-card-album-39-"));
    stage.close();
}

#[gpui::test]
async fn cancel_closes_the_question_and_keeps_the_albums_card(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    ask_to_delete(&mut stage);

    stage.within(library_question_cancelled(), |stage| {
        stage.click("alert-answer-1");
    });

    assert!(!stage.shows("alert-answer-0"));
    assert!(stage.shows("album-card-album-38-"));
    stage.close();
}

/// Hand on the answers of album 38's page one at a time, ahead of the grid's read of where the
/// list has the album. After each, the page is closed or still paints the album's tracks.
fn hand_on_page_answers(stage: &mut LibraryStage) {
    assert!(stage.browse.line.hand_on("subscribe_album_head"), "the head owes no answer");
    for read in
        ["subscribe_album_release_choices", "subscribe_album_release", "subscribe_album_track_list"]
    {
        assert_page_whole_or_closed(stage);
        // A page that has closed has ended its reads, which then owe nothing.
        stage.browse.line.hand_on(read);
    }
    assert_page_whole_or_closed(stage);
}

fn assert_page_whole_or_closed(stage: &mut LibraryStage) {
    stage.window.visual.run_until_parked();
    let open = stage.open_album();
    assert!(open.is_none() || stage.paints("Album 38 Track 1-01"), "{:?}", stage.words());
}

/// Hand on the answers that the library has no such album to the open page, which closes.
fn hand_on_page_answers_of_a_gone_album(stage: &mut LibraryStage) {
    for read in [
        "subscribe_album_head",
        "subscribe_album_release_choices",
        "subscribe_album_release",
        "subscribe_album_track_list",
    ] {
        // A page that has closed has ended its reads, which then owe nothing.
        stage.browse.line.hand_on(read);
        stage.window.visual.run_until_parked();
    }
}

#[gpui::test]
async fn deleting_the_open_album_keeps_its_page(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_opening("album-card-album-38-");
    stage.answer_album_page(38);
    ask_to_delete(&mut stage);
    let leaves = stage.album_leaves(38);
    stage.browse.line.change_on_next_write("delete_album", leaves);

    stage.within(library_press("Delete the open album", 7), |stage| {
        stage.window.click("alert-answer-0");
        stage.window.visual.run_until_parked();
        // The delete makes its change, and answers after the reads.
        assert!(stage.browse.line.hand_on("delete_album"), "the delete was not asked for");
        stage.window.visual.run_until_parked();
        hand_on_page_answers(stage);
        stage.settle();
    });

    assert_eq!(stage.calls("delete_album"), ["album-38"]);
    assert_eq!(stage.open_album(), None);
    assert!(!stage.shows("album-card-album-38-"));
    stage.close();
}

#[gpui::test]
async fn the_open_albums_detail_keeps_its_page(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_opening("album-card-album-38-");
    stage.answer_album_page(38);
    let leaves = stage.album_leaves(38);

    stage.within(library_open_album_leaves(), |stage| {
        leaves();
        hand_on_page_answers(stage);
        stage.settle();
    });

    assert_eq!(stage.calls("delete_album"), Vec::<String>::new());
    assert_eq!(stage.open_album(), None);
    assert!(!stage.shows("album-card-album-38-"));
    stage.close();
}

/// Open the only album of a grid grouped by artist and have it leave. The list's count and its
/// artists' groups answer apart, `first` ahead of the other.
async fn the_last_album_of_a_grouped_grid_leaves(cx: &mut TestAppContext, first: &str) {
    let mut stage = LibraryStage::open(Fixture { albums: 1, ..Fixture::default() }, cx).await;
    stage.group_albums(vec![1], &[("Singer", 1)]);
    stage.click_named("Group by artist");
    stage.click_opening("album-card-album-1-Singer");
    stage.answer_album_page(1);

    stage.group_albums_answering_first(Vec::new(), &[], first);

    assert!(stage.paints("No albums"), "{:?}", stage.words());
    assert_eq!(stage.open_album(), None);
    stage.close();
}

mod the_last_album_of_a_grouped_grid_leaves {
    use super::*;

    #[gpui::test]
    async fn as_the_sections_answer_first(cx: &mut TestAppContext) {
        super::the_last_album_of_a_grouped_grid_leaves(cx, "subscribe_album_sections").await;
    }

    #[gpui::test]
    async fn as_the_count_answers_first(cx: &mut TestAppContext) {
        super::the_last_album_of_a_grouped_grid_leaves(cx, "subscribe_list_count").await;
    }
}

#[gpui::test]
async fn failed_delete_says_delete_failed(cx: &mut TestAppContext) {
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

/// The id of the first card of the row that shows on top of the grid: the first row that is not
/// more than half scrolled past.
fn card_on_top(stage: &mut LibraryStage) -> &'static str {
    let top = stage.bounds("grid-view").origin.y;
    let cards = (1..=40).filter_map(|number| {
        let id: &'static str = format!("album-card-album-{number}-").leak();
        Some((id, stage.window.visual.debug_bounds(id)?))
    });
    let shown = cards.filter(|(_, card)| card.origin.y - top >= -card.size.height / 2.);
    let first = shown.min_by_key(|(_, card)| (card.origin.y, card.origin.x));
    first.expect("the grid shows a card").0
}

fn resize(stage: &mut LibraryStage, width: f32, height: f32) {
    stage.window.resize(size(px(width), px(height)));
    stage.settle();
}

fn top_of(stage: &mut LibraryStage, card: &'static str) -> Pixels {
    stage.bounds(card).origin.y
}

/// The grid stops short of the card on top as the window grows wider and higher, under an open
/// album that is then deleted on another device. The album's page answers for that before core says
/// where the cards stand.
#[gpui::test]
async fn an_album_the_page_finds_gone_keeps_the_way_back(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.wheel(-1000.);
    stage.settle();
    let ui = stage.browse.ui.clone();
    stage.window.visual.update(|_, cx| {
        ui.update(cx, |ui, cx| ui.select_album(Some("album-40".into()), cx));
    });
    stage.answer_album_page(40);
    stage.wheel(-1000.);
    stage.settle();
    let on_top = card_on_top(&mut stage);
    let left = top_of(&mut stage, on_top);
    resize(&mut stage, 1600., 1200.);
    assert_ne!(top_of(&mut stage, on_top), left, "the larger window reached the card on top");

    stage.browse.line.hold("subscribe_album_place");
    stage.album_leaves(40)();
    hand_on_page_answers_of_a_gone_album(&mut stage);
    assert_eq!(stage.open_album(), None);
    stage.browse.line.release("subscribe_album_place");
    stage.settle();
    assert!(!stage.shows("album-card-album-40-"));

    stage.within(columns_budget(), |stage| resize(stage, 1200., 900.));
    assert_eq!(top_of(&mut stage, on_top), left);
    stage.close();
}
