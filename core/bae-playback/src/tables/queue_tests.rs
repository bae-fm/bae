//! The playback queue tables' own rules: what the schema refuses, what a
//! deleted track takes with it, what opening keeps, and how the reads are
//! planned.

use super::*;
use crate::tables::tests::*;
use crate::{QueueEntryId, QueueGap};
use bae_store::test_fixtures::query_plan::query_plan;
/// Play `RELEASE_A` from `start`, returning the entry playing.
async fn play(db: &Store, start: ReleaseStart) -> crate::QueueEntry {
    match PlaybackQueueTables::new(db.clone())
        .fill(ContextFill::Release { release_id: RELEASE_A.to_string(), start })
        .await
        .unwrap()
    {
        ContextFilled::Playing { current, .. } => current,
        other => panic!("the release plays nothing: {other:?}"),
    }
}

/// Play `tracks` in order, from the one at `start`, returning the entry
/// playing.
async fn play_tracks(db: &Store, tracks: &[String], start: usize) -> crate::QueueEntry {
    match PlaybackQueueTables::new(db.clone())
        .fill(ContextFill::Tracks {
            tracks: tracks.to_vec().into(),
            start: TracksStart::Index(start),
        })
        .await
        .unwrap()
    {
        ContextFilled::Playing { current, .. } => current,
        other => panic!("the tracks play nothing: {other:?}"),
    }
}

async fn upcoming(db: &Store) -> Vec<String> {
    let manual = queue_value(db).await.unwrap().manual;
    manual.into_iter().chain(queue_upcoming(db).await.unwrap()).map(|item| item.track_id).collect()
}

/// What the context lane plays from, the play that filled it and where it
/// stands are NULL together; a release is named exactly when the lane plays
/// one; a position is never negative.
#[tokio::test]
async fn the_schema_refuses_a_half_written_context_and_a_negative_position() {
    let (db, _tmp, _tracks) = release_db(1).await;
    assert!(refuses(&db, SourceWithoutCursorParams {}).await);
    assert!(refuses(&db, ShuffledSourceWithoutCursorParams {}).await);
    assert!(refuses(&db, SourceWithoutFirstEntryParams {}).await);
    assert!(refuses(&db, ReleaseSourceWithoutReleaseParams {}).await);
    assert!(refuses(&db, ReleasesSourceNamingReleaseParams {}).await);
    assert!(refuses(&db, ReleaseWithoutSourceParams {}).await);
    assert!(refuses(&db, NegativeResumePositionParams {}).await);
}

/// The same track queued twice shows twice, in order, each with its own
/// entry id.
#[tokio::test]
async fn duplicate_entries_show_in_order_with_distinct_ids() {
    let (db, _tmp, tracks) = release_db(2).await;
    let items = queue_items(&db, &[&tracks[0], &tracks[0], &tracks[1]]).await;
    let track_ids: Vec<&str> = items.iter().map(|i| i.track_id.as_str()).collect();
    assert_eq!(track_ids, vec![tracks[0].as_str(), tracks[0].as_str(), tracks[1].as_str()]);
    let entry_ids: std::collections::HashSet<_> = items.iter().map(|item| &item.id).collect();
    assert_eq!(entry_ids.len(), 3);
}

/// A deleted track leaves both lanes.
#[tokio::test]
async fn deleting_a_queued_track_takes_its_rows() {
    let (db, _tmp, tracks) = single_track_releases_db(3).await;
    play_tracks(&db, &tracks, 0).await;
    queue_items(&db, &[&tracks[1], &tracks[2]]).await;

    delete_release_of(&db, &tracks[1]).await;

    assert_eq!(upcoming(&db).await, vec![tracks[2].clone(), tracks[2].clone()]);
}

/// A track queued twice in each lane leaves all four places when it is
/// deleted, through each lane's plain index on its track.
#[tokio::test]
async fn deleting_a_track_queued_twice_takes_every_entry() {
    let (db, _tmp, tracks) = single_track_releases_db(2).await;
    let filled = PlaybackQueueTables::new(db.clone())
        .fill(ContextFill::Tracks {
            tracks: [&tracks[..], &tracks[..]].concat().into(),
            start: TracksStart::Index(0),
        })
        .await
        .unwrap();
    assert!(matches!(filled, ContextFilled::Playing { track_count: 4, .. }));
    queue_items(&db, &[&tracks[1], &tracks[1]]).await;
    assert_eq!(
        upcoming(&db).await,
        vec![
            tracks[1].clone(),
            tracks[1].clone(),
            tracks[1].clone(),
            tracks[0].clone(),
            tracks[1].clone(),
        ]
    );

    delete_release_of(&db, &tracks[1]).await;

    assert_eq!(upcoming(&db).await, vec![tracks[0].clone()]);
}

