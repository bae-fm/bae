mod cover_gallery_tests;
pub(crate) mod desktop_subscriptions_tests;
mod find_online_source_switch_tests;
mod folder_images_lightbox_tests;
mod import_destination_tests;
mod import_folder_entry_tests;
mod import_list_selection_request_tests;
mod import_list_slot_tests;
pub(crate) mod import_selection_tests;
mod import_store_pick_tests;
mod import_store_scan_failure_tests;
mod invalid_candidate_selection_tests;
mod narrowed_count_tests;
mod not_sure_offer_tests;
mod open_requests_tests;
mod stated_value_tests;

use bae_gpui_bae_kit::{
    BridgeCandidateLiveState, BridgeCandidatePanePlacement, BridgeCandidateStage,
    BridgeFolderCandidate, BridgeImportCandidateHead, BridgeLookupCatalog, BridgeLookupRef,
    BridgeMetadataPresentation, BridgePressingLink,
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

/// The head of the folder candidate at `key`, which is being drafted.
pub(crate) fn candidate_head(
    key: &[u8],
    audio: &str,
    opens_on: BridgeMetadataPresentation,
) -> BridgeImportCandidateHead {
    BridgeImportCandidateHead {
        candidate: BridgeFolderCandidate {
            parts: Vec::new(),
            candidate_key: key.to_vec(),
            folder_path: key.to_vec(),
            source_folder_name: "Folder".into(),
            watched_folder_path: b"/watch".to_vec(),
            file_metadata_identity: audio.into(),
            skipped: false,
        },
        part_count: 0,
        actionable: true,
        placement: BridgeCandidatePanePlacement::Pending { folder_check: None },
        live: BridgeCandidateLiveState { import: None, offers: Vec::new(), needs_you: None },
        import_status: None,
        stage: BridgeCandidateStage::Drafting { failure: None, pane_failure: None, opens_on },
    }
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
