use super::*;

#[gpui::test]
async fn command_click_picks_the_track(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    stage.click_row(album_page_press("Pick a track", 0), 2, Modifiers::control());
    assert_eq!(stage.picked_rows(4), [2]);
    stage.finish();
}

#[gpui::test]
async fn shift_click_picks_the_range(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |library| {
        library.track_lists.range =
            Some(Ok(vec!["track-1".into(), "track-2".into(), "track-3".into()]));
    })
    .await;
    stage.click_row(album_page_press("Pick a track", 0), 1, Modifiers::control());
    stage.click_row(album_page_press("Pick a range", 1), 3, Modifiers::shift());
    assert_eq!(stage.picked_rows(4), [1, 2, 3]);
    assert_eq!(stage.window.calls("ids_between"), ["Release, track-1, track-3"]);
    stage.finish();
}

#[gpui::test]
async fn plain_click_clears_the_picks(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    stage.click_row(album_page_press("Pick a track", 0), 1, Modifiers::control());
    assert_eq!(stage.picked_rows(4), [1]);
    stage.click_row(album_page_press("Clear the picks", 0), 2, Modifiers::none());
    assert!(stage.picked_rows(4).is_empty());
    stage.finish();
}
