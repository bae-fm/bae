use super::*;
use crate::audio_output::{
    audio_event_channel, AudioError, AudioEvent, AudioEventSender, AudioOutputControls, AudioStream,
};
use crate::service::tests::*;
use bae_audio::track_stream::create_track_stream_pair;

/// Attach a track headed for Playing, as a load does: onto the output, whose
/// stream then opens when it has none.
fn attach_playing(
    service: &mut PlaybackService,
    track_stream: TrackStream,
    fmt: TrackFmt,
    sample_rate: u32,
) {
    service.attach_track(track_stream, fmt, sample_rate, 2, StagedNextOnReplace::Discard);
    service.open_stream_to_play(&TrackPhase::Playing).expect("the stream opens");
}

/// `attach_track` reuses the one persistent output stream for a same-format
/// transition (swapping the source in place, which fires `on_source_replaced`)
/// and rebuilds the device stream only when the format changes. Drives it
/// directly through a `TestAudioOutput` that counts builds vs replaces.
#[tokio::test]
async fn attach_track_reuses_stream_on_same_format_and_rebuilds_on_change() {
    use std::sync::atomic::Ordering;

    let (_home, mut service, _rx) = test_playback_service().await;
    let output = TestAudioOutput::new();
    let builds = output.build_count.clone();
    let replaces = output.replace_count.clone();
    service.audio_output = test_player_output(output);

    // First attach: nothing is attached yet, so it builds the stream.
    let (_s1, ts1, _r1) = create_track_stream_pair(44_100, 2);
    attach_playing(
        &mut service,
        ts1,
        TrackFmt::for_test("08c7ff07-b56a-4e16-8df6-ae2967fa0806"),
        44_100,
    );
    assert_eq!(builds.load(Ordering::Relaxed), 1, "first attach builds once");
    assert_eq!(replaces.load(Ordering::Relaxed), 0, "no swap on the first attach");

    // Same format: swap in place, no rebuild.
    let (_s2, ts2, _r2) = create_track_stream_pair(44_100, 2);
    attach_playing(
        &mut service,
        ts2,
        TrackFmt::for_test("08c7fe07-b56a-4c63-8df6-ad2967fa0653"),
        44_100,
    );
    assert_eq!(
        builds.load(Ordering::Relaxed),
        1,
        "a same-format attach reuses the one persistent stream"
    );
    assert_eq!(
        replaces.load(Ordering::Relaxed),
        1,
        "a same-format attach swaps the source (on_source_replaced)"
    );

    // Format change: drop the old stream and build a fresh one.
    let (_s3, ts3, _r3) = create_track_stream_pair(96_000, 2);
    attach_playing(&mut service, ts3, TrackFmt::for_test("t3"), 96_000);
    assert_eq!(builds.load(Ordering::Relaxed), 2, "a format change rebuilds the device stream");
    assert_eq!(replaces.load(Ordering::Relaxed), 1, "a rebuild is not a source swap");
}

const RELEASE: &str = "c61a9e19-f3ba-4728-842c-c59dbc82e238";

/// A service over a release of two playable tracks, playing on a
/// `TestAudioOutput`, with that output's counts of streams built and sources swapped.
async fn service_counting_streams() -> (
    SeededStore,
    PlaybackService,
    Arc<std::sync::atomic::AtomicU64>,
    Arc<std::sync::atomic::AtomicU64>,
) {
    let (home, mut service, _rx) = seeded_playback_service(&[(RELEASE, &[TRACK_A, TRACK_B])]).await;
    seed_playable_track(&home, RELEASE, TRACK_A).await;
    seed_playable_track(&home, RELEASE, TRACK_B).await;
    let output = TestAudioOutput::new();
    let builds = output.build_count.clone();
    let replaces = output.replace_count.clone();
    service.audio_output = test_player_output(output);
    (home, service, builds, replaces)
}

async fn load(service: &mut PlaybackService, track_id: &str, target: PlayTarget) {
    service.play_track(track_id, TrackStart::Direct, target, TrackTransition::Manual).await;
}

const PAUSED: PlayTarget = PlayTarget::Paused(PausePhase::Manual);

