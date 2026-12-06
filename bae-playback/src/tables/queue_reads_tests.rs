use super::*;
use crate::tables::tests::*;
use crate::tables::{queue_upcoming, ContextFill, ManualPlace, PlaybackQueueTables, ReleaseStart};
use bae_records::test_fixtures::chunked_tracks::SQL_MAX_IN_VARS;

#[tokio::test]
async fn queue_items_order_track_artist_names_inside_the_aggregate() {
    let (db, _tmp) =
        bae_records::test_fixtures::aggregate_ordering::queue_db(crate::TEST_SCHEMA).await;
    let items = queue_items(&db, &[TRACK_A]).await;

    assert_eq!(items.len(), 1);
    assert_eq!(
        items[0].track.display.artist_line.plain_text(),
        "Track Artist Name First, Track Artist Name Second"
    );
}

/// Up Next longer than one SQL statement's parameter limit takes every track,
/// and the queue value shows each with what the track → release → album join
/// resolved.
#[tokio::test]
async fn a_queue_longer_than_one_in_clause_reads_every_track() {
    let (db, _tmp, track_ids) =
        bae_records::test_fixtures::chunked_tracks::chunked_track_db(crate::TEST_SCHEMA).await;
    let mut requested = track_ids.clone();
    requested.insert(SQL_MAX_IN_VARS / 2, bae_util::test_ids::test_uuid("missing-track"));

    let added =
        PlaybackQueueTables::new(db.clone()).add_manual(requested, ManualPlace::End).await.unwrap();
    assert_eq!(added, track_ids.len(), "the track the library lacks is left out");

    let items = queue_value(&db).await.unwrap().manual;
    let resolved: Vec<&str> = items.iter().map(|item| item.track.track_id.as_str()).collect();
    let expected: Vec<&str> = track_ids.iter().map(String::as_str).collect();
    assert_eq!(resolved, expected);
    assert!(items.iter().all(|item| item.track.display.album_title == "Album Title A"));
}

/// The queue's status is one row: shuffle, what the context plays from, how the
/// queue repeats, and the flags, with Up Next's rows a read of their own.
#[tokio::test]
async fn the_queue_status_holds_the_repeat_mode_and_the_flags() {
    let (db, _tmp, tracks) = release_db(4).await;
    let queue = PlaybackQueueTables::new(db.clone());

    let empty = queue_status_on_store(&db).await;
    assert_eq!(empty.repeat_mode, crate::RepeatMode::Off);
    assert!(empty.context.is_none() && empty.is_empty && !empty.has_next);

    up_next_with_both_lanes(&db, &tracks, false).await;
    queue.set_repeat(crate::RepeatMode::Context).await.unwrap();
    let status = queue_status_on_store(&db).await;
    assert_eq!(status.repeat_mode, crate::RepeatMode::Context);
    assert!(status.context.is_some() && status.has_next && status.has_previous);
    assert_eq!(status.up_next_count, 2);
    assert!(!status.is_empty);
    assert_eq!(queue_value(&db).await.unwrap().manual.len(), 2, "Up Next is its own read");
}

async fn queue_status_on_store(db: &Store) -> crate::QueueStatus {
    db.read(|sql| queue_status_on(&sql)).await.unwrap()
}

/// Play `RELEASE_A`'s `tracks` from the second, shuffled when `shuffled`, and
/// queue the last two by hand.
async fn up_next_with_both_lanes(db: &Store, tracks: &[String], shuffled: bool) {
    let queue = PlaybackQueueTables::new(db.clone());
    queue.set_shuffle(shuffled).await.unwrap();
    queue
        .fill(ContextFill::Release {
            release_id: RELEASE_A.to_string(),
            start: ReleaseStart::Track(tracks[1].clone()),
        })
        .await
        .unwrap();
    queue.add_manual(tracks[tracks.len() - 2..].to_vec(), ManualPlace::End).await.unwrap();
}

async fn session_up_next(db: &Store, limit: u64) -> Vec<String> {
    let items =
        session_up_next_of(db.read_rows(session_up_next_read(limit)).await.unwrap()).unwrap();
    items.into_iter().map(|item| item.track.track_id).collect()
}

