use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::RecordingBugReporter;
use bae_gpui_bae_kit_services::CreateLibraryForm;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary, FakePreparedLibrary, RecordedCall};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn create_is_off_while_blank(cx: &mut TestAppContext) {
    let form = cx.new(|_| CreateLibraryForm::<FakePreparedLibrary>::default());
    form.update(cx, |form, cx| {
        assert!(!form.can_create());
        form.set_name("   ".into(), cx);
        assert!(!form.can_create());
        form.set_name("Robin".into(), cx);
        assert!(form.can_create());
    });
}

#[gpui::test]
fn create_sends_the_trimmed_name(cx: &mut TestAppContext) {
    let host = Arc::new(FakeBridgeHost::empty_device());
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("library-1"))));
    let unanswered = UnansweredCount::default();
    let form = cx.new(|_| CreateLibraryForm::default());
    let created = Rc::new(RefCell::new(Vec::new()));
    cx.update(|cx| {
        let created = created.clone();
        cx.subscribe(&form, move |_, library: &Arc<FakePreparedLibrary>, _| {
            created.borrow_mut().push(library.clone());
        })
        .detach();
    });
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
    form.update(cx, |form, cx| {
        form.set_name("  Robin \n".into(), cx);
        form.create(
            host.clone(),
            "Test computer".into(),
            Arc::new(RecordingBugReporter::default()),
            &unanswered,
            |error| panic!("{error}"),
            cx,
        );
        assert!(!form.can_create());
    });
    settling.wait(cx, |_| 0).unwrap();
    assert_eq!(created.borrow().len(), 1);
    assert_eq!(unanswered.value(), 0);
    let calls = host.line.calls();
    assert_eq!(
        calls.iter().filter(|call| call.name == "create_library").collect::<Vec<_>>(),
        [&RecordedCall::new("create_library", "Robin, Test computer")]
    );
    WorkBudget::discrete("Create with a trimmed name")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn blank_creates_nothing(cx: &mut TestAppContext) {
    let host = Arc::new(FakeBridgeHost::empty_device());
    let unanswered = UnansweredCount::default();
    let form = cx.new(|_| CreateLibraryForm::default());
    form.update(cx, |form, cx| {
        form.set_name(" ".into(), cx);
        form.create(
            host.clone(),
            "Test computer".into(),
            Arc::new(RecordingBugReporter::default()),
            &unanswered,
            |error| panic!("{error}"),
            cx,
        );
        assert!(form.progress().is_none());
    });
    assert!(host.line.calls().is_empty());
    assert_eq!(unanswered.value(), 0);
}
