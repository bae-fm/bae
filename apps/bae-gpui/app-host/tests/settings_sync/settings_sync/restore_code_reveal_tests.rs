use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeRestoreCodeShare};
use bae_gpui_bae_kit_services::{RestoreCodeReveal, RestoreCodeState};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeRestoreCode, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct RevealTest {
    model: Entity<RestoreCodeReveal>,
    settling: Settling,
    line: OwedAnswers,
    count: UnansweredCount,
    work: ViewWorkCounter,
}

impl RevealTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        Self {
            model: cx.new(|_| RestoreCodeReveal::default()),
            settling,
            line,
            count: UnansweredCount::default(),
            work,
        }
    }

    fn open(&self, result: Result<BridgeRestoreCodeShare, BridgeError>, cx: &mut TestAppContext) {
        self.open_on(&self.line, result, cx);
    }

    fn open_on(
        &self,
        line: &OwedAnswers,
        result: Result<BridgeRestoreCodeShare, BridgeError>,
        cx: &mut TestAppContext,
    ) {
        let calls = Arc::new(FakeRestoreCode::new(line.clone(), result));
        self.model.update(cx, |model, cx| model.open(calls, &self.count, cx));
    }

    fn check(&self, name: &'static str, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

fn share(code: &str) -> BridgeRestoreCodeShare {
    BridgeRestoreCodeShare {
        code: code.into(),
        masked_groups: vec![code.into()],
        qr_text: code.into(),
    }
}

#[gpui::test]
fn holds_the_generated_code_masked(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    test.model.read_with(cx, |model, _| assert!(matches!(model.state(), RestoreCodeState::Closed)));
    test.open(Ok(share("CVR1 SHOWN")), cx);
    test.model
        .read_with(cx, |model, _| assert!(matches!(model.state(), RestoreCodeState::Loading)));
    test.check("Generate a masked restore code", cx);
    test.model.read_with(cx, |model, _| {
        assert!(
            matches!(model.state(), RestoreCodeState::Masked(share) if share.code == "CVR1 SHOWN")
        );
    });
}

#[gpui::test]
fn show_and_hide(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    test.open(Ok(share("CVR1 HELD")), cx);
    test.check("Generate the restore code before revealing it", cx);
    test.model.update(cx, |model, cx| model.show(cx));
    test.model.read_with(cx, |model, _| {
        assert!(
            matches!(model.state(), RestoreCodeState::Shown(share) if share.code == "CVR1 HELD")
        );
    });
    test.model.update(cx, |model, cx| model.hide(cx));
    test.model.read_with(cx, |model, _| {
        assert!(
            matches!(model.state(), RestoreCodeState::Masked(share) if share.code == "CVR1 HELD")
        );
    });
    test.check("Show and mask the same restore code", cx);
}

#[gpui::test]
fn failure_shows_its_line(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Config, "storage unreachable");
    test.open(Err(failure.clone()), cx);
    test.check("Show a failed restore code request", cx);
    test.model.read_with(cx, |model, _| {
        assert!(matches!(model.state(), RestoreCodeState::Failed(error) if error == &failure));
    });
}

#[gpui::test]
fn core_cancellation_closes(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    test.open(Err(BridgeError::Cancelled), cx);
    test.check("Close the section after core cancels generation", cx);
    test.model.read_with(cx, |model, _| assert!(matches!(model.state(), RestoreCodeState::Closed)));
}

#[gpui::test]
fn closed_while_generating_stays_closed(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    test.line.hold("generate_restore_code");
    test.open(Ok(share("CVR1 LATE")), cx);
    test.settling.wait(cx, |_| 0).unwrap();
    test.line.release("generate_restore_code");
    assert!(test.line.hand_on_next());
    test.model.update(cx, |model, cx| model.close(cx));
    test.model.read_with(cx, |model, _| assert!(matches!(model.state(), RestoreCodeState::Closed)));
    test.check("Close the section before generation answers", cx);
    test.model.read_with(cx, |model, _| assert!(matches!(model.state(), RestoreCodeState::Closed)));
}

#[gpui::test]
fn newer_request_wins(cx: &mut TestAppContext) {
    let test = RevealTest::new(cx);
    // The old request has a line of its own, so that it can answer after the newer one.
    let old = OwedAnswers::default();
    old.hold("generate_restore_code");
    test.open_on(&old, Ok(share("CVR1 OLD")), cx);
    cx.run_until_parked();
    assert_eq!(old.calls(), [RecordedCall::new("generate_restore_code", "")]);
    test.open(Ok(share("CVR1 NEW")), cx);
    test.check("Replace a restore code request before it answers", cx);
    let shows_the_new_code = |model: &RestoreCodeReveal, _: &gpui::App| {
        assert!(
            matches!(model.state(), RestoreCodeState::Masked(share) if share.code == "CVR1 NEW")
        );
    };
    test.model.read_with(cx, shows_the_new_code);
    old.release("generate_restore_code");
    // The newer request ends the old run, so the old line may owe no answer.
    old.hand_on_next();
    cx.run_until_parked();
    test.model.read_with(cx, shows_the_new_code);
}
