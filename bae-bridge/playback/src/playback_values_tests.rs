//! What playback is doing, as the app pulls it.

use crate::test_support::{playback, pull_until, seeded_library};
use crate::{BridgePlaybackValueState, BridgeQueueGap};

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

    // The volume's save returns once the pulls took the new level.
    let changes = seeded.library.store().undelivered_changes();
    let (saved, taken) = changes
        .save_after_the_app_takes(playback.clone().set_volume(0.4), || values.clone().next())
        .await;
    saved.unwrap();
    assert_eq!(taken.volume, 0.4);
    let (saved, taken) = changes
        .save_after_the_app_takes(playback.clone().set_muted(true), || values.clone().next())
        .await;
    saved.unwrap();
    assert_eq!((taken.volume, taken.is_muted), (0.4, true));

    values.clone().cancel().await.unwrap();
    assert!(matches!(values.clone().next().await, Err(bae_bridge_shared::BridgeError::Cancelled)));
}

/// A queue reorder returns once the app has taken Up Next in its new order and
/// asked past it, so a drag's row stays where the person dropped it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_queue_reorder_returns_after_the_app_took_the_new_order() {
    let seeded = seeded_library(2).await;
    let playback = playback(&seeded.library);
    let changes = seeded.library.store().undelivered_changes();
    let up_next = playback.subscribe_up_next();
    pull_until(|| up_next.clone().next(), |_| true).await;
    let (added, rows) = changes
        .save_while_pulling(playback.clone().add_to_queue(seeded.track_ids.clone()), || {
            up_next.clone().next()
        })
        .await;
    assert_eq!(added.unwrap(), 2);
    let queued = rows.last().expect("Up Next took the tracks");
    let (first, second) = (queued.entries[0].entry_id.clone(), queued.entries[1].entry_id.clone());

    let gap = BridgeQueueGap::Below { entry_id: second };
    let reorder = playback.clone().reorder_entry(first.clone(), gap);
    let (moved, taken) = changes.save_after_the_app_takes(reorder, || up_next.clone().next()).await;
    assert_eq!(moved.unwrap(), Some(0));
    assert_eq!(taken.entries[1].entry_id, first);
}
