use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeCodeInfo, BridgeCodeMetadata, BridgeError, BridgeInviteInfo,
    BridgeS3Credentials, BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    BootstrapCodeForm, BootstrapOutcome, CodeStep, CodeTarget, LibraryBootstrap,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, RecordedCall};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, TestAppContext};

const CODE: &str = "CVR1-RESTORECODE";

fn metadata(carries_s3_key: bool) -> BridgeCodeMetadata {
    BridgeCodeMetadata {
        library_id: "library-1".into(),
        member_id: "member-1".into(),
        provider: BridgeCloudProvider::S3,
        location: BridgeStorageLocation::S3 {
            bucket: "music-library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        },
        oauth_access: None,
        carries_s3_key,
    }
}

fn invite() -> BridgeInviteInfo {
    BridgeInviteInfo {
        metadata: metadata(false),
        library_name: "Low Tide Hours".into(),
        inviter: "Mara Quill".into(),
    }
}

type Form = BootstrapCodeForm<FakeBridgeHost>;

struct CodeTest {
    host: Arc<FakeBridgeHost>,
    form: Entity<Form>,
    unanswered: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
}

impl CodeTest {
    fn new(cx: &mut TestAppContext, info: BridgeCodeInfo, target: CodeTarget) -> Self {
        let host = Arc::new(FakeBridgeHost::empty_device());
        host.bootstrap.code(CODE.into(), Ok(info));
        let bootstrap = cx.new(|_| LibraryBootstrap::default());
        let unanswered = UnansweredCount::default();
        let form = cx.new(|cx| {
            BootstrapCodeForm::new(
                host.clone(),
                bootstrap,
                target,
                "Test computer".into(),
                Arc::new(RecordingBugReporter::default()),
                unanswered.clone(),
                |error| panic!("{error}"),
                cx,
            )
        });
        let (settling, work) = cx
            .update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
        Self { host, form, unanswered, settling, work }
    }

    fn restore(cx: &mut TestAppContext, carries_key: bool) -> Self {
        Self::new(cx, BridgeCodeInfo::Restore { metadata: metadata(carries_key) }, CodeTarget::Add)
    }

    fn invitation(cx: &mut TestAppContext) -> Self {
        Self::new(cx, BridgeCodeInfo::Invite { invite: invite() }, CodeTarget::Add)
    }

    fn pair(cx: &mut TestAppContext, carries_key: bool) -> Self {
        Self::new(cx, BridgeCodeInfo::Pairing { metadata: metadata(carries_key) }, CodeTarget::Add)
    }

    fn cancelled_answer(&self) {
        self.host.bootstrap.answer(Err(BridgeError::Cancelled));
    }

    fn edit(&self, cx: &mut TestAppContext, edit: impl FnOnce(&mut Form, &mut Context<Form>)) {
        self.form.update(cx, edit);
    }

    fn scan(&self, cx: &mut TestAppContext) {
        self.edit(cx, |form, cx| assert!(form.accept_scan(CODE.into(), cx)));
    }

    fn submit(&self, cx: &mut TestAppContext) {
        self.edit(cx, |form, cx| {
            form.edit(CODE.into(), cx);
            assert!(form.submit(cx));
        });
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.unanswered.value(), 0);
        WorkBudget::discrete("Enter a library code")
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn arguments(&self, call: &str) -> Vec<String> {
        self.host
            .line
            .calls()
            .into_iter()
            .filter_map(|entry| (entry.name == call).then_some(entry.arguments))
            .collect()
    }
}

#[gpui::test]
fn scanned_code_starts_the_add(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.cancelled_answer();
    test.scan(cx);
    test.form.read_with(cx, |form, _| assert!(matches!(form.step(), CodeStep::Running(_))));
    test.settle(cx);
    assert_eq!(test.host.bootstrap.submitted_codes(), [CODE]);
}

#[gpui::test]
fn scanned_code_without_key_waits(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, false);
    test.scan(cx);
    test.form.read_with(cx, |form, _| {
        assert!(matches!(form.step(), CodeStep::S3Key(_)));
        assert!(!form.can_continue());
    });
    test.settle(cx);
    assert!(test.host.bootstrap.submitted_codes().is_empty());
}

