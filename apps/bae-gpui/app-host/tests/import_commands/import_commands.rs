mod import_candidate_combine_action_tests;
mod import_candidate_commands_tests;
mod import_metadata_source_tests;
mod import_store_tests;

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeImportCandidateHead, BridgeMetadataPresentation};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakeImportCandidateQueries, OwedAnswers};
use bae_gpui_services::{
    candidate_pane_state::CandidatePaneState,
    commit_fields::{CommitFields, FieldNotStored},
    desktop_subscriptions::ImportSelectionObservation,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use crate::import_fixtures::candidate_head;

const KEY: &[u8] = b"candidate";
const AUDIO: &str = "audio";

/// A commit that records `end_editing` on `line`, and answers `stored` once the line answers it.
fn commit_fields(line: &OwedAnswers, stored: Result<(), FieldNotStored>) -> CommitFields {
    let line = line.clone();
    Rc::new(move |cx| {
        let line = line.clone();
        let (answered, answer) = async_channel::bounded::<()>(1);
        // As a field's write does, the call goes on when the caller drops the commit's answer.
        cx.spawn(async move |_| {
            line.call("end_editing", "", || Ok(())).await.expect("the commit ends");
            answered.close();
        })
        .detach();
        cx.spawn(async move |_| {
            assert!(answer.recv().await.is_err(), "the channel closes with nothing sent");
            stored
        })
    })
}

/// The names of the commands sent on `line`, without the reads' and the progress feed's.
fn commands_sent(line: &OwedAnswers) -> Vec<String> {
    line.calls()
        .into_iter()
        .map(|call| call.name)
        .filter(|name| {
            !name.starts_with("subscribe_") && !name.starts_with("selection_action_progress")
        })
        .collect()
}

/// The head of the candidate at [`KEY`], whose pane core opens on `opens_on`.
fn head(opens_on: BridgeMetadataPresentation) -> BridgeImportCandidateHead {
    candidate_head(KEY, AUDIO, opens_on)
}

/// The candidate pane over the fake core.
struct Pane {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    reads: Arc<FakeImportCandidateQueries>,
    pane: Entity<ImportSelectionObservation>,
}

impl Pane {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let reads = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let pane = cx.new(|_| {
            ImportSelectionObservation::new(
                reads.clone(),
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settling, reads, pane }
    }

    /// The pane showing the candidate at [`KEY`], which core opens on the draft.
    fn showing(cx: &mut TestAppContext) -> Self {
        let pane = Self::new(cx);
        pane.select(Some(KEY), cx);
        pane.answer(KEY, head(BridgeMetadataPresentation::Draft), cx);
        pane
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| pane.selection_changed(key.map(<[u8]>::to_vec), cx));
        cx.run_until_parked();
    }

    /// Answers each read of the pane's candidate at `key`, whose head is `head`.
    fn answer(&self, key: &[u8], head: BridgeImportCandidateHead, cx: &mut TestAppContext) {
        let key = key.to_vec();
        self.reads.head.answer(key.clone(), Some(head));
        self.reads.summary.answer(key.clone(), None);
        self.reads.album_artists.answer(key.clone(), None);
        self.reads.tracks.answer(key.clone(), None);
        self.reads.files.answer(key.clone(), None);
        self.reads.images.answer(key.clone(), None);
        self.reads.filed_album.answer(key.clone(), None);
        self.reads.left_out.answer(key, None);
        self.settle(cx);
    }

    fn state(&self, cx: &TestAppContext) -> Entity<CandidatePaneState> {
        self.pane.read_with(cx, |pane, _| pane.state().expect("the pane shows a candidate").clone())
    }

    /// Where the pane stands: where the person moved it, else where the head it shows opens it.
    fn presentation(&self, cx: &TestAppContext) -> BridgeMetadataPresentation {
        let state = self.state(cx);
        self.pane.read_with(cx, |pane, cx| {
            let shown = pane.shown(cx).expect("the pane shows a candidate");
            let opens_on = match &shown.head.read(cx).as_ref().unwrap().stage {
                bae_gpui_bae_kit::BridgeCandidateStage::Drafting { opens_on, .. } => *opens_on,
                stage => panic!("the candidate is not being drafted: {stage:?}"),
            };
            state.read(cx).presentation(Some(opens_on))
        })
    }
}