/// A load that lands paused builds no stream, and the resume builds one.
/// Sabotage: build the stream as the track attaches, and the load builds one.
#[tokio::test]
async fn a_paused_load_builds_no_stream_and_the_resume_builds_one() {
    use std::sync::atomic::Ordering;
    let (_home, mut service, builds, _replaces) = service_counting_streams().await;

    load(&mut service, TRACK_A, PAUSED).await;
    assert_eq!(builds.load(Ordering::Relaxed), 0);

    service.resume().await;
    assert_eq!(builds.load(Ordering::Relaxed), 1);
    assert!(service.output.as_ref().is_some_and(|out| out.open.is_some()));
}

/// A paused load in another format drops the open stream with the old output,
/// and no stream is built until the resume. Sabotage: swap the source into
/// the old output whatever its format, and the old stream stays open.
#[tokio::test]
async fn a_paused_load_of_another_format_drops_the_stream_until_the_resume() {
    use std::sync::atomic::Ordering;
    let (_home, mut service, builds, _replaces) = service_counting_streams().await;
    let (_sink, stream, _ready) = create_track_stream_pair(96_000, 2);
    attach_playing(&mut service, stream, TrackFmt::for_test("t"), 96_000);

    load(&mut service, TRACK_A, PAUSED).await;
    assert!(service.output.as_ref().is_some_and(|out| out.open.is_none()));
    assert_eq!(builds.load(Ordering::Relaxed), 1);

    service.resume().await;
    assert_eq!(builds.load(Ordering::Relaxed), 2);
}

/// A paused load in the format of the open stream keeps it, with the new
/// source swapped in. Sabotage: drop the stream for each paused load, and no
/// stream stays open.
#[tokio::test]
async fn a_paused_load_of_the_same_format_keeps_the_open_stream() {
    use std::sync::atomic::Ordering;
    let (_home, mut service, builds, replaces) = service_counting_streams().await;
    load(&mut service, TRACK_A, PlayTarget::Playing).await;

    load(&mut service, TRACK_B, PAUSED).await;

    assert!(service.output.as_ref().is_some_and(|out| out.open.is_some()));
    assert_eq!(builds.load(Ordering::Relaxed), 1);
    assert_eq!(replaces.load(Ordering::Relaxed), 1);
}

/// A preview that ends over a track loaded paused while it played resumes
/// that track, whose stream opens then. Sabotage: resume without opening it,
/// and the track heads for Playing with nothing to play it.
#[tokio::test]
async fn a_preview_ending_over_a_paused_load_opens_its_stream() {
    use std::sync::atomic::Ordering;
    let (_home, mut service, builds, _replaces) = service_counting_streams().await;
    load(&mut service, TRACK_A, PAUSED).await;
    service.preview.main_player_paused();

    service.preview_stop().await;

    assert_eq!(builds.load(Ordering::Relaxed), 1);
    assert!(matches!(
        &service.slot,
        PlaybackSlot::Active(cur) if cur.phase.intent() == PlayIntent::Playing
    ));
}

