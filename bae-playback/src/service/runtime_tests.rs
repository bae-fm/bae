use super::*;
use crate::audio_output::{
    audio_event_channel, AudioError, AudioEventSender, AudioOutputControls, AudioStream,
};
use crate::service::tests::*;
use bae_audio::track_stream::create_track_stream_pair;
use bae_util::test_channels::HANG_GUARD;

#[tokio::test]
async fn retiring_preloaded_next_stops_decoder_but_keeps_buffer_alive() {
    let (_home, mut service, _progress) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    let (_sink, source, _ready) = create_track_stream_pair(44_100, 2);
    let cancel_token = Arc::new(std::sync::atomic::AtomicBool::new(false));
    service.preloaded_next = Some(PreloadedNext {
        cancel_token: cancel_token.clone(),
        ..test_preloaded_next(
            test_prepared_track(NEXT_TRACK, buffer.clone()),
            PreloadedNextSource::Held(source),
        )
    });

    assert!(service.retire_preloaded_track());

    assert!(service.preloaded_next.is_none());
    assert_eq!(
        service.file_buffers.retired_track_ids(),
        [NEXT_TRACK],
        "the prepared track is retained until buffer release"
    );
    assert!(cancel_token.load(std::sync::atomic::Ordering::Acquire));
    // The buffer stays alive: whether it survives is the caller's release
    // decision (`FileBuffers::release` / stop), not the discard's.
    assert!(!buffer.is_cancelled());
}

#[tokio::test]
async fn retiring_preloaded_next_removes_staged_source() {
    let (_home, mut service, _progress) = test_playback_service().await;
    let (_current_sink, current_source, _current_ready) = create_track_stream_pair(44_100, 2);
    let (_next_sink, next_source, _next_ready) = create_track_stream_pair(44_100, 2);
    let gapless = Arc::new(Mutex::new(source::PlaybackSource::new(
        current_source,
        TrackFmt::for_test("current-track"),
    )));
    gapless.lock().unwrap().stage_next(next_source, TrackFmt::for_test(NEXT_TRACK));

    let buffer = create_sparse_buffer(1_024);
    service.preloaded_next = Some(test_preloaded_next(
        test_prepared_track(NEXT_TRACK, buffer.clone()),
        PreloadedNextSource::Staged,
    ));

    let (_audio_tx, audio_events) =
        audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    service.output = Some(test_output(gapless.clone(), audio_events));
    assert!(service.retire_preloaded_track());

    assert!(service.preloaded_next.is_none());
    assert_eq!(service.file_buffers.retired_track_ids(), [NEXT_TRACK]);
    assert!(!gapless.lock().unwrap().has_next());
    assert!(!buffer.is_cancelled());
}

/// A preloaded next track whose bytes stop arriving — its release was deleted,
/// its cloud fetch failed — breaks nothing the user is hearing, so the playing
/// track keeps playing and no error reaches the UI. The preload is discarded
/// instead: its buffer is cancelled by the time this runs, so a gapless crossing
/// into it would play a truncated track.
#[tokio::test]
async fn read_failure_on_the_preloaded_next_discards_it_and_keeps_playing() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let current_buffer = create_sparse_buffer(1_024);
    let preload_buffer = create_sparse_buffer(1_024);
    service.file_buffers.cache_for_test("preload-file", preload_buffer.clone());
    service.slot = active_slot(
        test_prepared_track_with_file("current-track", "current-file", current_buffer),
        TrackPhase::Playing,
    );
    let (_next_sink, next_source, _next_ready) = create_track_stream_pair(44_100, 2);
    service.preloaded_next = Some(test_preloaded_next(
        test_prepared_track_with_file(NEXT_TRACK, "preload-file", preload_buffer.clone()),
        PreloadedNextSource::Held(next_source),
    ));

    service
        .handle_read_failed(
            preload_buffer.id(),
            std::sync::Arc::new(bae_track_audio::TrackReadError::OriginalMissing),
        )
        .await;

    assert!(
        matches!(
            &service.slot,
            PlaybackSlot::Active(cur)
                if cur.prepared.track_id == "current-track"
                    && matches!(cur.phase, TrackPhase::Playing)
        ),
        "the playing track is untouched by the next track's read failure"
    );
    assert!(
        !drained_a_playback_error(&mut progress_rx),
        "a preload's read failure must not surface an error that halts playback"
    );
    assert!(service.preloaded_next.is_none(), "the preload whose bytes are gone is discarded");
    assert!(
        !service.file_buffers.holds("preload-file"),
        "its cancelled buffer leaves the shared cache rather than being reused dead"
    );
}

