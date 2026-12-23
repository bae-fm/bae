//! The glide of the parts of a track that this computer has.

use std::time::Duration;

use bae_gpui_components::GpuiSlimTrack;
use bae_gpui_work_budgets::{
    HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS, HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS,
};
use gpui::{px, TestAppContext};

use crate::playback_panes_app_tests::view_stage::{ViewStage, TRACK};

async fn check_growth(frame: Duration, draws: usize) {
    let mut stage: ViewStage<GpuiSlimTrack> =
        ViewStage::open(px(400.), |_, _| {}, |sources, cx| sources.held_track(cx)).await;
    let left = stage.along("seek-bar-track", 0.).x;
    let width = stage.along("seek-bar-track", 1.).x - left;

    stage.hold_parts(TRACK, Some(&[(0., 0.4)]));
    assert_eq!(stage.draws_at(frame), 1, "a stretch that appears shows at once");
    assert_eq!(stage.painted_parts(left, width).len(), 1);

    stage.hold_parts(TRACK, Some(&[(0., 0.6)]));
    assert_eq!(stage.draws_at(frame), draws, "a grown stretch glides its end");
    assert!((stage.painted_parts(left, width)[0].1 - 0.6).abs() < 0.01);

    stage.hold_parts(TRACK, Some(&[(0., 0.6), (0.75, 0.875)]));
    assert_eq!(stage.draws_at(frame), 1, "a stretch that appears shows at once");
    assert!((stage.painted_parts(left, width)[1].1 - 0.125).abs() < 0.01);
    stage.finish();
}

#[gpui::test]
async fn held_stretches_glide_their_growth_at_60_hz(_cx: &mut TestAppContext) {
    check_growth(Duration::from_nanos(16_666_667), HELD_STRETCH_GLIDE_AT_60_HZ_DRAWS).await;
}

#[gpui::test]
async fn held_stretches_glide_their_growth_at_120_hz(_cx: &mut TestAppContext) {
    check_growth(Duration::from_nanos(8_333_334), HELD_STRETCH_GLIDE_AT_120_HZ_DRAWS).await;
}