/// A stream whose device reported it can't go on — the default device changed
/// on Windows, or its device was unplugged — is rebuilt over the SAME
/// `PlaybackSource` on the current default device, at the next drain of the
/// output's events, so playback follows without losing position or state.
/// Builds go up by one, no source swap (the source is reused, not replaced),
/// and the callback's play state is untouched. Sabotage: stop asking the stream
/// for its device's report in `follow_output_devices`, and no rebuild
/// happens.
#[tokio::test]
async fn an_invalidated_stream_is_rebuilt_over_the_same_source() {
    use std::sync::atomic::Ordering;

    let (_home, mut service, _rx) = test_playback_service().await;
    let output = TestAudioOutput::new();
    let builds = output.build_count.clone();
    let replaces = output.replace_count.clone();
    service.audio_output = test_player_output(output);
    service.audio_output.set_state(crate::audio_output::AudioState::Playing);

    // Attach a track so there's a live output stream to move.
    let (_s1, ts1, _r1) = create_track_stream_pair(44_100, 2);
    attach_playing(
        &mut service,
        ts1,
        TrackFmt::for_test("08c7ff07-b56a-4e16-8df6-ae2967fa0806"),
        44_100,
    );
    assert_eq!(builds.load(Ordering::Relaxed), 1, "one build so far");
    let source_before = service.output.as_ref().unwrap().source.clone();

    // The device reports the stream can't go on.
    service.output.as_mut().unwrap().open.as_mut().unwrap().stream =
        Box::new(InvalidatedTestStream::new("the default device changed"));
    service.follow_output_devices().await;

    assert_eq!(builds.load(Ordering::Relaxed), 2, "an invalidated stream is rebuilt");
    assert_eq!(
        replaces.load(Ordering::Relaxed),
        0,
        "the rebuild reuses the source, it is not a swap"
    );
    let source_after = service.output.as_ref().unwrap().source.clone();
    assert!(
        Arc::ptr_eq(&source_before, &source_after),
        "the rebuild reuses the very same PlaybackSource so position/state survive"
    );
    assert_eq!(
        service.audio_output.get_state(),
        crate::audio_output::AudioState::Playing,
        "playback keeps playing across the device switch"
    );

    // The rebuilt stream reported nothing, so the next report leaves it alone.
    service.follow_output_devices().await;
    assert_eq!(builds.load(Ordering::Relaxed), 2, "one report, one rebuild");
}

/// A stream invalidated with no default device to rebuild on stops playback
/// and says the audio device isn't available, rather than leaving playback
/// "playing" through a stream that plays nothing. Sabotage: ignore the build
/// failure, and playback stays active with no output.
#[tokio::test]
async fn an_invalidated_stream_with_no_device_to_move_to_stops_playback() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    struct NoDeviceOutput;
    impl AudioOutput for NoDeviceOutput {
        fn create_stream(
            &mut self,
            _controls: crate::audio_output::AudioOutputControls,
            _source: Arc<Mutex<source::PlaybackSource>>,
            _source_sample_rate: u32,
            _source_channels: u32,
            _audio_events: AudioEventSender,
            _position_update_interval_ms: u32,
        ) -> Result<Box<dyn AudioStream>, AudioError> {
            Err(AudioError::DeviceUnavailable)
        }
    }
    service.audio_output = crate::audio_output::PlayerOutput::new(
        Box::new(NoDeviceOutput),
        AudioOutputControls::new(crate::Volume::FULL),
    );

    let (_sink, stream, _r) = create_track_stream_pair(44_100, 2);
    let source = Arc::new(Mutex::new(source::PlaybackSource::new(stream, TrackFmt::for_test("t"))));
    let (_tx, rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    let mut out = test_output(source, rx);
    out.open.as_mut().unwrap().stream = Box::new(InvalidatedTestStream::new("device disconnected"));
    service.output = Some(out);
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);

    service.follow_output_devices().await;

    assert!(service.output.is_none(), "no stream is left behind");
    assert!(!matches!(service.slot, PlaybackSlot::Active(_)), "playback stopped");
    let mut reasons = Vec::new();
    while let Ok(progress) = progress_rx.try_recv() {
        if let PlaybackProgress::PlaybackError { reason } = progress {
            reasons.push(reason);
        }
    }
    assert!(
        reasons.iter().any(|reason| matches!(
            reason,
            crate::PlaybackErrorReason::AudioOutput {
                problem: crate::AudioOutputProblem::DeviceUnavailable
            }
        )),
        "the person is told the audio device isn't available: {reasons:?}"
    );
}

/// Spawn a stand-in decoder that fills `sink`'s ring until the sink is
/// cancelled, then exits. A stub output never drains the ring, so
/// the thread parks on a full ring in `push_samples_blocking` — the common
/// steady-state condition, and the only way to prove the source was cancelled
/// (the AVIO cancel token does not unpark a write-blocked decoder; only the
/// sink's cancel flag does).
fn spawn_ring_filling_decoder(
    mut sink: bae_audio::track_stream::TrackSink,
) -> std::thread::JoinHandle<()> {
    bae_util::test_spawn::thread(move || {
        let chunk = vec![0.0f32; 4096];
        while !sink.is_cancelled() {
            sink.push_samples_blocking(&chunk);
        }
    })
}

