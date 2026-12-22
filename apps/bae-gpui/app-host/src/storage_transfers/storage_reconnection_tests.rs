use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeSetupCancellation,
    BridgeStorageLocation, BridgeStorageSetup, BridgeStorageSetupChange,
    BridgeStorageSetupProgress, BridgeStorageSetupStep,
};
use bae_gpui_bae_kit_services::StorageReconnection;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeStorageSetupRun, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct ReconnectionTest {
    model: Entity<StorageReconnection>,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    work: ViewWorkCounter,
}

impl ReconnectionTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let model = cx.new(|_| StorageReconnection::default());
        Self { model, line, settling, count: UnansweredCount::default(), work }
    }

    fn run(
        &self,
        answer: Result<BridgeStorageSetup, BridgeError>,
        cx: &mut TestAppContext,
    ) -> Arc<FakeStorageSetupRun> {
        self.line.hold("sign_in_again");
        let fake = FakeStorageSetupRun::new(&self.line);
        fake.finishing.owe(Ok(false));
        fake.steps
            .owe(Ok(vec![BridgeStorageSetupChange { key: Vec::new(), value: Some(connecting()) }]));
        let line = self.line.clone();
        self.model.update(cx, |model, cx| {
            model.run(
                || fake.clone(),
                move |_| async move { line.call("sign_in_again", "", || answer).await },
                || BridgeSetupCancellation::NoSetup,
                &self.count,
                |error| panic!("{error}"),
                cx,
            )
        });
        fake
    }

    fn finish_sign_in(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 1);
        self.line.release("sign_in_again");
        assert!(self.line.hand_on_next());
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn check(&self, name: &'static str) {
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn connecting() -> BridgeStorageSetupProgress {
    BridgeStorageSetupProgress {
        step: BridgeStorageSetupStep::Connecting,
        key: "core.library.storage_setup_step.connecting".into(),
        done: 0,
        total: 1,
        fraction: None,
    }
}

#[gpui::test]
fn steps_while_running(cx: &mut TestAppContext) {
    let test = ReconnectionTest::new(cx);
    let setup = test.run(
        Ok(BridgeStorageSetup {
            location: BridgeStorageLocation::Dropbox {
                location: BridgeDropboxLocation::AppFolder,
                account_label: None,
                folder_label: None,
            },
            restore_code: "CVR1".into(),
        }),
        cx,
    );
    test.settling.wait(cx, |_| 0).unwrap();
    let received = std::rc::Rc::new(std::cell::RefCell::new(None));
    let steps = received.clone();
    let following = test.model.read_with(cx, |model, cx| {
        assert!(model.is_running());
        let (step, following) = model
            .follow_steps(
                move |step, _| {
                    *steps.borrow_mut() = step.cloned();
                },
                cx,
            )
            .unwrap();
        assert_eq!(step, Some(connecting()));
        following
    });
    let recording = BridgeStorageSetupProgress {
        step: BridgeStorageSetupStep::RecordingAccess,
        key: "core.library.storage_setup_step.recording_access".into(),
        done: 0,
        total: 1,
        fraction: None,
    };
    setup.steps.owe(Ok(vec![BridgeStorageSetupChange {
        key: Vec::new(),
        value: Some(recording.clone()),
    }]));
    test.settling.wait(cx, |_| 0).unwrap();
    assert_eq!(received.borrow().as_ref(), Some(&recording));
    drop(following);
    test.finish_sign_in(cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_running());
        assert!(model.error().is_none());
    });
    test.check("Show steps while storage reconnects");
}

#[gpui::test]
fn failure_shows(cx: &mut TestAppContext) {
    let test = ReconnectionTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    test.run(Err(error.clone()), cx);
    test.finish_sign_in(cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_running());
        assert_eq!(model.error(), Some(&error));
    });
    test.check("Show a failed storage reconnection");
}

#[gpui::test]
fn cancel_shows_nothing(cx: &mut TestAppContext) {
    let test = ReconnectionTest::new(cx);
    test.run(Err(BridgeError::Cancelled), cx);
    test.model.update(cx, |model, cx| model.cancel(cx));
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_running());
        assert!(model.error().is_none());
    });
    test.check("Cancel a storage reconnection");
}
