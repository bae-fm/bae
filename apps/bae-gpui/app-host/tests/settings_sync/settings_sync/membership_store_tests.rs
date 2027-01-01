use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeAddDevice, BridgeAdminChangePlace, BridgeError, BridgeInvite,
    BridgeInviteEntry, BridgeInviteShown, BridgeMemberAccess, BridgeMemberRole,
    BridgeRefusedInvite, BridgeSharingRefusal, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, MembershipStore, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAddDevice, FakeBridgeHost, FakeMemberReads, FakeMemberSettings, OwedAnswers,
};
use bae_gpui_test_support::{logged, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Context, Entity, TestAppContext};

struct StoreTest {
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    members: Arc<FakeMemberSettings>,
    reporter: Arc<RecordingBugReporter>,
    store: Entity<MembershipStore<FakeMemberSettings>>,
}

impl StoreTest {
    /// A store over a library's members, which reads nothing yet.
    fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::device_with_a_library();
        let handle = host.prepared(host.libraries[0].clone()).open(false).unwrap();
        Self::over(host.line.clone(), handle.membership_reads(), cx)
    }

    fn over(line: OwedAnswers, members: Arc<FakeMemberSettings>, cx: &mut TestAppContext) -> Self {
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let count = UnansweredCount::default();
        let reporter = Arc::new(RecordingBugReporter::default());
        let store = cx.new(|cx| {
            MembershipStore::new(
                members.clone(),
                &count,
                BugReports::new(reporter.clone()),
                |error| assert!(matches!(error, BridgeError::Diagnostic { .. }), "{error}"),
                cx,
            )
        });
        Self { line, settling, count, members, reporter, store }
    }

    /// Start the store's reads for the library, and show the invites.
    fn shown(cx: &mut TestAppContext) -> Self {
        let test = Self::new(cx);
        test.update(cx, |store, cx| {
            store.start(cx);
            store.show(cx);
        });
        test
    }

    fn update(
        &self,
        cx: &mut TestAppContext,
        act: impl FnOnce(
            &mut MembershipStore<FakeMemberSettings>,
            &mut Context<MembershipStore<FakeMemberSettings>>,
        ),
    ) {
        self.store.update(cx, act);
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn settle(&self, cx: &mut TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn calls(&self, name: &str) -> Vec<String> {
        self.line.arguments(name)
    }

    fn entries(&self, cx: &mut TestAppContext) -> Vec<BridgeInviteEntry> {
        self.store.read_with(cx, |store, cx| store.invite_entries().read(cx).clone())
    }
}

fn invite(id: &str) -> BridgeInvite {
    BridgeInvite {
        id: id.into(),
        member: "member-1".into(),
        label: Some("test@example.test".into()),
        label_initials: Some("T".into()),
        role: Some(BridgeMemberRole::Member),
        made_at: std::time::UNIX_EPOCH,
        ends_at: std::time::UNIX_EPOCH,
        access: BridgeMemberAccess::ProviderAccount { email: "test@example.test".into() },
        shown: BridgeInviteShown::Granting,
        held: None,
    }
}

fn open(id: &str) -> BridgeInviteEntry {
    BridgeInviteEntry::Open { invite: invite(id) }
}

#[gpui::test]
fn a_pairing_ended_by_the_close_is_no_bug(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);

    let ((), events) = logged(|| {
        test.update(cx, |store, cx| {
            store.end_add_device("1", async { Err(BridgeError::ShuttingDown) }, cx)
        });
    });

    assert!(test.reporter.reports().is_empty(), "{:?}", test.reporter.reports());
    // The end's answer reached the store.
    let line = "DEBUG message=End adding a device failed, with nothing to show;error=ShuttingDown;";
    assert!(events.iter().any(|event| event == line), "{events:?}");
    assert!(!events.iter().any(|event| event.starts_with("ERROR")), "{events:?}");
}