/// Wait for the decoder thread to exit.
async fn await_decoder_exit(handle: std::thread::JoinHandle<()>, why: &str) {
    tokio::time::timeout(
        bae_util::test_channels::HANG_GUARD,
        bae_util::test_spawn::on_blocking_pool(move || handle.join().unwrap()),
    )
    .await
    .unwrap_or_else(|_| panic!("{why}"));
}

/// `stop()` must cancel the output's `PlaybackSource` before dropping it, so the
/// outgoing decoder — which `teardown_local_playback` only stopped via its AVIO
/// token — is unparked and exits even when it's blocked writing a full ring.
/// Dropping the source alone abandons the ring but never sets the sink's cancel
/// flag, so a ring-parked decoder would spin forever (leaking its thread and
/// FFmpeg contexts). Sabotage — drop the source-cancel — and this hangs.
#[tokio::test]
async fn stop_cancels_the_output_source_so_a_ring_parked_decoder_exits() {
    let (_home, mut service, _rx) = test_playback_service().await;

    let (sink, track_stream, _ready) = create_track_stream_pair(44_100, 2);
    let handle = spawn_ring_filling_decoder(sink);
    let source =
        Arc::new(Mutex::new(source::PlaybackSource::new(track_stream, TrackFmt::for_test("t"))));
    let (_tx, audio_rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    service.output = Some(test_output(source, audio_rx));
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);

    service.stop().await;

    await_decoder_exit(
        handle,
        "stop() must cancel the output source so a ring-parked decoder exits",
    )
    .await;
}

/// A format-change rebuild (`attach_track` into a different sample rate/channel
/// count) discards the old output's `PlaybackSource`; it must cancel that source
/// first so its ring-parked decoder exits, for the same reason as `stop()`.
#[tokio::test]
async fn format_change_rebuild_cancels_the_old_source_so_its_decoder_exits() {
    let (_home, mut service, _rx) = test_playback_service().await;

    // An old output at 44.1kHz whose decoder is parked filling a full ring.
    let (sink, track_stream, _ready) = create_track_stream_pair(44_100, 2);
    let handle = spawn_ring_filling_decoder(sink);
    let source =
        Arc::new(Mutex::new(source::PlaybackSource::new(track_stream, TrackFmt::for_test("t"))));
    let (_tx, audio_rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    service.output = Some(test_output(source, audio_rx));

    // Attach a track in a DIFFERENT format, forcing a rebuild that drops the old
    // output's source.
    let (_new_sink, new_stream, _new_ready) = create_track_stream_pair(96_000, 2);
    service.attach_track(
        new_stream,
        TrackFmt::for_test("08c7fe07-b56a-4c63-8df6-ad2967fa0653"),
        96_000,
        2,
        StagedNextOnReplace::Discard,
    );

    await_decoder_exit(
        handle,
        "a format-change rebuild must cancel the discarded source so its decoder exits",
    )
    .await;
}

fn queued_completion(track_id: &str) -> AudioEvent {
    AudioEvent::Completion((Arc::new(TrackFmt::for_test(track_id)), 0, 44_100))
}

/// A same-format switch swaps the source in place but keeps the one persistent
/// audio-events receiver. Events queued for the outgoing track before the swap
/// must be dropped under the same lock the swap takes, or a later drain would
/// pop the outgoing track's `Completion` and stamp the incoming track
/// `Completed` (muting it) and fire a spurious auto-advance. Sabotage — skip the
/// drain in `attach_track`'s replace branch — and the stale `TrackCompleted`
/// fires.
#[tokio::test]
async fn same_format_replace_drops_events_queued_for_the_outgoing_track() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;

    let (_sink_a, stream_a, _r_a) = create_track_stream_pair(44_100, 2);
    let source =
        Arc::new(Mutex::new(source::PlaybackSource::new(stream_a, TrackFmt::for_test("A"))));
    // A Completion for A is already in the receiver, not yet drained.
    let (mut tx, rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    tx.push_required(queued_completion("A"));
    service.output = Some(test_output(source, rx));
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("A", buffer), TrackPhase::Playing);

    // A same-format switch to B swaps the source in place.
    let (_sink_b, stream_b, _r_b) = create_track_stream_pair(44_100, 2);
    service.attach_track(
        stream_b,
        TrackFmt::for_test("B"),
        44_100,
        2,
        StagedNextOnReplace::Discard,
    );

    // Draining now must find nothing stale — the outgoing track's Completion is
    // gone, so no TrackCompleted (which would drive a spurious advance).
    service.drain_current_audio_events().await;
    assert!(
        drained_track_completed_ids(&mut progress_rx).is_empty(),
        "a same-format swap must drop events queued for the outgoing track"
    );
}

