//! Where playback is, as the surfaces that show it pull it.

use bae_util::test_channels::HANG_GUARD;

use crate::test_support::{playback, seeded_library};

/// When nothing has played, the timeline's first value has no library or
/// preview position. Cancelling the subscription makes the next pull return
/// Cancelled.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_timeline_starts_with_no_line_until_cancelled() {
    let seeded = seeded_library(0).await;
    let timeline = playback(&seeded.library).subscribe_playback_timeline();

    let first = tokio::time::timeout(HANG_GUARD, timeline.clone().next())
        .await
        .expect("the first value in time")
        .expect("the pull reads");
    assert_eq!(first, crate::BridgePlaybackTimeline { library: None, preview: None });

    timeline.clone().cancel().await.unwrap();
    assert!(matches!(
        timeline.clone().next().await,
        Err(bae_bridge_shared::BridgeError::Cancelled)
    ));
}
