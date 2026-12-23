use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::BridgeErrorDetails,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeAirPlayCode, BridgeAirPlayCodeAsked, BridgeAirPlayCodeRequest, BridgeCastReceiver,
    BridgeError, BridgeErrorCategory, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::{Cast, CastAttempt, CastStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeCast, OwedAnswers, RecordedCall};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

struct Fixture {
    store: Entity<CastStore>,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
}

impl Fixture {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let count = UnansweredCount::default();
        Self { store: cx.new(|_| CastStore::new(count.clone())), line, settling, count }
    }

    fn fake(&self) -> FakeCast {
        FakeCast { line: self.line.clone(), outcome: Some(Ok(())), ..Default::default() }
    }

    fn start(&self, receiver: &str, fake: FakeCast, cx: &mut TestAppContext) -> CastAttempt {
        let receiver = BridgeCastReceiver {
            id: receiver.into(),
            name: receiver.into(),
            kind: BridgeRendererKind::AirPlay,
            model: None,
            address: "192.0.2.1".into(),
            takes_volume: true,
        };
        self.store.update(cx, |store, cx| {
            store.start(receiver, |id, prompt| Arc::new(fake).cast_to(id, prompt), cx)
        })
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }
}

fn code_request() -> (BridgeAirPlayCodeRequest, String) {
    (
        BridgeAirPlayCodeRequest {
            code: BridgeAirPlayCode::Pin,
            why: BridgeAirPlayCodeAsked::FirstPairing,
            last_try: None,
        },
        "1234".into(),
    )
}

#[gpui::test]
fn counts_from_the_press(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let attempt = test.start("Kitchen", test.fake(), cx);
    assert_eq!(test.count.commands_running(), 1);
    test.settle(cx);
    assert_eq!(test.count.commands_running(), 0);
    test.store.read_with(cx, |store, _| assert!(store.did_start(attempt)));
}

#[gpui::test]
fn failure_is_reported(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let problem = BridgeError::config("The receiver did not connect");
    let mut fake = test.fake();
    fake.outcome = Some(Err(problem.clone()));
    let attempt = test.start("Desk", fake, cx);
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        assert_eq!(store.failure().unwrap().error, problem);
        assert!(store.connection().is_none());
        assert!(!store.did_start(attempt));
    });
}

#[gpui::test]
fn newer_cast_calls_off_older(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    test.line.hold("receiver_decision");
    let mut fake = test.fake();
    fake.owner_decides = true;
    let first = test.start("Desk", fake, cx);
    test.settle(cx);
    let second = test.start("Kitchen", test.fake(), cx);
    test.settle(cx);
    test.line.release("receiver_decision");
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        assert!(!store.did_start(first));
        assert!(store.did_start(second));
        assert!(store.failure().is_none());
    });
    assert!(!test.line.calls().contains(&RecordedCall::new("cast_answer", "Desk")));
}

#[gpui::test]
fn receiver_holding_cast_for_owner(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    test.line.hold("receiver_decision");
    let mut fake = test.fake();
    fake.owner_decides = true;
    let attempt = test.start("Kitchen", fake, cx);
    test.settle(cx);
    test.store.read_with(cx, |store, _| assert!(store.connection().unwrap().owner_deciding));
    test.line.release("receiver_decision");
    test.settle(cx);
    test.store.read_with(cx, |store, _| assert!(store.did_start(attempt)));
}

#[gpui::test]
fn only_the_asker_sees_it_start(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let first = test.start("Desk", test.fake(), cx);
    test.settle(cx);
    let second = test.start("Kitchen", test.fake(), cx);
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        assert!(!store.did_start(first));
        assert!(store.did_start(second));
    });
}

#[gpui::test]
fn ask_opens_the_sheet_and_pair_answers(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let (request, code) = code_request();
    let mut fake = test.fake();
    fake.expects_code = Some((request, code.clone()));
    let attempt = test.start("Desk", fake, cx);
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        let sheet = store.code_sheet().unwrap();
        assert_eq!(sheet.attempt, attempt);
        assert_eq!(sheet.request, request);
        assert!(!sheet.pairing);
    });
    test.store.update(cx, |store, cx| {
        store.pair(attempt, code, cx);
        assert!(store.code_sheet().unwrap().pairing);
    });
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        assert!(store.code_sheet().is_none());
        assert!(store.did_start(attempt));
    });
}

#[gpui::test]
fn cancel_calls_the_cast_off(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let mut fake = test.fake();
    fake.expects_code = Some(code_request());
    let attempt = test.start("Desk", fake, cx);
    test.settle(cx);
    test.store.update(cx, |store, cx| store.cancel(attempt, cx));
    test.settle(cx);
    test.store.read_with(cx, |store, _| {
        assert!(store.connection().is_none());
        assert!(store.code_sheet().is_none());
        assert!(store.failure().is_none());
        assert!(!store.did_start(attempt));
    });
    assert!(!test.line.calls().contains(&RecordedCall::new("cast_answer", "Desk")));
}

#[gpui::test]
fn refusal_names_the_receiver(cx: &mut TestAppContext) {
    let test = Fixture::new(cx);
    let mut fake = test.fake();
    fake.outcome = Some(Err(BridgeError::diagnostic(
        BridgeErrorCategory::AirPlayBusy { receiver: "Desk".into() },
        "The receiver is pairing",
    )));
    test.start("Desk", fake, cx);
    test.settle(cx);
    let strings = Strings::new(
        LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    );
    test.store.read_with(cx, |store, _| {
        let failure = store.failure().unwrap();
        let (receiver, message) = failure.error.cast_refusal(&strings).unwrap();
        assert_eq!(receiver, "Desk");
        assert!(message.contains("Desk"));
    });
}
