use super::super::tests::queue_tracks;
use super::*;
use crate::types::BridgeUpNext;
use bae_playback::tables::{
    ContextFill, ManualPlace, PlaybackQueueTables, ReleaseStart, TracksStart,
};
use bae_records::test_fixtures::RELEASE_A;
use bae_store::test_fixtures::query_plan::{unbound_plan, PlanOf};
use bae_util::test_channels::HANG_GUARD;

async fn open_lane(store: &Store, shuffled: bool) -> PlaybackQueueTables {
    let queue = PlaybackQueueTables::new(store.clone());
    queue.set_shuffle(shuffled).await.unwrap();
    queue
        .fill(ContextFill::Release {
            release_id: RELEASE_A.to_string(),
            start: ReleaseStart::First,
        })
        .await
        .unwrap();
    queue
}

#[tokio::test]
async fn a_queue_reorder_reruns_only_the_upcoming_window_it_changes() {
    use bae_playback::QueueGap;
    use bae_store::ListWindow;

    let (store, _home, track_ids) = queue_tracks(8).await;
    let queue = open_lane(&store, false).await;
    let store = &store;
    let upper_start = upcoming_key_at(store, false, 3).await.unwrap().unwrap();
    let mut top = subscribe_upcoming_window(store, false, ListWindow::top(3));
    let mut upper =
        subscribe_upcoming_window(store, false, ListWindow { from: Some(upper_start), limit: 4 });
    top.next_inline().await.unwrap().result.unwrap();
    let upper_rows = upper.next_inline().await.unwrap().result.unwrap().read;
    let (last, _) = upper_rows.rows.last().unwrap();
    assert_eq!(last.track.track_id, track_ids[7]);
    // Above the window's first row.
    let gap = QueueGap::Above(upper_rows.rows[0].0.entry_id.parse().unwrap());
    let moved = queue.reorder(last.entry_id.parse().unwrap(), gap).await.unwrap();
    assert_eq!(moved, Some(6));

    assert!(upper.is_marked_for_rerun());
    assert!(!top.is_marked_for_rerun());
    let moved = upper.next_inline().await.unwrap().result.unwrap().read;
    assert_eq!(moved.rows[0].0.track.track_id, track_ids[7]);
}

#[tokio::test]
async fn the_upcoming_read_counts_places_and_follows_both_orders() {
    let (store, _home, tracks) = queue_tracks(8).await;
    let queue = open_lane(&store, false).await;
    let read = async |shuffled| {
        let mut query = subscribe_upcoming_window(&store, shuffled, ListWindow::top(12));
        let first = tokio::time::timeout(HANG_GUARD, query.next_inline())
            .await
            .unwrap()
            .unwrap()
            .result
            .unwrap();
        first.read.rows.into_iter().map(|(entry, _)| entry.track.track_id).collect::<Vec<_>>()
    };
    assert_eq!(read(false).await, tracks[1..]);

    queue.set_shuffle(true).await.unwrap();
    let mut expected = queue.context_order().await.unwrap();
    expected.remove(0);
    assert_eq!(read(true).await, expected);
    assert_eq!(read(false).await, tracks[1..]);

    let mut count = subscribe_upcoming_count(&store, true);
    assert_eq!(count.next_inline().await.unwrap().unwrap(), 7);
    let last = upcoming_key_at(&store, true, 6).await.unwrap().unwrap();
    let mut window =
        subscribe_upcoming_window(&store, true, ListWindow { from: Some(last), limit: 2 });
    let read = window.next_inline().await.unwrap().result.unwrap().read;
    assert_eq!(read.before.row, 6);
    assert_eq!(read.rows.len(), 1);
    assert_eq!(read.rows[0].0.track.track_id, expected[6]);
}

async fn assert_upcoming_keys(shuffled: bool) {
    let (store, _home, _tracks) = queue_tracks(8).await;
    let queue = open_lane(&store, shuffled).await;
    let mut window = subscribe_upcoming_window(&store, shuffled, ListWindow::top(12));
    let rows = window.next_inline().await.unwrap().result.unwrap().read.rows;
    let key_at = async |position| upcoming_key_at(&store, shuffled, position).await.unwrap();
    assert_eq!(key_at(2).await.as_ref(), Some(&rows[2].1));
    let last = rows.last().map(|(_, key)| key);
    assert_eq!(key_at(rows.len() as u64).await.as_ref(), last);
    assert_eq!(key_at(u64::MAX).await.as_ref(), last);

    queue.clear_context().await.unwrap();
    assert_eq!(key_at(0).await, None);
}