/// Deleting the playing track keeps where the lane stands: the track after it
/// still plays next and the one before it is still behind.
#[tokio::test]
async fn deleting_the_playing_track_keeps_the_lane_s_place() {
    let (db, _tmp, tracks) = single_track_releases_db(3).await;
    play_tracks(&db, &tracks, 1).await;

    delete_release_of(&db, &tracks[1]).await;

    assert_eq!(upcoming(&db).await, vec![tracks[2].clone()]);
    assert!(queue_value(&db).await.unwrap().status.has_previous);
    let back = PlaybackQueueTables::new(db.clone()).step_back(None).await.unwrap();
    assert_eq!(back.map(|entry| entry.track_id), Some(tracks[0].clone()));
}

/// What the `playback_queue` row says the context lane plays from: its
/// source's kind and release, whether it is shuffled, and its cursor.
async fn context_head(db: &Store) -> (Option<String>, Option<String>, Option<bool>, Option<i64>) {
    let head = db.read_row(ContextHeadParams {}).await.unwrap();
    (head.source_kind, head.source_release_id, head.shuffled, head.ordered_cursor)
}

/// Every row of the context lane with its two places, by entry.
async fn lane_rows(db: &Store) -> Vec<(i64, i64, i64)> {
    let rows = db.read_rows(LaneRowsParams {}).await.unwrap();
    rows.into_iter().map(|row| (row.entry, row.ordered, row.shuffled)).collect()
}

/// Turning shuffle off changes the mode and nothing in the lane: the lane
/// reads in its `ordered` places again.
#[tokio::test]
async fn shuffle_off_writes_nothing_to_the_lane() {
    let (db, _tmp, tracks) = release_db(6).await;
    let tables = PlaybackQueueTables::new(db.clone());
    play(&db, ReleaseStart::First).await;
    tables.set_shuffle(true).await.unwrap();
    let shuffled = lane_rows(&db).await;

    tables.set_shuffle(false).await.unwrap();

    assert_eq!(lane_rows(&db).await, shuffled);
    assert_eq!(tables.context_order().await.unwrap(), tracks, "the lane reads in order again");
}

async fn plant_context_without_rows(db: &Store) {
    db.call(|sql| {
        sql.run(&SeedLibraryPlaybackParams { first_entry: 1 })?;
        Ok::<_, DbError>(())
    })
    .await
    .unwrap();
}

#[tokio::test]
async fn queue_changes_reject_shuffle_without_context_positions() {
    let (db, _tmp, heard) =
        bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;
    plant_context_without_rows(&db).await;
    let before = context_head(&db).await;

    let result = PlaybackQueueTables::new(db.clone()).set_shuffle(true).await;

    let error = result.unwrap_err();
    assert!(error.to_string().contains("Shuffled"), "{error}");
    let reports = heard.take();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert!(reports[0].message.contains("Shuffled"), "{reports:?}");
    assert_eq!(context_head(&db).await, before);
}

#[tokio::test]
async fn queue_changes_reject_a_shift_without_lane_positions() {
    let (db, _tmp, heard) =
        bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;

    let result = db.call(|sql| shift_on(sql, LaneOrder::UpNext, 1, 2, 1)).await;

    assert!(result.unwrap_err().to_string().contains("UpNext"));
    assert_eq!(heard.take().len(), 1);
}

/// A gap names entries of the moved entry's own lane: one of the other lane is
/// the caller's bug, and the reorder writes nothing.
#[tokio::test]
async fn a_reorder_gap_naming_an_entry_of_the_other_lane_is_a_bug() {
    let (db, _tmp, heard) =
        bae_store::test_fixtures::temp_db_hearing_bugs(crate::TEST_SCHEMA).await;
    let tracks = seed_release_tracks(&db, 3).await;
    play_tracks(&db, &tracks, 0).await;
    let manual = queue_items(&db, &[&tracks[2]]).await[0].id.clone();
    let context = queue_upcoming(&db).await.unwrap()[0].id.clone();
    let before = upcoming(&db).await;

    let tables = PlaybackQueueTables::new(db.clone());
    let result = tables.reorder(manual, QueueGap::Above(context)).await;

    assert!(result.unwrap_err().to_string().contains("other lane"));
    assert_eq!(heard.take().len(), 1);
    assert_eq!(upcoming(&db).await, before);
}

