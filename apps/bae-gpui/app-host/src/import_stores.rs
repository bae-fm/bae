mod cover_gallery_tests;
mod desktop_subscriptions_tests;
mod find_online_source_switch_tests;
mod folder_images_lightbox_tests;
mod import_folder_entry_tests;
mod import_list_selection_request_tests;
mod import_list_slot_tests;
mod import_selection_tests;
mod import_store_pick_tests;
mod import_store_scan_failure_tests;
mod invalid_candidate_selection_tests;
mod narrowed_count_tests;
mod not_sure_offer_tests;
mod open_requests_tests;
mod stated_value_tests;

use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeLookupCatalog, BridgeLookupRef, BridgePressingLink,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

fn deliver(cx: &TestAppContext, line: &OwedAnswers) {
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();
}

fn check_work(work: &ViewWorkCounter) {
    WorkBudget::discrete("Read the selected import folder")
        .allow_draws(0, "The selection model has no window")
        .check(&work.take())
        .unwrap();
}

fn strings(locale: &str) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![locale.into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}

fn english() -> Strings {
    strings("en-US")
}

fn pressing_link() -> BridgePressingLink {
    BridgePressingLink {
        record: BridgeLookupRef {
            catalog: BridgeLookupCatalog::MusicBrainz,
            key: "rel-123".into(),
        },
        partners: Vec::new(),
    }
}