/// The playing track's own bytes stopping is fatal: nothing can play, so the
/// error surfaces and the halt path tears playback down.
#[tokio::test]
async fn read_failure_on_the_playing_track_reports_the_error() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let current_buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(
        test_prepared_track_with_file("current-track", "current-file", current_buffer.clone()),
        TrackPhase::Playing,
    );

    service
        .handle_read_failed(
            current_buffer.id(),
            std::sync::Arc::new(bae_track_audio::TrackReadError::OriginalMissing),
        )
        .await;

    assert!(
        drained_a_playback_error(&mut progress_rx),
        "the playing track's read failure surfaces as a playback error"
    );
}

/// Halting playback names no operation: it can't tell which one failed, so
/// the failure's own site reports it.
#[tokio::test]
async fn halting_an_active_slot_ships_no_failure() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    service.slot = active_slot(
        test_prepared_track_with_file("current-track", "current-file", create_sparse_buffer(1_024)),
        TrackPhase::Playing,
    );

    service.halt_on_error().await;

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), Vec::<String>::new());
}

/// The playing track's read failure ships the read as the operation that
/// failed; the halt it causes ships nothing of its own.
#[tokio::test]
async fn the_playing_tracks_read_failure_ships_a_read_failure_and_its_halt_ships_none() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(
        test_prepared_track_with_file("current-track", "current-file", buffer.clone()),
        TrackPhase::Playing,
    );

    service
        .handle_read_failed(
            buffer.id(),
            std::sync::Arc::new(bae_track_audio::TrackReadError::OriginalMissing),
        )
        .await;
    service.halt_on_error().await;

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), ["read"]);
}

/// A decode failure ships the decode as the operation that failed.
#[tokio::test]
async fn a_decode_failure_ships_a_decode_failure() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());

    let served =
        service.handle_command(PlaybackCommand::DecodeFailed { message: "bad frame".into() }).await;
    assert!(served.is_continue());

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), ["decode"]);
}

/// A buffer that serves neither the current track nor the preload left the
/// pipeline before its failure surfaced (released on a track change, cancelled
/// by a stop). There is nothing to halt, and halting would kill whatever the
/// user started in the meantime.
#[tokio::test]
async fn read_failure_on_a_buffer_out_of_play_is_ignored() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let abandoned_buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(
        test_prepared_track_with_file("current-track", "current-file", create_sparse_buffer(1_024)),
        TrackPhase::Playing,
    );

    service
        .handle_read_failed(
            abandoned_buffer.id(),
            std::sync::Arc::new(bae_track_audio::TrackReadError::OriginalMissing),
        )
        .await;

    assert!(
        matches!(
            &service.slot,
            PlaybackSlot::Active(cur) if cur.prepared.track_id == "current-track"
        ),
        "a failure from a buffer out of play leaves the current track alone"
    );
    assert!(
        !drained_a_playback_error(&mut progress_rx),
        "a failure from a buffer out of play surfaces no error"
    );
}

/// A failure reported after playback already stopped emits no second Stopped.
#[tokio::test]
async fn halt_on_error_noops_when_stopped() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    // The slot starts Stopped.
    service.halt_on_error().await;
    assert!(progress_rx.try_recv().is_err(), "halting an already-stopped slot must emit nothing");
}

/// A `Play` whose context load fails (here: the track doesn't exist) must
/// fail loud — a `PlaybackError` and nothing else — rather than silently
/// falling back to a single-track queue. `release_id` is a required column,
/// so there is no legitimate "track with no context" case to preserve a
/// fallback for.
#[tokio::test]
async fn play_context_load_failure_surfaces_error_without_touching_the_queue() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let queue_before = crate::tables::queue_value(&service.store).await.unwrap();

    service.handle_play("4b6f0e2a-91c3-4d58-b7e6-0a2f3c4d5e6f".to_string()).await;

    let mut saw_error = false;
    let mut saw_playing = false;
    while let Ok(progress) = progress_rx.try_recv() {
        match progress {
            PlaybackProgress::PlaybackError { .. } => saw_error = true,
            PlaybackProgress::StateChanged { state: PlaybackState::Playing { .. } } => {
                saw_playing = true
            }
            _ => {}
        }
    }
    assert!(saw_error, "a failed context load must surface a PlaybackError");
    assert_eq!(
        crate::tables::queue_value(&service.store).await.unwrap(),
        queue_before,
        "a failed context load must not mutate the queue with a fallback single-track entry"
    );
    assert!(!saw_playing, "a failed context load must never reach Playing");
    assert!(
        matches!(service.slot, PlaybackSlot::Stopped),
        "the slot must stay Stopped, not start loading a track whose context failed"
    );
}

