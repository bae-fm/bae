use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeFolderReleaseDecisionKey, BridgeImportListCount,
    BridgeImportListFolds, BridgeImportListItem, BridgeImportListOpening, BridgeImportListOrder,
    BridgeImportListRequest, BridgeImportListReveal, BridgeImportListViewChange,
    BridgeImportQueueSummary, BridgeInvalidCandidate, BridgeInvalidReason, BridgeNarrowedCount,
    BridgePendingFilter, BridgeSelectionSummary, BridgeTriageTab, BridgeTriageTabCounts,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::ImportListCalls;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeImportList, FakeImportListFixtures, FakeImportListPage, OwedAnswers};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    import_list_slot::{ImportListPlace, ImportListScroll, ImportListSlot, ImportRows},
    import_selection::ImportSelection,
    import_store::ImportStore,
    ui_store::{ImportFilters, UiStore},
    user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use gpui::{px, AppContext, Entity, TestAppContext};

use super::{check_work, deliver};
use crate::import_fixtures::request;

pub(super) fn row(offset: usize) -> BridgeImportListItem {
    let name = format!("folder-{offset}");
    BridgeImportListItem::Invalid {
        stable_key: name.clone(),
        invalid_candidate: BridgeInvalidCandidate {
            candidate_key: name.as_bytes().to_vec(),
            folder_path: name.as_bytes().to_vec(),
            source_folder_name: name,
            watched_folder_path: b"/music".to_vec(),
            separable: false,
            reason: BridgeInvalidReason::NoValidAudio,
            tags: None,
            cover: None,
        },
    }
}

pub(super) fn page() -> FakeImportListPage {
    FakeImportListPage {
        rows: (0..80).map(row).collect(),
        count: BridgeImportListCount {
            rows: 80,
            narrowed: None,
            tabs: BridgeTriageTabCounts { pending: 80, done: 80, skipped: 0 },
        },
    }
}

pub(super) fn fixtures() -> FakeImportListFixtures {
    let mut fixtures = FakeImportListFixtures {
        summary: Some(BridgeImportQueueSummary { has_watched_folders: true, has_groups: false }),
        filters: Some(Vec::new()),
        ..Default::default()
    };
    fixtures.pages.set(request(), vec![Ok(page())]);
    fixtures.selection.set(
        Vec::new(),
        vec![Ok(BridgeSelectionSummary { count: 0, single: None, offers: Vec::new() })],
    );
    fixtures
}

/// The errors the slot reports.
type Reports = Rc<RefCell<Vec<BridgeError>>>;

pub(super) struct Slot {
    pub(super) slot: Entity<ImportListSlot>,
    rows: Entity<ImportRows>,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
}

/// An import list slot over `handle`, in the order that `preferences` hold.
fn open_slot(
    handle: &Rc<dyn ImportListCalls>,
    preferences: &BrowseSortPreferences,
    count: &UnansweredCount,
    reports: &Reports,
    cx: &mut TestAppContext,
) -> Slot {
    let reported = reports.clone();
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let strings = cx.update(|cx| crate::test_strings::english().into_entity(cx));
    let selection = cx.new(|_| {
        ImportSelection::new(
            handle.clone(),
            count.clone(),
            Rc::new(|_, _| {}),
            strings,
            Rc::new(|error, _| panic!("{error:?}")),
            |error| {
                panic!("{error}");
            },
            BugReports::new(Arc::new(RecordingBugReporter::default())),
        )
    });
    let store = cx.new(|_| ImportStore::default());
    let (slot, rows) = cx.update(|cx| {
        ImportListSlot::new(
            handle.clone(),
            store,
            ui.clone(),
            selection.clone(),
            preferences.clone(),
            preferences.import_order().unwrap(),
            count.clone(),
            Rc::new(move |error, _| reported.borrow_mut().push(error)),
            |error| panic!("{error}"),
            cx,
        )
    });
    Slot { slot, rows, selection, ui }
}