#[gpui::test]
fn clearing_the_reading_keeps_the_code(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, false);
    test.scan(cx);
    test.edit(cx, |form, cx| form.clear_reading(cx));
    test.form.read_with(cx, |form, _| {
        assert!(matches!(form.step(), CodeStep::Entering));
        assert_eq!(form.code(), "CVR1 REST OREC ODE");
    });
    test.settle(cx);
}

#[gpui::test]
fn an_invites_code_asks_the_name(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.submit(cx);
    test.settle(cx);
    test.form.read_with(cx, |form, _| {
        let CodeStep::Name(invite) = form.step() else { panic!("The form asks for a name") };
        assert_eq!(invite.library_name, "Low Tide Hours");
    });
    assert!(test.arguments("join_with_invite").is_empty());
}

#[gpui::test]
fn join_sends_the_trimmed_name(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.cancelled_answer();
    test.submit(cx);
    test.settle(cx);
    test.edit(cx, |form, cx| form.submit_name("   ", cx));
    assert!(test.arguments("join_with_invite").is_empty());
    test.edit(cx, |form, cx| form.submit_name("  Odile Fen \n", cx));
    test.settle(cx);
    assert_eq!(test.arguments("join_with_invite"), ["Odile Fen, Test computer"]);
    assert_eq!(test.host.bootstrap.submitted_codes(), [CODE]);
}

#[gpui::test]
fn a_join_under_way_asks_no_name(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.unfinished_join(invite());
    test.cancelled_answer();
    test.submit(cx);
    test.settle(cx);
    assert_eq!(test.arguments("resume_join"), ["library-1"]);
    assert!(test.arguments("join_with_invite").is_empty());
    test.form.read_with(cx, |form, _| assert!(matches!(form.step(), CodeStep::Entering)));
}

#[gpui::test]
fn grouped_code_is_passed_on_without_spaces(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.cancelled_answer();
    test.edit(cx, |form, cx| {
        form.edit("CVR1 REST ORE CODE".into(), cx);
        assert!(form.submit(cx));
    });
    test.settle(cx);
    assert_eq!(test.host.bootstrap.submitted_codes(), [CODE]);
}

#[gpui::test]
fn restore_screen_reads_on_continue(cx: &mut TestAppContext) {
    let test = CodeTest::new(
        cx,
        BridgeCodeInfo::Restore { metadata: metadata(false) },
        CodeTarget::RestoreOver("library-1".into()),
    );
    test.edit(cx, |form, cx| {
        form.edit(CODE.into(), cx);
        assert!(form.can_continue());
        assert!(test.host.line.calls().is_empty());
        form.submit(cx);
        assert!(matches!(form.step(), CodeStep::S3Key(_)));
        assert!(!form.can_continue());
    });
    test.settle(cx);
}

#[gpui::test]
fn continuing_with_an_unreadable_code(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, false);
    test.edit(cx, |form, cx| {
        form.edit("half a code".into(), cx);
        assert!(form.error().is_none());
        assert!(!form.submit(cx));
        assert!(form.error().is_some());
    });
    test.settle(cx);
}

#[gpui::test]
fn empty_field_cannot_continue(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.form.read_with(cx, |form, _| assert!(!form.can_continue()));
    test.settle(cx);
    assert!(test.host.line.calls().is_empty());
}

#[gpui::test]
fn typed_code_shows_in_groups(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.edit(cx, |form, cx| {
        form.edit(CODE.into(), cx);
        assert_eq!(form.code(), "CVR1 REST OREC ODE");
    });
    test.settle(cx);
}

#[gpui::test]
fn typed_code_waits_for_add(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.edit(cx, |form, cx| {
        form.edit(CODE.into(), cx);
        assert!(form.can_continue());
    });
    test.settle(cx);
    assert!(test.host.line.calls().is_empty());
}

