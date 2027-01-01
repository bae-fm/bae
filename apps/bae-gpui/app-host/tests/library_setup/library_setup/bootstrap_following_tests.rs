use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeBootstrapState, BridgeBootstrapStatus, BridgeError,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{BootstrapOutcome, BootstrapRun, JoinLibrary, LibraryBootstrap};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn each_state_reaches_the_screen(cx: &mut TestAppContext) {
    let host = Arc::new(FakeBridgeHost::empty_device());
    host.line.hold("join_with_invite");
    let unanswered = UnansweredCount::default();
    let model = cx.new(|_| LibraryBootstrap::default());
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
    model.update(cx, |model, cx| {
        model.start(
            host.clone(),
            BootstrapRun::Join(JoinLibrary::Invite {
                code: "ABCD".into(),
                name: "Robin".into(),
                device_name: "Test computer".into(),
            }),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            &unanswered,
            |error| panic!("{error}"),
            cx,
        );
    });
    model.read_with(cx, |model, _| assert!(model.state().is_none()));

    let connecting = BridgeBootstrapState {
        status: BridgeBootstrapStatus::Connecting,
        cancellable: true,
        unanswered: false,
    };
    host.bootstrap.state(connecting.clone());
    settling.wait(cx, |_| 0).unwrap();
    model.read_with(cx, |model, _| {
        assert_eq!(model.state(), Some(&connecting));
        assert!(model.cancellable());
        model.cancel();
    });

    let loading = BridgeBootstrapState {
        status: BridgeBootstrapStatus::Loading,
        cancellable: false,
        unanswered: false,
    };
    host.bootstrap.state(loading.clone());
    settling.wait(cx, |_| 0).unwrap();
    model.read_with(cx, |model, _| {
        assert_eq!(model.state(), Some(&loading));
        assert!(!model.cancellable());
        model.cancel();
    });
    assert_eq!(host.line.call_count("cancel_join"), 1);

    let prepared = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    let warning = BridgeError::config("First load stopped");
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared {
        library: prepared.clone(),
        warning: Some(warning.clone()),
    }));
    host.line.release("join_with_invite");
    settling.wait(cx, |_| 0).unwrap();
    model.update(cx, |model, _| {
        let Some(Ok(BootstrapOutcome::Prepared { library, warning: answer })) = model.take_answer()
        else {
            panic!("The approval published the library");
        };
        assert!(Arc::ptr_eq(&library, &prepared));
        assert_eq!(answer, Some(warning));
        assert!(model.take_answer().is_none());
    });
    assert_eq!(unanswered.value(), 0);
    assert!(host.line.snapshot().open_reads.is_empty());
    WorkBudget::discrete("Follow a library join")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}
