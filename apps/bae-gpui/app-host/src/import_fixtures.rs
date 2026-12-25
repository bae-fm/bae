//! The candidate head, draft summary, list row, list request and folder queues that the import
//! tests share.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeAlbumLine, BridgeCandidateDraftSummary, BridgeCandidateLiveState,
    BridgeCandidatePanePlacement, BridgeCandidateStage, BridgeFolderCandidate,
    BridgeImportCandidateHead, BridgeImportListFolds, BridgeImportListOrder,
    BridgeImportListRequest, BridgeImportListView, BridgeMetadataPresentation, BridgePendingFilter,
    BridgePressingFacts, BridgePressingOffers, BridgeRawPressingEdit, BridgeRawReleaseEdit,
    BridgeTriageListLiveState, BridgeTriagePlacement, BridgeTriageReading, BridgeTriageRow,
    BridgeTriageRowStatus, BridgeTriageTab,
};
use bae_gpui_release_editing::{FolderQueues, ReleaseFieldWriter};
use bae_gpui_services::commit_fields::CommitFields;

/// The folders' queues of a window whose tests send no change to a draft.
pub fn folder_queues(commit: CommitFields) -> Rc<FolderQueues> {
    Rc::new(FolderQueues::new(commit, |_| {
        ReleaseFieldWriter::new(|_, _, _| panic!("no change to a draft is sent"))
    }))
}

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

/// The summary of a draft titled `title` of `year`, whose pressing states nothing.
pub fn candidate_summary(title: &str, year: &str) -> BridgeCandidateDraftSummary {
    BridgeCandidateDraftSummary {
        picked_library_status: None,
        metadata_draft: BridgeRawReleaseEdit {
            album_title: title.into(),
            album_year: year.into(),
            pressing: BridgeRawPressingEdit {
                year: String::new(),
                labels: Vec::new(),
                barcodes: Vec::new(),
                facts: BridgePressingFacts {
                    area: None,
                    media: Vec::new(),
                    status: None,
                    packaging: None,
                    discogs_details: Vec::new(),
                },
                media_is_empty: true,
                discogs_details_are_empty: true,
            },
        },
        album_line: BridgeAlbumLine::TitleAlone { title: title.into() },
        pressing_offers: BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() },
        release_lines: None,
        metadata_draft_is_blank: false,
        metadata_provenance: None,
        release_link: None,
        cover: None,
        has_cover_options: true,
        source_audio: None,
        track_count: 0,
        untitled_track_count: 0,
        records: None,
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

/// A row of a folder with no draft.
pub fn folder_row(key: &str) -> BridgeTriageRow {
    BridgeTriageRow {
        candidate_key: key.as_bytes().to_vec(),
        folder_name: "Release".into(),
        watched_folder_path: b"/library".to_vec(),
        actionable: true,
        placement: BridgeTriagePlacement::Pending,
        live: live(None),
        cover: None,
        import_status: None,
        metadata_provenance: None,
        reading: BridgeTriageReading::Unidentified,
    }
}

pub fn live(status: Option<BridgeTriageRowStatus>) -> BridgeTriageListLiveState {
    BridgeTriageListLiveState { identifying: None, offers: Vec::new(), badge: None, status }
}
