use std::collections::BTreeSet;

use bae_gpui_bae_kit::{
    BridgeReleaseQueueRun, BridgeReleaseStorageAction, BridgeSortDirection, BridgeStorageFilter,
    BridgeStorageInspectorRequest, BridgeStorageSort, BridgeStorageSortField, BridgeUploadQueueRun,
};
use bae_gpui_bae_kit_services::{StorageInspector, StorageListRequest, StorageManagerStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeStorage, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, TestAppContext};

use crate::storage_fixtures::{ranges_over, request, selection, storage_row};

#[gpui::test]
fn filter_change_drops_the_inspectors_release(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let storage = FakeStorage::new(line.clone());
    let count = UnansweredCount::default();
    let (settling, work) =
        cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
    let manager = cx.new(|_| {
        StorageManagerStore::new(storage.manager_reads(), count.clone(), |error| panic!("{error}"))
    });
    let inspector = cx.new(|cx| {
        StorageInspector::new(
            &manager,
            storage.reads(),
            count.clone(),
            |error| panic!("{error}"),
            cx,
        )
    });
    manager.update(cx, |store, cx| {
        store.select(BTreeSet::from(["rel-1".into()]), cx);
        store.update(request(BridgeStorageFilter::Local), cx);
    });
    storage.selection_read().owe(Ok(selection(&["rel-1"], &["rel-1"])));
    // What core says of `rel-1`, with files or with none.
    let inspected = |has_files| bae_gpui_bae_kit::BridgeStorageInspector {
        release_id: "rel-1".into(),
        transfers: Vec::new(),
        waiting_file: None,
        unavailable: None,
        has_files,
        files: Vec::new(),
    };
    cx.run_until_parked();
    storage.answer_inspector(Some(inspected(false)));
    settling.wait(cx, |_| 0).unwrap();
    assert!(inspector.read_with(cx, |store, _| store.release().is_some()));
    let old_inspector = storage.inspector_read();
    let local = storage.inspector_request();
    line.hold("storage_ids");
    manager.update(cx, |store, cx| store.select_all(cx));
    cx.run_until_parked();

    manager.update(cx, |store, cx| store.update(request(BridgeStorageFilter::Remote), cx));
    // The list takes the other filter's rows, and core is asked about them.
    cx.run_until_parked();
    while line.hand_on_next() {
        cx.run_until_parked();
    }
    storage.selection_read().owe(Ok(selection(&["rel-1"], &[])));
    old_inspector.owe(Ok(bae_gpui_bae_kit_services::KeyedDetailDelivery {
        id: Some(local),
        value: Some(inspected(true)),
    }));
    cx.run_until_parked();
    while line.hand_on_next() {
        cx.run_until_parked();
    }
    // Core's late answer about the list left behind changes nothing.
    assert!(inspector
        .read_with(cx, |store, _| { store.release().is_some_and(|release| !release.has_files) }));
    storage.answer_inspector(None);
    line.release("storage_ids");
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(inspector.read_with(cx, |store, _| store.release().is_none()));
    let active = line.snapshot();
    assert_eq!(
        active
            .open_reads
            .iter()
            .filter(|r| r.subscription.name == "subscribe_storage_selection")
            .count(),
        1
    );
    assert_eq!(line.calls().iter().filter(|call| call.name.ends_with("_queue")).count(), 3);

    WorkBudget::discrete("Change the storage filter as its releases are read")
        .allow_draws(0, "The model opens no window")
        .check(&work.take())
        .unwrap();
}

struct ManagerTest {
    line: OwedAnswers,
    storage: FakeStorage,
    settling: Settling,
    count: UnansweredCount,
    manager: gpui::Entity<StorageManagerStore>,
    work: ViewWorkCounter,
}

