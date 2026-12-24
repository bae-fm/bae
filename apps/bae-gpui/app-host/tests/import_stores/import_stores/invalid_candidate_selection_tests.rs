use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCandidateImages, BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeInvalidReason,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeInvalidCandidateQueries, OwedAnswers};
use bae_gpui_services::desktop_subscriptions::InvalidCandidateSelectionObservation;
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

use super::{check_work, deliver};

const PARTS: [&str; 3] = [
    "subscribe_invalid_candidate_head",
    "subscribe_invalid_candidate_files",
    "subscribe_invalid_candidate_images",
];

fn folder(key: &[u8], reason: BridgeInvalidReason) -> BridgeInvalidCandidate {
    BridgeInvalidCandidate {
        candidate_key: key.to_vec(),
        folder_path: key.to_vec(),
        source_folder_name: "Folder".into(),
        watched_folder_path: b"/watch".to_vec(),
        separable: false,
        reason,
        tags: None,
        cover: None,
    }
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settling: Settling,
    work: ViewWorkCounter,
    reads: Arc<FakeInvalidCandidateQueries>,
    pane: Entity<InvalidCandidateSelectionObservation>,
}

impl Test {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let reads = Arc::new(FakeInvalidCandidateQueries::new(line.clone()));
        let pane = cx.new(|_| {
            InvalidCandidateSelectionObservation::new(
                reads.clone(),
                count.clone(),
                |error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settling, work, reads, pane }
    }

    fn select(&self, key: Option<&[u8]>, cx: &mut TestAppContext) {
        self.pane.update(cx, |pane, cx| pane.selection_changed(key.map(<[u8]>::to_vec), cx));
    }

    fn answer_folder(&self, key: &[u8], cx: &TestAppContext) {
        self.reads.head.answer(key.to_vec(), Some(folder(key, BridgeInvalidReason::NoValidAudio)));
        self.reads.images.answer(key.to_vec(), None);
        self.reads.files.answer(key.to_vec(), None);
        self.settle(cx);
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn assert_shown(&self, expected: Option<&[u8]>, cx: &TestAppContext) {
        self.pane.read_with(cx, |pane, cx| {
            assert_eq!(pane.shown(cx).map(|candidate| candidate.key.as_slice()), expected);
        });
    }
}

#[gpui::test]
fn the_reads_follow_the_selection(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = b"folder-a";
    let second = b"folder-b";
    test.select(Some(first), cx);
    test.select(Some(second), cx);
    let calls = test.line.calls();
    for part in PARTS {
        assert_eq!(calls.iter().filter(|call| call.name == part).count(), 1);
        let requests = calls
            .iter()
            .filter(|call| call.name == format!("{part}.set_id"))
            .map(|call| call.arguments.clone())
            .collect::<Vec<_>>();
        assert_eq!(requests, [format!("{first:?}"), format!("{second:?}")]);
    }

    test.select(None, cx);
    test.settle(cx);
    test.assert_shown(None, cx);
    let calls = test.line.calls();
    for part in PARTS {
        assert_eq!(calls.iter().filter(|call| call.name == format!("{part}.cancel")).count(), 1);
    }
    check_work(&test.work);
}

#[gpui::test]
fn a_new_folder_shows_once_all_reads_returned(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = b"folder-a";
    let second = b"folder-b";
    test.select(Some(first), cx);
    test.answer_folder(first, cx);
    test.assert_shown(Some(first), cx);

    test.select(Some(second), cx);
    test.reads
        .head
        .answer(second.to_vec(), Some(folder(second, BridgeInvalidReason::NoValidAudio)));
    deliver(cx, &test.line);
    test.assert_shown(Some(first), cx);

    test.reads.images.answer(second.to_vec(), Some(BridgeCandidateImages { images: Vec::new() }));
    deliver(cx, &test.line);
    test.assert_shown(Some(first), cx);

    test.reads.files.answer(second.to_vec(), None);
    test.settle(cx);
    test.assert_shown(Some(second), cx);
    check_work(&test.work);
}

#[gpui::test]
fn a_later_value_of_one_read_changes_only_its_part(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"folder";
    test.select(Some(key), cx);
    test.answer_folder(key, cx);

    test.reads.files.answer(key.to_vec(), Some(BridgeInvalidCandidateFiles { files: Vec::new() }));
    test.settle(cx);
    test.pane.read_with(cx, |pane, cx| {
        let shown = pane.shown(cx).unwrap();
        assert_eq!(
            shown.head.read(cx).as_ref(),
            Some(&folder(key, BridgeInvalidReason::NoValidAudio))
        );
        assert!(shown.images.read(cx).is_none());
        assert!(shown.files.read(cx).as_ref().unwrap().files.is_empty());
    });
    check_work(&test.work);
}

#[gpui::test]
fn a_folder_that_fails_again_is_drawn_again(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let key = b"folder";
    test.select(Some(key), cx);
    test.answer_folder(key, cx);

    test.reads.head.answer(key.to_vec(), None);
    test.settle(cx);
    test.assert_shown(None, cx);

    let damaged = folder(key, BridgeInvalidReason::DamagedAudio { count: 2 });
    test.reads.head.answer(key.to_vec(), Some(damaged.clone()));
    test.settle(cx);
    test.pane.read_with(cx, |pane, cx| {
        assert_eq!(pane.shown(cx).unwrap().head.read(cx).as_ref(), Some(&damaged));
    });
    check_work(&test.work);
}
