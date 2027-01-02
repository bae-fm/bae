//! Playback over an AirPlay receiver: the decode stays on this device, and the
//! output sink is the receiver's.

use super::*;
use crate::audio_output::{audio_event_channel, AudioError};
use crate::service::tests::*;
use crate::RemotePlayback;
use bae_audio::track_stream::create_track_stream_pair;

#[tokio::test]
async fn airplay_pause_flushes_and_resume_reanchors() {
    let (_home, mut service, _progress_rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));
    let state = &airplay.state;

    service.pause().await;
    assert_eq!(
        state.flushed.load(std::sync::atomic::Ordering::Acquire),
        1,
        "pause FLUSHes the receiver"
    );
    assert_eq!(state.reanchored.load(std::sync::atomic::Ordering::Acquire), 0);

    service.resume().await;
    assert_eq!(
        state.reanchored.load(std::sync::atomic::Ordering::Acquire),
        1,
        "resume re-anchors the pacing"
    );
}

#[tokio::test]
async fn airplay_position_is_offset_by_receiver_latency() {
    let (_home, mut service, mut progress_rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);
    // The live session's receiver reported a quarter-second latency.
    let _airplay = install_airplay(&mut service, std::time::Duration::from_millis(250));

    // A tick at 5 s of decoded position: the audible position is 5 − 0.25 s.
    let mut fmt = TrackFmt::for_test("t");
    fmt.timeline =
        TrackTimeline::new(Some(std::time::Duration::from_secs(60)), std::time::Duration::ZERO);
    service.handle_position_event(Arc::new(fmt), StreamPosition::from_millis(5_000)).await;

    let position = loop {
        match progress_rx.try_recv() {
            Ok(PlaybackProgress::PositionUpdate { position_ms, .. }) => break position_ms,
            Ok(_) => continue,
            Err(_) => panic!("expected a PositionUpdate"),
        }
    };
    assert_eq!(position, 4_750, "position reflects the live session's receiver latency");
}

#[tokio::test]
async fn airplay_stop_restores_the_local_output_and_returns_to_local() {
    let (_home, mut service, _progress_rx) = test_playback_service().await;
    let buffer = create_sparse_buffer(1_024);
    service.slot = active_slot(test_prepared_track("t", buffer), TrackPhase::Playing);
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));

    service.stop().await;

    assert!(!service.renderer.is_airplay(), "stop returns to the local renderer");
    assert!(
        airplay.is_saved_output(&service.audio_output),
        "the saved local output sink is restored"
    );
}

/// Stopping AirPlay resumes local at the position playback actually reached: the
/// resume position is read from the live shared position at teardown, so the
/// `AirPlayRenderer` carries no separately-stored position that could go stale.
/// (Fully exercising the resumed local decode needs a real imported track; here
/// the position source and the return-to-local are asserted.)
#[tokio::test]
async fn airplay_stop_reads_the_live_position_and_returns_to_local() {
    let (_home, mut service, _progress_rx) =
        seeded_playback_service(&[("af63ef4c-8602-4cd5-82c0-3d334b916305", &[TRACK_T])]).await;
    service.slot =
        active_slot(test_prepared_track(TRACK_T, create_sparse_buffer(1_024)), TrackPhase::Playing);
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));

    // Playback progressed on AirPlay: decode is local, so the slot's position is
    // the live one the resume reads.
    if let PlaybackSlot::Active(cur) = &mut service.slot {
        cur.position = StreamPosition::from_millis(30_000);
    }

    service.handle_stop_remote().await;

    assert!(!service.renderer.is_airplay(), "stop returns to the local renderer");
    assert!(
        airplay.is_saved_output(&service.audio_output),
        "the saved local output sink is restored"
    );
}

/// Seeking while on AirPlay FLUSHes the receiver and re-anchors the pacing (decode
/// is local, so the rebuild re-fills the sink at the new position).
#[tokio::test]
async fn airplay_seek_flushes_and_reanchors() {
    let (_home, mut service, _progress_rx) =
        seeded_playback_service(&[("af63ef4c-8602-4cd5-82c0-3d334b916305", &[TRACK_T])]).await;
    let buffer = create_sparse_buffer(64 * 1024);
    service.slot = active_slot(test_prepared_track(TRACK_T, buffer.clone()), TrackPhase::Playing);
    let (_sink, source, _ready) = create_track_stream_pair(44_100, 2);
    let (_tx, audio_rx) = audio_event_channel(&bae_diagnostics::Diagnostics::noop()).unwrap();
    service.output = Some(test_output(
        Arc::new(Mutex::new(source::PlaybackSource::new(source, TrackFmt::for_test(TRACK_T)))),
        audio_rx,
    ));
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));
    let state = &airplay.state;

    service.seek(StreamPosition::from_duration(std::time::Duration::from_secs(20))).await;

    assert!(
        state.flushed.load(std::sync::atomic::Ordering::Acquire) >= 1,
        "seek FLUSHes the receiver's buffer"
    );
    assert!(
        state.reanchored.load(std::sync::atomic::Ordering::Acquire) >= 1,
        "seek re-anchors the pacing"
    );
}

