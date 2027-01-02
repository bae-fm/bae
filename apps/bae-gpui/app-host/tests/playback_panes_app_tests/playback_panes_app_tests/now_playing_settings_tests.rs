//! The now playing bar's shuffle and repeat, its keyboard order, volume and mute.

use std::sync::Arc;

use bae_gpui_app_host::now_playing_window::{queue_status_of, BarSetup, BarWindow};
use bae_gpui_bae_kit::{
    BridgeCastReceiver, BridgeError, BridgeErrorCategory, BridgeQueueStatus, BridgeRemotePlayback,
    BridgeRendererKind, BridgeRepeatMode,
};
use bae_gpui_fake_core::{FakePlayback, RecordedCall};
use bae_gpui_now_playing::GpuiVolumeSlider;
use bae_gpui_work_budgets::{answered_input, WorkBudget};
use gpui::{px, TestAppContext};

use crate::view_stage::ViewStage;

/// Press `control` on a bar that opens on `repeat_mode`, check that it makes the call `asked`,
/// have core answer with `answer`, and check that a screen reader then reads the button `named`,
/// with `value`.
async fn check_press(
    repeat_mode: BridgeRepeatMode,
    control: &'static str,
    asked: RecordedCall,
    answer: BridgeQueueStatus,
    (named, value): (&str, Option<&str>),
) {
    let mut stage = BarWindow::open(BarSetup { repeat_mode, ..Default::default() }).await;
    let (calls, reads) = (stage.calls.clone(), stage.reads.clone());
    let queue_status = stage.queue_status.clone();
    let input = &mut stage.window.input;
    let made = calls.clone();
    stage.window.app.counted(answered_input(control, 0), move |app| {
        input.click(control);
        app.cx.run_until_parked();
        assert_eq!(made.calls(), [asked]);
    });
    let written = WorkBudget::discrete("The write returns")
        .allow_draws(0, "a write's answer shows nothing apart");
    stage.window.app.counted(written, move |_| {
        assert!(calls.hand_on_next(), "the write owes its answer");
    });
    let shown = WorkBudget::discrete("Core's queue status").allow_draws(1, "the answer draws once");
    stage.window.app.counted(shown, move |_| {
        queue_status.owe(Ok(answer));
        assert!(reads.hand_on("subscribe_queue_status"));
    });
    let buttons = stage.accessible("Button");
    let expected = (named.to_owned(), value.map(str::to_owned));
    assert!(buttons.contains(&expected), "{buttons:?}");
    stage.finish();
}

/// Press Repeat on `from`, which asks core for `to`, and check the value the button then reads.
async fn check_repeat(from: BridgeRepeatMode, to: BridgeRepeatMode, reading: &str) {
    check_press(
        from,
        "repeat",
        RecordedCall::new("set_repeat_mode", &format!("{to:?}")),
        queue_status_of(false, to),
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
        BridgeRepeatMode::Off,
        "shuffle",
        RecordedCall::new("set_shuffle", "true"),
        queue_status_of(true, BridgeRepeatMode::Off),
        ("Turn off shuffle", None),
    )
    .await;
}

#[gpui::test]
async fn the_keyboard_reaches_each_transport_control_in_order(_cx: &mut TestAppContext) {
    let mut stage = BarWindow::open(BarSetup::default()).await;
    // The playing track's button comes before the transport.
    stage.window.input("Tab to the playing track", |window| window.shortcut("tab"));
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
    while stage.calls.hand_on_next() {}
    stage.finish();
}

type Volume = ViewStage<GpuiVolumeSlider<FakePlayback>>;

/// The volume slider once core said `volume` and `muted`.
async fn volume_slider(volume: f32, muted: bool) -> Volume {
    ViewStage::open(
        px(200.),
        move |sources, cx| Volume::set_volume(sources, volume, muted, cx),
        |sources, cx| sources.volume(cx),
    )
    .await
}

/// Core's next volume and mute.
fn core_says(stage: &Volume, volume: f32, muted: bool) {
    stage.cx.update(|cx| {
        stage.sources.store.update(cx, |store, cx| store.apply_level(volume, muted, cx))
    });
    stage.cx.run_until_parked();
}

#[gpui::test]
async fn volume_drag_shows_and_stores_the_drop_level(_cx: &mut TestAppContext) {
    let mut stage = volume_slider(0.8, false).await;
    stage.line.hold("set_volume");
    let start = stage.along("volume-slider-track", 0.25);
    let end = stage.along("volume-slider-track", 0.5);
    stage.press(start);
    stage.drag_to(end);
    stage.release(end);
    stage.cx.run_until_parked();
    assert!(stage.drawn() <= 6, "two draws for the press, the drag and the release");

    assert_eq!(
        stage.writes(),
        [
            RecordedCall::new("set_volume_live", "0.25"),
            RecordedCall::new("set_volume_live", "0.5"),
            RecordedCall::new("set_volume", "0.5"),
        ]
    );
    assert_eq!(stage.shown().percent("Volume"), "50", "the drop stays while its write runs");

    core_says(&stage, 0.5, false);
    assert_eq!(stage.drawn(), 1, "core's level draws once, under the drop");
    stage.line.release("set_volume");
    stage.check(WorkBudget::discrete("The write returns").allow_draws(1, "the answer draws once"));
    assert_eq!(stage.shown().percent("Volume"), "50");
    stage.finish();
}