/// A stale `AutoAdvance` — for a track that is no longer current because the user
/// pressed Next first — must be dropped, not advance again (which would skip the
/// track Next landed on). The completed track's id no longer matches the current
/// track, so the advance is stale.
#[tokio::test]
async fn auto_advance_ignores_a_stale_track_id_after_a_manual_next() {
    let (_home, mut service, _rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    // The user already pressed Next: B is current and Playing. A stale
    // AutoAdvance for the previously-completed A arrives afterward.
    service.slot = active_slot(test_prepared_track("B", buffer), TrackPhase::Playing);

    service.handle_auto_advance("A".to_string()).await;

    assert_eq!(
        service.slot.current_track_id(),
        Some("B"),
        "a stale AutoAdvance for a no-longer-current track must not advance"
    );
}

/// A stale `AutoAdvance` whose track IS still current but is no longer in the
/// `Completed` phase — because a seek after its completion reset the phase — must
/// also be dropped, or the queued advance would abandon the seek the user just
/// made.
#[tokio::test]
async fn auto_advance_ignores_a_matching_track_that_is_no_longer_completed() {
    let (_home, mut service, _rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    // A is current again and Playing (a seek after its completion moved the phase
    // off Completed). The stale AutoAdvance for A must not advance.
    service.slot = active_slot(test_prepared_track("A", buffer), TrackPhase::Playing);

    service.handle_auto_advance("A".to_string()).await;

    assert_eq!(
        service.slot.current_track_id(),
        Some("A"),
        "AutoAdvance must only fire while the completed track is still Completed"
    );
}

/// A play command ships `playback_command` (the user intent), `playback_started`
/// (the new context), and `track_started` (the track it begins), driven through
/// the real command loop out to the (recording) Datadog transport. Driving it as
/// a queued command — not a direct `handle_play` — is what exercises the
/// `playback_command` emission, which lives in the loop, not the handler. The
/// seeded release has no backing audio, so preparing the track fails after all
/// three events are already emitted — the events fire at the command, not on a
/// successful decode.
#[tokio::test]
async fn a_play_command_ships_playback_command_started_and_track_started() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[(
        "c61a9e19-f3ba-4728-842c-c59dbc82e238",
        &["08c80007-b56a-4fc9-8df6-af2967fa09b9", "08c7ff07-b56a-4e16-8df6-ae2967fa0806"],
    )])
    .await;
    let (mut service, mut command_rx, _progress_rx) =
        playback_service_and_commands_over(store.store(), diagnostics.clone());

    // Queue the play command and a shutdown, then let the real loop drain both:
    // it emits the command telemetry, runs the play, then breaks on shutdown.
    let commands = service.command_tx.clone();
    dispatch_command(
        &commands,
        PlaybackCommand::Play("08c80007-b56a-4fc9-8df6-af2967fa09b9".to_string()),
    );
    let (shutdown_tx, _shutdown_rx) = tokio::sync::oneshot::channel::<()>();
    dispatch_command(&commands, PlaybackCommand::Shutdown(shutdown_tx));
    service.run(None, &mut command_rx).await;

    diagnostics.flush().await.expect("flush succeeds");
    let names = transport.event_names();
    assert!(
        names.iter().any(|n| n == "playback_command"),
        "a play command ships playback_command (got {names:?})"
    );
    assert!(
        names.iter().any(|n| n == "playback_started"),
        "a play command ships playback_started (got {names:?})"
    );
    assert!(
        names.iter().any(|n| n == "track_started"),
        "a play command ships track_started (got {names:?})"
    );
}

/// `Previous` ships `track_started` for the track it lands on — a path that
/// carried no emission until the event moved into `play_track`. The seeded
/// release has no backing audio, so preparing the previous track fails after
/// the event is already emitted: the event fires at the command, not on a
/// successful decode.
#[tokio::test]
async fn previous_ships_track_started() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[(
        "c61a9e19-f3ba-4728-842c-c59dbc82e238",
        &["08c80007-b56a-4fc9-8df6-af2967fa09b9", "08c7ff07-b56a-4e16-8df6-ae2967fa0806"],
    )])
    .await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());

    // A two-track context playing from t1, so Previous steps back to t0.
    service
        .playback_queue
        .play(ContextFill::Release {
            release_id: "c61a9e19-f3ba-4728-842c-c59dbc82e238".to_string(),
            start: ReleaseStart::Track("08c7ff07-b56a-4e16-8df6-ae2967fa0806".to_string()),
        })
        .await
        .unwrap();
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(
        test_prepared_track("08c7ff07-b56a-4e16-8df6-ae2967fa0806", buffer),
        TrackPhase::Playing,
    );

    service.handle_previous().await;

    diagnostics.flush().await.expect("flush succeeds");
    let names = transport.event_names();
    assert!(
        names.iter().any(|n| n == "track_started"),
        "Previous ships track_started (got {names:?})"
    );
}

