use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeLibraryState, RecordingBugReporter};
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
        Arc::new(RecordingBugReporter::default()),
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
