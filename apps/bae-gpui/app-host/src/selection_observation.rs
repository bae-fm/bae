//! The pane's reads of the selected import candidate, over a fake core, that the import
//! stores' and catalog's tests share.

use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeImportCandidateHead, BridgeMetadataPresentation};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImportCandidateQueries, OwedAnswers};
use bae_gpui_services::desktop_subscriptions::ImportSelectionObservation;
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use crate::import_fixtures::candidate_head;
pub const PARTS: [&str; 8] = [
    "subscribe_import_candidate_head",
    "subscribe_import_candidate_summary",
    "subscribe_import_candidate_album_artists",
    "subscribe_import_candidate_tracks",
    "subscribe_import_candidate_files",
    "subscribe_import_candidate_images",
    "subscribe_import_candidate_filed_album",
    "subscribe_import_candidate_left_out",
];

pub fn head(key: &[u8]) -> BridgeImportCandidateHead {
    candidate_head(key, "audio", BridgeMetadataPresentation::Draft)
}

pub struct Test {
    pub line: OwedAnswers,
    pub count: UnansweredCount,
    settling: Settling,
    pub work: ViewWorkCounter,
    pub reads: Arc<FakeImportCandidateQueries>,
    pub pane: Entity<ImportSelectionObservation>,
}

impl Test {
    pub fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let reads = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let pane = cx.new(|_| {
            ImportSelectionObservation::new(
                reads.clone(),
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settling, work, reads, pane }
    }

    pub fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| pane.selection_changed(key.map(<[u8]>::to_vec), cx));
    }

    pub fn answer_before_left_out(&self, key: &[u8]) {
        self.reads.tracks.answer(key.to_vec(), None);
        self.reads.summary.answer(key.to_vec(), None);
        self.reads.head.answer(key.to_vec(), Some(head(key)));
        self.reads.filed_album.answer(key.to_vec(), None);
        self.reads.images.answer(key.to_vec(), None);
        self.reads.album_artists.answer(key.to_vec(), None);
        self.reads.files.answer(key.to_vec(), None);
    }

    pub fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    pub fn assert_shown(&self, expected: Option<&[u8]>, cx: &TestAppContext) {
        self.pane.read_with(cx, |pane, cx| {
            assert_eq!(pane.shown(cx).map(|candidate| candidate.key.as_slice()), expected);
        });
    }

    pub fn assert_requests(&self, keys: &[&[u8]]) {
        let calls = self.line.calls();
        for part in PARTS {
            assert_eq!(calls.iter().filter(|call| call.name == part).count(), 1, "{part}");
            let requests = calls
                .iter()
                .filter(|call| call.name == format!("{part}.set_id"))
                .map(|call| call.arguments.clone())
                .collect::<Vec<_>>();
            assert_eq!(requests, keys.iter().map(|key| format!("{key:?}")).collect::<Vec<_>>());
        }
    }
}
