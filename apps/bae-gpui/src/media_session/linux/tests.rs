use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};
use bae_gpui_bae_kit::{
    playback_line::PlaybackLine, BridgeLoadingTrack, BridgeMediaControlPlayback,
    BridgeNowPlayingDisplay, BridgeNowPlayingTrack, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlayingTrack, BridgePreviewTarget, BridgePreviewTimelinePoint,
    BridgeQueueStatus, BridgeRepeatMode, BridgeTimelinePoint,
};
use bae_gpui_bae_kit_services::media_session::{MediaControlService, MediaPublication};

use super::*;

#[gpui::test]
async fn media_session_switches_to_preview(_: &mut gpui::TestAppContext) {
    let (events, received) = async_channel::unbounded();
    let player = Player { edition: Edition::Bae, events, state: RwLock::default() };
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    );
    let mut service = MediaControlService::default();
    let now = line_now_ms();
    let target = BridgePreviewTarget {
        path: b"/tmp/take.wav".to_vec(),
        name: "take.wav".into(),
        start_sample: 0,
        end_sample: None,
    };
    let publish = |service: &MediaControlService| {
        player
            .replace(
                DesktopPublication::new(
                    MediaPublication {
                        playback: service.current().cloned(),
                        artwork: None,
                        timeline_changed: false,
                    },
                    &strings,
                    &player.events,
                ),
                None,
            )
            .unwrap();
    };
    service.apply_queue(&BridgeQueueStatus {
        context: None,
        shuffled: false,
        repeat_mode: BridgeRepeatMode::Off,
        has_next: true,
        has_previous: false,
        is_empty: false,
    });
    let track = BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: "track-1".into(), duration_ms: Some(50_000) },
        display: BridgeNowPlayingDisplay::Removed,
    };
    service.apply_media(
        BridgeMediaControlPlayback::Library {
            state: BridgePlaybackValueState::Loading {
                track: BridgeLoadingTrack::Prepared { track: track.clone() },
                waits_on_storage: false,
            },
        },
        now,
    );
    publish(&service);
    assert_eq!(player.playback_status().await.unwrap(), PlaybackStatus::Paused);

    service.apply_media(
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Playing { track } },
        now,
    );
    let timeline = |position_ms, moving| BridgePlaybackTimeline {
        library: Some(BridgeTimelinePoint {
            track_id: "track-1".into(),
            position_ms,
            duration_ms: Some(50_000),
            moving,
            at_ms: now,
            seeks: 0,
        }),
        preview: None,
    };
    let apply = |service: &mut MediaControlService, timeline: BridgePlaybackTimeline| {
        service.apply_timeline(
            timeline.library.map(PlaybackLine::from),
            timeline.preview.map(PlaybackLine::from),
            now,
        )
    };
    apply(&mut service, timeline(-1_000, true));
    publish(&service);
    assert_eq!(player.position().await.unwrap(), Time::ZERO);
    assert_eq!(player.playback_status().await.unwrap(), PlaybackStatus::Paused);
    apply(&mut service, timeline(0, true));
    publish(&service);
    assert_eq!(player.playback_status().await.unwrap(), PlaybackStatus::Playing);
    let earlier = player.metadata().await.unwrap().trackid().unwrap();

    service.apply_media(
        BridgeMediaControlPlayback::Preview {
            target: target.clone(),
            duration_ms: 80_000,
            is_playing: false,
        },
        now,
    );
    apply(
        &mut service,
        BridgePlaybackTimeline {
            library: None,
            preview: Some(BridgePreviewTimelinePoint {
                target,
                position_ms: 12_000,
                duration_ms: 80_000,
                moving: false,
                at_ms: now,
                seeks: 0,
            }),
        },
    );
    publish(&service);
    let metadata = player.metadata().await.unwrap();
    assert_eq!(metadata.title(), Some("take.wav"));
    assert_eq!(metadata.url(), None);
    assert_eq!(metadata.length(), Some(Time::from_micros(80_000_000)));
    assert_eq!(player.position().await.unwrap(), Time::from_micros(12_000_000));
    assert_eq!(player.rate().await.unwrap(), 1.);
    assert!(matches!(
        player.set_position(earlier, Time::ZERO).await,
        Err(fdo::Error::InvalidArgs(_))
    ));
    assert!(matches!(player.previous().await, Err(fdo::Error::NotSupported(_))));

    player.set_position(metadata.trackid().unwrap(), Time::from_micros(90_000_000)).await.unwrap();
    let MediaEvent::Transport { occurrence, command, valid } = received.try_recv().ok().unwrap()
    else {
        panic!("the player sent a transport command")
    };
    assert!(valid());
    assert_eq!(occurrence, service.current().unwrap().occurrence);
    assert!(matches!(command, MediaCommand::SeekToMicros(90_000_000)));
    assert!(received.is_empty());

    service.apply_media(
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Stopped },
        now,
    );
    publish(&service);
    assert_eq!(player.playback_status().await.unwrap(), PlaybackStatus::Stopped);
    assert_eq!(player.metadata().await.unwrap().trackid(), None);
    assert!(!player.can_seek().await.unwrap());
}

#[gpui::test]
async fn a_length_past_what_the_controls_count_is_reported_and_left_out(
    _: &mut gpui::TestAppContext,
) {
    let (events, received) = async_channel::unbounded();
    let player = Player { edition: Edition::Bae, events, state: RwLock::default() };
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    );
    let mut service = MediaControlService::default();
    let track = BridgeNowPlayingTrack {
        track: BridgePlayingTrack { track_id: "track-1".into(), duration_ms: Some(u64::MAX) },
        display: BridgeNowPlayingDisplay::Removed,
    };
    service.apply_media(
        BridgeMediaControlPlayback::Library { state: BridgePlaybackValueState::Playing { track } },
        line_now_ms(),
    );
    let publication = DesktopPublication::new(
        MediaPublication {
            playback: service.current().cloned(),
            artwork: None,
            timeline_changed: false,
        },
        &strings,
        &player.events,
    );
    player.replace(publication, None).unwrap();
    assert!(matches!(received.try_recv().ok(), Some(MediaEvent::Failed(_))));
    let metadata = player.metadata().await.unwrap();
    assert!(metadata.trackid().is_some());
    assert_eq!(metadata.length(), None);
    assert!(!player.can_seek().await.unwrap());
}
