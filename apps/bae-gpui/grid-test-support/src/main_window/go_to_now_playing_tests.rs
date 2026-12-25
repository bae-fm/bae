//! *Go to Now Playing* finds the paused track in its album from the far end of the grid.

use bae_gpui_bae_kit::{BridgeAlbumDetailRequest, BridgeRevealedTrackPlace};
use bae_gpui_work_budgets::go_to_now_playing_shortcut;
use gpui::{point, px, TestAppContext};

use super::app_stage::{answer_album_page, open, paints, paused_on, FIRST_ALBUM};
use crate::album_page::stage::{page, tracks};

#[gpui::test]
async fn go_to_now_playing_scrolls_to_the_tracks_row_far_down(_cx: &mut TestAppContext) {
    let track = "track-1-1-38";
    let mut app = open(|library| library.playback = paused_on(track, "Album 1 Track 1-38")).await;
    // The page opens with no spring, so the draws are those of the answers.
    app.cx.update(|cx| cx.set_reduce_motion(true));
    app.window.wheel(point(px(300.), px(300.)), point(0., -1_000.));
    app.settle().unwrap();
    assert!(!paints(&mut app, FIRST_ALBUM));

    let request = BridgeAlbumDetailRequest {
        album_id: "album-1".into(),
        chosen_release_id: Some("release-1".into()),
        track_id: Some(track.into()),
    };
    let mut shown = page(1, &["release-1"], "release-1");
    shown.track_list = tracks(1, 1, 40);
    // The 38th track is the 18th of the second column.
    shown.track_list.revealed_place =
        Some(BridgeRevealedTrackPlace { item_index: 37, group: 0, column: 1, row: 17 });
    app.counted(go_to_now_playing_shortcut(), |app| {
        app.window.shortcut("ctrl-l");
        answer_album_page(app, &request, &shown);
    });
    assert_eq!(
        app.host.line.arguments("subscribe_album_track_list.set_id"),
        [format!("{request:?}")]
    );

    let row = app.window.visual.debug_bounds("album-track-track-1-1-38");
    let row = row.expect("the revealed track's row is drawn");
    let window = app.window.visual.update(|window, _| window.viewport_size());
    assert!(row.top() >= px(0.) && row.bottom() <= window.height, "{row:?}");
    app.finish();
}
