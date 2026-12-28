use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeAccessKeyOutcome, BridgeError, BridgeErrorCategory};
use bae_gpui_bae_kit_services::{S3KeyFailure, S3KeyLine, S3KeyReplacement};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeSync, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct ReplacementTest {
    model: Entity<S3KeyReplacement>,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    work: ViewWorkCounter,
}

impl ReplacementTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self {
            model: cx.new(|_| S3KeyReplacement::default()),
            line,
            settling,
            work,
            count: UnansweredCount::default(),
        }
    }

    fn save(&self, access_key: &str, outcome: BridgeAccessKeyOutcome, cx: &mut TestAppContext) {
        let calls = Arc::new(FakeSync::open(&self.line));
        calls.replies.lock().unwrap().access_key = outcome;
        self.model.update(cx, |model, cx| {
            model.open(cx);
            model.save(access_key.into(), "secret".into(), calls, &self.count, cx);
            assert!(model.is_checking());
        });
    }

    fn cancel(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| model.cancel(cx));
    }

    fn wait(&self, name: &'static str, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn cancel_pending(&self, outcome: BridgeAccessKeyOutcome, cx: &mut TestAppContext) {
        self.line.hold("use_access_key");
        self.save("NEW", outcome, cx);
        self.settling.wait(cx, |_| 0).unwrap();
        self.cancel(cx);
        self.line.release("use_access_key");
        assert!(self.line.hand_on_next());
    }

    fn check_fields(&self, failure: S3KeyFailure, cx: &TestAppContext) {
        self.model.read_with(cx, |model, _| {
            let fields = model.fields().unwrap();
            assert_eq!(fields.access_key, "NEW");
            assert_eq!(fields.secret_key, "secret");
            assert_eq!(fields.failure.as_ref(), Some(&failure));
        });
    }
}

fn offline() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")
}

#[gpui::test]
fn saved_key_closes_the_sheet(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.save("NEW", BridgeAccessKeyOutcome::Saved { replaced: Some("OLD".into()) }, cx);
    test.wait("Show the old key to delete", cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_open());
        assert_eq!(model.line(), Some(&S3KeyLine::Saved { old_key: Some("OLD".into()) }));
    });
    test.model.update(cx, |model, cx| model.dismiss_line(cx));
    test.model.read_with(cx, |model, _| assert!(model.line().is_none()));
}

#[gpui::test]
fn saved_key_with_no_old_key(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.save("NEW", BridgeAccessKeyOutcome::Saved { replaced: None }, cx);
    test.wait("Show a save without an old key", cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_open());
        assert_eq!(model.line(), Some(&S3KeyLine::Saved { old_key: None }));
    });
}

#[gpui::test]
fn refused_key_shows_the_fields(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.save("NEW", BridgeAccessKeyOutcome::Refused, cx);
    test.wait("Keep the rejected key's fields", cx);
    test.check_fields(S3KeyFailure::Refused, cx);
    test.model.read_with(cx, |model, _| assert!(model.line().is_none()));
}

#[gpui::test]
fn failed_key_shows_the_fields(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.save("NEW", BridgeAccessKeyOutcome::Failed { error: offline() }, cx);
    test.wait("Keep the fields when the key check fails", cx);
    test.check_fields(S3KeyFailure::Failed(offline()), cx);
}

#[gpui::test]
fn cancel_stops_the_check(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.cancel_pending(BridgeAccessKeyOutcome::Cancelled, cx);
    test.wait("Cancel a pending key check", cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_open());
        assert!(model.line().is_none());
    });
}

#[gpui::test]
fn save_after_cancel_shows_the_line(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.cancel_pending(BridgeAccessKeyOutcome::Saved { replaced: Some("OLD".into()) }, cx);
    test.wait("Keep a saved key's result after Cancel", cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_open());
        assert_eq!(model.line(), Some(&S3KeyLine::Saved { old_key: Some("OLD".into()) }));
    });
    assert_eq!(test.line.calls_of("use_access_key"), [RecordedCall::new("use_access_key", "NEW")]);
}

#[gpui::test]
fn failure_after_cancel_shows_on_the_page(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.cancel_pending(BridgeAccessKeyOutcome::Failed { error: offline() }, cx);
    test.wait("Show the failed key replacement after Cancel", cx);
    test.model.read_with(cx, |model, _| {
        assert!(!model.is_open());
        assert_eq!(model.line(), Some(&S3KeyLine::Failed(offline())));
    });
}

#[gpui::test]
fn replaced_call_failure_shows_on_the_page(cx: &mut TestAppContext) {
    let test = ReplacementTest::new(cx);
    test.line.hold("use_access_key");
    test.save("NEW", BridgeAccessKeyOutcome::Failed { error: offline() }, cx);
    test.settling.wait(cx, |_| 0).unwrap();
    test.cancel(cx);
    test.save("NEWER", BridgeAccessKeyOutcome::Refused, cx);
    test.settling.wait(cx, |_| 0).unwrap();
    // Only the first check answers. The fake hands on calls of one name in the order of their
    // keys, and `NEW` sorts before `NEWER`.
    test.line.release("use_access_key");
    assert!(test.line.hand_on("use_access_key"));
    test.line.hold("use_access_key");
    cx.run_until_parked();
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.line(), Some(&S3KeyLine::Failed(offline())));
        assert!(model.is_checking());
    });
    test.line.release("use_access_key");
    test.wait("Keep each key check's result in its place", cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.line(), Some(&S3KeyLine::Failed(offline())));
        let fields = model.fields().unwrap();
        assert_eq!(fields.access_key, "NEWER");
        assert_eq!(fields.failure, Some(S3KeyFailure::Refused));
    });
}
