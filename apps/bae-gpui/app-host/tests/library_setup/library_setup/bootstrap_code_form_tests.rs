use std::{cell::Cell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    code_as_entered, diagnostics::BugReports, BridgeCloudProvider, BridgeCodeInfo,
    BridgeCodeMetadata, BridgeCodeS3Key, BridgeError, BridgeErrorCategory, BridgeInviteInfo,
    BridgeS3Credentials, BridgeStorageFailure, BridgeStorageLocation, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    BootstrapCodeForm, BootstrapOutcome, CodeStep, CodeTarget, FinishAgain, LibraryBootstrap,
    RunningCode,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, TestAppContext};

const CODE: &str = "CVR1-RESTORECODE";

fn metadata(key_in_code: bool) -> BridgeCodeMetadata {
    BridgeCodeMetadata {
        library_id: "library-1".into(),
        member_id: "member-1".into(),
        provider: BridgeCloudProvider::S3,
        location: Some(BridgeStorageLocation::S3 {
            bucket: "music-library".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        oauth_access: None,
        s3_key: if key_in_code { BridgeCodeS3Key::Held } else { BridgeCodeS3Key::Typed },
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
    reporter: Arc<RecordingBugReporter>,
    settling: Settling,
    work: ViewWorkCounter,
}

impl CodeTest {
    fn new(cx: &mut TestAppContext, info: BridgeCodeInfo, target: CodeTarget) -> Self {
        let host = Arc::new(FakeBridgeHost::empty_device());
        host.bootstrap.code(CODE.into(), Ok(info));
        let bootstrap = cx.new(|_| LibraryBootstrap::default());
        let unanswered = UnansweredCount::default();
        let reporter = Arc::new(RecordingBugReporter::default());
        let form = cx.new(|cx| {
            BootstrapCodeForm::new(
                host.clone(),
                bootstrap,
                target,
                "Test computer".into(),
                BugReports::new(reporter.clone()),
                unanswered.clone(),
                |error| panic!("{error}"),
                cx,
            )
        });
        let (settling, work) = cx
            .update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
        Self { host, form, unanswered, reporter, settling, work }
    }

    fn restore(cx: &mut TestAppContext, key_in_code: bool) -> Self {
        Self::new(cx, BridgeCodeInfo::Restore { metadata: metadata(key_in_code) }, CodeTarget::Add)
    }

    fn invitation(cx: &mut TestAppContext) -> Self {
        Self::new(cx, BridgeCodeInfo::Invite { invite: invite() }, CodeTarget::Add)
    }

    fn pair(cx: &mut TestAppContext, key_in_code: bool) -> Self {
        Self::new(cx, BridgeCodeInfo::Pairing { metadata: metadata(key_in_code) }, CodeTarget::Add)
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
        self.host.line.arguments(call)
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
        assert_eq!(invite.inviter, "Mara Quill");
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
    let refused = BridgeError::config("The fixture cannot read the code");
    test.host.bootstrap.code(code_as_entered("half a code".into()), Err(refused));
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

/// The app's open finishes a restore of this device's copy, and the form shows that run. A
/// finishing that did not reach the library's computer asks for the open again, and not for a code.
#[gpui::test]
fn follows_the_restore_that_an_open_finishes(cx: &mut TestAppContext) {
    let test = CodeTest::new(
        cx,
        BridgeCodeInfo::Restore { metadata: metadata(true) },
        CodeTarget::RestoreOver("library-1".into()),
    );
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    let _asking = cx.update(|cx| {
        cx.subscribe(&test.form, move |_, _: &FinishAgain, _| counted.set(counted.get() + 1))
    });
    let failure = BridgeStorageFailure::ComputerNotReached;
    let unreached = BridgeErrorCategory::Storage { failure };
    test.edit(cx, |form, cx| {
        form.show_finishing(cx);
        assert!(matches!(form.step(), CodeStep::Running(RunningCode::Restore)));
    });
    test.edit(cx, |form, cx| {
        form.show_stopped_finishing(BridgeError::diagnostic(unreached, "no answer"), cx);
        assert!(form.unreached());
        form.confirm(cx);
    });
    test.settle(cx);
    assert_eq!(asked.get(), 1);
    assert!(test.host.line.calls().is_empty());
}

#[gpui::test]
fn resuming_a_restore_begins_at_once(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.cancelled_answer();
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.host.line.hold("resume_restore");
    test.edit(cx, Form::resume_unfinished);
    // The form reads what is unfinished, and then core works on the restore it found.
    test.host.line.drawn_at_each_answer(|| cx.run_until_parked());
    test.form.read_with(cx, |form, _| {
        assert!(matches!(form.step(), CodeStep::Running(RunningCode::Restore)));
    });
    test.host.line.release("resume_restore");
    test.settle(cx);
    assert_eq!(test.arguments("resume_restore"), ["library-1"]);
}

/// The form goes on with the restore that did not reach the library's computer, and not with
/// another setup that is unfinished.
#[gpui::test]
fn trying_a_resumed_restore_again_goes_on_with_its_library(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    let failure = BridgeStorageFailure::ComputerNotReached;
    let unreached = BridgeErrorCategory::Storage { failure };
    test.host.bootstrap.answer(Err(BridgeError::diagnostic(unreached, "no answer")));
    test.cancelled_answer();
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.edit(cx, Form::resume_unfinished);
    test.settle(cx);
    test.form.read_with(cx, |form, _| assert!(form.unreached()));

    test.edit(cx, Form::confirm);
    test.settle(cx);
    assert_eq!(test.arguments("unfinished_setup"), ["", "library-1"]);
    assert_eq!(test.arguments("resume_restore"), ["library-1", "library-1"]);
}

#[gpui::test]
fn a_restore_refused_for_a_call_under_way_goes_on_with_it(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.host
        .bootstrap
        .answer(Ok(BootstrapOutcome::CallUnderWay { library_id: "library-1".into() }));
    test.cancelled_answer();
    test.scan(cx);
    test.settle(cx);
    assert_eq!(test.arguments("unfinished_setup"), ["library-1"]);
    assert_eq!(test.arguments("resume_restore"), ["library-1"]);
}

#[gpui::test]
fn a_sent_request_that_left_no_join_resumes_no_restore(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.unfinished_restore("library-1".into());
    test.host.bootstrap.answer(Ok(BootstrapOutcome::JoinRequestSent));
    test.submit(cx);
    test.settle(cx);
    test.edit(cx, |form, cx| form.submit_name("Odile Fen", cx));
    test.settle(cx);
    test.form.read_with(cx, |form, _| {
        assert!(matches!(form.step(), CodeStep::Entering));
        assert!(form.error().is_some());
    });
    assert_eq!(test.reporter.reports().len(), 1);
    assert!(test.arguments("resume_restore").is_empty());
}

#[gpui::test]
fn a_sent_request_goes_on_with_the_join_of_its_library(cx: &mut TestAppContext) {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.answer(Ok(BootstrapOutcome::JoinRequestSent));
    test.cancelled_answer();
    test.submit(cx);
    test.settle(cx);
    // Core lists the join once its request is sent.
    test.host.bootstrap.unfinished_join(invite());
    test.edit(cx, |form, cx| form.submit_name("Odile Fen", cx));
    test.settle(cx);
    assert_eq!(test.arguments("unfinished_join_for"), ["library-1", "library-1"]);
    assert_eq!(test.arguments("resume_join"), ["library-1"]);
    assert!(test.reporter.reports().is_empty());
}

/// A join resumed at launch, whose call failed.
fn failed_resumed_join(cx: &mut TestAppContext, failure: BridgeError) -> CodeTest {
    let test = CodeTest::invitation(cx);
    test.host.bootstrap.unfinished_join(invite());
    test.host.bootstrap.answer(Err(failure));
    test.edit(cx, Form::resume_unfinished);
    test.settle(cx);
    test
}

#[gpui::test]
fn continue_on_a_resumed_join_goes_on_with_its_library(cx: &mut TestAppContext) {
    let failure = BridgeError::diagnostic(BridgeErrorCategory::Network, "offline");
    let test = failed_resumed_join(cx, failure);
    test.cancelled_answer();
    test.edit(cx, |form, cx| form.confirm(cx));
    test.settle(cx);
    assert_eq!(test.arguments("unfinished_join_for"), ["library-1"]);
    assert_eq!(test.arguments("resume_join"), ["library-1", "library-1"]);
}

#[gpui::test]
fn continue_on_a_resumed_join_that_is_gone_offers_a_code(cx: &mut TestAppContext) {
    // A cancel before the request was sent removes the join.
    let test = failed_resumed_join(cx, BridgeError::Cancelled);
    test.host.bootstrap.nothing_unfinished();
    test.edit(cx, |form, cx| form.confirm(cx));
    test.settle(cx);
    test.form.read_with(cx, |form, _| {
        assert!(form.resumed_join().is_none());
        assert!(matches!(form.step(), CodeStep::Entering));
    });
    assert_eq!(test.arguments("resume_join"), ["library-1"]);
}

/// No request the form makes restores from a saved code, so core answering as if one did is a bug.
#[gpui::test]
fn a_saved_code_answer_is_reported_as_a_bug(cx: &mut TestAppContext) {
    let test = CodeTest::restore(cx, true);
    test.host.bootstrap.answer(Ok(BootstrapOutcome::SavedCodeRemoved));
    test.scan(cx);
    test.settle(cx);
    test.form.read_with(cx, |form, _| {
        assert!(matches!(form.step(), CodeStep::Entering));
        assert!(form.error().is_some());
    });
    assert_eq!(test.reporter.reports().len(), 1);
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
        assert_eq!(invite.inviter, "Mara Quill");
    });
}

#[gpui::test]
fn scanned_pairing_code_starts_the_pairing(cx: &mut TestAppContext) {
    let test = CodeTest::pair(cx, true);
    test.cancelled_answer();
    test.scan(cx);
    test.form.read_with(cx, |form, _| assert!(matches!(form.step(), CodeStep::Running(_))));
    test.settle(cx);
    assert_eq!(test.arguments("join_with_pairing"), ["Test computer, access_key_id=none"]);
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
    assert_eq!(test.arguments("join_with_pairing"), ["Test computer, access_key_id=key"]);
    assert_eq!(test.host.bootstrap.submitted_codes(), [CODE]);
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