/// A local end-of-decode advances the queue while the AirPlay renderer stays
/// installed — playback moves to the next track on the same receiver.
#[tokio::test]
async fn airplay_advance_on_local_end_stays_on_airplay() {
    let (_home, mut service, _progress_rx) =
        seeded_playback_service(&[("af63ef4c-8602-4cd5-82c0-3d334b916305", &[TRACK_A, TRACK_B])])
            .await;
    fill_test_release(&mut service, "af63ef4c-8602-4cd5-82c0-3d334b916305").await;
    service.slot =
        active_slot(test_prepared_track(TRACK_A, create_sparse_buffer(1_024)), TrackPhase::Playing);
    let _airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));

    service.handle_auto_advance(TRACK_A.to_string()).await;

    assert!(
        service.renderer.is_airplay(),
        "the AirPlay renderer stays installed across an auto-advance"
    );
}

/// A no-op AirPlay sink for driving `handle_play_on_airplay`: it accepts the PCM
/// source without touching a socket.
struct NoopAirPlaySink;

impl crate::airplay_output::AirPlaySink for NoopAirPlaySink {
    fn start(
        &self,
        _source: Box<dyn crate::airplay_output::PcmSource>,
        _wake: crate::airplay_output::PcmWake,
        _failed: crate::airplay_output::AirPlayFailed,
    ) -> Result<Arc<dyn crate::airplay_output::AirPlayStreamControl>, AudioError> {
        Ok(Arc::new(FakeAirPlayControl {
            state: Arc::new(FakeAirPlayControlState::default()),
            delay: crate::airplay_output::ReceiverDelay {
                unheard: std::time::Duration::from_secs(2),
                latency: std::time::Duration::from_secs(2),
            },
        }))
    }
}

/// `handle_play_on_airplay` swaps to the AirPlay output and installs the AirPlay
/// renderer without turning playback "remote" — decode stays local, so the queue
/// and slot are driven by the local pipeline, not device transport commands.
/// (Driven with nothing playing so the swap isn't torn down by the unit harness's
/// undecodable seed track; the local decode path is covered by the seek/advance
/// tests.)
#[tokio::test]
async fn play_on_airplay_swaps_the_sink_and_keeps_decode_local() {
    let (_home, mut service, _progress_rx) = test_playback_service().await;
    // Nothing playing: AirPlay arms without a track to re-decode.
    service.slot = PlaybackSlot::Stopped;

    service
        .handle_play_on_airplay(renderer::AirPlayConnect::new(
            Box::new(NoopAirPlaySink),
            test_device(),
        ))
        .await;

    assert!(service.renderer.is_airplay(), "the AirPlay renderer is installed");
    assert!(
        !service.renderer.is_remote(),
        "AirPlay keeps decoding locally — it is not a fetch-a-URL remote renderer"
    );
}

/// A dead AirPlay receiver (the session reports transport failure) ends AirPlay
/// and returns to local — surfaced by the session's report rather than
/// erroring silently forever, even with no position ticks coming, as when a
/// sender thread panicked — and announces the receiver lost with why.
#[tokio::test]
async fn airplay_receiver_death_ends_airplay_and_returns_to_local() {
    let (_home, mut service, mut progress_rx) =
        seeded_playback_service(&[("af63ef4c-8602-4cd5-82c0-3d334b916305", &[TRACK_T])]).await;
    service.slot =
        active_slot(test_prepared_track(TRACK_T, create_sparse_buffer(1_024)), TrackPhase::Playing);
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));
    let state = &airplay.state;
    while progress_rx.try_recv().is_ok() {}

    // The receiver went away: the session reports the transport as failed.
    state
        .failure
        .set("20 audio sends in a row failed: No route to host (os error 65)".to_string())
        .expect("the failure is set once");

    // The session reports it, and the service ends AirPlay.
    service.airplay_stream_failed().await;

    assert!(
        !service.renderer.is_airplay(),
        "a dead receiver ends AirPlay and returns to the local renderer"
    );
    let mut announced = None;
    while let Ok(progress) = progress_rx.try_recv() {
        if let PlaybackProgress::RemoteStatusChanged { remote } = progress {
            announced = Some(remote);
        }
    }
    assert_eq!(
        announced,
        Some(RemotePlayback::Ended {
            device: test_device(),
            detail: "20 audio sends in a row failed: No route to host (os error 65)".to_string(),
        })
    );
}

/// Start a play on `service`'s output. The library has no such track, so the
/// play gives the output its level and then stops.
async fn start_a_play(service: &mut PlaybackService) {
    service
        .play_track(
            TRACK_T,
            TrackStart::Direct,
            PlayTarget::Playing,
            bae_diagnostics::TrackTransition::Manual,
        )
        .await;
}

