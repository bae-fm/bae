use std::{cell::RefCell, collections::BTreeSet, rc::Rc};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeError, BridgeImportFastValue, BridgeImportFastValueChange,
    BridgeImportListFolds, BridgeImportListOrder, BridgeImportListRequest, BridgeImportListView,
    BridgePendingFilter, BridgeSelectionActionFailure, BridgeSelectionActionProgress,
    BridgeSelectionOffer, BridgeSelectionSummary, BridgeTriageTab,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImportList, FakeImportListFixtures, OwedAnswers};
use bae_gpui_services::{
    import_list_selection_request::{SelectionAnswer, SelectionEdit, SelectionRun},
    import_selection::ImportSelection,
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, Task, TestAppContext};

use super::{check_work, deliver};

const HIDDEN: &[u8] = b"/music/Hidden";
const SHOWN: &[u8] = b"/music/Shown";
const OTHER: &[u8] = b"/music/Other";
const CLICKED: &[u8] = b"/music/Clicked";

pub(crate) fn request() -> BridgeImportListRequest {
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

fn keys(values: &[&[u8]]) -> BTreeSet<Vec<u8>> {
    values.iter().map(|value| value.to_vec()).collect()
}

fn range(from: &[u8], to: &[u8]) -> SelectionRun {
    SelectionRun { from: from.to_vec(), to: to.to_vec() }
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settled: Settling,
    work: ViewWorkCounter,
    fake: Rc<FakeImportList>,
    selection: Entity<ImportSelection>,
    errors: Rc<RefCell<Vec<BridgeError>>>,
}

impl Test {
    fn new(cx: &mut TestAppContext, fixtures: FakeImportListFixtures) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settled, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let errors: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let report = errors.clone();
        let fake = FakeImportList::new(line.clone(), fixtures);
        let selection = cx.new(|_| {
            ImportSelection::new(
                Rc::new(fake.handle()),
                count.clone(),
                Rc::new(move |error, _| report.borrow_mut().push(error)),
                |error| panic!("{error}"),
            )
        });
        Self { line, count, settled, work, fake, selection, errors }
    }

    fn on_list(cx: &mut TestAppContext, fixtures: FakeImportListFixtures) -> Self {
        let test = Self::new(cx, fixtures);
        test.selection.update(cx, |selection, _| selection.show_request(request()));
        test
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settled.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
    }

    fn select(&self, values: &[&[u8]], cx: &mut TestAppContext) {
        self.selection.update(cx, |selection, cx| selection.select_only(keys(values), cx));
    }

    fn adjust(
        &self,
        add: &[&[u8]],
        remove: &[&[u8]],
        range: Option<SelectionRun>,
        cx: &mut TestAppContext,
    ) {
        let edit = SelectionEdit::Adjust { add: keys(add), remove: keys(remove), range };
        self.selection.update(cx, |selection, cx| {
            selection.apply(SelectionAnswer::Change { edit, anchor: None }, cx)
        });
    }

    fn assert_keys(&self, expected: &[&[u8]], cx: &TestAppContext) {
        self.selection.read_with(cx, |selection, _| assert_eq!(selection.keys(), &keys(expected)));
    }

    fn assert_waiting(&self, command: &str, cx: &TestAppContext) {
        cx.run_until_parked();
        assert!(self.line.snapshot().pending_calls.iter().any(|call| call.name == command));
    }

    fn check(&self) {
        assert!(self.errors.borrow().is_empty());
        check_work(&self.work);
    }
}

#[gpui::test]
fn acting_before_a_list_fails(cx: &mut TestAppContext) {
    let test = Test::new(cx, FakeImportListFixtures::default());
    test.selection.update(cx, |selection, cx| {
        selection.select_all(cx);
        assert!(selection.source_folders().is_err());
        selection.run(BridgeCandidateAction::Skip, Task::ready(Ok(())), cx);
    });
    test.settle(cx);
    assert_eq!(test.errors.borrow().len(), 2);
    assert!(test.line.calls().is_empty());
    check_work(&test.work);
}