/// Each window names the play that filled the lane, also one that starts past
/// the end of another play's rows and so has none.
async fn assert_upcoming_windows_name_their_play(shuffled: bool) {
    let (store, _home, _tracks) = queue_tracks(4).await;
    let queue = open_lane(&store, shuffled).await;
    let mut top = subscribe_upcoming_window(&store, shuffled, ListWindow::top(12));
    let first = top.next_inline().await.unwrap().result.unwrap().play.expect("a filled lane");
    // A window from a place no lane of four tracks reaches.
    let past = ListWindow { from: Some(key_of(0, 100)), limit: 2 };
    let mut past = subscribe_upcoming_window(&store, shuffled, past);
    let mut read_past = async || {
        let window = past.next_inline().await.unwrap().result.unwrap();
        assert_eq!(window.read.rows.len(), 0);
        window.play
    };
    assert_eq!(read_past().await, Some(first));

    let fill =
        ContextFill::Release { release_id: RELEASE_A.to_string(), start: ReleaseStart::First };
    queue.fill(fill).await.unwrap();

    let second = read_past().await;
    assert!(second.is_some_and(|second| second != first), "another play: {second:?}");
    queue.clear_context().await.unwrap();
    assert_eq!(read_past().await, None);
}

#[tokio::test]
async fn an_ordered_upcoming_window_names_the_play_that_filled_the_lane() {
    assert_upcoming_windows_name_their_play(false).await;
}

#[tokio::test]
async fn a_shuffled_upcoming_window_names_the_play_that_filled_the_lane() {
    assert_upcoming_windows_name_their_play(true).await;
}

#[tokio::test]
async fn an_ordered_upcoming_position_names_its_row_or_the_last() {
    assert_upcoming_keys(false).await;
}

#[tokio::test]
async fn a_shuffled_upcoming_position_names_its_row_or_the_last() {
    assert_upcoming_keys(true).await;
}

#[tokio::test]
async fn the_queue_reads_follow_the_source_and_manual_lane() {
    use super::super::queue;
    use crate::types::BridgePlaybackSourceKind;

    let (store, _home, tracks) = queue_tracks(4).await;
    let mut status = queue::subscribe_queue_status(&store);
    let mut up_next = queue::subscribe_up_next(&store);
    assert!(status.next_inline().await.unwrap().unwrap().context.is_none());
    assert!(up_next.next_inline().await.unwrap().unwrap().entries.is_empty());
    let tables = open_lane(&store, false).await;
    let context = status.next_inline().await.unwrap().unwrap().context.unwrap();
    assert_eq!(context.kind, BridgePlaybackSourceKind::Release);
    assert_eq!(context.source_title.as_deref(), Some("Album Title A"));

    tables.add_manual(vec![tracks[3].clone()], ManualPlace::End).await.unwrap();
    let row = up_next.next_inline().await.unwrap().unwrap().entries.remove(0);
    assert_eq!(row.track.track_id, tracks[3]);
    assert!(matches!(row.entry_id.parse(), Ok(bae_playback::QueueEntryId::Manual(_))));

    let mut session = queue::subscribe_session_up_next(&store, 2);
    let next = session.next_inline().await.unwrap().unwrap();
    assert_eq!(next[0], row);
    assert_eq!(next[1].track.track_id, tracks[1]);
    tables.clear_manual().await.unwrap();
    assert!(up_next.next_inline().await.unwrap().unwrap().entries.is_empty());

    tables
        .fill(ContextFill::Tracks { tracks: tracks.into(), start: TracksStart::Index(0) })
        .await
        .unwrap();
    let context = status.next_inline().await.unwrap().unwrap().context.unwrap();
    assert_eq!(context.kind, BridgePlaybackSourceKind::Tracks);
    assert_eq!(context.source_title, None);
}

async fn assert_session_up_next(shuffled: bool, limit: u32) {
    use super::super::queue::subscribe_session_up_next;

    let (store, _home, tracks) = queue_tracks(6).await;
    let queue = open_lane(&store, shuffled).await;
    let manual = &tracks[4..];
    queue.add_manual(manual.to_vec(), ManualPlace::End).await.unwrap();
    let context = queue.context_order().await.unwrap();
    let expected: Vec<_> =
        manual.iter().chain(&context[1..]).take(usize::try_from(limit).unwrap()).cloned().collect();

    let mut session = subscribe_session_up_next(&store, limit);
    let track_ids: Vec<_> = session
        .next_inline()
        .await
        .unwrap()
        .unwrap()
        .into_iter()
        .map(|entry| entry.track.track_id)
        .collect();
    assert_eq!(track_ids, expected);
}

#[tokio::test]
async fn the_media_session_lists_the_manual_lane_then_the_ordered_lane() {
    assert_session_up_next(false, 100).await;
}

#[tokio::test]
async fn the_media_session_lists_the_manual_lane_then_the_shuffled_lane() {
    assert_session_up_next(true, 100).await;
}

#[tokio::test]
async fn the_media_session_limits_the_ordered_lane_after_the_manual_lane() {
    assert_session_up_next(false, 3).await;
}

#[tokio::test]
async fn the_media_session_limits_the_shuffled_lane_after_the_manual_lane() {
    assert_session_up_next(true, 3).await;
}

#[tokio::test]
async fn the_media_session_limits_the_manual_lane_before_the_ordered_lane() {
    assert_session_up_next(false, 1).await;
}

#[tokio::test]
async fn the_media_session_limits_the_manual_lane_before_the_shuffled_lane() {
    assert_session_up_next(true, 1).await;
}

