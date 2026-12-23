use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit_services::{
    LibrarySessionHandle, MembershipStore, PreparedLibrary, SectionLoad,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

#[gpui::test]
fn two_consumers_share_the_people_read(cx: &mut TestAppContext) {
    let host = FakeBridgeHost::device_with_a_library();
    let handle = host.prepared(host.libraries[0].clone()).open(false).unwrap();
    let settings = handle.settings();
    let count = UnansweredCount::default();
    let received = Rc::new(RefCell::new(Vec::new()));
    let (mut membership, settling, work) = cx.update(|cx| {
        let settling = Settling::install(cx, host.line.clone());
        let work = ViewWorkCounter::install(cx);
        let membership =
            MembershipStore::new(settings.clone(), &count, |error| panic!("{error}"), cx);
        for consumer in ["profile", "settings"] {
            let received = received.clone();
            cx.observe(membership.people(), move |people, cx| {
                let SectionLoad::Loaded(row) = people.read(cx).state() else {
                    panic!("The people read answered with a failure or not at all");
                };
                let name = &row.own.as_ref().unwrap().profile.as_ref().unwrap().name;
                received.borrow_mut().push((consumer, name.clone()));
            })
            .detach();
        }
        (membership, settling, work)
    });
    settling.wait(cx, |_| count.value()).unwrap();
    let mut names = received.take();
    names.sort();
    assert_eq!(names, [("profile", "First".into()), ("settings", "First".into())]);
    assert_eq!(
        host.line.calls().iter().filter(|call| call.name == "subscribe_members_view").count(),
        1
    );
    cx.update(|cx| drop(membership.stop(cx)));
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(host.line.snapshot().open_reads.is_empty());
    handle.close_library(None).unwrap();
    WorkBudget::discrete("Follow the same people rows from two consumers")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}
