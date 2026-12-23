use crate::track_actions::playlists;

use super::*;

/// Play, Play next, Add to queue, then Add to playlist, whose submenu starts on
/// the first playlist.
const INTO_PLAYLISTS: &str = "down down down down right";

async fn stage_with_a_playlist() -> Stage {
    Stage::open(one_side(4, BridgeTrackRating::Hidden), playlists).await
}

#[gpui::test]
async fn adding_a_track_to_a_playlist(_cx: &mut TestAppContext) {
    let mut stage = stage_with_a_playlist().await;
    stage.open_menu(2);
    stage.window.press_in_menu(INTO_PLAYLISTS, 1);
    let tracks = ["track-2"];
    assert_eq!(stage.window.calls("append_picked"), [format!("playlist-2, Release, {tracks:?}")]);
    stage.finish();
}

#[gpui::test]
async fn adding_picked_tracks_to_a_playlist(_cx: &mut TestAppContext) {
    let mut stage = stage_with_a_playlist().await;
    stage.pick([3, 2]);
    stage.open_menu(3);
    stage.window.press_in_menu(INTO_PLAYLISTS, 1);
    let tracks = ["track-2", "track-3"];
    assert_eq!(stage.window.calls("append_picked"), [format!("playlist-2, Release, {tracks:?}")]);
    stage.finish();
}
