use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeAddDevice, BridgeAddDeviceEnd, BridgeAddDeviceRequest,
    BridgeAddDeviceStatus, BridgeError, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{AddDeviceFace, AddDevicePairing, AddDevicePhase, MembershipStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAddDevice, FakeMemberReads, FakeMemberSettings, OwedAnswers, RecordedCall,
};
use bae_gpui_test_support::{for_each_case, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

const PAIRING: &str = "6f1f0ab0-0000-4000-8000-000000000001";
const OTHER_PAIRING: &str = "6f1f0ab0-0000-4000-8000-000000000002";

struct PairingTest {
    line: OwedAnswers,
    settling: Settling,
    work: ViewWorkCounter,
    count: UnansweredCount,
    calls: Arc<FakeAddDevice>,
    store: Entity<MembershipStore<FakeMemberSettings>>,
    model: Entity<AddDevicePairing<FakeAddDevice, FakeMemberSettings>>,
}

impl PairingTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let count = UnansweredCount::default();
        let calls = Arc::new(FakeAddDevice::new(
            line.clone(),
            BridgeAddDevice {
                id: PAIRING.into(),
                code: "PAIR 1234 5678".into(),
                qr_text: "PAIR-1234-5678".into(),
            },
        ));
        let members = Arc::new(FakeMemberSettings::new(
            line.clone(),
            FakeMemberReads::default(),
            calls.clone(),
        ));
        let store = cx.new(|cx| {
            MembershipStore::new(
                members,
                &count,
                BugReports::new(Arc::new(RecordingBugReporter::default())),
                |error| assert!(matches!(error, BridgeError::Diagnostic { .. }), "{error}"),
                cx,
            )
        });
        let model =
            cx.new(|cx| AddDevicePairing::new(calls.clone(), store.clone(), count.clone(), cx));
        Self { line, settling, work, count, calls, store, model }
    }

    fn open(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| model.open(cx));
    }

    fn close(&self, cx: &mut TestAppContext) {
        self.model.update(cx, |model, cx| model.close(cx));
    }

    /// Open a second pairing on the same store, as the other window's sheet does.
    fn open_another(
        &self,
        cx: &mut TestAppContext,
    ) -> Entity<AddDevicePairing<FakeAddDevice, FakeMemberSettings>> {
        self.calls.make_next(BridgeAddDevice {
            id: OTHER_PAIRING.into(),
            code: "PAIR 8765 4321".into(),
            qr_text: "PAIR-8765-4321".into(),
        });
        let other = cx.new(|cx| {
            AddDevicePairing::new(self.calls.clone(), self.store.clone(), self.count.clone(), cx)
        });
        other.update(cx, |model, cx| model.open(cx));
        self.wait(cx);
        other
    }

    fn wait(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
    }

    fn check(&self, name: &'static str) {
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

#[gpui::test]
fn code_once_started(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    test.model.read_with(cx, |model, _| assert!(matches!(model.phase(), AddDevicePhase::Starting)));
    test.wait(cx);
    test.model.read_with(cx, |model, _| {
        assert!(matches!(model.phase(), AddDevicePhase::Started(started) if started.adding.id == PAIRING));
        assert_eq!(model.face(), &AddDeviceFace::Code);
    });
    test.close(cx);
    test.wait(cx);
    test.check("Show the code when pairing starts");
}

#[gpui::test]
fn read_that_cannot_start_shows_why(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    let failure = BridgeError::internal("The status cannot be followed");
    test.line.refuse_next("follow_add_device", failure.clone());
    test.open(cx);
    test.wait(cx);
    test.model.read_with(cx, |model, _| assert_eq!(model.read_error(), Some(&failure)));
    // The page behind the sheet shows no failure of the pairing.
    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), None));
    test.close(cx);
    test.wait(cx);
    test.check("Show why the pairing's status cannot be read");
}

#[gpui::test]
fn says_when_the_new_device_is_added(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    test.wait(cx);
    assert!(test.line.calls().contains(&RecordedCall::new("follow_add_device", PAIRING)));
    let added = BridgeAddDeviceEnd::Added { name: "New Phone".into() };
    test.calls.deliver(BridgeAddDeviceStatus::Ended { end: added.clone() });
    test.wait(cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.face(), &AddDeviceFace::Ended(added));
    });
    test.close(cx);
    test.wait(cx);
    assert!(test.line.snapshot().open_reads.is_empty());
    test.check("Show the name of the device that joined");
}

#[gpui::test]
fn closing_delivers_no_status_after_it(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    test.wait(cx);
    let before_close = test.line.calls().len();
    test.close(cx);
    test.calls.deliver(BridgeAddDeviceStatus::Forgotten);
    test.wait(cx);
    assert_eq!(
        test.line.calls()[before_close..],
        [
            RecordedCall::new("follow_add_device.cancel", PAIRING),
            RecordedCall::new("end_add_device", PAIRING),
        ],
    );
    test.model.read_with(cx, |model, _| {
        assert!(matches!(model.phase(), AddDevicePhase::Closed));
        assert_eq!(model.face(), &AddDeviceFace::Code);
    });
    test.check("Stop following a pairing before ending it");
}

