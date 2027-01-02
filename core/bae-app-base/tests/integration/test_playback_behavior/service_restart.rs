use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Barrier, Mutex};

use bae_playback::audio_output::{AudioEventSender, AudioOutputControls, AudioStream};
use bae_playback::renderer::{
    PolledRenderer, ReceiverStatus, RendererChannel, RendererError, RendererFlavor, RendererLink,
    RendererMedia, RendererMediaSource, RendererPlayerState,
};
use bae_playback::source::PlaybackSource;
use bae_playback::{
    AudioError, AudioOutput, AudioOutputDevice, AudioOutputProblem, PlaybackClock,
    PlaybackErrorReason, PlaybackSleep,
};

use crate::test_playback_behavior::fixtures::*;
use crate::test_playback_behavior::support::*;

/// An audio device whose first opening panics: a bug that ends the service
/// that asked for it.
struct PanicsOnce {
    device: Box<dyn AudioOutputDevice>,
    panicked: AtomicBool,
}

impl AudioOutputDevice for PanicsOnce {
    fn open_output(&self) -> Box<dyn AudioOutput> {
        assert!(self.panicked.swap(true, Ordering::SeqCst), "the device would not open");
        self.device.open_output()
    }
}

/// A playback service over what the library holds, whose first start ends on
/// a panic.
async fn start_service_that_ends_once(
    library: &TestLibrary,
) -> (
    bae_playback::PlaybackHandle,
    bae_playback::PlaybackProgressFeed,
    bae_playback::test_capture::CaptureStreamRx,
    AudioClock,
) {
    let (device, capture_rx, audio_clock) = bae_playback::test_capture::manual_capture_device();
    let device = PanicsOnce { device, panicked: AtomicBool::new(false) };
    let handle = library
        .start_playback_on(
            Box::new(device),
            bae_playback::test_capture::wall_playback_clock(),
            true,
        )
        .await;
    let progress_rx = handle.subscribe_progress();
    (handle, progress_rx, capture_rx, audio_clock)
}

/// The press after a service ended resumes the track the resume row holds, at
/// its position and at the level the person set. Sabotage: start the fresh
/// service with nothing taken up, and the resume finds no track.
#[tokio::test(flavor = "multi_thread")]
async fn the_press_after_an_end_plays_on_from_the_saved_position_and_level() {
    with_fixture(MultiWindowPlayback::new("restart-plays-on"), async |playback| {
        let last_track = playback.track_ids[2].clone();
        playback.play_and_wait(&last_track).await;
        playback.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(20)));
        wait_for_seeked_on(&mut playback.progress_rx).await.expect("the seek lands");
        playback.playback_handle.set_volume(0.3).await.expect("playback stores the volume");
        playback.playback_handle.shutdown().await;

        let (handle, mut progress_rx, _capture_rx, audio_clock) =
            start_service_that_ends_once(&playback.library).await;

        handle.resume();
        wait_for_state_on(
            &mut progress_rx,
            |s| matches!(s, PlaybackState::Playing { track, .. } if track.track_id == last_track),
        )
        .await
        .expect("the resume plays the track the resume row holds");
        wait_for_position_advance(&handle, &audio_clock, &mut progress_rx)
            .await
            .expect("the resumed track plays on");
        let position = handle.subscribe_positions().positions().library.expect("a position");
        assert!(position.position_ms >= 20_000, "{position:?}");
        assert_eq!(
            bae_playback::tables::playback_level(playback.library.store()).await.unwrap(),
            bae_playback::tables::PlaybackLevel {
                volume: bae_playback::Volume::new(0.3).unwrap(),
                is_muted: false
            }
        );
        handle.shutdown().await;
    })
    .await;
}