#[gpui::test]
fn finishing_a_restore_begins_at_once(cx: &mut TestAppContext) {
    let test = CodeTest::new(
        cx,
        BridgeCodeInfo::Restore { metadata: metadata(true) },
        CodeTarget::RestoreOver("library-1".into()),
    );
    test.cancelled_answer();
    test.edit(cx, |form, cx| {
        form.resume_replacement(cx);
        assert!(matches!(form.step(), CodeStep::Running(_)));
    });
    test.settle(cx);
    assert_eq!(test.arguments("resume_replacement"), ["library-1"]);
}

#[gpui::test]
fn resuming_a_restore_begins_at_once(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.cancelled_answer();
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.edit(cx, Form::resume_unfinished);
    test.settle(cx);
    assert_eq!(test.arguments("resume_restore"), ["library-1"]);
}

#[gpui::test]
fn a_restore_refused_for_a_call_under_way_goes_on_with_it(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.host.bootstrap.answer(Ok(BootstrapOutcome::CallUnderWay));
    test.cancelled_answer();
    test.scan(cx);
    test.settle(cx);
    assert_eq!(test.arguments("resume_restore"), ["library-1"]);
}

#[gpui::test]
fn a_declined_join_ends(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    test.submit(cx);
    test.settle(cx);
    test.edit(cx, |form, cx| form.submit_name("Odile Fen", cx));
    test.settle(cx);
    test.edit(cx, |form, cx| {
        let CodeStep::InviteEnded(invite) = form.step() else { panic!("The invite ended") };
        assert_eq!(invite.inviter, "Mara Quill");
        assert!(form.error().is_none());
        form.acknowledge_end(cx);
        assert!(form.code().is_empty());
        assert!(matches!(form.step(), CodeStep::Entering));
    });
}

#[gpui::test]
fn a_declined_resumed_join_ends(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.unfinished_join(invite());
    test.host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    test.submit(cx);
    test.settle(cx);
    test.form.read_with(cx, |form, _| {
        let CodeStep::InviteEnded(invite) = form.step() else { panic!("The resumed invite ended") };
        assert_eq!(invite.library_name, "Low Tide Hours");
    });
}

#[gpui::test]
fn scanned_pairing_code_starts_the_pairing(cx: &mut TestAppContext) {
    let test = CodeTest::pair(cx, true);
    test.cancelled_answer();
    test.scan(cx);
    test.settle(cx);
    assert_eq!(test.arguments("join_with_pairing"), ["Test computer, credentials=false"]);
    assert_eq!(test.host.bootstrap.submitted_codes(), [CODE]);
}

#[gpui::test]
fn typed_pairing_code_waits_for_the_key(cx: &mut TestAppContext) {
    let test = CodeTest::pair(cx, false);
    test.cancelled_answer();
    test.submit(cx);
    test.form.read_with(cx, |form, _| assert!(matches!(form.step(), CodeStep::S3Key(_))));
    assert!(test.arguments("join_with_pairing").is_empty());
    test.edit(cx, |form, cx| {
        form.submit_key(
            BridgeS3Credentials { access_key_id: "key".into(), secret_access_key: "secret".into() },
            cx,
        )
    });
    test.settle(cx);
    assert_eq!(test.arguments("join_with_pairing"), ["Test computer, credentials=true"]);
}

#[gpui::test]
fn a_pairing_that_ended_says_so(cx: &mut TestAppContext) {
    let test = CodeTest::pair(cx, true);
    test.host.bootstrap.answer(Ok(BootstrapOutcome::Declined));
    test.scan(cx);
    test.settle(cx);
    test.edit(cx, |form, cx| {
        assert!(matches!(form.step(), CodeStep::PairingEnded));
        form.acknowledge_end(cx);
        assert!(matches!(form.step(), CodeStep::Entering));
    });
}

#[gpui::test]
fn leaving_cancels_the_attempt(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.host.line.hold("restore_from_code");
    test.scan(cx);
    test.settle_running(cx);
    test.edit(cx, Form::leave);
    test.settle(cx);
    assert!(test.host.line.snapshot().pending_calls.is_empty());
    assert!(test.host.line.snapshot().open_reads.is_empty());
}

impl CodeTest {
    fn settle_running(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(
            self.host.line.snapshot().pending_calls,
            [RecordedCall::new("restore_from_code", "Test computer, credentials=false")]
        );
    }
}