/// The rebuild of an invalidated stream mints a fresh audio-events channel but
/// reuses the SAME source. A `Completion` the callback queued before the old
/// stream was dropped must be carried onto the new channel — it can never
/// re-fire (the source's completion latch is already set), so losing it wedges
/// auto-advance at the end of that track. Sabotage — drop the old receiver
/// without carrying its events — and no `TrackCompleted` survives the rebuild.
#[tokio::test]
async fn an_invalidated_stream_rebuild_carries_a_queued_completion_forward() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;

    let (_sink, stream, _r) = create_track_stream_pair(44_100, 2);
    let source = Arc::new(Mutex::new(source::PlaybackSource::new(stream, TrackFmt::for_test("t"))));
    let (mut tx, rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    tx.push_required(queued_completion("t"));
    let mut out = test_output(source, rx);
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);

    let open = out.open.take().expect("a test output's stream is open");
    service.output = Some(out);
    service.follow_output_device(open, "the default device changed").await;
    service.drain_current_audio_events().await;

    assert_eq!(
        drained_track_completed_ids(&mut progress_rx),
        vec!["t".to_string()],
        "a queued Completion must survive a device-change rebuild so auto-advance still fires"
    );
}

/// An output that stops sending partway — an AirPlay conversion failing —
/// stops playback with an error and reports the bug, rather than playing on
/// with audio missing.
#[tokio::test]
async fn an_output_that_stops_sending_stops_playback_and_reports_the_bug() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let store = seeded_store(&[]).await;
    let (mut service, mut progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    service.slot =
        active_slot(test_prepared_track("t", create_sparse_buffer(1_024)), TrackPhase::Playing);

    service
        .handle_audio_event(AudioEvent::OutputFailed {
            fault: crate::AudioFault::Conversion {
                what: "a chunk",
                output: "the AirPlay speaker",
                error: "swr_convert".to_string(),
            },
        })
        .await;

    let mut saw_error = false;
    while let Ok(progress) = progress_rx.try_recv() {
        saw_error |= matches!(progress, PlaybackProgress::PlaybackError { .. });
    }
    assert!(saw_error, "the person is told playback stopped");
    assert!(matches!(service.slot, PlaybackSlot::Stopped));
    assert_eq!(bugs.reports().len(), 1);
    assert!(bugs.reports()[0].1.contains("swr_convert"));
}

/// A start that fails in a step of bae's own audio path reports the step.
#[tokio::test]
async fn a_start_that_fails_reports_the_step_that_failed() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    service.audio_output = crate::audio_output::PlayerOutput::new(
        crate::audio_output::FailingAudioDevice.open_output(),
        AudioOutputControls::new(crate::Volume::FULL),
    );
    let (_sink, stream, _r) = create_track_stream_pair(44_100, 2);
    service.attach_track(stream, TrackFmt::for_test("t"), 44_100, 2, StagedNextOnReplace::Discard);
    let error = service.open_stream_to_play(&TrackPhase::Playing).expect_err("no stream builds");

    output_start_failed(&diagnostics, "Start the audio output", None, &error);

    let fields = bugs.report_fields()[0].recorded();
    let kind = "PlaybackError::AudioOutput > AudioError::Unexpected > AudioFault::TestStreamBuild";
    assert_eq!(fields, [("kind", kind.to_string())]);
}

