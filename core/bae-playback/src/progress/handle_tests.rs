use super::*;
use bae_util::test_channels::HANG_GUARD;
use tokio::time::timeout;

/// The fan-out over a fresh library's host rows, with the
/// sender that feeds it. The `TestFolder` holds the library.
async fn started() -> (
    PlaybackProgressHandle,
    crate::progress::ProgressSender,
    bae_store::Store,
    bae_util::test_files::TestFolder,
) {
    started_reporting(bae_diagnostics::Diagnostics::noop()).await
}

/// [`started`], reporting to `diagnostics`.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn started_reporting(
    diagnostics: bae_diagnostics::Diagnostics,
) -> (
    PlaybackProgressHandle,
    crate::progress::ProgressSender,
    bae_store::Store,
    bae_util::test_files::TestFolder,
) {
    let tmp = bae_util::test_files::TestFolder::new();
    let db =
        bae_store::Store::new_test(crate::TEST_SCHEMA, tmp.path(), Arc::new(coven::SystemClock))
            .await;
    let (progress_tx, progress_rx) = crate::progress::progress_channel(
        bae_store::live_results::UndeliveredChanges::new(coven::task::HeardBugs::shared()),
    );
    let handle = PlaybackProgressHandle::new(
        progress_rx,
        tokio::runtime::Handle::current(),
        Arc::new(crate::ManualPlaybackClock::new(time::UtcDateTime::now())),
        crate::tables::PlaybackNowRow::new(db.clone()).await.unwrap(),
        crate::tables::PlaybackTimelineRow::new(db.clone()).await.unwrap(),
        diagnostics,
    );
    (handle, progress_tx, db, tmp)
}

#[tokio::test]
async fn forwards_to_live_subscribers_and_prunes_dropped_ones() {
    let (handle, progress_tx, _db, _tmp) = started().await;
    let mut live = handle.subscribe_all();
    let dropped = handle.subscribe_all();
    drop(dropped);

    progress_tx.send(track_1_plays()).unwrap();

    let event = next_event(&mut live).await;
    assert!(matches!(event, PlaybackProgress::StateChanged { .. }), "{event:?}");

    // The fan-out sends to every subscriber and prunes the closed ones under
    // one lock, so taking the lock after the live subscriber heard the event
    // waits for the prune.
    assert_eq!(handle.subscriptions.lock().unwrap().len(), 1, "dropped subscriber is pruned");
}

/// The row holds an event's change by the time the event is forwarded.
#[tokio::test]
async fn a_change_is_in_the_row_before_its_event_is_forwarded() {
    let (handle, progress_tx, db, _tmp) = started().await;
    let mut events = handle.subscribe_all();

    progress_tx.send(track_1_plays()).unwrap();
    next_event(&mut events).await;

    assert_eq!(crate::tables::now_playing(&db).await.unwrap().state, track_1_playing());
}

/// A new line is in the timeline row by the time its event is
/// forwarded; a tick along the line it holds writes nothing.
#[tokio::test]
async fn a_new_line_is_in_the_timeline_row_before_its_event_is_forwarded() {
    let (handle, progress_tx, db, _tmp) = started().await;
    let mut events = handle.subscribe_all();
    let tick = |position_ms| PlaybackProgress::PositionUpdate {
        track_id: "track-1".into(),
        position_ms,
        duration_ms: Some(100_000),
        motion: crate::progress::PositionMotion::Output,
    };
    progress_tx
        .send(PlaybackProgress::StateChanged {
            state: crate::PlaybackState::Playing {
                track: crate::PlayingTrack {
                    track_id: "track-1".into(),
                    duration_ms: Some(100_000),
                },
            },
        })
        .unwrap();
    progress_tx.send(tick(10_000)).unwrap();
    // Within what an output's position may be off its line.
    progress_tx.send(tick(10_020)).unwrap();
    for _ in 0..3 {
        next_event(&mut events).await;
    }

    let timeline = crate::tables::timeline::stored_library_line(&db).await.unwrap();
    assert_eq!(
        timeline.map(|line| (line.position_ms, line.moving, line.seeks)),
        Some((10_000, true, 0)),
        "the tick along the line left the line as told"
    );

    // A seek playback takes starts a new line with a higher count, even one
    // that leaves the track where the line puts it.
    progress_tx.send(PlaybackProgress::SeekTaken { track_id: "track-1".into() }).unwrap();
    next_event(&mut events).await;
    let timeline = crate::tables::timeline::stored_library_line(&db).await.unwrap();
    assert_eq!(timeline.map(|line| (line.position_ms, line.seeks)), Some((10_020, 1)));
}

