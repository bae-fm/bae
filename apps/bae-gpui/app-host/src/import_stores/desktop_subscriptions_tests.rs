use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeCandidateImages, BridgeCandidateLiveState, BridgeCandidatePanePlacement,
    BridgeCandidateStage, BridgeFolderCandidate, BridgeImportCandidateHead, BridgeLeftOutAudio,
    BridgeMetadataPresentation, BridgeSelectionSummary, BridgeSingleSelection,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeImportCandidateQueries, FakeImportCommands, FakeImportList, FakeImportListFixtures,
    FakeInvalidCandidateQueries, OwedAnswers,
};
use bae_gpui_services::{
    candidate_picks::CandidatePicks,
    import_panes::{
        follow_picks, follow_selected_row, ImportSelectionObservation,
        InvalidCandidateSelectionObservation,
    },
    import_selection::ImportSelection,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use super::{check_work, deliver};

const PARTS: [&str; 8] = [
    "subscribe_import_candidate_head",
    "subscribe_import_candidate_summary",
    "subscribe_import_candidate_album_artists",
    "subscribe_import_candidate_tracks",
    "subscribe_import_candidate_files",
    "subscribe_import_candidate_images",
    "subscribe_import_candidate_filed_album",
    "subscribe_import_candidate_left_out",
];

fn head(key: &[u8]) -> BridgeImportCandidateHead {
    BridgeImportCandidateHead {
        candidate: BridgeFolderCandidate {
            parts: Vec::new(),
            candidate_key: key.to_vec(),
            folder_path: key.to_vec(),
            source_folder_name: "Folder".into(),
            watched_folder_path: b"/watch".to_vec(),
            file_metadata_identity: "audio".into(),
            skipped: false,
        },
        part_count: 0,
        actionable: true,
        placement: BridgeCandidatePanePlacement::Pending { folder_check: None },
        live: BridgeCandidateLiveState { import: None, offers: Vec::new(), needs_you: None },
        import_status: None,
        stage: BridgeCandidateStage::Drafting {
            failure: None,
            pane_failure: None,
            opens_on: BridgeMetadataPresentation::Draft,
        },
    }
}

fn summary(single: Option<&[u8]>) -> BridgeSelectionSummary {
    BridgeSelectionSummary {
        count: single.iter().len() as u64,
        single: single.map(|key| BridgeSingleSelection::Candidate { key: key.to_vec() }),
        offers: Vec::new(),
    }
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
    reads: Arc<FakeImportCandidateQueries>,
    pane: Entity<ImportSelectionObservation>,
}

impl Test {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let reads = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let pane = cx.new(|_| {
            ImportSelectionObservation::new(
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settling, work, reads, pane }
    }

    fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| {
            pane.selection_changed(&*self.reads, key.map(<[u8]>::to_vec), cx)
        });
    }

    fn answer_before_left_out(&self, key: &[u8]) {
        self.reads.tracks.answer(key.to_vec(), None);
        self.reads.summary.answer(key.to_vec(), None);
        self.reads.head.answer(key.to_vec(), Some(head(key)));
        self.reads.filed_album.answer(key.to_vec(), None);
        self.reads.images.answer(key.to_vec(), None);
        self.reads.album_artists.answer(key.to_vec(), None);
        self.reads.files.answer(key.to_vec(), None);
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn assert_shown(&self, expected: Option<&[u8]>, cx: &TestAppContext) {
        self.pane.read_with(cx, |pane, cx| {
            assert_eq!(pane.shown(cx).map(|candidate| candidate.key.as_slice()), expected);
        });
    }

    fn assert_requests(&self, keys: &[&[u8]]) {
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

#[gpui::test]
fn a_new_candidate_shows_once_all_reads_returned(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = b"candidate-a";
    let second = b"candidate-b";

    test.select(Some(first), cx);
    test.answer_before_left_out(first);
    test.reads.left_out.answer(first.to_vec(), None);
    test.settle(cx);
    test.assert_shown(Some(first), cx);

    test.select(Some(second), cx);
    test.reads.head.answer(second.to_vec(), Some(head(second)));
    deliver(cx, &test.line);
    test.assert_shown(Some(first), cx);

    test.reads.left_out.answer(
        first.to_vec(),
        Some(BridgeLeftOutAudio { file_count: 1, files: vec!["Old.flac".into()] }),
    );
    deliver(cx, &test.line);
    test.answer_before_left_out(second);
    for _ in 0..7 {
        deliver(cx, &test.line);
    }
    test.assert_shown(Some(first), cx);
    assert_eq!(test.count.value(), 1);

    test.reads.left_out.answer(second.to_vec(), None);
    test.settle(cx);
    test.assert_shown(Some(second), cx);
    test.assert_requests(&[first, second]);
    check_work(&test.work);
}

#[gpui::test]
fn a_later_value_of_one_read_changes_only_its_part(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    let (head, images) = test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        (shown.head.clone(), shown.images.clone())
    });
    let changes = std::rc::Rc::new(std::cell::Cell::new(0));
    let _watch = cx.update(|cx| {
        let changes = changes.clone();
        cx.observe(&head, move |_, _| changes.set(changes.get() + 1))
    });

    test.reads.images.answer(key.to_vec(), Some(BridgeCandidateImages { images: Vec::new() }));
    test.settle(cx);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        assert_eq!(shown.head, head);
        assert_eq!(shown.images, images);
        assert!(shown.images.read(cx).as_ref().unwrap().images.is_empty());
        assert!(shown.left_out.read(cx).is_none());
    });
    assert_eq!(changes.get(), 0);
    check_work(&test.work);
}

