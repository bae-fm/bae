use bae_gpui_bae_kit::{BridgePlaybackValueState, BridgeQueueStatus, BridgeRepeatMode};
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_work_budgets::transport_press;
use gpui::TestAppContext;

use super::{nodes, open, paused, playing, status, values, Stage};

/// What core answers a press with.
enum Answer {
    Values(BridgePlaybackValueState),
    QueueStatus(BridgeQueueStatus),
}

/// Press `control`, check that it makes the call `asked`, have core answer with `answer`, and
/// check that a screen reader then reads the button `named`, with `value`.
async fn check_press(
    mut stage: Stage,
    control: &'static str,
    asked: RecordedCall,
    answer: Answer,
    (named, value): (&str, Option<&str>),
) {
    let (calls, reads) = (stage.calls.clone(), stage.reads.clone());
    let (playback_values, queue_status) = (stage.values.clone(), stage.queue_status.clone());
    let input = &mut stage.window.input;
    stage.window.app.counted(transport_press(control), move |app| {
        input.click(control);
        app.cx.run_until_parked();
        assert_eq!(calls.calls(), [asked]);
        match answer {
            Answer::Values(state) => {
                playback_values.owe(Ok(values(state)));
                assert!(reads.hand_on("subscribe_playback_values"));
            }
            Answer::QueueStatus(status) => {
                queue_status.owe(Ok(status));
                assert!(reads.hand_on("subscribe_queue_status"));
            }
        }
    });
    let buttons = nodes(&mut stage.window, "Button");
    let expected = (named.to_owned(), value.map(str::to_owned));
    assert!(buttons.contains(&expected), "{buttons:?}");
    stage.window.finish();
}

/// Press Repeat on `from`, which asks core for `to`, and check the value the button then reads.
async fn check_repeat(from: BridgeRepeatMode, to: BridgeRepeatMode, reading: &str) {
    check_press(
        open(paused(), from).await,
        "repeat",
        RecordedCall::new("set_repeat_mode", &format!("{to:?}")),
        Answer::QueueStatus(status(to)),
        ("Repeat", Some(reading)),
    )
    .await;
}

#[gpui::test]
async fn repeat_off_shows_all(_cx: &mut TestAppContext) {
    check_repeat(BridgeRepeatMode::Off, BridgeRepeatMode::Context, "All").await;
}

#[gpui::test]
async fn repeat_all_shows_one(_cx: &mut TestAppContext) {
    check_repeat(BridgeRepeatMode::Context, BridgeRepeatMode::Track, "One").await;
}

#[gpui::test]
async fn repeat_one_shows_off(_cx: &mut TestAppContext) {
    check_repeat(BridgeRepeatMode::Track, BridgeRepeatMode::Off, "Off").await;
}

#[gpui::test]
async fn shuffle_asks_for_shuffle_and_shows_it_on(_cx: &mut TestAppContext) {
    check_press(
        open(paused(), BridgeRepeatMode::Off).await,
        "shuffle",
        RecordedCall::new("set_shuffle", "true"),
        Answer::QueueStatus(BridgeQueueStatus { shuffled: true, ..status(BridgeRepeatMode::Off) }),
        ("Turn off shuffle", None),
    )
    .await;
}

#[gpui::test]
async fn play_asks_to_resume_and_shows_pause(_cx: &mut TestAppContext) {
    check_press(
        open(paused(), BridgeRepeatMode::Off).await,
        "play-pause",
        RecordedCall::new("resume", ""),
        Answer::Values(playing()),
        ("Pause", None),
    )
    .await;
}

#[gpui::test]
async fn pause_asks_to_pause_and_shows_play(_cx: &mut TestAppContext) {
    check_press(
        open(playing(), BridgeRepeatMode::Off).await,
        "play-pause",
        RecordedCall::new("pause", ""),
        Answer::Values(paused()),
        ("Play", None),
    )
    .await;
}

/// Press `control`, which asks core for `call` and changes nothing on the transport by itself.
async fn check_skip(control: &'static str, call: &str) {
    let mut stage = open(paused(), BridgeRepeatMode::Off).await;
    stage.window.input(control, |window| window.click(control));
    assert_eq!(stage.calls.calls(), [RecordedCall::new(call, "")]);
    stage.window.finish();
}

#[gpui::test]
async fn previous_asks_core_for_the_previous_track(_cx: &mut TestAppContext) {
    check_skip("previous", "previous_track").await;
}

#[gpui::test]
async fn next_asks_core_for_the_next_track(_cx: &mut TestAppContext) {
    check_skip("next", "next_track").await;
}

#[gpui::test]
async fn the_keyboard_reaches_each_control_in_order(_cx: &mut TestAppContext) {
    let mut stage = open(paused(), BridgeRepeatMode::Off).await;
    for _ in 0..5 {
        stage.window.input("Tab to the next control", |window| window.shortcut("tab"));
        stage.window.input("Press Space", |window| window.press_space());
    }
    assert_eq!(
        stage.calls.calls(),
        [
            RecordedCall::new("set_shuffle", "true"),
            RecordedCall::new("previous_track", ""),
            RecordedCall::new("resume", ""),
            RecordedCall::new("next_track", ""),
            RecordedCall::new("set_repeat_mode", "Context"),
        ],
    );
    stage.window.finish();
}