pub(super) struct Test {
    pub(super) line: OwedAnswers,
    pub(super) count: UnansweredCount,
    settling: Settling,
    pub(super) work: ViewWorkCounter,
    pub(super) list: Slot,
    preferences: BrowseSortPreferences,
    pub(super) fake: Rc<FakeImportList>,
    handle: Rc<dyn ImportListCalls>,
    scrolls: Rc<RefCell<Vec<ImportListScroll>>>,
    reports: Reports,
    _directory: tempfile::TempDir,
}

impl Test {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test supplies its own temporary device preferences"
    )]
    pub(super) fn new(fixtures: FakeImportListFixtures, cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let fake = FakeImportList::new(line.clone(), fixtures);
        let handle = fake.calls();
        let directory = tempfile::tempdir().unwrap();
        let preferences = BrowseSortPreferences::new(directory.path());
        let reports = Reports::default();
        let list = open_slot(&handle, &preferences, &count, &reports, cx);
        let scrolls: Rc<RefCell<Vec<ImportListScroll>>> = Rc::default();
        let heard = scrolls.clone();
        cx.update(|cx| {
            cx.subscribe(&list.slot, move |_, scroll: &ImportListScroll, _| {
                heard.borrow_mut().push(scroll.clone())
            })
            .detach()
        });
        Self {
            line,
            count,
            settling,
            work,
            list,
            preferences,
            fake,
            handle,
            scrolls,
            reports,
            _directory: directory,
        }
    }

    pub(super) fn show(&self, cx: &mut TestAppContext) {
        self.list.slot.update(cx, ImportListSlot::show);
    }

    pub(super) fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
    }

    fn assert_filters(&self, request: &BridgeImportListRequest, cx: &TestAppContext) {
        self.list.ui.read_with(cx, |ui, _| {
            let filters = ui.import_filters();
            assert_eq!(filters.tab, request.view.tab);
            assert_eq!(filters.text, request.view.filter_text);
            assert_eq!(filters.pending, request.view.pending_filter);
        });
    }

    fn assert_request(&self, expected: &BridgeImportListRequest, cx: &TestAppContext) {
        self.list.slot.read_with(cx, |slot, _| {
            assert_eq!(slot.request(), Some(expected));
            assert!(slot.failure().is_none());
        });
    }
}

#[gpui::test]
fn a_failed_first_window_is_surfaced(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let error = BridgeError::internal("The list read failed");
    fixtures.pages.set(request(), vec![Err(error.clone())]);
    let test = Test::new(fixtures, cx);
    test.list.slot.read_with(cx, |slot, _| assert!(slot.failure().is_none()));
    assert!(test.reports.borrow().is_empty());
    test.show(cx);
    test.settle(cx);
    test.list.slot.read_with(cx, |slot, _| {
        assert!(slot.request().is_none());
        assert_eq!(slot.failure(), Some(&error));
    });
    assert_eq!(*test.reports.borrow(), [error]);
    check_work(&test.work);
}

/// A list's rows can answer before its count, and a read can fail between the two.
#[gpui::test]
fn a_first_read_that_fails_before_its_count_is_surfaced(cx: &mut TestAppContext) {
    let error = BridgeError::internal("The list read failed");
    let test = Test::new(fixtures(), cx);
    test.line.hold("subscribe_list_count");
    test.show(cx);
    test.line.drawn_at_each_answer(|| cx.run_until_parked());
    test.list.rows.read_with(cx, |rows, _| {
        assert!(rows.has_requested_window());
        assert!(rows.count().is_none());
    });
    test.list.slot.read_with(cx, |slot, _| assert!(slot.failure().is_none()));

    test.fake.fail(&request(), error.clone());
    test.line.drawn_at_each_answer(|| cx.run_until_parked());

    test.list.rows.read_with(cx, |rows, _| assert!(rows.count().is_none()));
    test.list.slot.read_with(cx, |slot, _| assert_eq!(slot.failure(), Some(&error)));
    assert_eq!(*test.reports.borrow(), [error]);
    check_work(&test.work);
}

