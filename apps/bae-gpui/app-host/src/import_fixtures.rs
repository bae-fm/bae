//! The candidate head and list request that the import stores' and commands' tests share.

use bae_gpui_bae_kit::{
    BridgeCandidateLiveState, BridgeCandidatePanePlacement, BridgeCandidateStage,
    BridgeFolderCandidate, BridgeImportCandidateHead, BridgeImportListFolds, BridgeImportListOrder,
    BridgeImportListRequest, BridgeImportListView, BridgeMetadataPresentation, BridgePendingFilter,
    BridgeTriageTab,
};

/// The head of the folder candidate at `key`, which is being drafted.
pub fn candidate_head(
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
        takes_picks: true,
        stage: BridgeCandidateStage::Drafting { failure: None, pane_failure: None, opens_on },
    }
}

pub fn request() -> BridgeImportListRequest {
    BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::NewestFirst,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    }
}
