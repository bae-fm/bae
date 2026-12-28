use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAirPlayCode, BridgeAirPlayCodeAsked, BridgeAirPlayCodeRefused, BridgeAirPlayCodeRequest,
    BridgeCastReceiver, BridgeError, BridgeErrorCategory, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{cast_start::Attempt, CastStart};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeCast, FakeCode, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

struct Fixture {
    start: Entity<CastStart>,
    reported: Rc<RefCell<Vec<BridgeError>>>,
    unanswered: UnansweredCount,
    line: OwedAnswers,
    settling: Settling,
}

impl Fixture {
    /// A start over a cast that connects, as `configure` changes it.
    fn new(configure: impl FnOnce(&mut FakeCast), cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let mut fake = FakeCast { line: line.clone(), outcome: Some(Ok(())), ..Default::default() };
        configure(&mut fake);
        let unanswered = UnansweredCount::default();
        let reported = Rc::new(RefCell::new(Vec::new()));
        let reports = reported.clone();
        let count = unanswered.clone();
        let start = cx.new(|_| {
            CastStart::new(Arc::new(fake), count, move |error, _| reports.borrow_mut().push(error))
        });
        Self { start, reported, unanswered, line, settling }
    }

    fn cast(&self, receiver: &str, cx: &mut TestAppContext) -> Attempt {
        let receiver = BridgeCastReceiver {
            id: receiver.into(),
            name: receiver.into(),
            kind: BridgeRendererKind::AirPlay,
            model: None,
            address: "192.0.2.1".into(),
            takes_volume: true,
        };
        self.start.update(cx, |start, cx| start.cast(receiver, cx))
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.unanswered.value()).unwrap();
    }

    fn did_start(&self, attempt: Attempt, cx: &TestAppContext) -> bool {
        self.start.read_with(cx, |start, _| start.did_start(Some(attempt)))
    }
}

fn pin_asked() -> FakeCode {
    FakeCode {
        request: BridgeAirPlayCodeRequest {
            code: BridgeAirPlayCode::Pin,
            why: BridgeAirPlayCodeAsked::FirstPairing,
            last_try: None,
        },
        entered: "1234".into(),
        refuses_first: None,
    }
}

#[gpui::test]
fn failure_is_reported(cx: &mut TestAppContext) {
    let problem = BridgeError::config("The receiver did not connect");
    let answer = problem.clone();
    let test = Fixture::new(|fake| fake.outcome = Some(Err(answer)), cx);
    let attempt = test.cast("Desk", cx);
    test.settle(cx);
    assert_eq!(*test.reported.borrow(), [problem]);
    assert!(!test.did_start(attempt, cx));
    test.start.read_with(cx, |start, _| {
        assert!(start.connecting().is_none());
        assert!(start.refusal().is_none());
    });
}

#[gpui::test]
fn newer_cast_calls_off_older(cx: &mut TestAppContext) {
    let test = Fixture::new(|fake| fake.owner_decides = true, cx);
    test.line.hold("receiver_decision");
    let first = test.cast("Desk", cx);
    test.settle(cx);
    let second = test.cast("Kitchen", cx);
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        assert_eq!(start.connecting().unwrap().receiver.name, "Kitchen");
    });
    test.line.release("receiver_decision");
    test.settle(cx);
    assert!(!test.did_start(first, cx));
    assert!(test.did_start(second, cx));
    assert!(test.reported.borrow().is_empty());
    assert!(!test.line.calls().contains(&RecordedCall::new("cast_answer", "Desk")));
}

#[gpui::test]
fn receiver_holding_cast_for_owner(cx: &mut TestAppContext) {
    let test = Fixture::new(|fake| fake.owner_decides = true, cx);
    test.line.hold("receiver_decision");
    let attempt = test.cast("Kitchen", cx);
    test.settle(cx);
    test.start.read_with(cx, |start, _| assert!(start.connecting().unwrap().owner_deciding));
    test.line.hold("cast_answer");
    test.line.release("receiver_decision");
    test.settle(cx);
    test.start.read_with(cx, |start, _| assert!(!start.connecting().unwrap().owner_deciding));
    test.line.release("cast_answer");
    test.settle(cx);
    assert!(test.did_start(attempt, cx));
}

#[gpui::test]
fn only_the_asker_sees_it_start(cx: &mut TestAppContext) {
    let test = Fixture::new(|_| {}, cx);
    test.line.hold("cast_answer");
    let first = test.cast("Desk", cx);
    test.settle(cx);
    assert!(!test.did_start(first, cx));
    test.line.release("cast_answer");
    test.settle(cx);
    let second = test.cast("Kitchen", cx);
    test.settle(cx);
    assert!(!test.did_start(first, cx));
    assert!(test.did_start(second, cx));
    test.start.read_with(cx, |start, _| assert!(!start.did_start(None)));
}

