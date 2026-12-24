//! The main window while a track plays in its playback bar.

use std::time::UNIX_EPOCH;

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::{BridgePlaybackTimeline, BridgePlaybackValueState, BridgeTimelinePoint};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{fake_current_track, fake_now};
use bae_gpui_work_budgets::playback_position_changes;
use gpui::TestAppContext;

use super::app_stage::{open, paints, FIRST_ALBUM};

/// The line of the playing track, standing at `position_ms` of its three minutes.
fn line_at(position_ms: i64, seeks: u64) -> BridgePlaybackTimeline {
    let at = fake_now().duration_since(UNIX_EPOCH).expect("a time past 1970");
    let point = BridgeTimelinePoint {
        track_id: "track-1".into(),
        position_ms,
        duration_ms: Some(180_000),
        moving: true,
        at_ms: i64::try_from(at.as_millis()).expect("milliseconds fit"),
        seeks,
    };
    BridgePlaybackTimeline { library: Some(point), preview: None }
}

#[gpui::test]
async fn a_still_grid_beside_a_playing_bar_renders_no_tile(_cx: &mut TestAppContext) {
    let mut app = open(|library| {
        library.playback =
            BridgePlaybackValueState::Playing { track: fake_current_track("track-1") };
    })
    .await;
    let library = app.host.libraries[0].clone();
    library.publish_timeline(line_at(60_000, 0));
    app.settle().unwrap();
    assert!(paints(&mut app, FIRST_ALBUM));
    let work = app.counted(playback_position_changes(), |_| {
        library.publish_timeline(line_at(120_000, 1));
    });
    let tile = ViewWorkCounter::view_name::<GpuiAlbumTile>();
    assert!(work.values().any(|window| !window.renders.is_empty()), "the bar drew the position");
    assert!(work.values().all(|window| !window.renders.contains_key(tile)), "{work:?}");
    app.finish();
}
