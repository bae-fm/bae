//! The answers of the commands that add to Up Next.

use crate::test_support::{playback, seeded_library};

/// Each command that adds tracks to Up Next returns how many tracks it added.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_add_returns_how_many_tracks_it_added() {
    let seeded = seeded_library(2).await;
    let playback = playback(&seeded.library);
    let tracks = seeded.track_ids.clone();

    let added = playback.clone().add_to_queue(tracks.clone()).await;
    assert_eq!(added.expect("add the tracks"), 2);
    let added = playback.clone().add_next(vec![tracks[0].clone()]).await;
    assert_eq!(added.expect("add the track next"), 1);
    let added = playback.clone().insert_in_queue(tracks, 1).await;
    assert_eq!(added.expect("insert the tracks"), 2);
}