#[gpui::test]
fn closing_while_starting_stays_closed(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.line.hold("add_device");
    test.open(cx);
    test.settling.wait(cx, |_| 0).unwrap();
    test.close(cx);
    test.line.release("add_device");
    assert!(test.line.hand_on_next());
    test.wait(cx);
    test.model.read_with(cx, |model, _| assert!(matches!(model.phase(), AddDevicePhase::Closed)));
    assert_eq!(
        test.line.calls(),
        [RecordedCall::new("add_device", ""), RecordedCall::new("end_add_device", PAIRING)],
    );
    test.check("Close Add device while core makes the code");
}

#[gpui::test]
fn closing_while_starting_counts_until_the_end_is_made(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.line.hold("add_device");
    test.open(cx);
    test.settling.wait(cx, |_| 0).unwrap();
    test.close(cx);
    test.line.release("add_device");
    assert!(test.line.hand_on_next());
    let end = RecordedCall::new("end_add_device", PAIRING);
    // Read the count after each task: a read after the settle would miss a moment at which
    // nothing counts and core has yet to be asked to end the pairing.
    while cx.executor().tick() {
        assert!(test.count.value() > 0 || test.line.calls().contains(&end));
    }
    test.wait(cx);
    assert!(test.line.calls().contains(&end));
    test.check("Count a close while core makes the code until the pairing is ended");
}

#[gpui::test]
fn counts_from_the_press(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    assert_eq!(test.count.value(), 1);
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    test.model.read_with(cx, |model, _| {
        assert!(matches!(model.phase(), AddDevicePhase::Started(_)));
    });
    // While the sheet follows the pairing, nothing counts.
    assert_eq!(test.count.value(), 0);
    test.close(cx);
    assert_eq!(test.count.value(), 1);
    test.settling.wait(cx, |_| test.count.value()).unwrap();
    assert_eq!(test.count.value(), 0);
    assert!(test.line.calls().contains(&RecordedCall::new("end_add_device", PAIRING)));
    test.check("Count the start and the end of a pairing");
}

/// The status of a pairing whose new device, `device_name`, asks to be added.
fn asking(device_name: &str, confirmation: u32) -> BridgeAddDeviceStatus {
    BridgeAddDeviceStatus::Waiting {
        request: Some(BridgeAddDeviceRequest::for_test(device_name, confirmation)),
    }
}

fn request_face(device_name: &str, confirmation: &str) -> AddDeviceFace {
    AddDeviceFace::Request { device_name: device_name.into(), confirmation: confirmation.into() }
}

#[gpui::test]
fn request_shows_in_its_own_pairing(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    test.wait(cx);
    let other = test.open_another(cx);
    test.calls.deliver_to(PAIRING, asking("Tablet", 412_778));
    test.wait(cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.face(), &request_face("Tablet", "412 778"));
    });
    other.read_with(cx, |model, _| assert_eq!(model.face(), &AddDeviceFace::Code));
    other.update(cx, |model, cx| model.close(cx));
    test.close(cx);
    test.wait(cx);
    test.check("Show a request in the sheet of its pairing alone");
}

#[gpui::test]
fn add_answers_the_request_of_its_own_sheet(cx: &mut TestAppContext) {
    let test = PairingTest::new(cx);
    test.open(cx);
    test.wait(cx);
    let other = test.open_another(cx);
    test.calls.deliver_to(PAIRING, asking("Tablet", 412_778));
    test.calls.deliver_to(OTHER_PAIRING, asking("Phone", 41_778));
    test.wait(cx);
    test.model.update(cx, |model, cx| model.decide(true, cx));
    test.wait(cx);
    let approved = test.line.calls_of("approve_add_device");
    assert_eq!(approved, [RecordedCall::new("approve_add_device", "Tablet")]);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.face(), &AddDeviceFace::Adding("Tablet".into()));
    });
    other.read_with(cx, |model, _| {
        assert_eq!(model.face(), &request_face("Phone", "041 778"));
    });
    other.update(cx, |model, cx| model.close(cx));
    test.close(cx);
    test.wait(cx);
    test.check("Approve the request of the sheet's own pairing");
}

fn face_of_an_end_without_device((status, face): (BridgeAddDeviceStatus, AddDeviceFace)) {
    assert_eq!(AddDeviceFace::from(&status), face);
}

/// The status that says a pairing ended in `end`, with the face that says the same.
fn ended(end: BridgeAddDeviceEnd) -> (BridgeAddDeviceStatus, AddDeviceFace) {
    (BridgeAddDeviceStatus::Ended { end: end.clone() }, AddDeviceFace::Ended(end))
}

for_each_case!(face_of_an_end_without_device:
    declined => ended(BridgeAddDeviceEnd::Declined),
    expired => ended(BridgeAddDeviceEnd::Expired),
    refused => ended(BridgeAddDeviceEnd::Refused),
    forgotten => (BridgeAddDeviceStatus::Forgotten, AddDeviceFace::Forgotten),
    approved => (
        BridgeAddDeviceStatus::Approved { device_name: "Tablet".into() },
        AddDeviceFace::Adding("Tablet".into()),
    ),
);