/// The track that plays next is one statement, whichever lane it comes from,
/// and so is the next track in the context's own order.
#[tokio::test]
async fn the_next_track_is_one_statement() {
    let (db, _tmp, tracks) = release_db(4).await;
    let queue = PlaybackQueueTables::new(db.clone());
    up_next_with_both_lanes(&db, &tracks, false).await;

    let counter = db.track_work_for_test().await.unwrap();
    assert_eq!(queue.front().await.unwrap(), Some(tracks[2].clone()), "Up Next's first");
    assert_eq!(counter.take().app_read_statements, 1);
    assert_eq!(queue.next_in_order().await.unwrap(), None, "Up Next holds tracks");
    assert_eq!(counter.take().app_read_statements, 1);

    queue.clear_manual().await.unwrap();
    let counter = db.track_work_for_test().await.unwrap();
    assert_eq!(queue.front().await.unwrap(), Some(tracks[2].clone()), "the context's next");
    assert_eq!(counter.take().app_read_statements, 1);
    assert_eq!(queue.next_in_order().await.unwrap(), Some(tracks[2].clone()));
    assert_eq!(counter.take().app_read_statements, 1);
}

/// A range or a pick among Up Next's tracks comes in the order it plays them,
/// and among the upcoming ones in the order the context lane reads in, shuffled
/// or not.
#[tokio::test]
async fn the_lanes_range_and_pick_their_tracks_in_the_order_they_show() {
    for shuffled in [false, true] {
        let (db, _tmp, tracks) = release_db(6).await;
        up_next_with_both_lanes(&db, &tracks, shuffled).await;
        let (a, b) = (tracks[4].clone(), tracks[5].clone());

        assert_eq!(
            up_next_track_range(&db, b.clone(), a.clone()).await.unwrap(),
            [a.clone(), b.clone()]
        );
        assert_eq!(
            up_next_track_range(&db, "none".into(), b.clone()).await.unwrap(),
            std::slice::from_ref(&b)
        );
        assert_eq!(up_next_picked_tracks(&db, vec![b.clone(), a.clone()]).await.unwrap(), [a, b]);

        let shown: Vec<String> = queue_upcoming::queue_upcoming(&db)
            .await
            .unwrap()
            .into_iter()
            .map(|item| item.track.track_id)
            .collect();
        let (first, last) = (shown[0].clone(), shown[shown.len() - 1].clone());
        assert_eq!(upcoming_track_range(&db, last.clone(), first.clone()).await.unwrap(), shown);
        assert_eq!(
            upcoming_picked_tracks(&db, vec![last.clone(), first.clone()]).await.unwrap(),
            [first, last],
            "shuffled: {shuffled}"
        );
        assert!(upcoming_track_range(&db, tracks[4].clone(), "none".into())
            .await
            .unwrap()
            .is_empty());
    }
}

/// The session's list is Up Next, then the context lane's tracks after the
/// playing one in the order the lane reads in, cut at the limit, shuffled or
/// not.
#[tokio::test]
async fn the_session_lists_up_next_then_the_context_up_to_its_limit() {
    for shuffled in [false, true] {
        let (db, _tmp, tracks) = release_db(6).await;
        up_next_with_both_lanes(&db, &tracks, shuffled).await;
        let manual = queue_value(&db).await.unwrap().manual;
        let context = queue_upcoming(&db).await.unwrap();
        let every: Vec<String> =
            manual.iter().chain(&context).map(|item| item.track.track_id.clone()).collect();
        assert_eq!(manual.len(), 2);
        assert!(context.len() >= 4, "the tracks after the playing one: {context:?}");

        assert_eq!(session_up_next(&db, 100).await, every, "shuffled: {shuffled}");
        assert_eq!(session_up_next(&db, 3).await, every[..3], "shuffled: {shuffled}");
        assert_eq!(session_up_next(&db, 1).await, every[..1], "shuffled: {shuffled}");
        assert!(session_up_next(&db, 0).await.is_empty());
    }
}