/// The context lane's last row leaving takes what it played from with it.
#[tokio::test]
async fn the_lane_s_last_track_deleted_clears_the_context() {
    let (db, _tmp, tracks) = single_track_releases_db(1).await;
    play_tracks(&db, &tracks, 0).await;
    assert!(queue_value(&db).await.unwrap().status.context.is_some());

    delete_release_of(&db, &tracks[0]).await;

    assert!(queue_value(&db).await.unwrap().status.context.is_none());
    assert_eq!(context_head(&db).await, (None, None, Some(false), None));
}

/// A play of several releases stores that it plays several, not which: its
/// tracks say which. One that finds a single release with tracks plays that
/// release, named.
#[tokio::test]
async fn a_play_of_releases_stores_its_kind_and_a_lone_release_its_id() {
    let (db, _tmp, _tracks) = release_db(1).await;
    let fill = |release_ids: Vec<String>| {
        let db = db.clone();
        async move {
            PlaybackQueueTables::new(db.clone())
                .fill(ContextFill::Releases(release_ids))
                .await
                .unwrap()
        }
    };

    fill(vec![RELEASE_A.to_string(), RELEASE_A.to_string()]).await;
    assert_eq!(context_head(&db).await, (Some("releases".to_string()), None, Some(false), Some(1)));
    let context = queue_value(&db).await.unwrap().status.context.unwrap();
    assert_eq!(context, crate::ContextSource::Releases);

    fill(vec![RELEASE_B.to_string(), RELEASE_A.to_string()]).await;
    assert_eq!(
        context_head(&db).await,
        (Some("release".to_string()), Some(RELEASE_A.to_string()), Some(false), Some(1))
    );
    let context = queue_value(&db).await.unwrap().status.context.unwrap();
    assert_eq!(context, crate::ContextSource::Release(RELEASE_A.to_string()));
}

/// Deleting every track of the lane in one write takes what it played from
/// with the last of them.
#[tokio::test]
async fn the_lane_s_tracks_deleted_together_clear_the_context() {
    let (db, _tmp, _tracks) = release_db(3).await;
    play(&db, ReleaseStart::First).await;

    delete_release(&test_records(&db), RELEASE_A).await;

    assert_eq!(context_head(&db).await, (None, None, Some(false), None));
}

/// The entry number that names the play that filled the context lane.
async fn play_of_lane(db: &Store) -> i64 {
    db.read_row(PlayOfLaneParams {}).await.unwrap().first_entry
}

/// Shuffle, a skip, a move and a removal change the rows of one play.
#[tokio::test]
async fn a_play_keeps_its_first_entry() {
    let (db, _tmp, _tracks) = release_db(5).await;
    let tables = PlaybackQueueTables::new(db.clone());
    play(&db, ReleaseStart::First).await;
    let first_entry = play_of_lane(&db).await;

    tables.set_shuffle(true).await.unwrap();
    let upcoming = queue_upcoming(&db).await.unwrap();
    tables.skip_to(upcoming[1].id.clone()).await.unwrap().expect("an upcoming row");
    let upcoming = queue_upcoming(&db).await.unwrap();
    let above = QueueGap::Above(upcoming[0].id.clone());
    tables.reorder(upcoming[1].id.clone(), above).await.unwrap().expect("a moved row");
    tables.remove(upcoming[0].id.clone()).await.unwrap().expect("the lane holds it");

    assert_eq!(play_of_lane(&db).await, first_entry);
}

#[tokio::test]
async fn another_play_has_another_first_entry() {
    let (db, _tmp, _tracks) = release_db(3).await;
    play(&db, ReleaseStart::First).await;
    let first = play_of_lane(&db).await;

    play(&db, ReleaseStart::First).await;

    assert_ne!(play_of_lane(&db).await, first);
}

/// Removing the lane's last row takes what it played from with it; removing
/// any other row leaves it.
#[tokio::test]
async fn removing_the_lane_s_last_row_clears_the_context() {
    let (db, _tmp, _tracks) = release_db(2).await;
    let playing = play(&db, ReleaseStart::First).await;
    let next = queue_upcoming(&db).await.unwrap().remove(0);
    let tables = PlaybackQueueTables::new(db.clone());

    tables.remove(next.id.clone()).await.unwrap().expect("the lane holds it");
    assert_eq!(
        context_head(&db).await,
        (Some("release".to_string()), Some(RELEASE_A.to_string()), Some(false), Some(1))
    );

    tables.remove(playing.id).await.unwrap().expect("the lane holds it");
    assert_eq!(context_head(&db).await, (None, None, Some(false), None));
}