/// A fresh service plays nothing until a press asks it to: a press that
/// doesn't leaves the resumed track paused. Sabotage: restore the track
/// playing, and the pause finds it Playing first.
#[tokio::test(flavor = "multi_thread")]
async fn a_fresh_service_plays_nothing_until_a_press_asks_it_to() {
    with_fixture(MultiWindowPlayback::new("restart-stays-paused"), async |playback| {
        let track = playback.track_ids[0].clone();
        playback.play_and_wait(&track).await;
        playback.playback_handle.shutdown().await;

        let (handle, mut progress_rx, _capture_rx, _audio_clock) =
            start_service_that_ends_once(&playback.library).await;

        handle.set_volume(0.5).await.expect("playback stores the volume");
        let states = collect_states_on(&mut progress_rx, |s| {
            matches!(s, PlaybackState::Paused { track: paused, .. } if paused.track_id == track)
        })
        .await;
        handle.commands_handled().await;
        assert!(
            !states.iter().any(|s| matches!(s, PlaybackState::Playing { .. })),
            "nothing plays: {states:?}"
        );
        assert!(
            matches!(states.last(), Some(PlaybackState::Paused { .. })),
            "the track is loaded paused: {states:?}"
        );
        handle.shutdown().await;
    })
    .await;
}

/// A clock whose wait for a side pause's countdown panics in the service loop,
/// past the boundary that catches what a wake does: a bug that ends the service
/// in mid-session. The loop's other waits, for a load's audio, are longer.
struct ClockThatBreaks(bae_playback::PlaybackClockRef);

impl PlaybackClock for ClockThatBreaks {
    fn now(&self) -> time::UtcDateTime {
        self.0.now()
    }

    fn sleep_until(&self, deadline: time::UtcDateTime) -> PlaybackSleep {
        if deadline - self.now() > Duration::from_secs(5) {
            return self.0.sleep_until(deadline);
        }
        Box::pin(async { panic!("the clock broke") })
    }
}

/// A service a panic ends in mid-session stops once, with an error, and a
/// fresh one serves the next play, which what the ended one reported leaves
/// playing. Sabotage: start no fresh service, and the play fails.
#[tokio::test(flavor = "multi_thread")]
async fn a_service_that_ends_in_mid_session_is_reported_once_and_the_next_play_plays() {
    with_fixture(
        async {
            SidePauseTestFixture::with_countdown_on(SidePauseCountdown::Seconds5, |clock| {
                Arc::new(ClockThatBreaks(clock))
            })
            .await
            .expect("side-pause fixture")
        },
        async |fixture| {
            let side_a_track_id = fixture.track_ids[1].clone();
            let first_track_id = fixture.track_ids[0].clone();
            fixture.play_to_side_pause(&side_a_track_id, side("A")).await;

            // The countdown's wait broke the loop: playback stopped with why.
            let mut failures = 0;
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                match event {
                    PlaybackProgress::PlaybackError { .. } => failures += 1,
                    PlaybackProgress::ServiceEnded => return Some(()),
                    _ => {}
                }
                None
            })
            .await
            .expect("the service's end is told");
            assert_eq!(failures, 1);

            fixture.play_track_and_wait(&first_track_id).await;

            let events = fixture.settled_events().await;
            assert!(
                !events.iter().any(|event| matches!(event, PlaybackProgress::PlaybackError { .. })),
                "the fresh service reports nothing of the ended one: {events:?}"
            );
            assert!(
                !states_in(&events).iter().any(|s| matches!(s, PlaybackState::Stopped)),
                "the play goes on: {events:?}"
            );
        },
    )
    .await;
}

/// A receiver that counts the stops it is told and plays the media it was
/// given through to its end once the test says so.
struct FakeReceiver {
    stops: Arc<AtomicU32>,
    finished: Arc<AtomicBool>,
}

impl RendererChannel for FakeReceiver {
    fn load(&mut self, _media: &RendererMedia) -> Result<(), RendererError> {
        Ok(())
    }

    fn play(&mut self) -> Result<(), RendererError> {
        Ok(())
    }

    fn pause(&mut self) -> Result<(), RendererError> {
        Ok(())
    }

    fn seek(&mut self, _position: Duration) -> Result<(), RendererError> {
        Ok(())
    }

    fn set_volume(&mut self, _level: bae_playback::Volume) -> Result<(), RendererError> {
        Ok(())
    }

