use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeDropboxLocation, BridgeError, BridgeErrorCategory, BridgeSetupCancellation,
    BridgeStorageLocation, BridgeStorageSetup, BridgeStorageSetupChange,
    BridgeStorageSetupProgress, BridgeStorageSetupStep,
};
use bae_gpui_bae_kit_services::{StorageSetupEnd, StorageSetupRunner};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeStorageSetupRun, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, Subscription, TestAppContext};

struct RunTest {
    model: Entity<StorageSetupRunner>,
    /// How each run ended, as the view that ran it hears.
    ends: Rc<RefCell<Vec<Result<(), BridgeError>>>>,
    _ends: Subscription,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    work: ViewWorkCounter,
}

impl RunTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let model = cx.new(|_| StorageSetupRunner::default());
        let ends = Rc::new(RefCell::new(Vec::new()));
        let heard = ends.clone();
        let subscription = cx.update(|cx| {
            cx.subscribe(&model, move |_, end: &StorageSetupEnd, _| {
                heard.borrow_mut().push(match end {
                    StorageSetupEnd::Connected(_) => Ok(()),
                    StorageSetupEnd::Failed(error) => Err(error.clone()),
                });
            })
        });
        let count = UnansweredCount::default();
        Self { model, ends, _ends: subscription, line, settling, count, work }
    }

    fn run(
        &self,
        answer: Result<BridgeStorageSetup, BridgeError>,
        cx: &mut TestAppContext,
    ) -> Arc<FakeStorageSetupRun> {
        self.run_cancelled_by(|| BridgeSetupCancellation::NoSetup, answer, cx)
    }

    /// Start a run whose Cancel asks `cancel` and whose sign-in waits.
    fn run_cancelled_by(
        &self,
        cancel: impl Fn() -> BridgeSetupCancellation + 'static,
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
                cancel,
                &self.count,
                |error| panic!("{error}"),
                cx,
            )
        });
        fake
    }

    fn finish_sign_in(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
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
    let test = RunTest::new(cx);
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
        let (step, following) = model.steps(cx).unwrap().follow(move |step, _| {
            *steps.borrow_mut() = step.cloned();
        });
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
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert_eq!(*test.ends.borrow(), [Ok(())]);
    test.check("Show steps while storage setup runs");
}

#[gpui::test]
fn counts_from_the_press(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    test.run(Err(BridgeError::Cancelled), cx);
    // The command, and the first answer of the run's finishing read.
    assert_eq!(test.count.value(), 2);
    // While the sign-in waits for core, nothing counts.
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    assert_eq!(test.count.value(), 0);
    test.line.release("sign_in_again");
    assert!(test.line.hand_on_next());
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert!(test.ends.borrow().is_empty(), "a dropped setup reports nothing");
    test.check("Count a storage setup from its press until it ends");
}

#[gpui::test]
fn failure_shows(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    test.run(Err(error.clone()), cx);
    test.finish_sign_in(cx);
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert_eq!(*test.ends.borrow(), [Err(error)]);
    test.check("Show a failed storage setup");
}

#[gpui::test]
fn cancel_shows_nothing(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    test.run(Err(BridgeError::Cancelled), cx);
    test.model.update(cx, |model, cx| model.cancel(cx));
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert!(test.ends.borrow().is_empty(), "a cancelled setup reports nothing");
    test.check("Cancel a storage setup");
}

#[gpui::test]
fn cancel_shows_under_way_until_the_call_ends(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    test.run_cancelled_by(|| BridgeSetupCancellation::Undoing, Err(BridgeError::Cancelled), cx);
    test.model.update(cx, |model, cx| model.cancel(cx));
    test.settling.wait(cx, |_| 0).unwrap();
    test.model.read_with(cx, |model, cx| {
        assert!(model.is_cancelling());
        assert!(!model.cancel_offered(cx));
    });

    test.finish_sign_in(cx);
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert!(test.ends.borrow().is_empty(), "a cancelled setup reports nothing");
    test.check("Cancel a storage setup that has to undo its work");
}

#[gpui::test]
fn finishing_offers_no_cancel(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    let setup = test.run_cancelled_by(
        || panic!("A setup past its point of no return was cancelled"),
        Err(error.clone()),
        cx,
    );
    setup.finishing.owe(Ok(true));
    test.settling.wait(cx, |_| 0).unwrap();

    test.model.update(cx, |model, cx| model.cancel(cx));
    test.model.read_with(cx, |model, cx| {
        assert!(model.is_running());
        assert!(!model.cancel_offered(cx));
    });

    test.finish_sign_in(cx);
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert_eq!(*test.ends.borrow(), [Err(error)]);
    test.check("Finish a storage setup past its point of no return");
}

#[gpui::test]
fn leaving_during_a_cancel_reports_no_failure(cx: &mut TestAppContext) {
    let test = RunTest::new(cx);
    test.run_cancelled_by(|| BridgeSetupCancellation::Undoing, Err(BridgeError::Cancelled), cx);
    test.settling.wait(cx, |_| 0).unwrap();

    test.model.update(cx, |model, cx| {
        model.cancel(cx);
        model.leave(cx);
    });
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    assert_eq!(test.count.value(), 0, "the dropped run is counted no longer");
    test.model.read_with(cx, |model, _| assert!(!model.is_running()));
    assert!(test.ends.borrow().is_empty());
    test.check("Leave a storage setup while its cancel is under way");
}