#[gpui::test]
fn the_reads_follow_the_single_selection(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = b"candidate-a".to_vec();
    let second = b"candidate-b".to_vec();
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.selection.set(Vec::new(), vec![Ok(summary(None))]);
    fixtures.selection.set(vec![first.clone()], vec![Ok(summary(Some(&first)))]);
    fixtures.selection.set(vec![second.clone()], vec![Ok(summary(Some(&second)))]);
    let list = FakeImportList::new(test.line.clone(), fixtures);
    let selection = cx.new(|_| {
        ImportSelection::new(
            Rc::new(list.handle()),
            test.count.clone(),
            Rc::new(|error, _| panic!("{error}")),
            |error| panic!("{error}"),
        )
    });
    let invalid = cx.new(|_| {
        InvalidCandidateSelectionObservation::new(
            test.count.clone(),
            |error, _| panic!("{error}"),
            |error| panic!("{error}"),
        )
    });
    let _following = cx.update(|cx| {
        follow_selected_row(
            &selection,
            test.reads.clone(),
            Arc::new(FakeInvalidCandidateQueries::new(test.line.clone())),
            test.pane.clone(),
            invalid,
            cx,
        )
    });
    selection.update(cx, |selection, cx| selection.open(cx).unwrap());
    deliver(cx, &test.line);
    for key in [&first, &second] {
        selection.update(cx, |selection, cx| selection.select_only([key.clone()].into(), cx));
        deliver(cx, &test.line);
    }
    test.assert_requests(&[&first, &second]);

    selection.update(cx, |selection, cx| selection.select_only(Default::default(), cx));
    test.settle(cx);
    test.assert_shown(None, cx);
    let calls = test.line.calls();
    for part in PARTS {
        assert_eq!(calls.iter().filter(|call| call.name == format!("{part}.cancel")).count(), 1);
    }
    check_work(&test.work);
}

#[gpui::test]
fn the_same_selection_again_keeps_the_pane(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);

    test.select(Some(key), cx);
    test.assert_shown(Some(key), cx);
    test.assert_requests(&[key]);
    check_work(&test.work);
}

#[gpui::test]
fn a_gone_folder_cancels_the_pick(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"candidate";
    let commands = FakeImportCommands::new(test.line.clone());
    let handle = Rc::new(commands.candidates());
    let picks = cx.new(|cx| {
        CandidatePicks::new(
            handle,
            cx.new(|_| crate::test_strings::english()),
            test.count.clone(),
            Rc::new(|error, _| panic!("{error}")),
            |error| panic!("{error}"),
        )
    });
    let _following = cx.update(|cx| follow_picks(&picks, &test.pane, cx));
    test.line.hold("select_candidate_release");
    test.select(Some(key), cx);
    test.answer_before_left_out(key);
    test.reads.left_out.answer(key.to_vec(), None);
    test.settle(cx);
    picks.update(cx, |picks, cx| {
        picks.pick(key.to_vec(), "audio".into(), super::pressing_link(), cx);
    });
    test.settle(cx);
    assert!(picks.read_with(cx, |picks, _| picks.is_applying(key)));

    test.reads.head.answer(key.to_vec(), None);
    test.settle(cx);

    assert!(!picks.read_with(cx, |picks, _| picks.is_applying(key)));
}