impl ManagerTest {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let mut storage = FakeStorage::new(line.clone());
        storage.rows = ["rel-1", "rel-2", "rel-3"].into_iter().map(storage_row).collect();
        storage.ranges = Some(ranges_over(storage.rows.clone()));
        storage.total_size = 7;
        storage.upload_queue = Some(BridgeUploadQueueRun { wait: None, paused: false });
        storage.download_queue =
            Some(BridgeReleaseQueueRun { wait: None, paused: false, active: Some("rel-1".into()) });
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let manager = cx.new(|_| {
            StorageManagerStore::new(storage.manager_reads(), count.clone(), |error| {
                panic!("{error}")
            })
        });
        Self { line, storage, settling, count, manager, work }
    }

    /// Ask for the list under `request`, and hand on the list's answers.
    fn open(&self, cx: &mut TestAppContext, request: StorageListRequest) {
        self.manager.update(cx, |store, cx| store.update(request, cx));
        cx.run_until_parked();
        self.hand_on(cx);
    }

    fn select(&self, cx: &mut TestAppContext, ids: &[&str]) {
        self.manager
            .update(cx, |store, cx| store.select(ids.iter().map(|id| (*id).into()).collect(), cx));
    }

    fn answer(&self, cx: &TestAppContext, asked: &[&str], held: &[&str]) {
        self.storage.selection_read().owe(Ok(selection(asked, held)));
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn answer_retarget(&self, cx: &TestAppContext, asked: &[&str], held: &[&str]) {
        self.storage.selection_read().owe(Ok(selection(asked, held)));
        cx.run_until_parked();
        assert!(self.line.hand_on_next());
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    /// The window's list, opened under *All*, after core answered about no selection.
    fn listing(cx: &mut TestAppContext) -> Self {
        let test = Self::new(cx);
        test.open(cx, by_size(BridgeStorageFilter::All, ""));
        test.answer(cx, &[], &[]);
        test
    }

    /// The releases the arrow keys move from.
    fn moves_from(&self, cx: &TestAppContext) -> Vec<String> {
        self.manager.read_with(cx, |store, _| store.releases_to_move_from())
    }

    fn extend_to(&self, cx: &mut TestAppContext, release: &str) {
        self.manager.update(cx, |store, cx| store.extend_to(release.into(), cx));
        cx.run_until_parked();
    }

    /// Hand on each answer core owes a call.
    fn hand_on(&self, cx: &TestAppContext) {
        while self.line.hand_on_next() {
            cx.run_until_parked();
        }
    }

    fn check(&self, interaction: &'static str) {
        WorkBudget::discrete(interaction)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn calls(&self, name: &str) -> Vec<String> {
        self.line.arguments(name)
    }
}

fn by_size(filter: BridgeStorageFilter, search: &str) -> StorageListRequest {
    StorageListRequest {
        filter,
        search: search.into(),
        sort: BridgeStorageSort {
            field: BridgeStorageSortField::TotalSize,
            direction: BridgeSortDirection::Descending,
        },
    }
}

#[gpui::test]
fn each_view_opens_its_own_reads(cx: &mut TestAppContext) {
    use bae_gpui_bae_kit::BridgeTransfersListCountExtra;
    let test = ManagerTest::new(cx);
    test.open(cx, request(BridgeStorageFilter::All));
    test.answer(cx, &[], &[]);
    test.manager.read_with(cx, |store, cx| {
        assert_eq!(store.count(cx).unwrap().rows, 3);
        assert_eq!(store.row(0, cx).unwrap().release.id, "rel-1");
    });
    assert_eq!(
        test.manager.read_with(cx, |store, cx| store.count(cx).unwrap().extra.clone()),
        BridgeTransfersListCountExtra::Storage { total_size: 7, searching: false }
    );
    test.open(cx, by_size(BridgeStorageFilter::All, ""));
    test.open(cx, by_size(BridgeStorageFilter::Local, "Album"));
    test.answer(cx, &[], &[]);
    assert_eq!(
        test.manager.read_with(cx, |store, cx| store.count(cx).unwrap().extra.clone()),
        BridgeTransfersListCountExtra::Storage { total_size: 7, searching: true }
    );
    let views = test.calls("subscribe_list_view");
    assert_eq!(views.len(), 3);
    // Each view's arguments start with the whole request it opened.
    let opened = [
        request(BridgeStorageFilter::All),
        by_size(BridgeStorageFilter::All, ""),
        by_size(BridgeStorageFilter::Local, "Album"),
    ]
    .map(|request| format!("{request:?}, "));
    assert!(views.iter().zip(&opened).all(|(view, opened)| view.starts_with(opened)), "{views:?}");
    assert_eq!(test.calls("subscribe_list_count").len(), 3);
    test.check("Change the storage sort, filter and search");
}

#[gpui::test]
fn queues_are_read_once(cx: &mut TestAppContext) {
    let test = ManagerTest::new(cx);
    test.open(cx, request(BridgeStorageFilter::All));
    test.answer(cx, &[], &[]);
    test.open(cx, by_size(BridgeStorageFilter::All, ""));
    test.answer(cx, &[], &[]);
    let queues = test.manager.read_with(cx, |store, _| store.queues().unwrap().clone());
    queues.read_with(cx, |queues, _| {
        assert_eq!(queues.uploads, Some(BridgeUploadQueueRun { wait: None, paused: false }));
        assert_eq!(
            queues.downloads,
            Some(BridgeReleaseQueueRun { wait: None, paused: false, active: Some("rel-1".into()) })
        );
        assert_eq!(queues.outputs, None);
    });
    for queue in ["upload", "download", "output"] {
        assert_eq!(test.calls(&format!("subscribe_storage_{queue}_queue")).len(), 1);
    }
    test.check("Read the storage queues across a sort change");
}

#[gpui::test]
fn selection_actions_are_cores_answer(cx: &mut TestAppContext) {
    let test = ManagerTest::new(cx);
    test.select(cx, &["rel-1", "rel-2"]);
    test.open(cx, request(BridgeStorageFilter::All));
    assert!(test.manager.read_with(cx, |store, _| store.held_selection().is_none()));
    test.answer(cx, &["rel-1", "rel-2"], &["rel-1", "rel-2"]);
    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.held_selection().unwrap().actions, [BridgeReleaseStorageAction::Upload]);
        assert_eq!(store.held_selection().unwrap().sole, None);
    });
    assert_eq!(test.calls("storage_selection.set_selected"), [r#"["rel-1", "rel-2"]"#]);
    test.select(cx, &["rel-1", "rel-2", "rel-3"]);
    assert!(test.manager.read_with(cx, |store, _| store.held_selection().is_none()));
    test.check("Read the actions for a storage selection");
}

#[gpui::test]
fn inspector_request_follows_the_list_on_screen(cx: &mut TestAppContext) {
    let test = ManagerTest::new(cx);
    let asked =
        |cx: &TestAppContext| test.manager.read_with(cx, |store, _| store.inspector_request());
    let request_of = |search: &str| BridgeStorageInspectorRequest {
        filter: BridgeStorageFilter::All,
        search: search.into(),
        selected: vec!["rel-1".into(), "rel-2".into()],
    };
    test.select(cx, &["rel-2", "rel-1"]);
    assert_eq!(asked(cx), None, "before the list's first request there is nothing to ask about");
    test.open(cx, request(BridgeStorageFilter::All));
    test.answer(cx, &["rel-1", "rel-2"], &["rel-1", "rel-2"]);
    assert_eq!(asked(cx), Some(request_of("")));
    let selection_reads = test.calls("subscribe_storage_selection");

    test.open(cx, by_size(BridgeStorageFilter::All, ""));

    assert_eq!(asked(cx), Some(request_of("")));
    assert_eq!(test.calls("subscribe_storage_selection"), selection_reads);

    test.manager
        .update(cx, |store, cx| store.update(by_size(BridgeStorageFilter::All, "tide"), cx));
    assert_eq!(asked(cx), Some(request_of("")), "the list on screen has no search");
    cx.run_until_parked();
    test.hand_on(cx);

    assert_eq!(asked(cx), Some(request_of("tide")));
    test.answer(cx, &["rel-1", "rel-2"], &[]);
    test.check("Ask about the selection in the list on screen");
}

#[gpui::test]
fn run_and_select_all_ask_core(cx: &mut TestAppContext) {
    let test = ManagerTest::new(cx);
    test.manager.update(cx, |store, cx| store.extend_to("rel-3".into(), cx));
    assert!(test.calls("storage_ids_between").is_empty());
    test.open(cx, by_size(BridgeStorageFilter::Local, "tide"));
    test.answer(cx, &[], &[]);
    test.manager.update(cx, |store, cx| {
        store.select(BTreeSet::from(["rel-1".into()]), cx);
    });
    test.answer(cx, &["rel-1"], &["rel-1"]);
    test.manager.update(cx, |store, cx| store.extend_to("rel-3".into(), cx));
    cx.run_until_parked();
    assert!(test.line.hand_on_next());
    cx.run_until_parked();
    let range = ["rel-1", "rel-2", "rel-3"];
    test.answer_retarget(cx, &range, &range);
    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.selected(), &range.map(String::from).into());
    });
    test.manager.update(cx, |store, cx| store.select_all(cx));
    cx.run_until_parked();
    assert!(test.line.hand_on_next());
    cx.run_until_parked();
    test.answer_retarget(cx, &["rel-1", "rel-2", "rel-3"], &["rel-1", "rel-2", "rel-3"]);
    test.manager.read_with(cx, |store, _| {
        assert_eq!(
            store.selected(),
            &BTreeSet::from(["rel-1".into(), "rel-2".into(), "rel-3".into()])
        );
    });
    assert_eq!(test.calls("storage_ids"), [r#"Local, "tide""#]);
    let list = by_size(BridgeStorageFilter::Local, "tide");
    assert_eq!(
        test.calls("storage_ids_between"),
        [format!("{list:?}, {:?}, {:?}", "rel-1", "rel-3")]
    );
    test.check("Read a storage range and select across the list");
}

#[gpui::test]
fn a_release_added_or_taken_out_is_the_release_picked_last(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-1"]);

    test.manager.update(cx, |store, cx| store.set_release_selected("rel-2".into(), true, cx));
    assert_eq!(test.moves_from(cx), ["rel-2"]);
    test.manager.update(cx, |store, cx| store.set_release_selected("rel-1".into(), false, cx));
    assert_eq!(test.moves_from(cx), ["rel-1"]);

    // A Shift gesture starts at the release taken out last.
    test.extend_to(cx, "rel-3");
    let asked = test.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-1", "rel-3""#), "{asked}");
}

#[gpui::test]
fn a_shift_gesture_with_none_picked_starts_at_its_own_release(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);

    test.extend_to(cx, "rel-2");

    assert_eq!(test.moves_from(cx), ["rel-2"]);
    let asked = test.calls("storage_ids_between").pop().expect("core was asked for the range");
    assert!(asked.ends_with(r#""rel-2", "rel-2""#), "{asked}");
}

#[gpui::test]
fn a_selection_of_several_or_none_leaves_none_picked(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-3"]);

    test.select(cx, &["rel-1", "rel-2"]);
    assert_eq!(test.moves_from(cx), ["rel-1", "rel-2"]);
    test.select(cx, &["rel-3"]);
    test.select(cx, &[]);
    assert!(test.moves_from(cx).is_empty());
}

#[gpui::test]
fn select_all_leaves_none_picked_once_core_answers(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-2"]);

    test.manager.update(cx, |store, cx| store.select_all(cx));
    cx.run_until_parked();
    assert_eq!(test.moves_from(cx), ["rel-2"]);
    test.hand_on(cx);

    assert_eq!(test.moves_from(cx), ["rel-1", "rel-2", "rel-3"]);
}

#[gpui::test]
fn another_sort_or_search_keeps_the_picked_release(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-2"]);

    test.open(cx, by_size(BridgeStorageFilter::All, "tide"));

    assert_eq!(test.moves_from(cx), ["rel-2"]);
}

/// Another sort lists the same releases, so Select All still applies. A Shift range follows the
/// list's order, so the sort ends its read.
#[gpui::test]
fn another_sort_ends_a_range_and_keeps_select_all(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-1"]);
    test.answer(cx, &["rel-1"], &["rel-1"]);
    test.line.hold("storage_ids_between");
    test.extend_to(cx, "rel-3");

    test.open(cx, request(BridgeStorageFilter::All));
    test.line.release("storage_ids_between");
    test.hand_on(cx);

    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.selected(), &BTreeSet::from(["rel-1".into()]));
    });
    test.line.hold("storage_ids");
    test.manager.update(cx, |store, cx| store.select_all(cx));
    test.open(cx, request(BridgeStorageFilter::All));
    test.line.release("storage_ids");
    test.hand_on(cx);
    test.manager.read_with(cx, |store, _| assert_eq!(store.selected().len(), 3));
    test.answer(cx, &["rel-1", "rel-2", "rel-3"], &["rel-1", "rel-2", "rel-3"]);
    test.check("Sort the storage list while the selection waits");
}