/// An output whose end of playback panics, the first time: a bug in one
/// command's handling.
struct EndPanicsOutput {
    panicked: bool,
}

impl crate::audio_output::AudioOutput for EndPanicsOutput {
    fn create_stream(
        &mut self,
        _controls: crate::audio_output::AudioOutputControls,
        _source: Arc<Mutex<source::PlaybackSource>>,
        _source_sample_rate: u32,
        _source_channels: u32,
        _audio_events: AudioEventSender,
        _position_update_interval_ms: u32,
    ) -> Result<Box<dyn AudioStream>, AudioError> {
        Err(AudioError::Unexpected("this test's output builds no stream".to_string()))
    }

    fn playback_ended(&mut self) {
        if !std::mem::replace(&mut self.panicked, true) {
            bae_diagnostics::test_panic::panics("the output's end failed")
        }
    }
}

/// A command that panics stops playback with an error, isn't reported again
/// (the panic hook reported it), and the service goes on to serve the next
/// command. Sabotage: drop the boundary in `run`, and the panic ends the
/// service, so the next command is never answered.
#[tokio::test]
async fn a_command_that_panics_stops_playback_and_the_next_is_served() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let store = seeded_store(&[]).await;
    let (mut service, mut command_rx, mut progress_rx) =
        playback_service_and_commands_over(store.store(), diagnostics.clone());
    service.audio_output = crate::audio_output::PlayerOutput::new(
        Box::new(EndPanicsOutput { panicked: false }),
        AudioOutputControls::new(crate::Volume::FULL),
    );
    let command_tx = service.command_tx.clone();
    let (saved_tx, saved_rx) = oneshot::channel();
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    dispatch_command(&command_tx, PlaybackCommand::Stop);
    dispatch_command(&command_tx, PlaybackCommand::SaveState(saved_tx));
    dispatch_command(&command_tx, PlaybackCommand::Shutdown(shutdown_tx));

    service.run(None, &mut command_rx).await;

    saved_rx.await.expect("the next command is served");
    shutdown_rx.await.expect("the service shuts down when asked");
    let mut saw_error = false;
    while let Ok(progress) = progress_rx.try_recv() {
        saw_error |= matches!(progress, PlaybackProgress::PlaybackError { .. });
    }
    assert!(saw_error, "the person is told playback stopped");
    assert_eq!(bugs.reports(), Vec::new());
}

/// A track deleted where playback didn't ask for it — its release deleted
/// in the library, as another device's deletion arriving by sync deletes it —
/// leaves the player all the same: the playing track's row going stops
/// playback.
#[tokio::test]
async fn a_playing_track_deleted_by_sync_stops_playback() {
    const RELEASE: &str = "c61a9e19-f3ba-4728-842c-c59dbc82e238";
    let store = seeded_store(&[(RELEASE, &[TRACK_A])]).await;
    let (mut service, mut command_rx, mut progress_rx) =
        playback_service_and_commands_over(store.store(), bae_diagnostics::Diagnostics::noop());
    fill_test_release(&mut service, RELEASE).await;
    service.slot =
        active_slot(test_prepared_track(TRACK_A, create_sparse_buffer(1_024)), TrackPhase::Playing);
    let commands = service.command_tx.clone();
    let db = store.store().clone();

    let delete_then_watch = async move {
        let records = bae_records::test_fixtures::test_records(&db);
        bae_records::test_fixtures::delete_release(&records, RELEASE).await;
        let stopped = tokio::time::timeout(HANG_GUARD, async {
            while let Some(progress) = progress_rx.recv().await {
                if matches!(
                    progress,
                    PlaybackProgress::StateChanged { state: PlaybackState::Stopped }
                ) {
                    return;
                }
            }
        })
        .await;
        let (shutdown_tx, _shutdown_rx) = oneshot::channel();
        dispatch_command(&commands, PlaybackCommand::Shutdown(shutdown_tx));
        stopped
    };
    let ((), stopped) = tokio::join!(service.run(None, &mut command_rx), delete_then_watch);

    assert!(stopped.is_ok(), "deleting the playing track's row stops playback");
}

