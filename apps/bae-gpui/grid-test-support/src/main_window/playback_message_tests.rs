//! Spec, §7.7: the alerts of a receiver that forgot this computer and of a cast that a receiver
//! refused.

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    BridgeAudioOutputProblem, BridgeCastReceiver, BridgeError, BridgeErrorCategory,
    BridgePlaybackDiagnostic, BridgePlaybackErrorReason, BridgeRendererKind,
};
use bae_gpui_work_budgets::{answer_playback_alert, pair_again_refused, show_playback_failure};
use gpui::TestAppContext;

use super::app_stage::{at, click, open, says};

fn receiver() -> BridgeCastReceiver {
    BridgeCastReceiver {
        id: "kitchen".into(),
        name: "Kitchen".into(),
        kind: BridgeRendererKind::AirPlay,
        model: None,
        address: "192.0.2.1".into(),
        takes_volume: true,
    }
}

/// Core's playback values carry `failure`, or none.
fn publish(app: &mut FakeApp, failure: Option<BridgePlaybackErrorReason>) {
    let library = app.host.libraries[0].clone();
    app.counted(show_playback_failure(), |_| library.publish_playback_failure(failure));
}

/// Core says the receiver forgot this computer.
fn forget(app: &mut FakeApp) {
    let problem = BridgeAudioOutputProblem::AirPlayPairingLost { receiver: receiver() };
    publish(app, Some(BridgePlaybackErrorReason::AudioOutput { problem }));
}

#[gpui::test]
async fn pair_again_casts_to_the_receiver_that_forgot_this_computer(_cx: &mut TestAppContext) {
    let mut app = open(|library| library.playback_write = Some(Ok(()))).await;
    forget(&mut app);
    assert!(says(&mut app, "Could not play on the receiver"));
    let pair = at(&mut app, "Pair again…");
    app.interaction(answer_playback_alert(), |window| click(window, pair));
    assert_eq!(app.host.line.arguments("cast_to"), ["kitchen"]);
    assert_eq!(app.host.line.call_count("dismiss_failure"), 1);
    app.finish();
}

#[gpui::test]
async fn a_refused_cast_shows_its_alert(_cx: &mut TestAppContext) {
    let mut app = open(|library| {
        library.playback_write = Some(Ok(()));
        library.cast_outcome = Err(BridgeError::diagnostic(
            BridgeErrorCategory::AirPlayBusy { receiver: "Kitchen".into() },
            "Test refusal",
        ));
    })
    .await;
    forget(&mut app);
    let pair = at(&mut app, "Pair again…");
    app.interaction(pair_again_refused(), |window| click(window, pair));
    assert!(says(&mut app, "Could not play on Kitchen"));
    let ok = at(&mut app, "OK");
    app.interaction(answer_playback_alert(), |window| click(window, ok));
    assert!(!says(&mut app, "Could not play on Kitchen"));
    app.finish();
}

#[gpui::test]
async fn a_diagnostic_playback_failure_shows_its_categorys_line_and_causes(
    _cx: &mut TestAppContext,
) {
    let mut app = open(|library| library.playback_write = Some(Ok(()))).await;
    let failure = BridgePlaybackErrorReason::Diagnostic {
        failure: BridgePlaybackDiagnostic::Internal,
        detail: "the decoder stopped".into(),
    };
    publish(&mut app, Some(failure));
    assert!(says(&mut app, "Something went wrong."));
    assert!(says(&mut app, "the decoder stopped"));
    let ok = at(&mut app, "OK");
    app.interaction(answer_playback_alert(), |window| click(window, ok));
    assert!(!says(&mut app, "Something went wrong."));
    assert_eq!(app.host.line.call_count("dismiss_failure"), 1);
    app.finish();
}

#[gpui::test]
async fn playback_failure_follows_the_values(_cx: &mut TestAppContext) {
    const DISCONNECTED: &str =
        "Reconnect to play this release. It is not pinned to this device yet.";
    const MISSING: &str =
        "Its original files are missing from this device, or changed since it was imported.";
    let mut app = open(|_| {}).await;
    publish(&mut app, Some(BridgePlaybackErrorReason::SyncDisconnected));
    assert!(says(&mut app, DISCONNECTED));
    // A later failure takes the place of the one that shows.
    publish(&mut app, Some(BridgePlaybackErrorReason::OriginalMissing));
    assert!(says(&mut app, MISSING));
    assert!(!says(&mut app, DISCONNECTED));
    // Core sends values with no failure after a dismissal, which close the alert.
    publish(&mut app, None);
    assert!(!says(&mut app, MISSING));
    assert!(app.host.line.arguments("dismiss_failure").is_empty());
    app.finish();
}
