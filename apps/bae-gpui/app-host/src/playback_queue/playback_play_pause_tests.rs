use bae_gpui_bae_kit::{
    BridgeLoadingTrack, BridgePlayOutcome, BridgePlaybackPauseReason, BridgePlaybackValueState,
};
use bae_gpui_bae_kit_services::PlaybackCommands;
use bae_gpui_fake_core::{fake_current_track, FakePlayback, OwedAnswers, RecordedCall};

fn dispatch(state: BridgePlaybackValueState) -> Vec<RecordedCall> {
    let line = OwedAnswers::default();
    FakePlayback::new(line.clone(), Ok(()), Ok(BridgePlayOutcome::Playing), Ok(()))
        .play_pause(&state);
    line.calls()
}

#[test]
fn playing_pauses() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Playing { track: fake_current_track("track-1") }),
        [RecordedCall::new("transport", "Pause")],
    );
}

#[test]
fn loading_pauses() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Loading {
            track: BridgeLoadingTrack::Prepared { track: fake_current_track("track-1") },
            waits_on_storage: false,
        }),
        [RecordedCall::new("transport", "Pause")],
    );
}

#[test]
fn paused_resumes() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Paused {
            track: fake_current_track("track-1"),
            reason: BridgePlaybackPauseReason::Manual,
        }),
        [RecordedCall::new("transport", "Resume")],
    );
}

#[test]
fn stopped_does_nothing() {
    assert!(dispatch(BridgePlaybackValueState::Stopped).is_empty());
}