#[gpui::test]
fn two_consumers_share_the_people_read(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    let received = Rc::new(RefCell::new(Vec::new()));
    let work = cx.update(ViewWorkCounter::install);
    cx.update(|cx| {
        let people = test.store.read(cx).people().clone();
        for consumer in ["profile", "settings"] {
            let received = received.clone();
            cx.observe(&people, move |people, cx| {
                let row = people.read(cx).as_ref().unwrap();
                let name = &row.own.as_ref().unwrap().profile.as_ref().unwrap().name;
                received.borrow_mut().push((consumer, name.clone()));
            })
            .detach();
        }
    });
    test.update(cx, |store, cx| store.start(cx));
    let mut names = received.take();
    names.sort();
    assert_eq!(names, [("profile", "First".into()), ("settings", "First".into())]);
    assert_eq!(test.calls("subscribe_members_view").len(), 1);
    test.store.read_with(cx, |store, cx| {
        let people = store.people().read(cx).as_ref().unwrap();
        assert_eq!(people.own.as_ref().unwrap().profile.as_ref().unwrap().name, "First");
        assert!(*store.self_is_admin().read(cx));
    });
    let ends = test.store.update(cx, |store, _| store.stop());
    drop(ends);
    test.settle(cx);
    assert!(test.line.snapshot().open_reads.is_empty());
    WorkBudget::discrete("Follow the same people rows from two consumers")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn pulled_invites_reach_the_store(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    assert!(test.entries(cx).is_empty());
    test.members.publish_invites(vec![open("11")]);
    test.settle(cx);
    assert_eq!(test.entries(cx), [open("11")]);
    test.members.publish_invites(Vec::new());
    test.settle(cx);
    assert!(test.entries(cx).is_empty());
}

#[gpui::test]
fn refused_invites_reach_the_store(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let refused = BridgeInviteEntry::Refused {
        refused: BridgeRefusedInvite {
            operation: 7,
            address: "refused@example.test".into(),
            address_initials: "R".into(),
            refusal: BridgeSharingRefusal::InvalidAddress,
            reason_key: "core.invite.refused.invalid_address".into(),
        },
    };
    test.members.publish_invites(vec![open("11"), refused.clone()]);
    test.settle(cx);
    assert_eq!(test.entries(cx), [open("11"), refused]);
}

#[gpui::test]
fn shown_reads_follow_the_screen(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.update(cx, |store, cx| store.start(cx));
    assert_eq!(test.calls("subscribe_members").len(), 1);
    assert_eq!(test.calls("subscribe_members_view").len(), 1);
    assert!(test.calls("subscribe_invites").is_empty());

    test.update(cx, |store, cx| store.show(cx));
    test.members.publish_invites(vec![open("11")]);
    test.settle(cx);
    assert_eq!(test.entries(cx), [open("11")]);

    test.update(cx, |store, cx| store.hide(cx));
    assert_eq!(test.calls("subscribe_invites.cancel").len(), 1);
    assert!(test.entries(cx).is_empty());

    test.update(cx, |store, cx| store.show(cx));
    assert_eq!(test.calls("subscribe_invites").len(), 2);

    test.update(cx, |store, cx| {
        store.show_admin_changes(BridgeAdminChangePlace::Library, cx);
        store.show_admin_changes(BridgeAdminChangePlace::Library, cx);
        store.show_admin_changes(BridgeAdminChangePlace::Members, cx);
    });
    assert_eq!(test.calls("subscribe_admin_changes"), ["Library", "Members"]);
    assert_eq!(test.calls("subscribe_members").len(), 1);
    test.store.read_with(cx, |store, cx| {
        assert!(store.admin_changes(&BridgeAdminChangePlace::Library, cx).is_some());
        assert!(store.admin_changes(&BridgeAdminChangePlace::Members, cx).is_some());
    });
    test.update(cx, |store, cx| {
        store.hide_admin_changes(&BridgeAdminChangePlace::Members, cx);
    });
    test.store.read_with(cx, |store, cx| {
        assert!(store.admin_changes(&BridgeAdminChangePlace::Members, cx).is_none());
        assert!(store.admin_changes(&BridgeAdminChangePlace::Library, cx).is_some());
    });
}

#[gpui::test]
fn a_covered_page_stops_its_reads_and_keeps_what_they_read(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    test.members.publish_invites(vec![open("11")]);
    test.update(cx, |store, cx| store.show_admin_changes(BridgeAdminChangePlace::Members, cx));
    test.update(cx, |store, _| store.cover());
    assert_eq!(test.calls("subscribe_invites.cancel").len(), 1);
    assert_eq!(test.calls("subscribe_admin_changes.cancel"), ["Members"]);
    assert_eq!(test.entries(cx), [open("11")]);
    test.store.read_with(cx, |store, cx| {
        assert!(store.admin_changes(&BridgeAdminChangePlace::Members, cx).is_some());
    });
}

#[gpui::test]
fn retry_reads_again(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let failure = BridgeError::internal("The person could not be read");
    let mut reads = FakeMemberReads::default();
    reads.member.set("member-1".to_owned(), vec![Err(failure.clone())]);
    let pairing = Arc::new(FakeAddDevice::new(
        line.clone(),
        BridgeAddDevice { id: "1".into(), code: "CODE".into(), qr_text: "CODE".into() },
    ));
    let members = Arc::new(FakeMemberSettings::new(line.clone(), reads, pairing));
    let test = StoreTest::over(line, members, cx);
    test.store.update(cx, |store, cx| {
        store.start(cx);
        store.show(cx);
        store.show_person("member-1".into(), cx);
    });
    // The fake's people read never answers here, so nothing waits on the count.
    test.settling.wait(cx, |_| 0).unwrap();
    test.store
        .read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), Some(failure.clone())));
    test.store.update(cx, |store, cx| store.retry(cx));
    test.settling.wait(cx, |_| 0).unwrap();
    assert_eq!(test.calls("subscribe_members_view").len(), 2);
    assert_eq!(test.calls("subscribe_members").len(), 2);
    assert_eq!(test.calls("subscribe_invites").len(), 2);
    // The person's read runs again, and fails as the first one did.
    assert_eq!(test.calls("subscribe_member").len(), 2);
    test.store
        .read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), Some(failure.clone())));

    // Once no page shows the person, Retry reads them no more.
    test.store.update(cx, |store, cx| {
        store.hide_person(cx);
        store.retry(cx);
    });
    test.settling.wait(cx, |_| 0).unwrap();
    assert_eq!(test.calls("subscribe_member").len(), 2);
    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), None));
}

