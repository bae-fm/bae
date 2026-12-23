use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, RecordingBugReporter};
use bae_gpui_bae_kit_services::{BootstrapOutcome, BootstrapRun, LibraryBootstrap, RestoreLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn a_bootstrap_runs_on_fake_setups(cx: &mut TestAppContext) {
    let host = Arc::new(FakeBridgeHost::empty_device());
    host.bootstrap.answer(Err(BridgeError::Cancelled));
    let model = cx.new(|_| LibraryBootstrap::default());
    let settling = cx.update(|cx| Settling::install(cx, host.line.clone()));
    let unanswered = UnansweredCount::default();
    model.update(cx, |model, cx| {
        model.start(
            host.clone(),
            BootstrapRun::Restore(RestoreLibrary::Code {
                code: "ABCD".into(),
                credentials: None,
                device_name: "Test computer".into(),
            }),
            Arc::new(RecordingBugReporter::default()),
            &unanswered,
            |error| panic!("{error}"),
            cx,
        );
    });
    settling.wait(cx, |_| 0).unwrap();

    let calls = host.line.calls();
    for name in ["setup", "feed_setup_steps", "subscribe_states", "restore_from_code"] {
        assert_eq!(calls.iter().filter(|call| call.name == name).count(), 1, "{name}: {calls:?}");
    }
    model.update(cx, |model, _| {
        assert!(matches!(
            model.take_answer(),
            Some(Err::<BootstrapOutcome<_>, _>(BridgeError::Cancelled))
        ));
    });
}
