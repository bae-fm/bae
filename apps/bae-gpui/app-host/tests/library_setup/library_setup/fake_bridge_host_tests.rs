use std::sync::Arc;

use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeError, RecordingBugReporter};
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
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            &unanswered,
            |error| panic!("{error}"),
            cx,
        );
    });
    settling.wait(cx, |_| 0).unwrap();

    for name in ["setup", "feed_setup_steps", "subscribe_states", "restore_from_code"] {
        assert_eq!(host.line.call_count(name), 1, "{name}: {:?}", host.line.calls());
    }
    model.update(cx, |model, _| {
        assert!(matches!(
            model.take_answer(),
            Some(Err::<BootstrapOutcome<_, _, _>, _>(BridgeError::Cancelled))
        ));
    });
}