#[gpui::test]
fn a_cancelled_read_is_not_a_failure(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    fixtures.pages.set(request(), vec![Err(BridgeError::Cancelled)]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test.list.slot.read_with(cx, |slot, _| {
        assert!(slot.request().is_none());
        assert!(slot.failure().is_none());
    });
    assert!(test.reports.borrow().is_empty());
    test.list.slot.update(cx, |slot, cx| assert!(slot.reveal_first_identifying(cx).is_err()));
    check_work(&test.work);
}

#[gpui::test]
fn a_new_tab_keeps_the_previous_list_until_its_own_reads(cx: &mut TestAppContext) {
    let mut next = request();
    next.view.tab = BridgeTriageTab::Done;
    let mut fixtures = fixtures();
    fixtures.pages.set(next.clone(), vec![Ok(page())]);
    fixtures.change.set(
        (request(), next.clone(), Vec::new()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::Top,
            left: Vec::new(),
        })],
    );
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test.assert_request(&request(), cx);

    test.list.slot.update(cx, |slot, cx| slot.set_tab(BridgeTriageTab::Done, cx));
    deliver(cx, &test.line);
    test.assert_request(&request(), cx);
    deliver(cx, &test.line);
    test.assert_request(&request(), cx);
    test.settle(cx);
    test.assert_request(&next, cx);
    check_work(&test.work);
}

#[gpui::test]
fn a_view_change_opens_at_its_opening(cx: &mut TestAppContext) {
    let mut next = request();
    next.view.filter_text = "folder".into();
    let mut fixtures = fixtures();
    let mut rows = page();
    rows.count.narrowed = Some(BridgeNarrowedCount { shown: 52, total: 80 });
    fixtures.pages.set(next.clone(), vec![Ok(rows)]);
    fixtures.change.set(
        (request(), next.clone(), Vec::new()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::At { position: 42 },
            left: Vec::new(),
        })],
    );
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);

    let filters = ImportFilters { text: "folder".into(), ..Default::default() };
    test.list.slot.update(cx, |slot, cx| slot.set_filter_text(filters.text.clone(), cx));
    test.settle(cx);
    test.assert_request(&next, cx);
    assert_eq!(test.scrolls.borrow().last(), Some(&opened(42)));
    test.list.slot.read_with(cx, |slot, _| assert_eq!(slot.place().position, 42));
    test.list.rows.read_with(cx, |rows, _| {
        assert!(rows.row(42).is_some());
        assert!(rows.row(0).is_none());
    });
    test.list.slot.update(cx, |slot, cx| {
        assert_eq!(
            slot.narrowed_count(&filters, cx),
            Some(BridgeNarrowedCount { shown: 52, total: 80 })
        );
        assert!(slot.narrowed_count(&ImportFilters::default(), cx).is_none());
    });
    let asked = test.line.arguments("subscribe_list_view");
    assert!(asked.iter().any(|arguments| arguments.ends_with(", 42, 42")));
    check_work(&test.work);
}

#[gpui::test]
fn sort_preference_reconfigures_and_persists(cx: &mut TestAppContext) {
    let orders = [
        BridgeImportListOrder::OldestFirst,
        BridgeImportListOrder::PathDescending,
        BridgeImportListOrder::PathAscending,
        BridgeImportListOrder::NewestFirst,
    ];
    let ordered = |order| {
        let mut ordered = request();
        ordered.view.order = order;
        ordered
    };
    let mut fixtures = fixtures();
    let mut previous = request();
    for order in orders {
        let next = ordered(order);
        fixtures.pages.set(next.clone(), vec![Ok(page())]);
        fixtures.change.set(
            (previous, next.clone(), Vec::new()),
            vec![opening(BridgeImportListOpening::InPlace { position: None })],
        );
        previous = next;
    }
    let test = Test::new(fixtures, cx);
    assert_eq!(
        test.list.slot.read_with(cx, |slot, _| slot.order()),
        BridgeImportListOrder::NewestFirst
    );
    test.show(cx);
    test.settle(cx);
    test.scrolls.borrow_mut().clear();
    let kept = ImportListScroll::Kept(test.list.slot.read_with(cx, |slot, _| slot.place().clone()));
    // One slot takes each order in turn, so each change starts from the order before it.
    for order in orders {
        test.list.slot.update(cx, |slot, cx| slot.set_order(order, cx));
        test.settle(cx);
        test.assert_request(&ordered(order), cx);
        assert_eq!(test.preferences.import_order().unwrap(), order);
        assert_eq!(test.scrolls.borrow_mut().split_off(0), std::slice::from_ref(&kept));

        let reopened =
            open_slot(&test.handle, &test.preferences, &test.count, &test.reports, cx).slot;
        assert_eq!(reopened.read_with(cx, |slot, _| slot.order()), order);
        reopened.update(cx, ImportListSlot::show);
        test.settle(cx);
        reopened.read_with(cx, |slot, _| assert_eq!(slot.request(), Some(&ordered(order))));
    }
    check_work(&test.work);
}

