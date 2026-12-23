use bae_gpui_bae_kit::BridgeRepeatMode;
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_work_budgets::repeat_step;
use gpui::TestAppContext;

use super::{nodes, open, paused, status};

/// Press Repeat on `from`, which asks core for `to`, and check the value the button then reads.
async fn check_repeat(from: BridgeRepeatMode, to: BridgeRepeatMode, reading: &str) {
    let (mut window, calls) = open(paused(), from).await;
    let store = window
        .app
        .cx
        .update(|cx| window.window.update(cx, |transport, _, _| transport.store.clone()).unwrap());
    window.app.counted(repeat_step("Press Repeat"), {
        let input = &mut window.input;
        let calls = calls.clone();
        let (asked, to) = (format!("{to:?}"), to.clone());
        move |app| {
            input.click("repeat");
            app.cx.run_until_parked();
            assert_eq!(calls.calls(), [RecordedCall::new("set_repeat_mode", &asked)]);
            app.cx.update(|cx| {
                store.update(cx, |store, cx| store.apply_queue_status(status(to), cx))
            });
        }
    });
    window.finish();

    let (mut window, _) = open(paused(), to).await;
    let buttons = nodes(&mut window, "Button");
    assert!(buttons.contains(&("Repeat".to_owned(), Some(reading.to_owned()))), "{buttons:?}");
    window.finish();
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
async fn the_keyboard_reaches_each_control_in_order(_cx: &mut TestAppContext) {
    let (mut window, calls) = open(paused(), BridgeRepeatMode::Off).await;
    for _ in 0..5 {
        window.input.shortcut("tab");
        window.input.press_space();
        window.app.settle().unwrap();
    }
    assert_eq!(
        calls.calls(),
        [
            RecordedCall::new("set_shuffle", "true"),
            RecordedCall::new("previous_track", ""),
            RecordedCall::new("resume", ""),
            RecordedCall::new("next_track", ""),
            RecordedCall::new("set_repeat_mode", "Context"),
        ],
    );
    window.finish();
}
