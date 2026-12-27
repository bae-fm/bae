use super::*;
use crate::test_support::{seeded_library, SeededLibrary};
use bae_app_base::CancellationToken;
use bae_bridge_shared::lists::view::{BridgeRowsOnScreen, ListView, ListViewValue};
use bae_util::test_channels::HANG_GUARD;

/// A seeded library playing its release from the first track, so the queue's
/// context lane is the one a real play fills. The tracks have no audio file, so
/// preparing the first track fails fast; that failure stops playback and leaves
/// the queue the play set.
async fn playing_library(track_count: usize) -> SeededLibrary {
    let seeded = seeded_library(track_count).await;
    play_from(&seeded, 0).await;
    seeded
}

/// Play the seeded release from the track at `first`.
async fn play_from(seeded: &SeededLibrary, first: usize) {
    let played = seeded
        .library
        .playback()
        .play_release(seeded.release_id.clone(), Some(seeded.track_ids[first].clone()), false)
        .await
        .expect("the play is answered");
    assert_eq!(played, bae_playback::PlayOutcome::Playing);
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
        value.rows.entries.iter().map(|item| item.track.track_id.clone()).collect::<Vec<_>>()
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
    library
        .playback()
        .skip_to_entry(first.rows.entries[0].entry_id.parse().unwrap())
        .await
        .unwrap();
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

/// A move of another track renumbers the places between its old and new one,
/// so the kept track's place changes while the track stays.
#[tokio::test]
async fn a_move_of_another_track_moves_the_kept_track_with_it() {
    let seeded = playing_library(40).await;
    let library = &seeded.library;
    wait_for_queue_context(library).await;
    let lane = upcoming_window(library, false, ListWindow::top(39));
    let entries: Vec<_> = tokio::time::timeout(HANG_GUARD, lane.next())
        .await
        .unwrap()
        .unwrap()
        .rows
        .entries
        .iter()
        .map(|row| row.entry_id.parse().unwrap())
        .collect();
    let (view, task) = ListView::open(
        upcoming_list(library, false),
        BridgeRowsOnScreen { first: 10, last: 14, keeps_top_row: true },
        CancellationToken::new(),
        library.store().undelivered_changes(),
    );
    #[expect(clippy::disallowed_methods, reason = "test code: it runs the view's task")]
    let task = tokio::spawn(task);
    let kept = |value: &ListViewValue<Rows>, position: u64| {
        let at = usize::try_from(position - value.before.row).unwrap();
        value.rows.entries[at].entry_id.parse::<bae_playback::QueueEntryId>().unwrap()
    };
    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!(kept(&first, 10), entries[10]);

    // A track from below the kept one, above it.
    let gap = bae_playback::QueueGap::Above(entries[7].clone());
    library.playback().reorder_entry(entries[20].clone(), gap).await.unwrap();
    let above = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!((above.top_row_moved_by, kept(&above, 11)), (1, entries[10].clone()));

    // A track from above the kept one, below it.
    let gap = bae_playback::QueueGap::Below(entries[14].clone());
    library.playback().reorder_entry(entries[7].clone(), gap).await.unwrap();
    let below = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!((below.top_row_moved_by, kept(&below, 10)), (-1, entries[10].clone()));

    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task).await.unwrap().unwrap();
}

/// A play numbers the lane's places from 1 again, so another track takes the
/// place of the one a screen keeps on top. The new lane lacks that row, and the
/// window stays at the screen's positions.
#[tokio::test]
async fn a_new_play_leaves_a_kept_window_at_its_position() {
    let seeded = seeded_library(40).await;
    let (library, track_ids) = (&seeded.library, &seeded.track_ids);
    play_from(&seeded, 20).await;
    wait_for_queue_context(library).await;
    let (view, task) = ListView::open(
        upcoming_list(library, false),
        BridgeRowsOnScreen { first: 0, last: 4, keeps_top_row: true },
        CancellationToken::new(),
        library.store().undelivered_changes(),
    );
    #[expect(clippy::disallowed_methods, reason = "test code: it runs the view's task")]
    let task = tokio::spawn(task);
    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!(first.rows.entries[0].track.track_id, track_ids[21]);

    play_from(&seeded, 0).await;
    let next = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!((next.before.row, &next.rows.entries[0].track.track_id), (0, &track_ids[1]));
    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task).await.unwrap().unwrap();
}