    fn stop(&mut self) -> Result<(), RendererError> {
        self.stops.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl PolledRenderer for FakeReceiver {
    fn poll_status(&mut self) -> Result<ReceiverStatus, RendererError> {
        let player_state = if self.finished.load(Ordering::SeqCst) {
            RendererPlayerState::Finished
        } else {
            RendererPlayerState::Playing
        };
        Ok(ReceiverStatus {
            player_state,
            position: None,
            duration: None,
            volume: Some(1.0),
            rate: None,
        })
    }
}

/// A service that ends while casting tells the receiver to stop, so the
/// receiver doesn't play on while the app says stopped. The receiver plays
/// out the side's last track, the side-pause countdown's wait breaks the
/// service, and the receiver has been told to stop by the time the end is
/// told. Sabotage: drop the session without a stop, and the count is 0.
#[tokio::test(flavor = "multi_thread")]
async fn a_service_that_ends_while_casting_tells_the_receiver_to_stop() {
    with_fixture(
        async {
            SidePauseTestFixture::with_countdown_on(SidePauseCountdown::Seconds5, |clock| {
                Arc::new(ClockThatBreaks(clock))
            })
            .await
            .expect("side-pause fixture")
        },
        async |fixture| {
            let side_a_track_id = fixture.track_ids[1].clone();
            fixture.play_track_and_wait(&side_a_track_id).await;

            let stops = Arc::new(AtomicU32::new(0));
            let finished = Arc::new(AtomicBool::new(false));
            fixture.playback_handle.play_on(
                RendererLink::Polled(Box::new(FakeReceiver {
                    stops: stops.clone(),
                    finished: finished.clone(),
                })),
                bae_playback::renderer::CastReceiver {
                    id: "receiver".to_string(),
                    name: "Receiver".to_string(),
                    kind: bae_playback::renderer::RendererKind::Cast,
                    model: None,
                    address: "192.168.1.20".to_string(),
                    takes_volume: true,
                },
                RendererMediaSource::new(
                    Arc::new(|track_id, _format| Ok(format!("http://receiver.test/{track_id}"))),
                    Arc::new(|cover| format!("http://receiver.test/cover/{}", cover.id)),
                    RendererFlavor::Cast,
                ),
            );
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(
                    event,
                    PlaybackProgress::RemoteStatusChanged {
                        remote: bae_playback::RemotePlayback::On(_)
                    }
                )
                .then_some(())
            })
            .await
            .expect("playback moves to the receiver");
            assert_eq!(stops.load(Ordering::SeqCst), 0, "casting stops nothing");

            finished.store(true, Ordering::SeqCst);
            bae_util::test_channels::next_matching(&mut fixture.progress_rx, HANG_GUARD, |event| {
                matches!(event, PlaybackProgress::ServiceEnded).then_some(())
            })
            .await
            .expect("the service's end is told");
            assert_eq!(stops.load(Ordering::SeqCst), 1, "the receiver is told to stop once");
        },
    )
    .await;
}

/// A computer whose sound output the test plugs in: while `plugged_in` is
/// unset, every stream asked of it fails for want of a device. Its output
/// opens once the test says it follows playback, so it hears all that the
/// service says from its start.
struct PluggableDevice {
    device: Box<dyn AudioOutputDevice>,
    plugged_in: Arc<AtomicBool>,
    followed: Arc<Barrier>,
}

impl AudioOutputDevice for PluggableDevice {
    fn open_output(&self) -> Box<dyn AudioOutput> {
        self.followed.wait();
        Box::new(PluggableOutput {
            output: self.device.open_output(),
            plugged_in: self.plugged_in.clone(),
        })
    }
}

struct PluggableOutput {
    output: Box<dyn AudioOutput>,
    plugged_in: Arc<AtomicBool>,
}