#[tokio::test]
async fn the_media_session_returns_no_ordered_entries_with_a_zero_limit() {
    assert_session_up_next(false, 0).await;
}

#[tokio::test]
async fn the_media_session_returns_no_shuffled_entries_with_a_zero_limit() {
    assert_session_up_next(true, 0).await;
}

async fn queued_cover(
    read: &mut coven::LiveQuery<BridgeUpNext, DbError>,
) -> bae_bridge_shared::BridgeImageRef {
    tokio::time::timeout(HANG_GUARD, read.next_inline())
        .await
        .unwrap()
        .unwrap()
        .unwrap()
        .entries
        .into_iter()
        .next()
        .unwrap()
        .track
        .display
        .cover_image
        .expect("the queued track has a cover")
}

#[tokio::test]
async fn up_next_follows_the_cover_of_an_albums_only_release() {
    use super::super::queue::subscribe_up_next;
    use bae_records::test_fixtures::{test_records, write_cover};

    let (store, _home, tracks) = queue_tracks(1).await;
    let records = test_records(&store);
    let original = write_cover(&records, RELEASE_A, "original cover").await;
    PlaybackQueueTables::new(store.clone()).add_manual(tracks, ManualPlace::End).await.unwrap();
    let mut up_next = subscribe_up_next(&store);
    let cover = queued_cover(&mut up_next).await;
    assert_eq!(cover.id, RELEASE_A);
    assert_eq!(cover.version, original);

    let replacement = write_cover(&records, RELEASE_A, "replacement cover").await;
    let changed = queued_cover(&mut up_next).await;
    assert_ne!(replacement, original);
    assert_eq!(changed.version, replacement);
}

#[tokio::test]
async fn up_next_shows_the_cover_of_the_tracks_non_primary_release() {
    use super::super::queue::subscribe_up_next;
    use bae_records::test_fixtures::{person_album_release, test_records, write_cover, ALBUM_A};

    let (store, _home) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = test_records(&store);
    let other_release = bae_util::test_ids::test_uuid("other-release");
    let other_track = bae_util::test_ids::test_uuid("other-track");
    person_album_release()
        .release(ALBUM_A, &other_release)
        .tracks(&other_release, &[(&other_track, "Other Track Title")])
        .write(&records)
        .await;
    records.set_album_primary_release(ALBUM_A, RELEASE_A).await.unwrap();
    write_cover(&records, RELEASE_A, "primary release cover").await;
    let version = write_cover(&records, &other_release, "other release cover").await;

    PlaybackQueueTables::new(store.clone())
        .add_manual(vec![other_track], ManualPlace::End)
        .await
        .unwrap();
    let mut up_next = subscribe_up_next(&store);
    let cover = queued_cover(&mut up_next).await;
    assert_eq!(cover.id, other_release);
    assert_eq!(cover.version, version);
}

#[tokio::test]
async fn the_upcoming_reads_seek_into_each_lane_order() {
    let (store, _home, _tracks) = queue_tracks(3).await;
    let ordered: [PlanOf; 5] = [
        WindowTopOrdered::SQL,
        WindowFromOrdered::SQL,
        CountOrdered::SQL,
        CountBeforeOrdered::SQL,
        LastOfFirstOrdered::SQL,
    ];
    let shuffled: [PlanOf; 5] = [
        WindowTopShuffled::SQL,
        WindowFromShuffled::SQL,
        CountShuffled::SQL,
        CountBeforeShuffled::SQL,
        LastOfFirstShuffled::SQL,
    ];
    for (column, index, reads) in [("ordered", 1, ordered), ("shuffled", 2, shuffled)] {
        for (at, read) in reads.into_iter().enumerate() {
            let plan = unbound_plan(&store, read).await.join(" | ");
            let seek = format!("INDEX sqlite_autoindex_playback_context_{index} ({column}>?");
            assert!(plan.contains(&seek), "{column} read {at}: {plan}");
            if at < 2 {
                assert!(
                    plan.contains("SEARCH track USING INDEX sqlite_autoindex_tracks_1 (id=?)")
                        && !plan.contains("USE TEMP B-TREE FOR ORDER BY"),
                    "{column} window {at}: {plan}"
                );
            }
        }
    }
}

#[tokio::test]
async fn the_session_up_next_list_is_planned_on_the_indexes() {
    use super::super::queue::SessionUpNext;

    let (store, _home, _tracks) = queue_tracks(3).await;
    let plan = unbound_plan(&store, SessionUpNext::SQL).await.join(" | ");
    for walk in [
        "SCAN manual USING INDEX sqlite_autoindex_playback_manual_1",
        "SEARCH lane USING INDEX sqlite_autoindex_playback_context_1 (ordered>?)",
        "SEARCH lane USING INDEX sqlite_autoindex_playback_context_2 (shuffled>?)",
        "SEARCH track USING INDEX sqlite_autoindex_tracks_1 (id=?)",
    ] {
        assert!(plan.contains(walk), "{walk}: {plan}");
    }
    assert!(!plan.contains("SCAN lane"), "{plan}");
}