/// A track that drained into an AirPlay receiver completes once the audio
/// still in the receiver has been heard: the loop waits for that deadline on
/// the clock, with no output or tick to drive it. Sabotage: leave the audible
/// deadline out of the loop's waits, and the track never completes.
#[tokio::test]
async fn the_loop_completes_an_airplay_track_when_its_last_audio_is_heard() {
    use std::time::Duration;
    const RELEASE: &str = "c61a9e19-f3ba-4728-842c-c59dbc82e238";
    let store = seeded_store(&[(RELEASE, &[TRACK_T])]).await;
    let (mut service, mut command_rx, mut progress) =
        playback_service_and_commands_over(store.store(), bae_diagnostics::Diagnostics::noop());
    let clock = Arc::new(crate::ManualPlaybackClock::new(test_clock_start()));
    service.clock = clock.clone();
    let mut prepared = test_prepared_track(TRACK_T, create_sparse_buffer(1024));
    prepared.timeline = TrackTimeline::new(Some(Duration::from_secs(40)), Duration::ZERO);
    prepared.sample_rate = 100;
    prepared.channels = 1;
    let (mut sink, stream, _) =
        bae_audio::track_stream::create_track_stream_pair_with_capacity(100, 1, 4000);
    sink.push_samples(&vec![0.25; 4000]);
    sink.mark_finished();
    let mut source = source::PlaybackSource::new(stream, prepared.track_fmt(StreamPosition::START));
    service.slot = active_slot(prepared, TrackPhase::Playing);
    let _airplay = install_airplay(&mut service, Duration::from_secs(2));
    assert!(service.begin_listening().await);
    let (mut tx, _) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    source.pull_samples(&mut vec![0.0; 4000], &mut tx);
    service
        .handle_audio_event(AudioEvent::Completion(source.take_completion_event().unwrap()))
        .await;
    assert!(drained_track_completed_ids(&mut progress).is_empty());
    assert_eq!(service.audible_deadline(), Some(test_clock_start() + time::Duration::seconds(2)));

    let commands = service.command_tx.clone();
    let hear_the_tail = async move {
        clock.advance(Duration::from_secs(2));
        let completed = tokio::time::timeout(HANG_GUARD, async {
            while let Some(progress) = progress.recv().await {
                if matches!(progress, PlaybackProgress::TrackCompleted { .. }) {
                    return;
                }
            }
        })
        .await;
        let (shutdown_tx, _shutdown_rx) = oneshot::channel();
        dispatch_command(&commands, PlaybackCommand::Shutdown(shutdown_tx));
        completed
    };
    let ((), completed) = tokio::join!(service.run(None, &mut command_rx), hear_the_tail);

    assert!(completed.is_ok(), "the track completes once its last audio is heard");
}

/// An event the output pushes reaches the loop with nothing polling the ring:
/// the push wakes it. Sabotage: push without the relay's wake, and the loop
/// never sees the completion.
#[tokio::test]
async fn the_loop_drains_an_event_the_moment_the_output_pushes_it() {
    const RELEASE: &str = "c61a9e19-f3ba-4728-842c-c59dbc82e238";
    let store = seeded_store(&[(RELEASE, &[TRACK_T])]).await;
    let (mut service, mut command_rx, mut progress) =
        playback_service_and_commands_over(store.store(), bae_diagnostics::Diagnostics::noop());
    let prepared = test_prepared_track(TRACK_T, create_sparse_buffer(1024));
    let (mut sink, stream, _) = create_track_stream_pair(44_100, 2);
    sink.mark_finished();
    let source = Arc::new(Mutex::new(source::PlaybackSource::new(
        stream,
        prepared.track_fmt(StreamPosition::START),
    )));
    service.slot = active_slot(prepared, TrackPhase::Playing);
    let (mut audio_tx, audio_rx) =
        audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    service.output = Some(test_output(source.clone(), audio_rx));

    let commands = service.command_tx.clone();
    let push_the_completion = async move {
        let completion = source.lock().unwrap().take_completion_event().unwrap();
        audio_tx.push_required(AudioEvent::Completion(completion));
        let completed = tokio::time::timeout(HANG_GUARD, async {
            while let Some(progress) = progress.recv().await {
                if matches!(progress, PlaybackProgress::TrackCompleted { .. }) {
                    return;
                }
            }
        })
        .await;
        let (shutdown_tx, _shutdown_rx) = oneshot::channel();
        dispatch_command(&commands, PlaybackCommand::Shutdown(shutdown_tx));
        completed
    };
    let ((), completed) = tokio::join!(service.run(None, &mut command_rx), push_the_completion);

    assert!(completed.is_ok(), "the pushed completion is handled");
}