#[gpui::test]
fn a_reveal_asked_before_the_first_list_lands_once_the_list_does(cx: &mut TestAppContext) {
    let key = b"folder-61".to_vec();
    let mut next = request();
    next.view.tab = BridgeTriageTab::Done;
    let mut fixtures = fixtures();
    fixtures.pages.set(next.clone(), vec![Ok(page())]);
    fixtures.reveal.set(
        (request(), key.clone()),
        vec![Ok(Some(BridgeImportListReveal { request: next.clone(), position: 61 }))],
    );
    fixtures.selection.set(
        vec![key.clone()],
        vec![Ok(BridgeSelectionSummary { count: 1, single: None, offers: Vec::new() })],
    );
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.list.slot.update(cx, |slot, cx| slot.reveal_candidate(key.clone(), cx).unwrap());
    test.settle(cx);
    test.assert_request(&next, cx);
    assert_eq!(test.scrolls.borrow().last(), Some(&ImportListScroll::Reveal(61)));
    test.list.selection.read_with(cx, |selection, _| assert!(selection.keys().contains(&key)));
    check_work(&test.work);
}

#[gpui::test]
fn a_reveal_waits_for_the_read_that_replaced_its_own(cx: &mut TestAppContext) {
    let target = key(61);
    let mut next = request();
    next.view.tab = BridgeTriageTab::Done;
    let mut fixtures = fixtures();
    fixtures.pages.set(next.clone(), vec![Ok(page())]);
    fixtures.identifying.set(BridgeImportListOrder::NewestFirst, vec![Ok(Some(target.clone()))]);
    fixtures.reveal.set(
        (request(), target.clone()),
        vec![Ok(Some(BridgeImportListReveal { request: next.clone(), position: 61 }))],
    );
    fixtures.selection.set(
        vec![target.clone()],
        vec![Ok(BridgeSelectionSummary { count: 1, single: None, offers: Vec::new() })],
    );
    let test = Test::new(fixtures, cx);
    test.show(cx);
    cx.run_until_parked();
    test.list.slot.update(cx, |slot, cx| slot.reveal_first_identifying(cx).unwrap());

    test.list.slot.update(cx, ImportListSlot::retry);
    test.settle(cx);

    test.assert_request(&next, cx);
    assert_eq!(test.scrolls.borrow().last(), Some(&ImportListScroll::Reveal(61)));
    test.list.selection.read_with(cx, |selection, _| assert!(selection.keys().contains(&target)));
    check_work(&test.work);
}

#[gpui::test]
fn a_reveal_with_no_list_fails(cx: &mut TestAppContext) {
    let test = Test::new(fixtures(), cx);
    test.list
        .slot
        .update(cx, |slot, cx| assert!(slot.reveal_candidate(b"folder-61".to_vec(), cx).is_err()));
    assert!(test.line.calls().is_empty());
    check_work(&test.work);
}

/// The list opening with the row at `position` on top.
fn opened(position: usize) -> ImportListScroll {
    let place = ImportListPlace { candidate_key: None, position, offset: px(0.) };
    ImportListScroll::Opening(place)
}

fn key(offset: usize) -> Vec<u8> {
    format!("folder-{offset}").into_bytes()
}

fn opening(opening: BridgeImportListOpening) -> Result<BridgeImportListViewChange, BridgeError> {
    Ok(BridgeImportListViewChange { opening, left: Vec::new() })
}

/// The list asked for under a filter that hides `folder-61`, and the one core answers to reveal it.
fn hidden_and_revealed() -> (BridgeImportListRequest, BridgeImportListRequest) {
    let mut hidden = request();
    hidden.view.filter_text = "hidden".into();
    let mut revealed = request();
    revealed.view.tab = BridgeTriageTab::Done;
    (hidden, revealed)
}

