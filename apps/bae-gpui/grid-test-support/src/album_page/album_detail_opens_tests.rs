//! Opening an album's page with a click on its card in the grid.

use bae_gpui_bae_kit::BridgeRevealedTrackPlace;
use gpui::{px, TestAppContext};

use super::stage::{page, tracks, PageStage, WINDOW_HEIGHT};
use crate::grid_fixture::Albums;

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