/// No trigger runs on the context lane's rows: a play takes out and puts in
/// up to a library's worth of them, and a trigger would run once for each
/// row taken out and keep SQLite from emptying the table without visiting
/// its rows.
#[tokio::test]
async fn the_context_lane_has_no_trigger() {
    let triggers = bae_store::test_fixtures::schema_checks::triggers_on(
        crate::TEST_SCHEMA,
        "playback_context",
    );
    assert!(triggers.is_empty(), "{triggers:?}");
}

/// The resume row names the entry playing; deleting its track leaves the row
/// with nothing to resume.
#[tokio::test]
async fn the_resume_row_round_trips_and_forgets_a_deleted_track() {
    let (db, _tmp, tracks) = single_track_releases_db(2).await;
    let current = play_tracks(&db, &tracks, 0).await;
    let state = PlaybackResumeRow { current: Some(current.clone()), position_ms: Some(42_000) };
    PlaybackQueueTables::new(db.clone()).save_playback_state(&state).await.unwrap();

    let loaded = load_playback_state(&db).await.unwrap().expect("a stored row");
    assert_eq!(loaded.current, Some(current));
    assert_eq!(loaded.position_ms, Some(42_000));

    delete_release_of(&db, &tracks[0]).await;
    let forgotten = load_playback_state(&db).await.unwrap().expect("the row stays");
    assert_eq!(forgotten.current, None);

    PlaybackQueueTables::new(db.clone()).clear_playback_state().await.unwrap();
    assert!(load_playback_state(&db).await.unwrap().is_none());
}

/// What a service takes up as it starts is one statement, with no resume row
/// stored and with one.
#[tokio::test]
async fn the_playback_start_state_is_one_statement() {
    let (db, _tmp, _tracks) = release_db(2).await;
    let current = play(&db, ReleaseStart::First).await;

    let counter = db.track_work_for_test().await.unwrap();
    let start = playback_start(&db).await.unwrap();
    assert_eq!(counter.take().app_read_statements, 1);
    assert_eq!(start.resume.unwrap(), None);
    assert_eq!(start.context_tracks, 2);

    let state = PlaybackResumeRow { current: Some(current), position_ms: Some(7_000) };
    PlaybackQueueTables::new(db.clone()).save_playback_state(&state).await.unwrap();
    let counter = db.track_work_for_test().await.unwrap();
    let start = playback_start(&db).await.unwrap();
    assert_eq!(counter.take().app_read_statements, 1);
    assert_eq!(start.resume.unwrap(), Some(state));
    assert_eq!(start.level.unwrap(), (crate::Volume::new(1.0).unwrap(), false));
    assert_eq!(start.repeat, crate::RepeatMode::Off);
}

/// Opening keeps the queue only when it will be resumed: "restore on launch"
/// on and a resume row stored. Otherwise the queue and the row are emptied.
/// Either way what playback is doing starts stopped; its volume and mute are
/// kept only to resume.
#[tokio::test]
async fn opening_keeps_the_queue_only_to_resume_it() {
    let (db, _tmp, tracks) = release_db(2).await;
    let current = play(&db, ReleaseStart::First).await;
    PlaybackQueueTables::new(db.clone()).set_repeat(crate::RepeatMode::Context).await.unwrap();
    let state = PlaybackResumeRow { current: Some(current.clone()), position_ms: None };
    PlaybackQueueTables::new(db.clone()).save_playback_state(&state).await.unwrap();
    let now = PlaybackNowRow::new(db.clone());
    for change in [
        crate::PlaybackChange::State(crate::PlaybackState::Playing {
            track: crate::PlayingTrack {
                track_id: current.track_id.clone(),
                duration_ms: Some(1_000),
            },
        }),
        crate::PlaybackChange::Volume(0.5),
        crate::PlaybackChange::Muted(true),
        crate::PlaybackChange::Failed(crate::PlaybackErrorReason::OriginalMissing),
    ] {
        now.apply(&change).await.unwrap();
    }

    settle_playback_queue(&db, true).await.unwrap();
    assert_eq!(upcoming(&db).await, vec![tracks[1].clone()], "kept to resume");
    let resumed = now_playing(&db).await.unwrap();
    assert_eq!(resumed.state, crate::PlaybackState::Stopped);
    assert_eq!(resumed.failure, None);
    assert_eq!(
        playback_level(&db).await.unwrap(),
        (crate::Volume::new(0.5).unwrap(), true),
        "kept to resume"
    );

    settle_playback_queue(&db, false).await.unwrap();
    assert_eq!(playback_level(&db).await.unwrap(), (crate::Volume::new(1.0).unwrap(), false));
    assert!(queue_value(&db).await.unwrap().status.context.is_none(), "restore off empties it");
    assert!(load_playback_state(&db).await.unwrap().is_none());
    assert_eq!(playback_start(&db).await.unwrap().repeat, crate::RepeatMode::Off);

    play(&db, ReleaseStart::First).await;
    settle_playback_queue(&db, true).await.unwrap();
    assert!(
        queue_value(&db).await.unwrap().status.context.is_none(),
        "with no resume row there is nothing to resume"
    );
}