fn showing_hidden(
    mut fixtures: FakeImportListFixtures,
    cx: &mut TestAppContext,
) -> (Test, BridgeImportListRequest, BridgeImportListRequest) {
    let (hidden, revealed) = hidden_and_revealed();
    fixtures.pages.set(hidden.clone(), vec![Ok(page())]);
    fixtures.pages.set(revealed.clone(), vec![Ok(page())]);
    fixtures
        .change
        .set((request(), hidden.clone(), Vec::new()), vec![opening(BridgeImportListOpening::Top)]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test.list.slot.update(cx, |slot, cx| slot.set_filter_text("hidden".into(), cx));
    test.settle(cx);
    test.assert_request(&hidden, cx);
    (test, hidden, revealed)
}

fn reveals(
    fixtures: &mut FakeImportListFixtures,
    answer: Option<BridgeImportListReveal>,
) -> Vec<u8> {
    let (hidden, _) = hidden_and_revealed();
    fixtures.reveal.set((hidden, key(61)), vec![Ok(answer)]);
    fixtures.selection.set(
        vec![key(61)],
        vec![Ok(BridgeSelectionSummary { count: 1, single: None, offers: Vec::new() })],
    );
    key(61)
}

fn revealed_at_61() -> Option<BridgeImportListReveal> {
    let (_, revealed) = hidden_and_revealed();
    Some(BridgeImportListReveal { request: revealed, position: 61 })
}

#[gpui::test]
fn reveal_shows_the_request_core_answers(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let target = reveals(&mut fixtures, revealed_at_61());
    let (test, hidden, revealed) = showing_hidden(fixtures, cx);

    test.list.slot.update(cx, |slot, cx| slot.reveal_candidate(target.clone(), cx).unwrap());
    cx.run_until_parked();
    test.assert_request(&hidden, cx);
    test.settle(cx);

    test.assert_request(&revealed, cx);
    assert_eq!(test.scrolls.borrow().last(), Some(&ImportListScroll::Reveal(61)));
    test.list.rows.read_with(cx, |rows, _| {
        let Some(BridgeImportListItem::Invalid { invalid_candidate, .. }) = rows.row(61) else {
            panic!("The list shows no folder at the revealed position");
        };
        assert_eq!(invalid_candidate.candidate_key, key(61));
    });
    test.assert_filters(&revealed, cx);
    check_work(&test.work);
}

#[gpui::test]
fn reveal_first_identifying_follows_cores_answer(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let target = reveals(&mut fixtures, revealed_at_61());
    fixtures.identifying.set(BridgeImportListOrder::NewestFirst, vec![Ok(Some(target.clone()))]);
    let (test, _, revealed) = showing_hidden(fixtures, cx);

    test.list.slot.update(cx, |slot, cx| slot.reveal_first_identifying(cx).unwrap());
    test.settle(cx);

    test.assert_request(&revealed, cx);
    assert_eq!(test.scrolls.borrow().last(), Some(&ImportListScroll::Reveal(61)));
    test.list.selection.read_with(cx, |selection, _| assert!(selection.keys().contains(&target)));
    test.assert_filters(&revealed, cx);
    check_work(&test.work);
}

#[gpui::test]
fn reveal_first_identifying_with_nothing_identifying(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    fixtures.identifying.set(BridgeImportListOrder::NewestFirst, vec![Ok(None)]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);

    test.list.slot.update(cx, |slot, cx| slot.reveal_first_identifying(cx).unwrap());
    test.settle(cx);

    test.assert_request(&request(), cx);
    assert!(test.line.call_count("reveal_candidate") == 0);
    check_work(&test.work);
}

#[gpui::test]
fn reveal_of_a_candidate_the_view_no_longer_shows_goes_nowhere(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let target = reveals(&mut fixtures, None);
    let (test, hidden, _) = showing_hidden(fixtures, cx);
    test.scrolls.borrow_mut().clear();

    test.list.slot.update(cx, |slot, cx| slot.reveal_candidate(target, cx).unwrap());
    test.settle(cx);

    test.assert_request(&hidden, cx);
    assert_eq!(*test.scrolls.borrow(), []);
    check_work(&test.work);
}

#[gpui::test]
fn a_cancelled_reveal_changes_nothing(cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let target = reveals(&mut fixtures, revealed_at_61());
    let (test, hidden, _) = showing_hidden(fixtures, cx);

    test.list.slot.update(cx, |slot, cx| slot.reveal_candidate(target, cx).unwrap());
    cx.run_until_parked();
    test.list.slot.update(cx, |slot, cx| slot.cancel_reveal(cx));
    test.settle(cx);

    test.assert_request(&hidden, cx);
    test.assert_filters(&hidden, cx);
    test.list.selection.read_with(cx, |selection, _| assert!(selection.keys().is_empty()));
    check_work(&test.work);
}

#[gpui::test]
fn view_changes_and_folds_take_out_what_they_hide(cx: &mut TestAppContext) {
    let (first, second, third) = (key(1), key(2), key(3));
    let mut done = request();
    done.view.tab = BridgeTriageTab::Done;
    let mut folded = done.clone();
    folded.folds = BridgeImportListFolds::AllBut { groups: Vec::new() };
    let mut fixtures = fixtures();
    fixtures.pages.set(done.clone(), vec![Ok(page())]);
    fixtures.pages.set(folded.clone(), vec![Ok(page())]);
    let all = vec![first.clone(), second.clone(), third.clone()];
    let without_first = vec![second.clone(), third.clone()];
    fixtures.change.set(
        (request(), done.clone(), all.clone()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::Top,
            left: vec![first],
        })],
    );
    fixtures.change.set(
        (done.clone(), folded.clone(), without_first.clone()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::InPlace { position: None },
            left: vec![second],
        })],
    );
    for keys in [all.clone(), without_first, vec![third.clone()]] {
        let count = keys.len() as u64;
        fixtures.selection.set(
            keys,
            vec![Ok(BridgeSelectionSummary { count, single: None, offers: Vec::new() })],
        );
    }
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test.list
        .selection
        .update(cx, |selection, cx| selection.select_only(all.into_iter().collect(), cx));
    test.settle(cx);

    test.list.slot.update(cx, |slot, cx| slot.set_tab(BridgeTriageTab::Done, cx));
    test.settle(cx);
    test.list.slot.update(cx, |slot, cx| slot.set_all_groups_expanded(false, cx));
    test.settle(cx);

    test.assert_request(&folded, cx);
    test.list.selection.read_with(cx, |selection, _| {
        assert_eq!(selection.keys().iter().cloned().collect::<Vec<_>>(), vec![third]);
    });
    check_work(&test.work);
}

