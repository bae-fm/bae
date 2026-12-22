use std::cell::Cell;

use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeError,
};
use bae_gpui_bae_kit::{
    BridgeLoadingTrack, BridgeMediaControlPlayback, BridgeNowPlayingDisplay, BridgeNowPlayingTrack,
    BridgePlaybackTimeline, BridgePlaybackValueState, BridgePlayingTrack, BridgePreviewTarget,
    BridgePreviewTimelinePoint, BridgeQueueStatus, BridgeRepeatMode, BridgeTimelinePoint,
};
use bae_gpui_bae_kit_services::{
    media_session::{MediaControlService, MediaPublication, MediaTransport},
    PreviewCommand, TransportCommand,
};

use super::*;

struct Commands(Cell<Option<PreviewCommand>>);

impl MediaTransport for Commands {
    fn media_transport(&self, command: TransportCommand) {
        panic!("the library received {command:?}");
    }

    fn media_preview(&self, command: PreviewCommand) -> Result<(), BridgeError> {
        assert!(self.0.replace(Some(command)).is_none());
        Ok(())
    }
}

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
        up_next_count: 1,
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
    service.apply_timeline(timeline(-1_000, true), now);
    publish(&service);
    assert_eq!(player.position().await.unwrap(), Time::ZERO);
    assert_eq!(player.playback_status().await.unwrap(), PlaybackStatus::Paused);
    service.apply_timeline(timeline(0, true), now);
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
    service.apply_timeline(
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
        now,
    );
    publish(&service);
    let metadata = player.metadata().await.unwrap();
    assert_eq!(metadata.title().as_deref(), Some("take.wav"));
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
    let commands = Commands(Cell::new(None));
    let MediaEvent::Transport { occurrence, command, valid } = received.try_recv().ok().unwrap()
    else {
        panic!("the player sent a transport command")
    };
    assert!(valid());
    service.command(occurrence, command, &commands, now).unwrap();
    assert!(matches!(commands.0.take(), Some(PreviewCommand::SeekByRatio(ratio)) if ratio == 1.));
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