/// Deleting a track finds its rows through each lane's track index.
#[tokio::test]
async fn queue_deletion_reads_use_the_track_indexes() {
    let (db, _tmp, _tracks) = release_db(3).await;
    let track = || "a track".to_owned();
    let by_tracks = [
        (
            query_plan(&db, ContextRowsOfTrackParams { track: track() }).await,
            "playback_context_track",
        ),
        (
            query_plan(&db, ManualRowsOfTrackParams { track: track() }).await,
            "playback_manual_track",
        ),
    ];
    for (steps, index) in by_tracks {
        let by_track = steps.join(" | ");
        assert!(by_track.contains(&format!("USING COVERING INDEX {index}")), "{by_track}");
    }
}

/// A context row is named by its entry, as an Up Next row is, and no entry
/// number names a row of either lane twice: a new play numbers its rows on
/// from the ones before it, so an id a screen still holds from the last play
/// names nothing.
#[tokio::test]
async fn a_context_row_is_named_by_its_entry() {
    let (db, _tmp, tracks) = release_db(3).await;
    let queued = queue_items(&db, &[&tracks[0]]).await;
    let first = play(&db, ReleaseStart::First).await;
    let first_upcoming = queue_upcoming(&db).await.unwrap();
    let second = play(&db, ReleaseStart::First).await;
    let upcoming = queue_upcoming(&db).await.unwrap();

    let ids: Vec<QueueEntryId> = [queued[0].id.clone(), first.id.clone()]
        .into_iter()
        .chain(first_upcoming.iter().map(|item| item.id.clone()))
        .chain([second.id.clone()])
        .chain(upcoming.iter().map(|item| item.id.clone()))
        .collect();
    assert!(matches!(ids[0], QueueEntryId::Manual(_)), "{ids:?}");
    assert!(ids[1..].iter().all(|id| matches!(id, QueueEntryId::Context(_))), "{ids:?}");
    let mut numbers: Vec<i64> = ids
        .iter()
        .map(|id| match id {
            QueueEntryId::Manual(n) | QueueEntryId::Context(n) => *n,
        })
        .collect();
    numbers.sort();
    numbers.dedup();
    assert_eq!(numbers.len(), 7, "{ids:?}");

    let tables = PlaybackQueueTables::new(db.clone());
    assert_eq!(
        tables.skip_to(first_upcoming[1].id.clone()).await.unwrap(),
        None,
        "an entry of the last play"
    );
    let skipped =
        tables.skip_to(upcoming[1].id.clone()).await.unwrap().expect("the row its entry names");
    assert_eq!(skipped.track_id, tracks[2]);
    assert!(queue_upcoming(&db).await.unwrap().is_empty());
}

/// Up Next rows are entries of their own, so the same track queued twice is
/// two rows the screens tell apart.
#[tokio::test]
async fn an_up_next_row_is_named_by_its_entry() {
    let (db, _tmp, tracks) = release_db(1).await;
    let items = queue_items(&db, &[&tracks[0], &tracks[0]]).await;
    assert!(items.iter().all(|item| matches!(item.id, QueueEntryId::Manual(_))));
    assert_ne!(items[0].id, items[1].id);
    let removed = PlaybackQueueTables::new(db.clone()).remove(items[1].id.clone()).await.unwrap();
    assert!(removed.is_some());
    assert_eq!(queue_value(&db).await.unwrap().manual, items[..1].to_vec());
}

/// A deleted track leaves the queue through a trigger on `tracks`, not a
/// foreign key, so filling the lane looks nothing up in `tracks` per row.
#[tokio::test]
async fn the_queue_tables_hold_no_foreign_key_and_a_deleted_track_still_leaves() {
    let (db, _tmp, tracks) = single_track_releases_db(3).await;
    let definitions = ["playback_context", "playback_manual"].map(|table| {
        bae_store::test_fixtures::schema_checks::table_definition(crate::TEST_SCHEMA, table)
    });
    assert!(definitions.iter().all(|sql| !sql.contains("REFERENCES")), "{definitions:?}");

    play_tracks(&db, &tracks, 0).await;
    queue_items(&db, &[&tracks[2]]).await;
    delete_release_of(&db, &tracks[2]).await;
    assert_eq!(upcoming(&db).await, vec![tracks[1].clone()]);
}