#[gpui::test]
fn retry_reads_what_the_pages_show(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let sheet = cx.update(|cx| cx.new(|_| ()).entity_id());
    test.update(cx, |store, cx| {
        store.show_person("member-1".into(), cx);
        store.show_waiting_request(BTreeSet::from(["12".to_owned()]), cx);
        store.show_invite(sheet, "11".into(), cx);
        store.show_admin_changes(BridgeAdminChangePlace::Library, cx);
        let member = BridgeAdminChangePlace::Member { member: "member-1".into() };
        store.show_admin_changes(member, cx);
    });

    test.update(cx, |store, cx| store.retry(cx));

    assert_eq!(test.calls("subscribe_member"), [r#""member-1""#; 2]);
    assert_eq!(test.calls("subscribe_waiting_join_request"), [r#"["12"]"#; 2]);
    assert_eq!(test.calls("subscribe_invite"), [r#""11""#; 2]);
    let places = ["Library", r#"Member { member: "member-1" }"#];
    assert_eq!(test.calls("subscribe_admin_changes"), [places, places].concat());
}

mod failed_read_shows_until_it_answers {
    use super::*;

    #[gpui::test]
    fn the_invites(cx: &mut TestAppContext) {
        let test = StoreTest::shown(cx);
        let sheet = cx.update(|cx| cx.new(|_| ()).entity_id());
        test.update(cx, |store, cx| {
            store.show_invite(sheet, "11".into(), cx);
            store.show_waiting_request(BTreeSet::new(), cx);
        });
        let failure = BridgeError::internal("The invite cannot be read");
        test.members.fail_invite_reads("11", failure.clone());
        test.settle(cx);
        test.store
            .read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), Some(failure.clone())));

        // Another read's answer leaves the invite's failure.
        test.members.publish_waiting_request(Vec::new(), Some(invite("12")));
        test.settle(cx);
        test.store.read_with(cx, |store, cx| {
            assert!(store.waiting_request().read(cx).as_ref().unwrap().value.is_some());
            assert_eq!(*store.error().read(cx), Some(failure));
        });

        test.members.publish_invites(vec![open("11")]);
        test.settle(cx);
        test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), None));
    }

    #[gpui::test]
    fn the_people(cx: &mut TestAppContext) {
        let host = FakeBridgeHost::device_with_a_library();
        let library = host.libraries[0].clone();
        let handle = host.prepared(library.clone()).open(false).unwrap();
        let test = StoreTest::over(host.line.clone(), handle.membership_reads(), cx);
        test.update(cx, |store, cx| store.start(cx));
        let people = test.store.read_with(cx, |store, cx| store.people().read(cx).clone().unwrap());

        let failure = BridgeError::internal("The people could not be read");
        library.set_members(Err(failure.clone()));
        test.settle(cx);
        test.store.read_with(cx, |store, cx| {
            assert_eq!(*store.people_error().read(cx), Some(failure));
            assert_eq!(*store.people().read(cx), Some(people.clone()));
        });

        library.set_members(Ok(people));
        test.settle(cx);
        test.store.read_with(cx, |store, cx| assert_eq!(*store.people_error().read(cx), None));
    }
}

#[gpui::test]
fn closed_invite_takes_its_failure_with_it(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let sheet = cx.update(|cx| cx.new(|_| ()).entity_id());
    test.update(cx, |store, cx| {
        store.show_invite(sheet, "11".into(), cx);
    });
    let failure = BridgeError::internal("The invite cannot be read");
    test.members.fail_invite_reads("11", failure.clone());
    test.settle(cx);
    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), Some(failure)));

    test.update(cx, |store, cx| store.hide_invite(sheet, cx));

    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), None));
}