#[gpui::test]
fn folding_reads_the_list_under_its_folds(cx: &mut TestAppContext) {
    let group = BridgeFolderReleaseDecisionKey {
        watched_folder_path: b"/music".to_vec(),
        relative_folder: b"Box".to_vec(),
    };
    let mut one = request();
    one.folds = BridgeImportListFolds::Only { groups: vec![group.clone()] };
    let mut all = request();
    all.folds = BridgeImportListFolds::AllBut { groups: Vec::new() };
    let mut fixtures = fixtures();
    fixtures.pages.set(one.clone(), vec![Ok(page())]);
    fixtures.pages.set(all.clone(), vec![Ok(page())]);
    for (before, after) in
        [(request(), one.clone()), (one.clone(), request()), (request(), all.clone())]
    {
        fixtures.change.set(
            (before, after, Vec::new()),
            vec![opening(BridgeImportListOpening::InPlace { position: None })],
        );
    }
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);

    test.list.slot.update(cx, |slot, cx| slot.set_group_expanded(group.clone(), false, cx));
    test.settle(cx);
    test.assert_request(&one, cx);
    test.list.slot.update(cx, |slot, cx| slot.set_group_expanded(group, true, cx));
    test.settle(cx);
    test.assert_request(&request(), cx);
    test.list.slot.update(cx, |slot, cx| slot.set_all_groups_expanded(false, cx));
    test.settle(cx);
    test.assert_request(&all, cx);
    check_work(&test.work);
}