#[gpui::test]
fn a_later_cast_ends_the_earlier_start(cx: &mut TestAppContext) {
    let test = Fixture::new(|_| {}, cx);
    let first = test.cast("Desk", cx);
    test.settle(cx);
    assert!(test.did_start(first, cx));
    test.line.hold("cast_answer");
    let second = test.cast("Kitchen", cx);
    test.settle(cx);
    assert!(!test.did_start(first, cx));
    assert!(!test.did_start(second, cx));
    test.line.release("cast_answer");
    test.settle(cx);
    assert!(test.did_start(second, cx));
}

/// A start over a cast to a receiver that asks for a code, and refuses the first one it gets.
fn refusing_the_first_code(cx: &mut TestAppContext) -> Fixture {
    Fixture::new(
        |fake| {
            let refused = Some(BridgeAirPlayCodeRefused::WrongCode);
            fake.expects_codes = vec![FakeCode { refuses_first: refused, ..pin_asked() }];
        },
        cx,
    )
}

#[gpui::test]
fn ask_opens_the_sheet_and_pair_answers(cx: &mut TestAppContext) {
    let FakeCode { request, entered: code, .. } = pin_asked();
    let test = refusing_the_first_code(cx);
    let attempt = test.cast("Desk", cx);
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        let sheet = start.code_sheet().unwrap();
        assert_eq!(sheet.id, attempt);
        assert_eq!(sheet.request, request);
        assert!(!sheet.pairing);
    });
    test.start.update(cx, |start, cx| {
        start.pair(code.clone(), cx);
        assert!(start.code_sheet().unwrap().pairing);
    });
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        let sheet = start.code_sheet().unwrap();
        assert_eq!(sheet.request.last_try, Some(BridgeAirPlayCodeRefused::WrongCode));
        assert!(!sheet.pairing);
    });
    test.start.update(cx, |start, cx| start.pair(code, cx));
    test.settle(cx);
    test.start.read_with(cx, |start, _| assert!(start.code_sheet().is_none()));
    assert!(test.did_start(attempt, cx));
}

#[gpui::test]
fn cancel_calls_the_cast_off(cx: &mut TestAppContext) {
    let test = Fixture::new(|fake| fake.expects_codes = vec![pin_asked()], cx);
    let attempt = test.cast("Desk", cx);
    test.settle(cx);
    test.start.update(cx, |start, cx| {
        start.cancel_code(cx);
        assert!(start.connecting().is_none());
        assert!(start.code_sheet().is_none());
    });
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        assert!(start.connecting().is_none());
        assert!(start.code_sheet().is_none());
    });
    assert!(test.reported.borrow().is_empty());
    assert!(!test.did_start(attempt, cx));
    assert!(!test.line.calls().contains(&RecordedCall::new("cast_answer", "Desk")));
}

#[gpui::test]
fn refusal_names_the_receiver(cx: &mut TestAppContext) {
    let refused = BridgeError::diagnostic(
        BridgeErrorCategory::AirPlayBusy { receiver: "Desk".into() },
        "The receiver is pairing",
    );
    let answer = refused.clone();
    let test = Fixture::new(|fake| fake.outcome = Some(Err(answer)), cx);
    test.cast("Desk", cx);
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        let refusal = start.refusal().unwrap();
        assert_eq!(refusal.receiver, "Desk");
        let shown = BridgeError::diagnostic(refusal.category.clone(), &refusal.detail);
        assert_eq!(shown, refused);
    });
    assert!(test.reported.borrow().is_empty());
    test.start.update(cx, |start, cx| start.dismiss_refusal(cx));
    test.start.read_with(cx, |start, _| assert!(start.refusal().is_none()));
}

#[gpui::test]
fn counts_from_the_press(cx: &mut TestAppContext) {
    let test = Fixture::new(|_| {}, cx);
    let attempt = test.cast("Kitchen", cx);
    assert_eq!(test.unanswered.value(), 1);
    test.settle(cx);
    assert_eq!(test.unanswered.value(), 0);
    assert!(test.did_start(attempt, cx));
}

#[gpui::test]
fn does_not_count_while_the_sheet_waits(cx: &mut TestAppContext) {
    let test = refusing_the_first_code(cx);
    test.cast("Desk", cx);
    test.settle(cx);
    test.start.read_with(cx, |start, _| assert!(start.code_sheet().is_some()));
    assert_eq!(test.unanswered.value(), 0);
    test.start.update(cx, |start, cx| start.pair(pin_asked().entered, cx));
    assert_eq!(test.unanswered.value(), 1);
    test.settle(cx);
    test.start.read_with(cx, |start, _| {
        let request = &start.code_sheet().unwrap().request;
        assert_eq!(request.last_try, Some(BridgeAirPlayCodeRefused::WrongCode));
    });
    assert_eq!(test.unanswered.value(), 0);
    test.start.update(cx, |start, cx| start.cancel_code(cx));
    assert_eq!(test.unanswered.value(), 1);
    test.settle(cx);
    assert_eq!(test.unanswered.value(), 0);
}
