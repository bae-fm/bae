use super::*;
use crate::test_support::{seeded_library, SeededLibrary};
use bae_util::test_channels::HANG_GUARD;

/// A seeded library playing its release from the first track, so the queue's
/// context lane is the one a real play fills. The tracks have no audio file, so
/// preparing the first track fails fast; that failure stops playback and leaves
/// the queue the play set.
async fn playing_library(track_count: usize) -> SeededLibrary {
    let seeded = seeded_library(track_count).await;
    let played = seeded
        .library
        .playback()
        .play_release(seeded.release_id.clone(), Some(seeded.track_ids[0].clone()), false)
        .await
        .expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);
    seeded
}

async fn wait_for_queue_context(library: &OpenLibrary) {
    let values = library
        .manager()
        .values_until_closed(crate::reads::queue::subscribe_queue_status(library.store()));
    loop {
        let value = tokio::time::timeout(HANG_GUARD, values.next())
            .await
            .expect("queue subscription delivers")
            .expect("queue projection resolves");
        if value.context.is_some() {
            return;
        }
    }
}

/// The upcoming tracks are a list the queue screens read like any other: a
/// window of the lane's order from a key, which the screen moves on the same
/// live query, its own count, and the key at a position. Skipping ahead
/// moves the playing track, which moves the list's top, its count and the
/// window over it.
#[tokio::test]
async fn the_upcoming_list_follows_the_playing_track_through_its_window_and_count() {
    let seeded = playing_library(12).await;
    let (library, track_ids) = (&seeded.library, &seeded.track_ids);
    wait_for_queue_context(library).await;
    let top = |limit| ListWindow::top(limit);
    let window = upcoming_window(library, false, top(3));
    let ids = |value: &values::ListWindowValue<Rows>| {
        value.rows.iter().map(|item| item.track.track_id.clone()).collect::<Vec<_>>()
    };
    let first = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
    assert_eq!(ids(&first), track_ids[1..4].to_vec());

    // The same window object moves to later rows, from a key the list
    // gave.
    let key = reads::upcoming_key_at(library.store(), false, 6).await.unwrap().expect("a key at 6");
    window.set(ListWindow { from: Some(key), limit: 2 }).unwrap();
    let moved = loop {
        let value = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
        if ids(&value) == track_ids[7..9].to_vec() {
            break value;
        }
    };
    assert_eq!(moved.keys.len(), 2, "each row carries its key");

    // Skipping to the next track moves the list's top, and its count.
    window.set(top(3)).unwrap();
    let count = upcoming_count(library, false);
    let counted = tokio::time::timeout(HANG_GUARD, count.next()).await.unwrap().unwrap();
    assert_eq!(counted, 11);
    library.playback().skip_to_entry(first.rows[0].entry_id.parse().unwrap()).await.unwrap();
    let skipped = loop {
        let value = tokio::time::timeout(HANG_GUARD, window.next()).await.unwrap().unwrap();
        if ids(&value).first() == Some(&track_ids[2]) {
            break value;
        }
    };
    assert_eq!(ids(&skipped), track_ids[2..5].to_vec());
    loop {
        let counted = tokio::time::timeout(HANG_GUARD, count.next()).await.unwrap().unwrap();
        if counted == 10 {
            break;
        }
    }
}
