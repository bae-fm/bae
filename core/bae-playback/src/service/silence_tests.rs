use super::*;
use crate::audio_output::AudioEvent;
use crate::service::tests::*;

const TRACK: &str = "t";

/// A service playing [`TRACK`], whose output has nothing decoded, with the
/// decoder's side of that output and the clock.
struct Dry {
    service: PlaybackService,
    progress_rx: crate::progress::ProgressReceiver,
    sink: bae_audio::track_stream::TrackSink,
    clock: Arc<crate::ManualPlaybackClock>,
    _audio_tx: crate::audio_output::AudioEventSender,
    _home: SeededStore,
}

impl Dry {
    async fn new() -> Self {
        let (home, mut service, progress_rx) = test_playback_service().await;
        let clock = Arc::new(crate::ManualPlaybackClock::new(test_clock_start()));
        service.clock = clock.clone();
        let prepared = test_prepared_track(TRACK, create_sparse_buffer(1_024));
        let (sink, stream, _ready) = bae_audio::track_stream::create_track_stream_pair(44_100, 2);
        let source = source::PlaybackSource::new(stream, prepared.track_fmt(StreamPosition::START));
        let (audio_tx, audio_rx) =
            crate::audio_output::audio_event_channel(&bae_diagnostics::Diagnostics::noop())
                .unwrap();
        service.output = Some(test_output(Arc::new(Mutex::new(source)), audio_rx));
        service.slot = active_slot(prepared, TrackPhase::Playing);
        Self { service, progress_rx, sink, clock, _audio_tx: audio_tx, _home: home }
    }

    async fn run_dry(&mut self) {
        let fmt = Arc::new(TrackFmt::for_test(TRACK));
        self.service.handle_audio_event(AudioEvent::RanDry((fmt, StreamPosition::START))).await;
    }

    /// Let the silence last until its deadline, as the run loop does.
    async fn last_until_the_deadline(&mut self) {
        let deadline = self.service.silence_deadline().expect("a silence with a deadline");
        self.clock.advance((deadline - self.service.clock.now()).try_into().unwrap());
        self.service.silence_lasted(deadline).await;
    }
}

/// The starvation telemetry says where in the track playback starved, as the
/// player shows it: in a 2 s pregap, 1.5 s into the stream is 0.5 s before the
/// track's start.
#[tokio::test]
async fn starvation_onset_reports_the_track_time_it_starved_at() {
    let (diagnostics, transport) = recording_diagnostics();
    let store = seeded_store(&[]).await;
    let (mut service, _progress_rx) = playback_service_over(store.store(), diagnostics.clone());
    let mut prepared = test_prepared_track("t", create_sparse_buffer(1_024));
    prepared.timeline = TrackTimeline::new(
        Some(std::time::Duration::from_secs(10)),
        std::time::Duration::from_millis(2_000),
    );
    let fmt = prepared.track_fmt(StreamPosition::START);
    service.slot = active_slot(prepared, TrackPhase::Playing);

    service
        .handle_audio_event(AudioEvent::RanDry((Arc::new(fmt), StreamPosition::from_millis(1_500))))
        .await;

    diagnostics.flush_blocking(bae_util::test_channels::HANG_GUARD).expect("flush succeeds");
    let starved: Vec<serde_json::Value> = transport
        .requests()
        .iter()
        .flat_map(|request| {
            serde_json::from_slice::<Vec<bae_diagnostics::DiagnosticEvent>>(&request.body)
                .expect("recorded request body is a diagnostic-event array")
        })
        .filter(|event| event.name == "playback_starved")
        .map(|event| event.fields["track_time"].clone())
        .collect();
    assert_eq!(starved, [serde_json::json!(-500)]);
}

/// A decoder that has the bytes it needs and decodes nothing for 30 seconds is
/// stuck, so playback stops with an error instead of staying silent.
#[tokio::test]
async fn a_stuck_decoder_stops_playback_with_an_error() {
    let mut dry = Dry::new().await;
    dry.run_dry().await;
    assert_eq!(
        dry.service.silence_deadline(),
        Some(test_clock_start() + time::Duration::seconds(30))
    );

    dry.last_until_the_deadline().await;

    assert!(drained_a_playback_error(&mut dry.progress_rx));
    assert!(matches!(dry.service.slot, PlaybackSlot::Stopped));
}

