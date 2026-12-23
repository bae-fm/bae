use std::sync::Arc;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::Playback;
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
    let playback =
        Arc::new(FakePlayback { line: line.clone(), write: Some(write), ..Default::default() });
    let answer = cx.executor().spawn(playback.answer_side_pause_prompt(keep_pausing, play));
    settling.wait(cx, |_| 0).unwrap();
    (line.calls(), answer.await)
}

#[gpui::test]
async fn close_checked_only_stops_the_countdown(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, true, false, Ok(())).await;
    answer.unwrap();
    assert_eq!(calls, [RecordedCall::new("cancel_side_pause_countdown", "")]);
}

#[gpui::test]
async fn play_checked_only_resumes(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, true, true, Ok(())).await;
    answer.unwrap();
    assert_eq!(calls, [RecordedCall::new("resume", "")]);
}

#[gpui::test]
async fn close_unchecked_turns_setting_off(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, false, false, Ok(())).await;
    answer.unwrap();
    assert_eq!(
        calls,
        [
            RecordedCall::new("set_pause_between_sides", "false"),
            RecordedCall::new("cancel_side_pause_countdown", ""),
        ],
    );
}

#[gpui::test]
async fn play_unchecked_turns_setting_off_and_resumes(cx: &mut TestAppContext) {
    let (calls, answer) = answer(cx, false, true, Ok(())).await;
    answer.unwrap();
    assert_eq!(
        calls,
        [RecordedCall::new("set_pause_between_sides", "false"), RecordedCall::new("resume", ""),],
    );
}

#[gpui::test]
async fn failed_write_still_resumes(cx: &mut TestAppContext) {
    let error = BridgeError::config("The pause setting could not be saved");
    let (calls, answer) = answer(cx, false, true, Err(error.clone())).await;
    assert_eq!(answer, Err(error));
    assert_eq!(
        calls,
        [RecordedCall::new("set_pause_between_sides", "false"), RecordedCall::new("resume", ""),],
    );
}
