use super::*;
use crate::audio_output::{audio_event_channel, AudioEvent, AudioState};
use crate::source::TrackFmt;
use bae_audio::track_stream::create_track_stream_pair_with_capacity;

/// A drain told where to stop pulls a one-second track up to the buffer that
/// reaches the stop, and never completes the track.
#[test]
fn a_drain_stopped_short_of_a_tracks_end_never_completes_it() {
    let samples = vec![0.25_f32; 1_000];
    let (mut sink, stream, _ready) =
        create_track_stream_pair_with_capacity(1_000, 1, samples.len());
    sink.push_samples(&samples);
    sink.mark_finished();
    let source = Arc::new(Mutex::new(PlaybackSource::new(stream, TrackFmt::for_test("t"))));
    let controls = AudioOutputControls::new(crate::Volume::FULL);
    controls.set_state(AudioState::Playing);
    let (events, mut received) =
        audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();

    let _drain = DrainThread::spawn(
        controls.clone(),
        source.clone(),
        events,
        250,
        100,
        false,
        Some(StreamPosition::from_millis(750)),
        |_| {},
    );
    controls.wait_until_drain_waits();

    assert_eq!(
        source.lock().unwrap().position(),
        StreamPosition::from_millis(800),
        "eight buffers of 100 ms"
    );
    assert!(!std::iter::from_fn(|| received.pop())
        .any(|event| matches!(event, AudioEvent::Completion(_))));
}