impl AudioOutput for PluggableOutput {
    fn create_stream(
        &mut self,
        controls: AudioOutputControls,
        source: Arc<Mutex<PlaybackSource>>,
        source_sample_rate: u32,
        source_channels: u32,
        audio_events: AudioEventSender,
        position_update_interval_ms: u32,
    ) -> Result<Box<dyn AudioStream>, AudioError> {
        if !self.plugged_in.load(Ordering::SeqCst) {
            return Err(AudioError::DeviceUnavailable);
        }
        self.output.create_stream(
            controls,
            source,
            source_sample_rate,
            source_channels,
            audio_events,
            position_update_interval_ms,
        )
    }

    fn on_source_replaced(&mut self) {
        self.output.on_source_replaced();
    }
}

/// A playback service over what the library holds, on a computer with no
/// sound output until the test sets the returned flag.
async fn start_service_with_no_device(
    library: &TestLibrary,
    restore_playback: bool,
) -> (
    bae_playback::PlaybackHandle,
    bae_playback::PlaybackProgressFeed,
    Arc<AtomicBool>,
    bae_playback::test_capture::CaptureStreamRx,
    AudioClock,
) {
    let (device, capture_rx, audio_clock) = bae_playback::test_capture::manual_capture_device();
    let plugged_in = Arc::new(AtomicBool::new(false));
    let followed = Arc::new(Barrier::new(2));
    let device =
        PluggableDevice { device, plugged_in: plugged_in.clone(), followed: followed.clone() };
    let handle = library
        .start_playback_on(
            Box::new(device),
            bae_playback::test_capture::wall_playback_clock(),
            restore_playback,
        )
        .await;
    let progress_rx = handle.subscribe_progress();
    followed.wait();
    (handle, progress_rx, plugged_in, capture_rx, audio_clock)
}

/// Play the last track, seek into it and shut the service down, so the
/// library holds it as the saved entry at 20 seconds. Returns the track.
async fn leave_a_track_saved_at_20_seconds(playback: &mut MultiWindowPlayback) -> String {
    let track = playback.track_ids[2].clone();
    playback.play_and_wait(&track).await;
    playback.playback_handle.seek(TrackTime::from_duration(Duration::from_secs(20)));
    wait_for_seeked_on(&mut playback.progress_rx).await.expect("the seek lands");
    playback.playback_handle.shutdown().await;
    track
}

/// The failures among `events`: playback's, and one that leaves the track paused.
fn failures_in(events: &[PlaybackProgress]) -> Vec<&PlaybackProgress> {
    events
        .iter()
        .filter(|event| {
            matches!(
                event,
                PlaybackProgress::PlaybackError { .. }
                    | PlaybackProgress::StaysPaused { .. }
                    | PlaybackProgress::ServiceEnded
            )
        })
        .collect()
}

/// On a computer with no sound output, a library whose saved track is taken up
/// opens with no failure. The resume says why it can't play, and the track
/// stays paused where it was, with its saved entry. Sabotage: open the stream
/// as the paused track loads, and the opening reports the failure.
#[tokio::test(flavor = "multi_thread")]
async fn a_library_opens_with_no_audio_device_and_says_so_when_the_person_plays() {
    with_fixture(MultiWindowPlayback::new("restart-no-device"), async |playback| {
        let track = leave_a_track_saved_at_20_seconds(playback).await;
        let (handle, mut progress_rx, _plugged_in, _capture_rx, _audio_clock) =
            start_service_with_no_device(&playback.library, true).await;

        // The load lands paused once its first samples are decoded; a failure
        // ends the wait too.
        let mut opened = Vec::new();
        bae_util::test_channels::next_matching(&mut progress_rx, HANG_GUARD, |event| {
            let landed = matches!(
                event,
                PlaybackProgress::StateChanged { state: PlaybackState::Paused { .. } }
                    | PlaybackProgress::PlaybackError { .. }
            );
            opened.push(event);
            landed.then_some(())
        })
        .await
        .expect("the restore ends");
        opened.extend(settled_events_on(&handle, &mut progress_rx).await);
        assert!(failures_in(&opened).is_empty(), "opening reports no failure: {opened:?}");
        assert!(
            matches!(
                states_in(&opened).last(),
                Some(PlaybackState::Paused { track: paused, .. }) if paused.track_id == track
            ),
            "the saved track is loaded paused: {opened:?}"
        );

        handle.resume();
        let resumed = settled_events_on(&handle, &mut progress_rx).await;
        assert!(
            matches!(
                failures_in(&resumed).as_slice(),
                [PlaybackProgress::StaysPaused {
                    reason: PlaybackErrorReason::AudioOutput {
                        problem: AudioOutputProblem::DeviceUnavailable
                    }
                }]
            ),
            "the resume says why it can't play: {resumed:?}"
        );
        assert!(
            states_in(&resumed).iter().all(|state| matches!(state, PlaybackState::Paused { .. })),
            "the track stays paused: {resumed:?}"
        );
        let position = handle.subscribe_positions().positions().library.expect("a position");
        assert!(position.position_ms >= 20_000, "{position:?}");
        let saved = bae_playback::tables::load_playback_state(playback.library.store())
            .await
            .unwrap()
            .expect("the saved entry stays");
        assert!(saved.position_ms.is_some_and(|ms| ms >= 20_000), "{saved:?}");
        handle.shutdown().await;
    })
    .await;
}