/// A level asked for past full or below silent is held to that range where
/// it is set, so the output, the device and what is stored and shown all
/// hold one level in range.
#[tokio::test]
async fn a_level_out_of_range_is_held_to_silent_and_full_where_it_is_set() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let mut emitted = Vec::new();
    for asked in [1.5, -0.5] {
        service.set_volume(crate::Volume::new(asked).unwrap());
        while let Ok(progress) = progress_rx.try_recv() {
            if let PlaybackProgress::VolumeChanged { volume } = progress {
                emitted.push(volume);
            }
        }
    }
    assert_eq!(emitted, vec![1.0, 0.0]);
    assert_eq!(service.audio_output.get_volume(), 0.0);
}

/// A slider drag moves the output at every step and announces nothing; the
/// level it ends on is announced once, which is the one write of the row.
#[tokio::test]
async fn a_volume_drag_moves_the_output_and_announces_only_where_it_ends() {
    fn announced(progress_rx: &mut crate::progress::ProgressReceiver) -> Vec<f32> {
        let mut volumes = Vec::new();
        while let Ok(progress) = progress_rx.try_recv() {
            if let PlaybackProgress::VolumeChanged { volume } = progress {
                volumes.push(volume);
            }
        }
        volumes
    }
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    for step in 1..=20 {
        let level = step as f32 / 20.0 * 0.5;
        service.set_volume_live(crate::Volume::new(level).unwrap());
        assert_eq!(service.audio_output.get_volume(), level);
    }
    assert_eq!(announced(&mut progress_rx), Vec::<f32>::new());
    service.set_volume(crate::Volume::new(0.5).unwrap());
    assert_eq!(announced(&mut progress_rx), vec![0.5]);
}

/// An AirPlay sink whose receiver refuses the pairing bae kept for it.
struct PairingLostSink;

impl crate::airplay_output::AirPlaySink for PairingLostSink {
    fn start(
        &self,
        _source: Box<dyn crate::airplay_output::PcmSource>,
        _wake: crate::airplay_output::PcmWake,
        _failed: crate::airplay_output::AirPlayFailed,
    ) -> Result<Arc<dyn crate::airplay_output::AirPlayStreamControl>, AudioError> {
        Err(AudioError::AirPlayPairingLost(test_device()))
    }
}

/// A receiver that no longer accepts this device when a session starts ends
/// AirPlay on this device, and the failure names that receiver, so the person
/// can pair with it again. Sabotage: map the refusal to `AirPlayRefused`, and
/// the failure names no receiver.
#[tokio::test]
async fn a_receiver_that_forgot_this_device_ends_airplay_and_names_the_receiver() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    service.slot = PlaybackSlot::Stopped;
    service
        .handle_play_on_airplay(crate::service::renderer::AirPlayConnect::new(
            Box::new(PairingLostSink),
            test_device(),
        ))
        .await;
    assert!(service.renderer.is_airplay());

    // The next session start on the receiver: an output built over a track.
    let (_sink, stream, _r) = create_track_stream_pair(44_100, 2);
    let source = Arc::new(Mutex::new(source::PlaybackSource::new(stream, TrackFmt::for_test("t"))));
    let (_tx, rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    let mut out = test_output(source, rx);
    out.open.as_mut().unwrap().stream = Box::new(InvalidatedTestStream::new("the session ended"));
    service.output = Some(out);
    service.slot =
        active_slot(test_prepared_track("t", create_sparse_buffer(1_024)), TrackPhase::Playing);
    while progress_rx.try_recv().is_ok() {}

    service.follow_output_devices().await;

    assert!(!service.renderer.is_airplay(), "playback comes back to this device");
    let mut reasons = Vec::new();
    while let Ok(progress) = progress_rx.try_recv() {
        if let PlaybackProgress::PlaybackError { reason } = progress {
            reasons.push(reason);
        }
    }
    assert_eq!(
        reasons,
        [crate::PlaybackErrorReason::AudioOutput {
            problem: crate::AudioOutputProblem::AirPlayPairingLost { receiver: test_device() },
        }]
    );
}
