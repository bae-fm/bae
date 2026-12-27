//! The playback screens' first values over a library where nothing has
//! played.

use crate::test_support::{playback, pull_until, seeded_library};
use crate::{BridgePreviewState, BridgeRepeatMode};
use bae_bridge_shared::lists::view::BridgeRowsOnScreen;

/// Each answers the library as it stands at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_pull_answers_at_once_over_an_idle_queue() {
    let seeded = seeded_library(0).await;
    let playback = playback(&seeded.library);

    let queue = playback.subscribe_queue_status();
    let status = pull_until(|| queue.clone().next(), |_| true).await;
    assert!(!status.has_next);
    assert!(matches!(status.repeat_mode, BridgeRepeatMode::Off));
    let up_next = playback.subscribe_up_next();
    assert!(pull_until(|| up_next.clone().next(), |_| true).await.entries.is_empty());
    let preview = playback.subscribe_preview();
    let held = pull_until(|| preview.clone().next(), |_| true).await;
    assert!(matches!(held, BridgePreviewState::Idle));
}

/// With nothing playing the upcoming list's view holds no rows and its count
/// is zero.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_upcoming_list_of_an_idle_queue_is_empty() {
    let seeded = seeded_library(0).await;
    let playback = playback(&seeded.library);
    let rows = BridgeRowsOnScreen { first: 0, last: 9, keeps_top_row: false };
    let window = playback.subscribe_upcoming_view(false, rows);
    let count = playback.subscribe_upcoming_count(false);

    let listed = pull_until(|| window.clone().next(), |_| true).await;
    assert!(listed.rows.is_empty() && listed.start == 0);
    assert_eq!(pull_until(|| count.clone().next(), |_| true).await, 0);
}
