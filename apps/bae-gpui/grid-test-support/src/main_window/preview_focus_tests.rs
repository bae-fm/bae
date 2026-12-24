//! Spec, §9.6: a preview takes the keys as it starts, and gives them back as it ends.

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    BridgeAudioOutputProblem, BridgePlaybackErrorReason, BridgePreviewState, BridgePreviewTarget,
};
use bae_gpui_work_budgets::{answer_playback_alert, preview_changes, show_playback_failure};
use gpui::{FocusHandle, TestAppContext};

use super::app_stage::{at, click, open};

fn playing() -> BridgePreviewState {
    let target = BridgePreviewTarget {
        path: b"/music/Here/01 Low Tide Hours.flac".to_vec(),
        name: "01 Low Tide Hours.flac".into(),
        start_sample: 0,
        end_sample: None,
    };
    BridgePreviewState::Playing { target, duration_ms: 120_000 }
}

fn keys(app: &mut FakeApp) -> Option<FocusHandle> {
    app.window.visual.update(|window, cx| window.focused(cx))
}

/// Opens the main window with the keys in the search field, and returns the field's focus.
async fn open_searching() -> (FakeApp, Option<FocusHandle>) {
    let mut app = open(|library| library.playback_write = Some(Ok(()))).await;
    app.window.visual.simulate_keystrokes("secondary-f");
    app.settle().unwrap();
    let field = keys(&mut app);
    (app, field)
}

fn preview(app: &mut FakeApp, state: BridgePreviewState) {
    let library = app.host.libraries[0].clone();
    app.counted(preview_changes(), |_| library.publish_preview(state));
}

#[gpui::test]
async fn a_closed_preview_gives_the_keys_back(_cx: &mut TestAppContext) {
    let (mut app, field) = open_searching().await;
    preview(&mut app, playing());
    assert_ne!(keys(&mut app), field);
    preview(&mut app, BridgePreviewState::Idle);
    assert_eq!(keys(&mut app), field);
    app.finish();
}

#[gpui::test]
async fn a_preview_that_ends_under_an_alert_gives_the_keys_back_as_it_closes(
    _cx: &mut TestAppContext,
) {
    let (mut app, field) = open_searching().await;
    preview(&mut app, playing());
    let library = app.host.libraries[0].clone();
    app.counted(show_playback_failure(), |_| {
        library.publish_playback_failure(Some(BridgePlaybackErrorReason::AudioOutput {
            problem: BridgeAudioOutputProblem::DeviceUnavailable,
        }));
    });
    let alert = keys(&mut app);
    preview(&mut app, BridgePreviewState::Idle);
    assert_eq!(keys(&mut app), alert);
    let ok = at(&mut app, "OK");
    app.interaction(answer_playback_alert(), |window| click(window, ok));
    assert_eq!(keys(&mut app), field);
    app.finish();
}