#[gpui::test]
fn replacing_gestures_let_go_of_hidden_keys(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.range.set(
        (request(), SHOWN.to_vec(), OTHER.to_vec()),
        vec![Ok(vec![SHOWN.to_vec(), OTHER.to_vec()])],
    );
    fixtures.keys.set(request(), vec![Ok(vec![SHOWN.to_vec(), OTHER.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.select(&[HIDDEN], cx);
    test.adjust(&[SHOWN], &[], None, cx);
    test.assert_keys(&[HIDDEN, SHOWN], cx);
    test.adjust(&[], &[SHOWN], None, cx);
    test.assert_keys(&[HIDDEN], cx);
    test.adjust(&[], &[], Some(range(SHOWN, OTHER)), cx);
    test.settle(cx);
    test.assert_keys(&[HIDDEN, SHOWN, OTHER], cx);

    test.select(&[SHOWN], cx);
    test.assert_keys(&[SHOWN], cx);
    test.select(&[HIDDEN], cx);
    test.selection.update(cx, |selection, cx| selection.select_all(cx));
    test.settle(cx);
    test.assert_keys(&[SHOWN, OTHER], cx);
    test.check();
}

#[gpui::test]
fn cancel_running_action(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.action.set((request(), BridgeCandidateAction::Skip, Vec::new()), vec![Ok(Vec::new())]);
    let test = Test::on_list(cx, fixtures);
    test.line.hold("run_selection_action");
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Skip, Task::ready(Ok(())), cx)
    });
    test.assert_waiting("run_selection_action", cx);
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Skip, Task::ready(Ok(())), cx)
    });
    let source = test.fake.progress().unwrap();
    source.owe(Ok(vec![progress_change()]));
    test.selection.update(cx, ImportSelection::cancel_action);
    test.line.release("run_selection_action");
    test.settle(cx);
    assert!(!test.selection.read_with(cx, |selection, _| selection.is_running()));
    let calls = test.line.calls();
    assert_eq!(calls.iter().filter(|call| call.name == "run_selection_action").count(), 1);
    assert!(calls.iter().any(|call| call.name == "selection_action_progress.cancel"));
    test.check();
}

fn progress_change() -> BridgeImportFastValueChange {
    BridgeImportFastValueChange {
        key: Vec::new(),
        value: Some(BridgeImportFastValue::SelectionActionProgress {
            progress: BridgeSelectionActionProgress {
                completed: 1,
                total: 3,
                fraction: Some(1.0 / 3.0),
            },
        }),
    }
}

#[gpui::test]
fn progress_follows_core(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.action.set((request(), BridgeCandidateAction::Skip, Vec::new()), vec![Ok(Vec::new())]);
    let test = Test::on_list(cx, fixtures);
    test.line.hold("run_selection_action");
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Skip, Task::ready(Ok(())), cx)
    });
    test.assert_waiting("run_selection_action", cx);
    let progress = test.selection.read_with(cx, |selection, _| {
        let running = selection.running().unwrap();
        assert_eq!(running.action, BridgeCandidateAction::Skip);
        running.progress.clone()
    });
    let shown = Rc::new(RefCell::new(Vec::new()));
    let (current, _following) = cx.update(|_| {
        let shown = shown.clone();
        progress.only().follow(move |value, _| shown.borrow_mut().push(value.copied()))
    });
    assert!(current.is_none());
    test.fake.progress().unwrap().owe(Ok(vec![progress_change()]));
    deliver(cx, &test.line);
    assert_eq!(
        *shown.borrow(),
        [Some(BridgeSelectionActionProgress { completed: 1, total: 3, fraction: Some(1.0 / 3.0) })]
    );
    test.line.release("run_selection_action");
    test.settle(cx);
    test.selection.read_with(cx, |selection, _| {
        assert!(selection.running().is_none());
        assert!(!selection.is_running());
    });
    test.check();
}

#[gpui::test]
fn failures_name_each_row(cx: &mut TestAppContext) {
    let album = b"/music/Album".to_vec();
    let other = b"/music/Other Album".to_vec();
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.action.set(
        (request(), BridgeCandidateAction::Import, vec![album.clone(), other.clone()]),
        vec![Ok(vec![
            BridgeSelectionActionFailure {
                candidate_key: album.clone(),
                name: "Album".into(),
                error: BridgeError::internal("The folder is still being identified"),
            },
            BridgeSelectionActionFailure {
                candidate_key: other.clone(),
                name: "Other Album".into(),
                error: BridgeError::internal("The folder is still being identified"),
            },
        ])],
    );
    let test = Test::on_list(cx, fixtures);
    test.select(&[&other, &album], cx);
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Import, Task::ready(Ok(())), cx)
    });
    test.settle(cx);
    test.selection.read_with(cx, |selection, _| {
        let failures = selection.failures();
        assert_eq!(
            failures.iter().map(|failure| failure.name.as_str()).collect::<Vec<_>>(),
            ["Album", "Other Album"]
        );
        assert_eq!(
            failures.iter().map(|failure| &failure.candidate_key).collect::<Vec<_>>(),
            [&album, &other]
        );
        assert!(!selection.is_running());
    });
    test.check();
}

