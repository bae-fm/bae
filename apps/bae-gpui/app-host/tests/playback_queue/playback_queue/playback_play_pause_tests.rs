use bae_gpui_bae_kit::{BridgeLoadingTrack, BridgePlaybackPauseReason, BridgePlaybackValueState};
use bae_gpui_bae_kit_services::Playback;
use bae_gpui_fake_core::{fake_current_track, FakePlayback, OwedAnswers, RecordedCall};

fn dispatch(state: BridgePlaybackValueState) -> Vec<RecordedCall> {
    let line = OwedAnswers::default();
    FakePlayback { line: line.clone(), ..Default::default() }.play_pause(&state);
    line.calls()
}

#[test]
fn playing_pauses() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Playing { track: fake_current_track("track-1") }),
        [RecordedCall::new("pause", "")],
    );
}

#[test]
fn loading_pauses() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Loading {
            track: BridgeLoadingTrack::Prepared { track: fake_current_track("track-1") },
            waits_on_storage: false,
        }),
        [RecordedCall::new("pause", "")],
    );
}

#[test]
fn paused_resumes() {
    assert_eq!(
        dispatch(BridgePlaybackValueState::Paused {
            track: fake_current_track("track-1"),
            reason: BridgePlaybackPauseReason::Manual,
        }),
        [RecordedCall::new("resume", "")],
    );
}

#[test]
fn stopped_does_nothing() {
    assert!(dispatch(BridgePlaybackValueState::Stopped).is_empty());
}