/// A put of what playback is doing that fails is a fault in bae: a playback
/// error follows the event it could not put, the failure reaches the crash
/// reporter and ships as a failed write, and the value the row refused is a
/// change to put again.
#[tokio::test]
async fn a_failed_put_of_the_playback_row_is_a_playback_error() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let (diagnostics, transport) = crate::service::tests::recording_diagnostics();
    let diagnostics = diagnostics.reporting_bugs_to(bugs.clone());
    let (handle, progress_tx, db, _tmp) = started_reporting(diagnostics.clone()).await;
    let mut events = handle.subscribe_all();
    db.close().await.unwrap();

    for _ in 0..2 {
        progress_tx.send(track_1_plays()).unwrap();
        assert!(matches!(next_event(&mut events).await, PlaybackProgress::StateChanged { .. }));
        match next_event(&mut events).await {
            PlaybackProgress::PlaybackError { reason } => assert!(
                matches!(
                    reason,
                    crate::PlaybackErrorReason::Diagnostic {
                        failure: crate::PlaybackDiagnostic::Internal,
                        ..
                    }
                ),
                "{reason:?}"
            ),
            other => panic!("expected a playback error, got {other:?}"),
        }
    }

    let operations: Vec<String> =
        bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    let both = ["write what playback is doing", "write why playback failed"];
    assert_eq!(operations, [both, both].concat());
    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");
    let shipped: Vec<_> = transport
        .requests()
        .iter()
        .flat_map(|request| {
            serde_json::from_slice::<Vec<bae_diagnostics::DiagnosticEvent>>(&request.body)
                .expect("recorded request body is a diagnostic-event array")
        })
        .map(|event| (event.name, event.fields["operation"].as_str().map(str::to_string)))
        .collect();
    let write = ("playback_failed".to_string(), Some("write".to_string()));
    assert_eq!(shipped, [write.clone(), write]);
}

/// A track playing that the library does not hold.
fn track_1_playing() -> crate::PlaybackState {
    crate::PlaybackState::Playing {
        track: crate::PlayingTrack { track_id: "track-1".into(), duration_ms: Some(100) },
    }
}

fn track_1_plays() -> PlaybackProgress {
    PlaybackProgress::StateChanged { state: track_1_playing() }
}

/// The next event the fan-out forwards, which it writes and folds into
/// the positions first.
async fn next_event(events: &mut PlaybackProgressFeed) -> PlaybackProgress {
    timeout(HANG_GUARD, events.recv())
        .await
        .expect("the fan-out forwards the event")
        .expect("the fan-out stays open")
}

/// A state change reaches the row and moves no position; a position report
/// moves the positions and leaves the row.
#[tokio::test]
async fn a_position_tick_moves_only_the_positions_and_a_state_change_moves_no_position() {
    let (handle, progress_tx, db, _tmp) = started().await;
    let mut events = handle.subscribe_all();
    let mut positions = handle.subscribe_positions();
    positions.positions();
    assert_eq!(crate::tables::now_playing(&db).await.unwrap().state, crate::PlaybackState::Stopped);

    progress_tx
        .send(PlaybackProgress::StateChanged {
            state: crate::PlaybackState::Playing {
                track: crate::PlayingTrack { track_id: "track-1".into(), duration_ms: Some(100) },
            },
        })
        .unwrap();
    next_event(&mut events).await;
    assert!(
        matches!(
            crate::tables::now_playing(&db).await.unwrap().state,
            crate::PlaybackState::Playing {
                track
            } if track.track_id == "track-1"
        ),
        "the row names track-1, which the library does not hold"
    );
    assert_eq!(
        positions.positions(),
        PlaybackPositions::initial(),
        "a state change moves no position"
    );

    progress_tx
        .send(PlaybackProgress::PositionUpdate {
            track_id: "track-1".into(),
            position_ms: 10,
            duration_ms: Some(100),
            motion: crate::progress::PositionMotion::Output,
        })
        .unwrap();
    next_event(&mut events).await;
    assert!(positions.has_changed().unwrap(), "a position tick sends a position");
}

/// A close writes and forwards what was sent before it, and waits for no
/// sender that is still there.
#[tokio::test]
async fn a_close_writes_what_was_sent_and_waits_for_no_sender() {
    let (handle, progress_tx, db, _tmp) = started().await;
    let mut events = handle.subscribe_all();

    progress_tx.send(track_1_plays()).unwrap();
    timeout(HANG_GUARD, handle.close()).await.expect("the close ends with a sender left");

    assert!(events.0.try_recv().is_ok(), "the event is forwarded");
    assert_eq!(crate::tables::now_playing(&db).await.unwrap().state, track_1_playing());
    drop(progress_tx);
}
