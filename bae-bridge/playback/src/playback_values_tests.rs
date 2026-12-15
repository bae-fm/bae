//! What playback is doing, as the app pulls it.

use crate::test_support::{playback, pull_until, seeded_library};
use crate::BridgePlaybackValueState;

/// The values start stopped at full volume with no failure and follow each
/// change playback makes; cancelling ends the pulls.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn playback_values_follow_playback_until_cancelled() {
    let seeded = seeded_library(0).await;
    let playback = playback(&seeded.library);
    let values = playback.subscribe_playback_values();

    let first = pull_until(|| values.clone().next(), |_| true).await;
    assert!(matches!(first.state, BridgePlaybackValueState::Stopped));
    assert_eq!((first.volume, first.is_muted), (1.0, false));
    assert!(first.failure.is_none());

    playback.clone().set_volume(0.4).await.unwrap();
    pull_until(|| values.clone().next(), |value| value.volume == 0.4).await;
    playback.set_muted(true);
    pull_until(|| values.clone().next(), |value| value.is_muted).await;

    values.clone().cancel().await.unwrap();
    assert!(matches!(values.clone().next().await, Err(bae_bridge_shared::BridgeError::Cancelled)));
}