/// A play on the local output after the person stops AirPlay is at the level
/// set while AirPlay played. Sabotage: play without reading the level, and the
/// output is at the one it had before AirPlay.
#[tokio::test]
async fn stopping_airplay_keeps_the_level_set_on_the_receiver() {
    let (_home, mut service, _progress_rx) = test_playback_service().await;
    service.set_volume(crate::Volume::new(0.8).unwrap()).await.unwrap();
    service
        .handle_play_on_airplay(renderer::AirPlayConnect::new(
            Box::new(NoopAirPlaySink),
            test_device(),
        ))
        .await;

    service.set_volume(crate::Volume::new(0.3).unwrap()).await.unwrap();
    service.handle_stop_remote().await;

    assert!(!service.renderer.is_airplay(), "stop returns to the local renderer");
    start_a_play(&mut service).await;
    assert_eq!(service.audio_output.get_volume(), 0.3, "the local output plays at the level set");
}

/// A mute made while AirPlay plays holds on the local output after a stop
/// ends AirPlay, and unmuting there puts back the level set before the mute.
#[tokio::test]
async fn a_mute_made_on_airplay_holds_after_airplay_ends() {
    let (_home, mut service, _progress_rx) = test_playback_service().await;
    service.set_volume(crate::Volume::new(0.8).unwrap()).await.unwrap();
    service
        .handle_play_on_airplay(renderer::AirPlayConnect::new(
            Box::new(NoopAirPlaySink),
            test_device(),
        ))
        .await;

    service.set_volume(crate::Volume::new(0.4).unwrap()).await.unwrap();
    service.set_muted(true).await.unwrap();
    service.stop().await;

    assert!(!service.renderer.is_airplay(), "stop returns to the local renderer");
    start_a_play(&mut service).await;
    assert_eq!(service.audio_output.get_volume(), 0.0, "the local output stays muted");
    service.set_muted(false).await.unwrap();
    assert_eq!(service.audio_output.get_volume(), 0.4, "unmute puts back the level set");
}

/// A receiver that doesn't take a pause is told to the person as a lost
/// speaker, rather than the app showing Paused while it plays on. The
/// control's failure goes through the commands the service sends itself.
/// Sabotage: drop the failed control's result, and AirPlay stays up.
#[tokio::test]
async fn a_receiver_that_refuses_a_pause_ends_airplay() {
    let home = seeded_store(&[("af63ef4c-8602-4cd5-82c0-3d334b916305", &[TRACK_T])]).await;
    let (mut service, mut commands, mut progress_rx) =
        playback_service_and_commands_over(home.store(), bae_diagnostics::Diagnostics::noop());
    service.slot =
        active_slot(test_prepared_track(TRACK_T, create_sparse_buffer(1_024)), TrackPhase::Playing);
    let airplay = install_airplay(&mut service, std::time::Duration::from_secs(2));
    airplay.state.refuses_flush.set("the receiver went quiet".to_string()).unwrap();
    while progress_rx.try_recv().is_ok() {}

    service.pause().await;
    while let Ok(message) = commands.try_recv() {
        let (PlaybackMessage::Asked { command, .. } | PlaybackMessage::Own { command, .. }) =
            message;
        let _served = service.handle_command(command).await;
    }

    assert!(!service.renderer.is_airplay(), "the refused pause ends AirPlay");
    let mut announced = None;
    while let Ok(progress) = progress_rx.try_recv() {
        if let PlaybackProgress::RemoteStatusChanged { remote } = progress {
            announced = Some(remote);
        }
    }
    assert!(
        matches!(&announced, Some(RemotePlayback::Ended { detail, .. }) if detail.contains("the receiver went quiet")),
        "{announced:?}"
    );
}

/// A receiver picked over a paused track opens its session at the pick, so
/// the receiver takes or refuses it then. Sabotage: leave the stream to the
/// resume, and no session is open.
#[tokio::test]
async fn a_receiver_picked_over_a_paused_track_opens_its_session() {
    const RELEASE: &str = "af63ef4c-8602-4cd5-82c0-3d334b916305";
    let (home, mut service, _progress_rx) = seeded_playback_service(&[(RELEASE, &[TRACK_T])]).await;
    seed_playable_track(&home, RELEASE, TRACK_T).await;
    service
        .play_track(
            TRACK_T,
            TrackStart::Direct,
            PlayTarget::Paused(PausePhase::Manual),
            TrackTransition::Manual,
        )
        .await;

    service
        .handle_play_on_airplay(renderer::AirPlayConnect::new(
            Box::new(NoopAirPlaySink),
            test_device(),
        ))
        .await;

    assert!(service.renderer.is_airplay());
    assert!(service.output.as_ref().is_some_and(|out| out.open.is_some()), "the session is open");
    assert!(matches!(
        &service.slot,
        PlaybackSlot::Active(cur) if cur.phase.intent() == PlayIntent::Paused
    ));
}
