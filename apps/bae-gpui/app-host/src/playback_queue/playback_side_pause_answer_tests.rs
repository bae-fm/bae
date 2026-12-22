use bae_gpui_bae_kit::{BridgeError, BridgePlayOutcome};
use bae_gpui_bae_kit_services::PlaybackCommands;
use bae_gpui_fake_core::{FakePlayback, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::TestAppContext;

async fn answer(
    cx: &TestAppContext,
    keep_pausing: bool,
    play: bool,
    write: Result<(), BridgeError>,
) -> (Vec<RecordedCall>, Result<(), BridgeError>) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let playback = FakePlayback::new(line.clone(), write, Ok(BridgePlayOutcome::Playing), Ok(()));
    let answer =
        cx.executor().spawn(async move { playback.answer_side_pause(keep_pausing, play).await });
    settling.wait(cx, |_| 0).unwrap();
    (line.calls(), answer.await)
}

#[gpui::test]
async fn close_checked_only_stops_the_countdown(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, true, false, Ok(())).await;
    answer.unwrap();
    assert_eq!(calls, [RecordedCall::new("transport", "CancelSidePauseCountdown")]);
}

#[gpui::test]
async fn play_checked_only_resumes(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, true, true, Ok(())).await;
    answer.unwrap();
    assert_eq!(calls, [RecordedCall::new("transport", "Resume")]);
}

#[gpui::test]
async fn close_unchecked_turns_setting_off(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, false, false, Ok(())).await;
    answer.unwrap();
    assert_eq!(
        calls,
        [
            RecordedCall::new("write_playback", "SetPauseBetweenSides(false)"),
            RecordedCall::new("transport", "CancelSidePauseCountdown"),
        ],
    );
}

#[gpui::test]
async fn play_unchecked_turns_setting_off_and_resumes(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, false, true, Ok(())).await;
    answer.unwrap();
    assert_eq!(
        calls,
        [
            RecordedCall::new("write_playback", "SetPauseBetweenSides(false)"),
            RecordedCall::new("transport", "Resume"),
        ],
    );
}

#[gpui::test]
async fn failed_write_still_resumes(cx: &mut TestAppContext) {
    let error = BridgeError::config("The pause setting could not be saved");
    let (calls, answer) = answer(cx, false, true, Err(error.clone())).await;
    assert_eq!(answer, Err(error));
    assert_eq!(
        calls,
        [
            RecordedCall::new("write_playback", "SetPauseBetweenSides(false)"),
            RecordedCall::new("transport", "Resume"),
        ],
    );
}