/// How one opening of a [`ScriptedDevice`] goes.
enum Opening {
    Panics,
    Fails,
    Opens,
}

/// An audio device whose openings go as the test scripted them, each waiting
/// for the test's word first, and that counts them.
struct ScriptedDevice {
    script: Mutex<std::collections::VecDeque<Opening>>,
    openings: Arc<std::sync::atomic::AtomicUsize>,
    allowed: Mutex<std::sync::mpsc::Receiver<()>>,
}

/// The test's side of a [`ScriptedDevice`]: its word to each opening, and how
/// many have happened.
struct DeviceScript {
    allow: std::sync::mpsc::Sender<()>,
    openings: Arc<std::sync::atomic::AtomicUsize>,
}

impl DeviceScript {
    fn allow(&self, openings: usize) {
        for _ in 0..openings {
            self.allow.send(()).expect("the device waits for the test");
        }
    }

    fn openings(&self) -> usize {
        self.openings.load(std::sync::atomic::Ordering::SeqCst)
    }
}

fn scripted_device(
    script: impl IntoIterator<Item = Opening>,
) -> (Box<dyn crate::audio_output::AudioOutputDevice>, DeviceScript) {
    let (allow, allowed) = std::sync::mpsc::channel();
    let openings = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let device = ScriptedDevice {
        script: Mutex::new(script.into_iter().collect()),
        openings: openings.clone(),
        allowed: Mutex::new(allowed),
    };
    (Box::new(device), DeviceScript { allow, openings })
}

impl crate::audio_output::AudioOutputDevice for ScriptedDevice {
    fn open_output(&self) -> Result<Box<dyn crate::audio_output::AudioOutput>, AudioError> {
        self.allowed.lock().unwrap().recv().expect("the test lets the device open");
        self.openings.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let opening = self.script.lock().unwrap().pop_front();
        match opening.expect("an opening the test scripted") {
            Opening::Panics => bae_diagnostics::test_panic::panics("the device would not open"),
            Opening::Fails => Err(AudioError::DeviceUnavailable),
            Opening::Opens => Ok(Box::new(crate::audio_output::FailingAudioOutput)),
        }
    }
}

/// The playback service over `store`, reporting to `diagnostics`, playing on
/// `device`.
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn start_playback_on(
    store: &SeededStore,
    diagnostics: bae_diagnostics::Diagnostics,
    device: Box<dyn crate::audio_output::AudioOutputDevice>,
) -> PlaybackHandle {
    let db = store.store();
    PlaybackService::start_with_audio_device(
        db.clone(),
        bae_records::test_fixtures::test_records(db),
        bae_members::Profiles::new(db.clone(), db.test_sources().files().clone()),
        Arc::new(coven::UuidIds),
        db.test_sources().files().clone(),
        crate::tables::PlaybackQueueTables::new(db.clone()),
        crate::tables::PlaybackNowRow::new(db.clone()),
        crate::tables::PlaybackTimelineRow::new(db.clone()),
        diagnostics,
        tokio::runtime::Handle::current(),
        50,
        false,
        device,
        Arc::new(crate::ManualPlaybackClock::new(test_clock_start())),
        bae_preferences::ReplayGainMode::Album,
    )
}

/// Every event `progress` hears up to playback stopping.
async fn heard_until_stopped(progress: &mut crate::PlaybackProgressFeed) -> Vec<PlaybackProgress> {
    tokio::time::timeout(HANG_GUARD, async {
        let mut heard = Vec::new();
        while let Some(event) = progress.recv().await {
            let stopped =
                matches!(event, PlaybackProgress::StateChanged { state: PlaybackState::Stopped });
            heard.push(event);
            if stopped {
                return heard;
            }
        }
        heard
    })
    .await
    .expect("the player's followers hear it stopped")
}

/// Every failure `progress` has heard so far, leaving it empty.
fn failures_heard(progress: &mut crate::PlaybackProgressFeed) -> Vec<crate::PlaybackErrorReason> {
    let mut failures = Vec::new();
    while let Ok(event) = progress.try_recv() {
        if let PlaybackProgress::PlaybackError { reason } = event {
            failures.push(reason);
        }
    }
    failures
}