#[gpui::test]
fn selection_pane_renders(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    let offer = |action, count, enabled| BridgeSelectionOffer { action, count, enabled };
    let summary = BridgeSelectionSummary {
        count: 2,
        single: None,
        offers: vec![
            offer(BridgeCandidateAction::Import, 1, true),
            offer(BridgeCandidateAction::Skip, 2, true),
            offer(BridgeCandidateAction::Combine, 0, false),
            offer(BridgeCandidateAction::RevealFolder, 2, true),
        ],
    };
    fixtures.selection.set(vec![OTHER.to_vec(), SHOWN.to_vec()], vec![Ok(summary.clone())]);
    let test = Test::on_list(cx, fixtures);
    test.select(&[SHOWN, OTHER], cx);
    test.selection.update(cx, |selection, cx| selection.open(cx).unwrap());
    test.settle(cx);
    test.selection.read_with(cx, |selection, _| assert_eq!(selection.summary(), Some(&summary)));
    test.check();
}

#[gpui::test]
fn combining_selects_the_release(cx: &mut TestAppContext) {
    let parts = [b"/music/Box/1".as_slice(), b"/music/Box/2".as_slice()];
    let combined = b"grouping-new";
    let mut fixtures = FakeImportListFixtures::default();
    fixtures
        .combine
        .set((request(), keys(&parts).into_iter().collect()), vec![Ok(combined.to_vec())]);
    let test = Test::on_list(cx, fixtures);
    test.select(&parts, cx);
    test.selection
        .update(cx, |selection, cx| selection.combine(Task::ready(Ok(())), |_, _| {}, cx));
    test.settle(cx);
    test.assert_keys(&[combined], cx);
    test.check();
}

#[gpui::test]
fn separating_selects_the_releases(cx: &mut TestAppContext) {
    let parts = [b"/music/Box/1".as_slice(), b"/music/Box/2".as_slice()];
    let combined = b"grouping-new";
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.separate.set(
        (request(), vec![combined.to_vec()]),
        vec![Ok(parts.iter().map(|part| part.to_vec()).collect())],
    );
    let test = Test::on_list(cx, fixtures);
    test.select(&[combined], cx);
    test.selection.update(cx, |selection, cx| selection.separate(Task::ready(Ok(())), cx));
    test.settle(cx);
    test.assert_keys(&parts, cx);
    test.check();
}

#[gpui::test]
fn click_cancels_select_all(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.keys.set(request(), vec![Ok(vec![SHOWN.to_vec(), OTHER.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.line.hold("keys");
    test.selection.update(cx, ImportSelection::select_all);
    test.assert_waiting("keys", cx);

    test.select(&[CLICKED], cx);
    test.line.release("keys");
    test.settle(cx);
    test.assert_keys(&[CLICKED], cx);
    test.check();
}

#[gpui::test]
fn click_cancels_range(cx: &mut TestAppContext) {
    let from = b"/music/A";
    let to = b"/music/C";
    let mut fixtures = FakeImportListFixtures::default();
    fixtures
        .range
        .set((request(), from.to_vec(), to.to_vec()), vec![Ok(vec![from.to_vec(), to.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.line.hold("keys_between");
    test.adjust(&[from, to], &[], Some(range(from, to)), cx);
    test.assert_keys(&[from, to], cx);
    test.assert_waiting("keys_between", cx);

    test.select(&[CLICKED], cx);
    test.line.release("keys_between");
    test.settle(cx);
    test.assert_keys(&[CLICKED], cx);
    test.check();
}

#[gpui::test]
fn range_joins_the_kept_keys(cx: &mut TestAppContext) {
    let from = b"/music/A";
    let to = b"/music/B";
    let mut fixtures = FakeImportListFixtures::default();
    fixtures
        .range
        .set((request(), from.to_vec(), to.to_vec()), vec![Ok(vec![from.to_vec(), to.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.select(&[CLICKED], cx);
    test.adjust(&[from], &[], Some(range(from, to)), cx);
    test.settle(cx);
    test.assert_keys(&[CLICKED, from, to], cx);
    test.check();
}

#[gpui::test]
fn adjust_keeps_the_other_keys(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, FakeImportListFixtures::default());
    test.select(&[HIDDEN, SHOWN], cx);
    test.adjust(&[CLICKED], &[SHOWN], None, cx);
    test.assert_keys(&[HIDDEN, CLICKED], cx);
    test.select(&[SHOWN], cx);
    test.assert_keys(&[SHOWN], cx);
    test.check();
}