async fn change_mute(from: bool, to: &'static str) {
    let mut stage = volume_slider(0.25, from).await;
    let button = stage.along("volume-mute", 0.5);
    stage.press(button);
    stage.release(button);
    stage.check(WorkBudget::discrete("Click the mute button"));
    assert_eq!(stage.writes(), [RecordedCall::new("set_muted", &(!from).to_string())]);

    core_says(&stage, 0.25, !from);
    stage.check(WorkBudget::discrete("Core's mute").allow_draws(1, "the answer draws once"));
    assert!(stage.shown().has(to));
    stage.finish();
}

#[gpui::test]
async fn mute_shows_unmute(_cx: &mut TestAppContext) {
    change_mute(false, "Unmute").await;
}

#[gpui::test]
async fn unmute_shows_mute(_cx: &mut TestAppContext) {
    change_mute(true, "Mute").await;
}

#[gpui::test]
async fn a_failed_volume_write_shows_the_stored_level(_cx: &mut TestAppContext) {
    let mut stage = ViewStage::open(
        px(200.),
        |sources, cx| {
            Volume::set_volume(sources, 0.8, false, cx);
            sources.playback = Arc::new(FakePlayback {
                line: sources.playback.line.clone(),
                write: Some(Err(BridgeError::diagnostic(
                    BridgeErrorCategory::Internal,
                    "the store is full",
                ))),
                play: None,
                settings: None,
            });
        },
        |sources, cx| sources.volume(cx),
    )
    .await;
    let half = stage.along("volume-slider-track", 0.5);
    stage.press(half);
    stage.release(half);
    stage.settle();
    assert_eq!(stage.sources.volume_failures.borrow().len(), 1);
    assert_eq!(stage.shown().percent("Volume"), "80");
    stage.finish();
}

fn receiver_without_volume() -> BridgeRemotePlayback {
    BridgeRemotePlayback::On {
        device: BridgeCastReceiver {
            id: "receiver".into(),
            name: "Living Room".into(),
            kind: BridgeRendererKind::Dlna,
            model: None,
            address: "192.0.2.27".into(),
            takes_volume: false,
        },
    }
}

fn cast_to(stage: &Volume, playback: BridgeRemotePlayback) {
    stage.cx.update(|cx| stage.sources.cast.apply_status(playback, cx));
}

/// The receiver's line takes the slider's place, so no release reaches the slider.
#[gpui::test]
async fn a_drag_ends_when_a_receiver_takes_the_volume(_cx: &mut TestAppContext) {
    let mut stage = volume_slider(0.8, false).await;
    let start = stage.along("volume-slider-track", 0.25);
    let end = stage.along("volume-slider-track", 0.5);
    stage.press(start);
    stage.check(WorkBudget::discrete("Press the slider"));
    cast_to(&stage, receiver_without_volume());
    stage.check(WorkBudget::discrete("A receiver takes the volume"));
    let receiver = stage.shown();
    assert_eq!(receiver.words, ["Volume is set on Living Room"]);
    assert!(!receiver.has("Volume"), "{receiver:?}");
    cast_to(&stage, BridgeRemotePlayback::Local);
    stage.check(WorkBudget::discrete("Playback comes back to this device"));
    assert_eq!(stage.shown().percent("Volume"), "80");

    stage.hover(end);
    stage.release(end);
    stage.check(WorkBudget::discrete("Release over the slider"));

    assert_eq!(
        stage.writes(),
        [RecordedCall::new("set_volume_live", "0.25"), RecordedCall::new("cancel_volume_drag", "")]
    );
    assert_eq!(stage.shown().percent("Volume"), "80");
    stage.finish();
}

#[gpui::test]
async fn controls_wait_for_core_and_give_way_to_a_receiver(_cx: &mut TestAppContext) {
    let mut stage: Volume =
        ViewStage::open(px(200.), |_, _| {}, |sources, cx| sources.volume(cx)).await;
    let waiting = stage.shown();
    assert!(waiting.controls.is_empty(), "{waiting:?}");
    assert!(waiting.words.is_empty(), "{waiting:?}");

    cast_to(&stage, receiver_without_volume());
    stage.settle();
    let shown = stage.shown();
    assert_eq!(shown.words, ["Volume is set on Living Room"]);
    assert!(shown.controls.is_empty(), "{shown:?}");
    stage.finish();
}

/// A screen reader reads the mute button before the slider, and the keyboard reaches both in
/// that order.
#[gpui::test]
async fn screen_reader_reads_mute_and_volume(_cx: &mut TestAppContext) {
    let mut stage = volume_slider(0.7, false).await;
    stage.window.activate_accessibility();
    stage.settle();
    assert_eq!(
        stage.read_order(),
        [("Button".into(), "Mute".into()), ("Slider".into(), "Volume".into())]
    );
    let slider = stage.window.accessible_node("Slider", "Volume");
    for action in ["Increment", "Decrement", "SetValue"] {
        let actions = slider["aria"]["on_action"].as_array().unwrap();
        assert!(actions.iter().any(|name| name == action), "{slider}");
    }
    assert_eq!(stage.tab(), "Mute");
    assert_eq!(stage.tab(), "Volume");
    stage.finish();
}