/// A panic that ends a playback service ends what it played: whoever follows
/// playback hears it stopped with an error, once, the service reports
/// nothing (the panic hook reported the panic), and the next press reaches a
/// fresh service, which reports nothing of the one that ended. Sabotage:
/// start no fresh service, and the play fails.
#[tokio::test]
async fn the_press_after_a_panic_ended_the_service_reaches_a_fresh_one() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Panics, Opening::Opens]);
    let playback = start_playback_on(&store, diagnostics, device);
    let mut progress = playback.subscribe_progress();
    script.allow(2);

    let heard = heard_until_stopped(&mut progress).await;
    let bug =
        bae_diagnostics::test_panic::bug("playback service thread", "the device would not open");
    assert!(
        matches!(
            heard.as_slice(),
            [
                PlaybackProgress::PlaybackError { reason },
                PlaybackProgress::StateChanged { state: PlaybackState::Stopped },
            ] if reason == &crate::PlaybackErrorReason::internal(&bug)
        ),
        "{heard:?}"
    );
    let played = playback.play_library_shuffled().await;
    assert!(matches!(played, Ok(PlayOutcome::NothingToPlay)), "{played:?}");
    assert_eq!(failures_heard(&mut progress), Vec::new());
    assert_eq!(bugs.reports(), Vec::new());
}

/// An audio device that won't open as playback starts ends that service:
/// whoever follows playback hears it stopped because the device isn't
/// available, nothing is reported as a bug, since the device's failure isn't
/// bae's, and a press once the device is back reaches a fresh service.
/// Sabotage: start no fresh service, and the volume is never heard.
#[tokio::test]
async fn the_press_after_the_device_failed_reaches_a_fresh_service() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Fails, Opening::Opens]);
    let playback = start_playback_on(&store, diagnostics, device);
    let mut progress = playback.subscribe_progress();
    script.allow(2);

    let heard = heard_until_stopped(&mut progress).await;
    assert!(
        matches!(
            heard.as_slice(),
            [
                PlaybackProgress::PlaybackError {
                    reason: crate::PlaybackErrorReason::AudioOutput {
                        problem: crate::AudioOutputProblem::DeviceUnavailable
                    }
                },
                PlaybackProgress::StateChanged { state: PlaybackState::Stopped },
            ]
        ),
        "{heard:?}"
    );
    let volume = tokio::time::timeout(HANG_GUARD, playback.set_volume(0.5))
        .await
        .expect("the service answers the volume command");
    assert!(volume.is_ok(), "{volume:?}");
    assert_eq!(bugs.reports(), Vec::new());
}

/// With nothing pressed after a service ended, no fresh one starts: a device
/// that can't open is tried once. Sabotage: start the fresh service straight
/// after the report, and the shutdown finds the device opened twice.
#[tokio::test]
async fn no_fresh_service_starts_until_a_press() {
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Fails, Opening::Fails]);
    let playback = start_playback_on(&store, bae_diagnostics::Diagnostics::noop(), device);
    let mut progress = playback.subscribe_progress();
    script.allow(2);
    heard_until_stopped(&mut progress).await;

    playback.shutdown().await;

    assert_eq!(script.openings(), 1);
}

/// A device that can't open is tried once for each press, and each death is
/// reported once: the play fails, visibly, and nothing tries again by itself.
/// Sabotage: restart whenever a service ends, and the device opens on and on.
#[tokio::test]
async fn a_service_that_dies_on_every_start_is_started_once_per_press() {
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Fails, Opening::Fails, Opening::Fails]);
    let playback = start_playback_on(&store, bae_diagnostics::Diagnostics::noop(), device);
    let mut progress = playback.subscribe_progress();
    script.allow(3);
    heard_until_stopped(&mut progress).await;

    let played = playback.play_library_shuffled().await;
    assert!(matches!(played, Err(PlayError::Stopped(_))), "{played:?}");
    let heard = heard_until_stopped(&mut progress).await;
    let failures = heard.iter().filter(|e| matches!(e, PlaybackProgress::PlaybackError { .. }));
    assert_eq!(failures.count(), 1, "{heard:?}");

    playback.shutdown().await;
    assert_eq!(script.openings(), 2);
}