/// A decoder that is slow but decodes is not stuck: each 30 seconds in which it
/// decoded something begin another 30.
#[tokio::test]
async fn a_slow_decoder_plays_on() {
    let mut dry = Dry::new().await;
    dry.run_dry().await;
    dry.sink.push_samples(&[0.0; 100]);

    dry.last_until_the_deadline().await;

    assert!(!drained_a_playback_error(&mut dry.progress_rx));
    assert!(matches!(dry.service.slot, PlaybackSlot::Active(_)));
    assert_eq!(
        dry.service.silence_deadline(),
        Some(test_clock_start() + time::Duration::seconds(60))
    );
}

#[tokio::test]
async fn audio_that_flows_again_ends_the_silence() {
    let mut dry = Dry::new().await;
    dry.run_dry().await;
    dry.service
        .handle_audio_event(AudioEvent::StarvationEnded {
            fmt: Arc::new(TrackFmt::for_test(TRACK)),
            starved_ms: 0,
            position: StreamPosition::START,
            samples_decoded: 0,
            decode_errors: 0,
        })
        .await;
    assert_eq!(dry.service.silence_deadline(), None);
}

#[tokio::test]
async fn a_pause_ends_the_silence() {
    let mut dry = Dry::new().await;
    dry.run_dry().await;
    dry.service.pause().await;
    assert_eq!(dry.service.silence_deadline(), None);
}

/// A resume with nothing decoded loads the track until its output has as much
/// audio as a start needs, and then plays it.
#[tokio::test]
async fn a_resume_with_no_audio_loads_until_there_is_some() {
    let mut dry = Dry::new().await;
    dry.service.pause().await;

    dry.service.resume().await;
    let PlaybackSlot::Active(cur) = &dry.service.slot else { panic!("the track stays") };
    let TrackPhase::Loading { generation, target: PlayTarget::Playing } = cur.phase else {
        panic!("a track with no audio loads toward playing");
    };
    assert!(dry.service.silence_deadline().is_some(), "a new silence is counted");

    dry.service.resolve_track_ready(TRACK.to_string(), generation).await;
    assert!(matches!(
        &dry.service.slot,
        PlaybackSlot::Active(cur) if matches!(cur.phase, TrackPhase::Playing)
    ));
    assert_eq!(dry.service.silence_deadline(), None);
}

/// A track that runs dry just before its end and drains there has ended, so
/// nothing waits for its decoder while playback stands at the end of a side.
#[tokio::test]
async fn the_end_of_the_track_ends_the_silence() {
    let mut dry = Dry::new().await;
    dry.run_dry().await;
    let fmt = Arc::new(TrackFmt::for_test(TRACK));
    dry.service.handle_audio_event(AudioEvent::Completion((fmt, 0, 0))).await;
    assert_eq!(dry.service.silence_deadline(), None);
}

/// The time a decoder may take starts as the bytes come, however long the
/// track waited on storage before.
#[tokio::test]
async fn a_decoder_gets_its_time_once_storage_brought_the_bytes() {
    let mut dry = Dry::new().await;
    let PlaybackSlot::Active(cur) = &dry.service.slot else { panic!("the track plays") };
    dry.service.file_buffers.mark_foreground(&cur.prepared);
    let buffer_id = cur.prepared.segments[0].buffer().id();
    dry.run_dry().await;
    let waits = dry.service.file_buffers.lose_a_fetch(buffer_id);
    dry.service.follow_storage_wait();
    assert_eq!(
        dry.service.silence_deadline(),
        Some(test_clock_start() + time::Duration::seconds(60)),
        "the person waits a minute for storage"
    );

    dry.clock.advance(std::time::Duration::from_secs(45));
    drop(waits);
    dry.service.follow_storage_wait();
    assert_eq!(
        dry.service.silence_deadline(),
        Some(test_clock_start() + time::Duration::seconds(45 + 30))
    );
}
