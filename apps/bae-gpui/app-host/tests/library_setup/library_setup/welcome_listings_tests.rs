use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeErrorCategory, BridgeLibraryState,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{HostWiring, LibraryListing, LibraryRemovals, WelcomeListings};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn removal_reads_both_lists_again(cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.library.state = BridgeLibraryState::NameUnreadable;
    library.library.offers_open = false;
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let unanswered = UnansweredCount::default();
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, host.line.clone()), ViewWorkCounter::install(cx)));
    let wiring = HostWiring::new(
        host.clone(),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        unanswered.clone(),
    );
    let removals = cx.new(|_| LibraryRemovals::new(wiring, |error| panic!("{error}")));
    let welcome = cx.new(|_| WelcomeListings::default());
    welcome
        .update(cx, |listing, cx| listing.activate(None, host.clone(), &removals, &unanswered, cx));
    settling.wait(cx, |_| 0).unwrap();
    let library = welcome.read_with(cx, |listing, _| {
        let LibraryListing::Listed(list) = listing.state() else {
            panic!("The device has a library");
        };
        assert!(!list.listing.libraries[0].offers_open);
        list.listing.libraries[0].clone()
    });
    removals.update(cx, |model, cx| {
        model.ask(library, cx);
        model.confirm(cx);
    });
    settling.wait(cx, |_| 0).unwrap();
    welcome.read_with(cx, |listing, _| {
        let LibraryListing::Listed(list) = listing.state() else {
            panic!("The refreshed listing should succeed");
        };
        assert!(list.listing.libraries.is_empty());
    });
    let calls = host.line.calls();
    let actions: Vec<_> = calls
        .iter()
        .map(|call| call.name.as_str())
        .filter(|call| {
            matches!(*call, "list_libraries" | "remove_unopenable_library" | "saved_restore_codes")
        })
        .collect();
    assert_eq!(actions, ["list_libraries", "remove_unopenable_library", "list_libraries"]);
    assert_eq!(unanswered.value(), 0);
    WorkBudget::discrete("Removing a library refreshes the chooser")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn a_failed_reload_keeps_the_list(cx: &mut TestAppContext) {
    // No work budget: the model opens no window.
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let unanswered = UnansweredCount::default();
    let settling = cx.update(|cx| Settling::install(cx, host.line.clone()));
    let listings = cx.new(|_| WelcomeListings::default());
    listings.update(cx, |list, cx| list.refresh(host.clone(), &unanswered, cx));
    settling.wait(cx, |_| 0).unwrap();

    host.lose_discovery(BridgeError::diagnostic(BridgeErrorCategory::Database, "no list"));
    listings.update(cx, |list, cx| list.reload(host.clone(), &unanswered, cx).detach());
    settling.wait(cx, |_| 0).unwrap();

    listings.read_with(cx, |list, _| {
        let LibraryListing::Listed(answer) = list.state() else {
            panic!("the list from before the failed read stays");
        };
        assert_eq!(answer.listing.libraries.len(), 1);
    });
    assert_eq!(unanswered.value(), 0);
}

#[gpui::test]
fn a_failed_reload_with_no_list_shows_the_failure(cx: &mut TestAppContext) {
    // No work budget: the model opens no window.
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let unanswered = UnansweredCount::default();
    let settling = cx.update(|cx| Settling::install(cx, host.line.clone()));
    let listings = cx.new(|_| WelcomeListings::default());
    host.lose_discovery(BridgeError::diagnostic(BridgeErrorCategory::Database, "no list"));

    // The reload replaces the read that a screen asked for.
    listings.update(cx, |list, cx| {
        list.refresh(host.clone(), &unanswered, cx);
        list.reload(host.clone(), &unanswered, cx).detach();
    });
    settling.wait(cx, |_| 0).unwrap();

    listings.read_with(cx, |list, _| {
        assert!(matches!(list.state(), LibraryListing::Failed(_)), "no list to keep");
    });
    assert_eq!(unanswered.value(), 0);
}

#[gpui::test]
fn a_failed_reload_drops_a_list_with_no_answer_about_the_asked_library(cx: &mut TestAppContext) {
    // No work budget: the model opens no window.
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let unanswered = UnansweredCount::default();
    let settling = cx.update(|cx| Settling::install(cx, host.line.clone()));
    let wiring = HostWiring::new(
        host.clone(),
        BugReports::new(Arc::new(RecordingBugReporter::default())),
        unanswered.clone(),
    );
    let removals = cx.new(|_| LibraryRemovals::new(wiring, |error| panic!("{error}")));
    let listings = cx.new(|_| WelcomeListings::default());
    listings.update(cx, |list, cx| list.refresh(host.clone(), &unanswered, cx));
    settling.wait(cx, |_| 0).unwrap();

    host.lose_discovery(BridgeError::diagnostic(BridgeErrorCategory::Database, "no list"));
    // A screen asks about a library, and the reload replaces its read.
    listings.update(cx, |list, cx| {
        list.activate(Some("library-1".into()), host.clone(), &removals, &unanswered, cx);
        list.reload(host.clone(), &unanswered, cx).detach();
    });
    settling.wait(cx, |_| 0).unwrap();

    listings.read_with(cx, |list, _| {
        assert!(matches!(list.state(), LibraryListing::Failed(_)), "the failed read shows");
    });
    assert_eq!(unanswered.value(), 0);
}