#[gpui::test]
fn another_order_opens_nothing(cx: &mut TestAppContext) {
    let mut next = request();
    next.view.order = BridgeImportListOrder::OldestFirst;
    let mut fixtures = fixtures();
    fixtures.pages.set(next.clone(), vec![Ok(page())]);
    fixtures.change.set(
        (request(), next.clone(), Vec::new()),
        vec![opening(BridgeImportListOpening::InPlace { position: None })],
    );
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    let place = ImportListPlace { candidate_key: None, position: 30, offset: px(4.) };
    assert_eq!(test.scrolls.borrow_mut().split_off(0), [opened(0)]);
    test.list.slot.update(cx, |slot, cx| slot.report_viewport(30..40, place.clone(), cx));

    test.list.slot.update(cx, |slot, cx| slot.set_order(BridgeImportListOrder::OldestFirst, cx));
    test.settle(cx);

    test.assert_request(&next, cx);
    assert_eq!(*test.scrolls.borrow(), [ImportListScroll::Kept(place)]);
    let asked = test.line.arguments("subscribe_list_view");
    assert!(asked.iter().any(|arguments| {
        arguments.starts_with(&format!("{next:?}")) && arguments.ends_with(", 30, 39")
    }));
    check_work(&test.work);
}

#[gpui::test]
fn a_chosen_entry_narrows_the_view(cx: &mut TestAppContext) {
    let mut needs_you = request();
    needs_you.view.pending_filter = BridgePendingFilter::NeedsYou;
    let mut fixtures = fixtures();
    fixtures.pages.set(needs_you.clone(), vec![Ok(page())]);
    for (before, after) in [(request(), needs_you.clone()), (needs_you.clone(), request())] {
        fixtures
            .change
            .set((before, after, Vec::new()), vec![opening(BridgeImportListOpening::Top)]);
    }
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);

    for expected in [needs_you, request()] {
        let pending = expected.view.pending_filter;
        test.list.slot.update(cx, |slot, cx| slot.set_pending_filter(pending, cx));
        test.settle(cx);
        test.assert_request(&expected, cx);
        test.assert_filters(&expected, cx);
    }
    check_work(&test.work);
}

#[gpui::test]
fn counts_pending_view_change(cx: &mut TestAppContext) {
    let mut next = request();
    next.view.pending_filter = BridgePendingFilter::NeedsYou;
    let mut narrowed = page();
    narrowed.rows.remove(0);
    narrowed.count.rows = 79;
    narrowed.count.tabs.pending = 79;
    let mut fixtures = fixtures();
    fixtures.pages.set(next.clone(), vec![Ok(narrowed)]);
    fixtures
        .change
        .set((request(), next.clone(), Vec::new()), vec![opening(BridgeImportListOpening::Top)]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    let first_row_and_count = |cx: &TestAppContext| {
        test.list.rows.read_with(cx, |rows, _| {
            let Some(BridgeImportListItem::Invalid { stable_key, .. }) = rows.row(0) else {
                panic!("the first row is in the window")
            };
            (stable_key.clone(), rows.count().unwrap().rows)
        })
    };
    assert_eq!(first_row_and_count(cx), ("folder-0".to_owned(), 80));

    let pending = next.view.pending_filter;
    test.list.slot.update(cx, |slot, cx| slot.set_pending_filter(pending, cx));
    while test.line.hand_on_next() {
        cx.run_until_parked();
        let published = test.list.slot.read_with(cx, |slot, _| slot.request() == Some(&next));
        if !published {
            assert!(test.count.value() > 0);
            test.assert_request(&request(), cx);
            assert_eq!(first_row_and_count(cx), ("folder-0".to_owned(), 80));
        }
    }
    test.settle(cx);
    test.assert_request(&next, cx);
    assert_eq!(first_row_and_count(cx), ("folder-1".to_owned(), 79));
    check_work(&test.work);
}

#[gpui::test]
#[expect(
    clippy::disallowed_methods,
    reason = "the test supplies its own temporary device preferences"
)]
fn unreadable_sort_preference(_cx: &mut TestAppContext) {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("importCandidateSortOrder.json"), "oldestFirst").unwrap();
    let preferences = BrowseSortPreferences::new(directory.path());
    assert_eq!(preferences.import_order().unwrap(), BridgeImportListOrder::NewestFirst);
}
