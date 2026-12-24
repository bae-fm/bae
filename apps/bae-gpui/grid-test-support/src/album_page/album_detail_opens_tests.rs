//! Opening an album's page with a click on its card in the grid.

use bae_gpui_bae_kit::BridgeRevealedTrackPlace;
use bae_gpui_work_budgets::album_page_in_grid;
use gpui::{px, TestAppContext};

use super::stage::{page, tracks, PageStage, WINDOW_HEIGHT};
use crate::grid_fixture::{scroll_budget, Albums, GridFixture};

/// The height the grid's last draw scrolls over, which an open page adds its own to.
fn content_height(fixture: &mut GridFixture) -> f64 {
    let grid = fixture.grid.clone();
    fixture.read(|cx| grid.read(cx).scroll_place()).expect("the grid has drawn").1
}

#[gpui::test]
async fn shows_its_tracks_within_the_budget(_cx: &mut TestAppContext) {
    // The library's oldest album, last in the grid, of twelve discs.
    let mut stage = PageStage::open(Albums::flat(40), |_| {}).await;
    let mut open = page(40, &["release-40"], "release-40");
    open.track_list = tracks(40, 12, 13);
    stage.grid.scroll(100_000.);
    let mut heights = vec![content_height(&mut stage.grid)];
    stage.within(album_page_in_grid("Open an album's page", 4), |stage| {
        let card = stage.grid.card_ids[39];
        stage.grid.window.click(card);
        stage.grid.answer_before_any_frame();
        stage.owe_album(stage.request(), &open);
        heights.extend(stage.grid.answer_reading_each(content_height));
        stage.grid.settle();
    });
    // The page takes its full height below the last row once it has read what it shows, and
    // keeps it.
    let (closed, shown) = (heights[0], content_height(&mut stage.grid));
    assert!(shown > closed, "{heights:?} then {shown}");
    assert!(heights.iter().all(|height| *height == closed || *height == shown), "{heights:?}");

    // The page opens below the window and builds none of its rows.
    let (first, last) = ("album-track-track-40-1-1", "album-track-track-40-12-13");
    assert_eq!([stage.grid.bounds(first), stage.grid.bounds(last)], [None, None]);
    stage.within(scroll_budget(), |stage| stage.grid.scroll(100_000.));
    assert!(stage.grid.shows_whole(last));
    let shown = stage.grid.bounds(first);
    assert!(shown.is_none_or(|row| row.bottom() <= px(0.)), "{shown:?}");
    stage.finish();
}

#[gpui::test]
async fn reveal_builds_the_open_details_unbuilt_row(_cx: &mut TestAppContext) {
    // The library's oldest album, last in the grid, of twelve discs.
    let mut stage = PageStage::open(Albums::flat(40), |_| {}).await;
    let mut open = page(40, &["release-40"], "release-40");
    open.track_list = tracks(40, 12, 13);
    stage.grid.scroll(100_000.);
    stage.open_page(40, &open);
    stage.grid.reveal("album-40", None);
    // The last track of the last disc lies below the window while the album's card stands at
    // the top.
    let (first, last) = ("album-track-track-40-1-1", "album-track-track-40-12-13");
    assert!(stage.grid.shows_whole(first));
    let shown = stage.grid.bounds(last);
    assert!(shown.is_none_or(|row| row.top() >= px(WINDOW_HEIGHT)), "{shown:?}");
    stage.grid.flashed();

    // Core says where the revealed track's row is: the last of the second column of the last
    // disc's seven and six.
    let mut revealed = open;
    revealed.track_list.revealed_place =
        Some(BridgeRevealedTrackPlace { item_index: 155, group: 11, column: 1, row: 5 });
    stage.reveal_track("album-40", "track-40-12-13", &revealed);

    assert_eq!(stage.grid.flashed(), ["track-40-12-13"]);
    assert!(stage.grid.shows_whole(last));
    stage.finish();
}