/// A refused resume leaves the next press to try again: once the device is
/// there, it plays on from the saved position. Sabotage: cancel the source
/// when the stream won't open, and the track never plays on.
#[tokio::test(flavor = "multi_thread")]
async fn the_press_after_the_audio_device_returns_plays_on_from_the_saved_position() {
    with_fixture(MultiWindowPlayback::new("restart-device-returns"), async |playback| {
        let track = leave_a_track_saved_at_20_seconds(playback).await;
        let (handle, mut progress_rx, plugged_in, _capture_rx, audio_clock) =
            start_service_with_no_device(&playback.library, true).await;

        handle.resume();
        let refused = settled_events_on(&handle, &mut progress_rx).await;
        assert!(
            matches!(failures_in(&refused).as_slice(), [PlaybackProgress::StaysPaused { .. }]),
            "{refused:?}"
        );

        plugged_in.store(true, Ordering::SeqCst);
        handle.resume();
        wait_for_state_on(
            &mut progress_rx,
            |s| matches!(s, PlaybackState::Playing { track: playing, .. } if playing.track_id == track),
        )
        .await
        .expect("the resume plays the saved track");
        wait_for_position_advance(&handle, &audio_clock, &mut progress_rx)
            .await
            .expect("the resumed track plays on");
        let position = handle.subscribe_positions().positions().library.expect("a position");
        assert!(position.position_ms >= 20_000, "{position:?}");
        handle.shutdown().await;
    })
    .await;
}

/// With no sound output and nothing restored, opening, the volume and the
/// queue report no failure; a play says why once and stops. Sabotage: open a
/// stream as the service starts, and the opening reports the failure.
#[tokio::test(flavor = "multi_thread")]
async fn a_play_with_no_audio_device_says_why_once_and_stops() {
    with_fixture(PlaybackTestFixture::new(), async |playback| {
        playback.playback_handle.shutdown().await;
        let track = playback.track_ids[0].clone();
        let (handle, mut progress_rx, _plugged_in, _capture_rx, _audio_clock) =
            start_service_with_no_device(&playback.library, false).await;

        handle.set_volume(0.5).await.expect("playback stores the volume");
        handle.add_to_queue(vec![track.clone()]).await.expect("the track is added");
        let before = settled_events_on(&handle, &mut progress_rx).await;
        assert!(failures_in(&before).is_empty(), "nothing has played: {before:?}");

        playback.library.play_track(&handle, &track).await;
        let played = settled_events_on(&handle, &mut progress_rx).await;
        assert!(
            matches!(
                failures_in(&played).as_slice(),
                [PlaybackProgress::PlaybackError {
                    reason: PlaybackErrorReason::AudioOutput {
                        problem: AudioOutputProblem::DeviceUnavailable
                    }
                }]
            ),
            "the play says why it can't play, once: {played:?}"
        );
        assert!(
            matches!(states_in(&played).last(), Some(PlaybackState::Stopped)),
            "the play stops: {played:?}"
        );
        handle.shutdown().await;
    })
    .await;
}
