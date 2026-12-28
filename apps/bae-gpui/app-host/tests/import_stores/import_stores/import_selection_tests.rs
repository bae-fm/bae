use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, diagnostics::BugReports, BridgeCandidateAction,
    BridgeCandidateActionGroup, BridgeError, BridgeImportFastValue, BridgeImportFastValueChange,
    BridgeSelectionActionFailure, BridgeSelectionActionProgress, BridgeSelectionOffer,
    BridgeSelectionSummary, RecordingBugReporter,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImportList, FakeImportListFixtures, OwedAnswers};
use bae_gpui_services::import_selection::{ImportSelection, SelectionGesture};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, Modifiers, Task, TestAppContext};

use super::{check_work, deliver};
use crate::{import_fixtures::request, test_strings::english};

const HIDDEN: &[u8] = b"/music/Hidden";
const SHOWN: &[u8] = b"/music/Shown";
const OTHER: &[u8] = b"/music/Other";
const CLICKED: &[u8] = b"/music/Clicked";

fn keys(values: &[&[u8]]) -> BTreeSet<Vec<u8>> {
    values.iter().map(|value| value.to_vec()).collect()
}

/// A range's two ends and the releases core lists between them.
type Range<'a> = (&'a [u8], &'a [u8], &'a [&'a [u8]]);

/// The fixtures whose list answers each range of `answers`.
fn ranges(answers: &[Range<'_>]) -> FakeImportListFixtures {
    let mut fixtures = FakeImportListFixtures::default();
    for (from, to, listed) in answers {
        let listed = listed.iter().map(|key| key.to_vec()).collect();
        fixtures.range.set((request(), from.to_vec(), to.to_vec()), vec![Ok(listed)]);
    }
    fixtures
}

struct Test {
    line: OwedAnswers,
    count: UnansweredCount,
    settled: Settling,
    work: ViewWorkCounter,
    fake: Rc<FakeImportList>,
    selection: Entity<ImportSelection>,
    errors: Rc<RefCell<Vec<BridgeError>>>,
    /// The errors the selection words itself, as the window's alert gets them.
    alerts: Rc<RefCell<Vec<DisplayError>>>,
}

impl Test {
    fn new(cx: &mut TestAppContext, fixtures: FakeImportListFixtures) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settled, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let errors: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
        let report = errors.clone();
        let alerts: Rc<RefCell<Vec<DisplayError>>> = Rc::default();
        let shown = alerts.clone();
        let strings = cx.update(|cx| english().into_entity(cx));
        let fake = FakeImportList::new(line.clone(), fixtures);
        let selection = cx.new(|_| {
            ImportSelection::new(
                fake.calls(),
                count.clone(),
                Rc::new(move |error, _| report.borrow_mut().push(error)),
                strings,
                Rc::new(move |error, _| shown.borrow_mut().push(error)),
                |error| panic!("{error}"),
                BugReports::new(Arc::new(RecordingBugReporter::default())),
            )
        });
        Self { line, count, settled, work, fake, selection, errors, alerts }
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

    fn pick(&self, key: &[u8], gesture: SelectionGesture, cx: &mut TestAppContext) {
        self.selection.update(cx, |selection, cx| selection.pick(key.to_vec(), gesture, cx));
    }

    fn assert_keys(&self, expected: &[&[u8]], cx: &TestAppContext) {
        self.selection.read_with(cx, |selection, _| assert_eq!(selection.keys(), &keys(expected)));
    }

    fn assert_moves_from(&self, expected: &[&[u8]], cx: &TestAppContext) {
        let expected: Vec<_> = expected.iter().map(|key| key.to_vec()).collect();
        self.selection
            .read_with(cx, |selection, _| assert_eq!(selection.keys_to_move_from(), expected));
    }

    fn remove(&self, key: &[u8], cx: &mut TestAppContext) {
        self.selection.update(cx, |selection, cx| selection.remove(&[key.to_vec()], cx));
    }

    fn assert_waiting(&self, command: &str, cx: &TestAppContext) {
        cx.run_until_parked();
        assert!(self.line.snapshot().pending_calls.iter().any(|call| call.name == command));
    }

    fn assert_not_waiting(&self, command: &str, cx: &TestAppContext) {
        cx.run_until_parked();
        assert!(self.line.snapshot().pending_calls.iter().all(|call| call.name != command));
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
    let mut fixtures = ranges(&[(SHOWN, OTHER, &[SHOWN, OTHER])]);
    fixtures.keys.set(request(), vec![Ok(vec![SHOWN.to_vec(), OTHER.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.select(&[HIDDEN], cx);
    test.pick(SHOWN, SelectionGesture::Set { selected: true }, cx);
    test.assert_keys(&[HIDDEN, SHOWN], cx);
    test.pick(OTHER, SelectionGesture::Extend, cx);
    test.settle(cx);
    test.assert_keys(&[HIDDEN, SHOWN, OTHER], cx);

    test.pick(SHOWN, SelectionGesture::Replace, cx);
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
    assert_eq!(test.line.call_count("run_selection_action"), 1);
    assert!(test.line.call_count("selection_action_progress.cancel") > 0);
    test.check();
}

/// Asks `test`'s selection to clear its rows, and answers what the action answers once the test
/// is parked.
fn clear_answering(test: &Test, cx: &mut TestAppContext) -> Option<Vec<Vec<u8>>> {
    let answered = test.selection.update(cx, |selection, cx| {
        selection.run_answering(BridgeCandidateAction::ClearMetadata, Task::ready(Ok(())), cx)
    });
    let answer: Rc<RefCell<Option<Vec<Vec<u8>>>>> = Rc::default();
    let into = answer.clone();
    cx.spawn(async move |_| *into.borrow_mut() = Some(answered.await)).detach();
    cx.run_until_parked();
    answer.take()
}

#[gpui::test]
fn an_action_asked_for_while_one_runs_answers_each_selected_row(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    let chosen = keys(&[OTHER, SHOWN]).into_iter().collect::<Vec<_>>();
    fixtures
        .action
        .set((request(), BridgeCandidateAction::Skip, chosen.clone()), vec![Ok(Vec::new())]);
    let test = Test::on_list(cx, fixtures);
    test.select(&[OTHER, SHOWN], cx);
    test.line.hold("run_selection_action");
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Skip, Task::ready(Ok(())), cx)
    });

    assert_eq!(clear_answering(&test, cx), Some(chosen));

    test.line.release("run_selection_action");
    test.settle(cx);
    test.check();
}

#[gpui::test]
fn an_action_before_a_list_answers_each_selected_row(cx: &mut TestAppContext) {
    let test = Test::new(cx, FakeImportListFixtures::default());
    test.select(&[SHOWN], cx);

    assert_eq!(clear_answering(&test, cx), Some(vec![SHOWN.to_vec()]));

    assert_eq!(test.errors.borrow().len(), 1);
    check_work(&test.work);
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

/// A failed row of an action over `/music/<name>`.
fn failed_row(name: &str, error: BridgeError) -> BridgeSelectionActionFailure {
    let candidate_key = format!("/music/{name}").into_bytes();
    BridgeSelectionActionFailure { candidate_key, name: name.into(), error }
}

/// Runs Import over two selected folders, which core answers with `failures`.
fn import_two(cx: &mut TestAppContext, failures: Vec<BridgeSelectionActionFailure>) -> Test {
    let album = b"/music/Album".to_vec();
    let other = b"/music/Other Album".to_vec();
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.action.set(
        (request(), BridgeCandidateAction::Import, vec![album.clone(), other.clone()]),
        vec![Ok(failures)],
    );
    let test = Test::on_list(cx, fixtures);
    test.select(&[&other, &album], cx);
    test.selection.update(cx, |selection, cx| {
        selection.run(BridgeCandidateAction::Import, Task::ready(Ok(())), cx)
    });
    test.settle(cx);
    test.selection.read_with(cx, |selection, _| assert!(!selection.is_running()));
    test
}

#[gpui::test]
fn failures_name_each_row(cx: &mut TestAppContext) {
    let test = import_two(
        cx,
        vec![
            failed_row("Album", BridgeError::internal("The folder is still being identified")),
            // A cancellation has no words for a person, so its row adds none.
            failed_row("Stopped Album", BridgeError::Cancelled),
            failed_row("Other Album", BridgeError::config("The library has no import folder")),
        ],
    );
    assert_eq!(
        *test.alerts.borrow(),
        [DisplayError {
            detail: Some(
                "The folder is still being identified\n\nThe library has no import folder".into()
            ),
            ..DisplayError::new(
                "Album: Something went wrong.\n\
                 Other Album: Something went wrong with your settings."
                    .into()
            )
        }]
    );
    test.check();
}

#[gpui::test]
fn an_action_with_no_failed_row_shows_no_error(cx: &mut TestAppContext) {
    let test = import_two(cx, Vec::new());
    assert!(test.alerts.borrow().is_empty());
    test.check();
}

#[gpui::test]
fn selection_pane_renders(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    use BridgeCandidateActionGroup::{Folder, Importing, Placement};
    let offer =
        |action, count, enabled, group| BridgeSelectionOffer { action, count, enabled, group };
    let summary = BridgeSelectionSummary {
        count: 2,
        single: None,
        offers: vec![
            offer(BridgeCandidateAction::Import, 1, true, Importing),
            offer(BridgeCandidateAction::Skip, 2, true, Placement),
            offer(BridgeCandidateAction::Combine, 0, false, Importing),
            offer(BridgeCandidateAction::RevealFolder, 2, true, Folder),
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
    test.selection
        .update(cx, |selection, cx| selection.separate(combined.to_vec(), Task::ready(Ok(())), cx));
    test.settle(cx);
    test.assert_keys(&parts, cx);
    test.check();
}

/// A change of view takes a release out of the selection before the pane that shows it turns its
/// button off.
#[gpui::test]
fn separating_a_release_no_longer_selected_calls_nothing(cx: &mut TestAppContext) {
    let combined: &[u8] = b"grouping-new";
    let test = Test::on_list(cx, FakeImportListFixtures::default());
    test.select(&[combined], cx);
    test.remove(combined, cx);
    test.selection
        .update(cx, |selection, cx| selection.separate(combined.to_vec(), Task::ready(Ok(())), cx));
    test.settle(cx);
    assert!(test.line.calls().is_empty());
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
    test.assert_not_waiting("keys", cx);
    test.line.release("keys");
    test.settle(cx);
    test.assert_keys(&[CLICKED], cx);
    test.check();
}

#[gpui::test]
fn click_cancels_range(cx: &mut TestAppContext) {
    let from: &[u8] = b"/music/A";
    let to: &[u8] = b"/music/C";
    let test = Test::on_list(cx, ranges(&[(from, to, &[from, to])]));
    test.select(&[from], cx);
    test.line.hold("keys_between");
    test.pick(to, SelectionGesture::Extend, cx);
    test.assert_waiting("keys_between", cx);

    test.select(&[CLICKED], cx);
    test.assert_not_waiting("keys_between", cx);
    test.line.release("keys_between");
    test.settle(cx);
    test.assert_keys(&[CLICKED], cx);
    test.check();
}

#[gpui::test]
fn range_joins_the_kept_keys(cx: &mut TestAppContext) {
    let from: &[u8] = b"/music/A";
    let to: &[u8] = b"/music/B";
    let test = Test::on_list(cx, ranges(&[(from, to, &[from, to])]));
    test.select(&[CLICKED], cx);
    test.pick(from, SelectionGesture::Set { selected: true }, cx);
    test.pick(to, SelectionGesture::Extend, cx);
    test.settle(cx);
    test.assert_keys(&[CLICKED, from, to], cx);
    test.check();
}

/// A Shift gesture's range replaces the one before it from the same anchor, on the same side of
/// the anchor or the other, and leaves the releases selected otherwise.
#[gpui::test]
fn a_shift_range_replaces_the_one_before(cx: &mut TestAppContext) {
    let [a, b, c, d]: [&[u8]; 4] = [b"/music/A", b"/music/B", b"/music/C", b"/music/D"];
    let test = Test::on_list(cx, ranges(&[(b, d, &[b, c, d]), (b, c, &[b, c]), (b, a, &[a, b])]));
    test.select(&[CLICKED], cx);
    test.pick(b, SelectionGesture::Set { selected: true }, cx);
    let steps: [(&[u8], &[&[u8]]); 3] =
        [(d, &[b, c, d, CLICKED]), (c, &[b, c, CLICKED]), (a, &[a, b, CLICKED])];
    for (to, expected) in steps {
        test.pick(to, SelectionGesture::Extend, cx);
        test.settle(cx);
        test.assert_keys(expected, cx);
    }
    test.check();
}

/// With no release picked before it, a Shift gesture starts its range at its own release.
#[gpui::test]
fn a_shift_gesture_without_an_anchor_adds_its_release(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, ranges(&[(SHOWN, SHOWN, &[SHOWN])]));
    test.select(&[HIDDEN, OTHER], cx);
    test.pick(SHOWN, SelectionGesture::Extend, cx);
    test.settle(cx);
    test.assert_keys(&[HIDDEN, OTHER, SHOWN], cx);
    test.check();
}

/// A Ctrl-click adds its release, or takes it out, and leaves the others.
#[gpui::test]
fn command_click_toggles(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, FakeImportListFixtures::default());
    test.select(&[HIDDEN, SHOWN], cx);
    test.pick(CLICKED, SelectionGesture::Set { selected: true }, cx);
    test.assert_keys(&[HIDDEN, SHOWN, CLICKED], cx);
    test.pick(SHOWN, SelectionGesture::Set { selected: false }, cx);
    test.assert_keys(&[HIDDEN, CLICKED], cx);
    test.check();
}

/// A Ctrl-click that arrives twice from one drawing of the row asks for the same state twice.
#[gpui::test]
fn a_repeated_command_click_keeps_its_state(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, FakeImportListFixtures::default());
    test.select(&[HIDDEN], cx);
    let unselected_row = SelectionGesture::from_press(Modifiers::control(), false);
    test.pick(CLICKED, unselected_row, cx);
    test.pick(CLICKED, unselected_row, cx);
    test.assert_keys(&[HIDDEN, CLICKED], cx);
    test.check();
}

/// A press and a Ctrl-click, selecting or unselecting, each pick the release the arrow keys
/// move from.
#[gpui::test]
fn the_arrows_move_from_the_release_picked_last(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, FakeImportListFixtures::default());
    test.pick(SHOWN, SelectionGesture::Replace, cx);
    test.assert_moves_from(&[SHOWN], cx);
    test.pick(CLICKED, SelectionGesture::Set { selected: true }, cx);
    test.assert_moves_from(&[CLICKED], cx);
    test.pick(SHOWN, SelectionGesture::Set { selected: false }, cx);
    test.assert_keys(&[CLICKED], cx);
    test.assert_moves_from(&[SHOWN], cx);
    test.select(&[OTHER], cx);
    test.assert_moves_from(&[OTHER], cx);
    test.check();
}

#[gpui::test]
fn a_shift_gesture_moves_to_its_release_before_its_range_is_read(cx: &mut TestAppContext) {
    let test = Test::on_list(cx, ranges(&[(SHOWN, OTHER, &[SHOWN, OTHER])]));
    test.select(&[SHOWN], cx);
    test.line.hold("keys_between");
    test.pick(OTHER, SelectionGesture::Extend, cx);
    test.assert_waiting("keys_between", cx);
    test.assert_moves_from(&[OTHER], cx);
    test.line.release("keys_between");
    test.settle(cx);
    test.assert_moves_from(&[OTHER], cx);
    test.check();
}

/// With no release picked, the arrow keys move from the selected ones.
#[gpui::test]
fn selecting_several_releases_at_once_picks_none(cx: &mut TestAppContext) {
    let mut fixtures = FakeImportListFixtures::default();
    fixtures.keys.set(request(), vec![Ok(vec![SHOWN.to_vec(), OTHER.to_vec()])]);
    let test = Test::on_list(cx, fixtures);
    test.pick(CLICKED, SelectionGesture::Replace, cx);
    test.selection.update(cx, ImportSelection::select_all);
    test.settle(cx);
    test.assert_moves_from(&[OTHER, SHOWN], cx);

    test.pick(CLICKED, SelectionGesture::Replace, cx);
    test.select(&[SHOWN, HIDDEN], cx);
    test.assert_moves_from(&[HIDDEN, SHOWN], cx);

    test.pick(CLICKED, SelectionGesture::Replace, cx);
    test.select(&[], cx);
    test.assert_moves_from(&[], cx);
    test.check();
}

/// A selection of [`HIDDEN`] and the range a Shift gesture selected from [`SHOWN`] to
/// [`OTHER`].
fn shift_picked(cx: &mut TestAppContext) -> Test {
    let answers = [(SHOWN, OTHER, &[SHOWN, OTHER][..]), (CLICKED, CLICKED, &[CLICKED][..])];
    let test = Test::on_list(cx, ranges(&answers));
    test.select(&[HIDDEN], cx);
    test.pick(SHOWN, SelectionGesture::Set { selected: true }, cx);
    test.pick(OTHER, SelectionGesture::Extend, cx);
    test.settle(cx);
    test
}

/// A change of view that hides the release picked last leaves the arrow keys on it: core finds
/// that the list doesn't show it.
#[gpui::test]
fn hiding_the_release_picked_last_keeps_it_for_the_arrows(cx: &mut TestAppContext) {
    let test = shift_picked(cx);
    test.remove(OTHER, cx);
    test.assert_keys(&[HIDDEN, SHOWN], cx);
    test.assert_moves_from(&[OTHER], cx);
    test.check();
}

/// With the release picked without Shift hidden, a Shift gesture selects its own release alone.
#[gpui::test]
fn a_view_change_keeps_the_release_picked_last(cx: &mut TestAppContext) {
    let test = shift_picked(cx);
    test.remove(SHOWN, cx);
    test.assert_moves_from(&[OTHER], cx);
    test.pick(CLICKED, SelectionGesture::Extend, cx);
    test.settle(cx);
    test.assert_keys(&[HIDDEN, OTHER, CLICKED], cx);
    test.check();
}

mod modifiers_name_the_gesture {
    use super::*;

    #[test]
    fn a_plain_press_selects_the_row_alone() {
        let gesture = SelectionGesture::from_press(Modifiers::default(), false);
        assert_eq!(gesture, SelectionGesture::Replace);
    }

    #[test]
    fn a_control_press_on_an_unselected_row_selects_it() {
        let gesture = SelectionGesture::from_press(Modifiers::control(), false);
        assert_eq!(gesture, SelectionGesture::Set { selected: true });
    }

    #[test]
    fn a_control_press_on_a_selected_row_unselects_it() {
        let gesture = SelectionGesture::from_press(Modifiers::control(), true);
        assert_eq!(gesture, SelectionGesture::Set { selected: false });
    }

    #[test]
    fn a_shift_press_extends_the_selection() {
        let gesture = SelectionGesture::from_press(Modifiers::shift(), true);
        assert_eq!(gesture, SelectionGesture::Extend);
    }

    #[test]
    fn control_outranks_shift() {
        let gesture = SelectionGesture::from_press(Modifiers::control_shift(), false);
        assert_eq!(gesture, SelectionGesture::Set { selected: true });
    }
}