/// Commands sent while a service is dying wait for the next one: the first
/// starts it, and the rest reach it in order, none lost. Sabotage: drop what
/// the ended service left unread, and the play never answers.
#[tokio::test]
async fn commands_sent_while_the_service_dies_reach_the_next_one() {
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Fails, Opening::Opens]);
    let playback = start_playback_on(&store, bae_diagnostics::Diagnostics::noop(), device);

    let volume = playback.set_volume(0.25);
    let played = playback.play_library_shuffled();
    let (volume, played, ()) = tokio::time::timeout(HANG_GUARD, async {
        tokio::join!(volume, played, async { script.allow(2) })
    })
    .await
    .expect("the service answers the volume and play commands");

    assert!(volume.is_ok(), "{volume:?}");
    assert!(matches!(played, Ok(PlayOutcome::NothingToPlay)), "{played:?}");
}

/// Saving state with no service running has nothing to save and starts none:
/// an app going to the background is no press. Sabotage: let it start a
/// service, and the shutdown finds the device opened twice.
#[tokio::test]
async fn saving_state_starts_no_fresh_service() {
    let store = seeded_store(&[]).await;
    let (device, script) = scripted_device([Opening::Fails, Opening::Opens]);
    let playback = start_playback_on(&store, bae_diagnostics::Diagnostics::noop(), device);
    let mut progress = playback.subscribe_progress();
    script.allow(2);
    heard_until_stopped(&mut progress).await;

    tokio::time::timeout(HANG_GUARD, playback.save_state()).await.expect("the save is answered");
    playback.shutdown().await;

    assert_eq!(script.openings(), 1);
}

/// An output that stopped sending partway through a track ships the output
/// stopping as the operation that failed.
#[tokio::test]
async fn an_output_that_stopped_sending_ships_an_output_stopped_failure() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());

    service.output_stopped_sending("the conversion failed".to_string()).await;

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), ["output_stopped"]);
}

/// A required audio event the callback's queue dropped ships the dropped
/// events as the operation that failed.
#[tokio::test]
async fn a_dropped_required_audio_event_ships_an_audio_events_failure() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    let prepared = test_prepared_track("current-track", create_sparse_buffer(1_024));
    let fmt = prepared.track_fmt(StreamPosition::START);
    let (_sink, stream, _) =
        bae_audio::track_stream::create_track_stream_pair_with_capacity(100, 1, 4000);
    let source = Arc::new(Mutex::new(source::PlaybackSource::new(stream, fmt)));
    let (mut audio_tx, audio_rx) =
        crate::audio_output::audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    for _ in 0..4_096 {
        audio_tx
            .push_required(crate::audio_output::AudioEvent::SourceLockReacquired { missed_ms: 0 });
    }
    service.output = Some(test_output(source, audio_rx));

    service.drain_current_audio_events().await;

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), ["audio_events"]);
}

/// A panic the loop recovers from ships the panic as the operation that
/// failed, once.
#[tokio::test]
async fn a_recovered_panic_ships_one_panic_failure() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    let bug = bae_util::task_failure::caught_sync("serve a command", || {
        bae_diagnostics::test_panic::panics("the command failed")
    })
    .expect_err("the closure panics");

    service.recover_from_panic(bug).await;

    diagnostics.flush().await.expect("flush succeeds");
    assert_eq!(playback_failed_operations(&transport), ["panic"]);
}

/// Just after an AirPlay stream starts or resumes, the receiver has less
/// than its latency of the audio sent and plays none of it yet: the position
/// holds back by what it was sent, so the bar stays where the stream started
/// until the receiver plays.
/// Sabotage: hold the position back by the latency, and the bar shows audio
/// before the resume, which the receiver never plays.
#[tokio::test]
async fn airplay_position_after_a_resume_holds_back_by_the_audio_sent() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);
    // The stream resumed at 5 s and has sent half a second of a 2 s latency.
    let _airplay = install_airplay_delayed(
        &mut service,
        crate::airplay_output::ReceiverDelay {
            unheard: std::time::Duration::from_millis(500),
            latency: std::time::Duration::from_secs(2),
        },
    );

    let mut fmt = TrackFmt::for_test("t");
    fmt.timeline =
        TrackTimeline::new(Some(std::time::Duration::from_secs(60)), std::time::Duration::ZERO);
    service.handle_position_event(Arc::new(fmt), StreamPosition::from_millis(5_500)).await;

    let position = loop {
        match progress_rx.try_recv() {
            Ok(PlaybackProgress::PositionUpdate { position_ms, .. }) => break position_ms,
            Ok(_) => continue,
            Err(_) => panic!("expected a PositionUpdate"),
        }
    };
    assert_eq!(position, 5_000, "the receiver plays nothing sent since the resume yet");
}