#[gpui::test]
fn a_person_page_reads_its_person(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let id = test.store.read_with(cx, |store, cx| {
        store.people().read(cx).as_ref().unwrap().own.as_ref().unwrap().membership.id.clone()
    });
    test.update(cx, |store, cx| store.show_person(id.clone(), cx));
    test.store.read_with(cx, |store, cx| {
        let shown = store.person().read(cx).as_ref().unwrap();
        assert_eq!(shown.value.as_ref().map(|person| &person.membership.id), Some(&id));
    });
    test.update(cx, |store, cx| store.hide_person(cx));
    test.store.read_with(cx, |store, cx| assert!(store.person().read(cx).is_none()));
}

#[gpui::test]
fn waiting_request_follows_the_closed_invites(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let shown = |test: &StoreTest, cx: &mut TestAppContext| {
        test.store.read_with(cx, |store, cx| {
            let shown = store.waiting_request().read(cx).as_ref()?;
            Some((shown.key.clone(), shown.value.as_ref().map(|invite| invite.id.clone())))
        })
    };
    let closed = BTreeSet::from(["11".to_owned()]);
    test.update(cx, |store, cx| store.show_waiting_request(BTreeSet::new(), cx));
    test.members.publish_waiting_request(Vec::new(), Some(invite("11")));
    test.settle(cx);
    assert_eq!(shown(&test, cx), Some((BTreeSet::new(), Some("11".into()))));

    // Until the new read answers, the earlier one's answer stays.
    test.store.update(cx, |store, cx| store.show_waiting_request(closed.clone(), cx));
    assert_eq!(shown(&test, cx), Some((BTreeSet::new(), Some("11".into()))));
    test.settle(cx);
    assert_eq!(test.calls("subscribe_waiting_join_request"), ["[]", "[\"11\"]"]);
    assert_eq!(shown(&test, cx), Some((closed, None)));

    test.update(cx, |store, cx| store.hide_waiting_request(cx));
    assert_eq!(shown(&test, cx), None);
}

#[gpui::test]
fn shown_invite_follows_its_read(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let sheet = cx.update(|cx| cx.new(|_| ()).entity_id());
    let shown = |test: &StoreTest, cx: &mut TestAppContext| {
        test.store.read_with(cx, |store, cx| {
            let shown = store.invite(sheet)?.read(cx).as_ref()?;
            Some((shown.key.clone(), shown.value.as_ref().map(|invite| invite.id.clone())))
        })
    };
    test.members.publish_invites(vec![open("11")]);
    test.update(cx, |store, cx| {
        store.show_invite(sheet, "11".into(), cx);
    });
    assert_eq!(shown(&test, cx), Some(("11".into(), Some("11".into()))));
    assert_eq!(test.calls("subscribe_invite").len(), 1);
    test.members.end_invite("11").unwrap();
    test.settle(cx);
    assert_eq!(shown(&test, cx), Some(("11".into(), None)));
    test.update(cx, |store, cx| store.hide_invite(sheet, cx));
    assert_eq!(shown(&test, cx), None);
}

#[gpui::test]
fn retry_that_cannot_start_an_invite_read_shows_why(cx: &mut TestAppContext) {
    let test = StoreTest::shown(cx);
    let sheet = cx.update(|cx| cx.new(|_| ()).entity_id());
    test.members.publish_invites(vec![open("11")]);
    test.update(cx, |store, cx| {
        store.show_invite(sheet, "11".into(), cx);
    });
    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), None));
    let failure = BridgeError::internal("The invite cannot be read");

    test.line.refuse_next("subscribe_invite", failure.clone());
    test.update(cx, |store, cx| store.retry(cx));

    test.store.read_with(cx, |store, cx| assert_eq!(*store.error().read(cx), Some(failure)));
}

#[gpui::test]
fn an_invite_sheet_holds_frequent_sync_until_it_drops_the_hold(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    let hold = test.store.read_with(cx, |store, _| store.hold_invite_screen_sync());
    assert_eq!(test.calls("hold_invite_screen_sync").len(), 1);
    assert!(test.calls("release_invite_screen_sync").is_empty());
    drop(hold);
    assert_eq!(test.calls("release_invite_screen_sync").len(), 1);
}

#[gpui::test]
fn a_pairing_that_cannot_be_ended_is_reported(cx: &mut TestAppContext) {
    let test = StoreTest::new(cx);
    test.update(cx, |store, cx| store.follow_add_device("1".into(), |_, _| {}, cx).unwrap());
    test.update(cx, |store, cx| {
        let error = BridgeError::internal("The pairing stays for /fixture/private.flac");
        store.end_add_device("1", async { Err(error) }, cx)
    });
    assert_eq!(test.calls("follow_add_device.cancel"), ["1"]);
    let reports = test.reporter.reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].0, "End adding a device");
    assert!(!reports[0].1.contains("/fixture/private.flac"), "{}", reports[0].1);
    assert!(reports[0].1.contains("BridgeError"), "{}", reports[0].1);
}
