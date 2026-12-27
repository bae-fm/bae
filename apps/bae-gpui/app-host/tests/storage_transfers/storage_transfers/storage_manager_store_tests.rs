use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeError, BridgeReleaseQueueRun, BridgeReleaseStorageAction, BridgeSortDirection,
    BridgeStorageFilter, BridgeStorageSort, BridgeStorageSortField, BridgeUploadQueueRun,
};
use bae_gpui_bae_kit_services::{
    ReleaseEditor, StorageInspector, StorageListRequest, StorageManagerStore,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeReleaseEditor, FakeStorage, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, ForegroundExecutor, TestAppContext};

use crate::storage_fixtures::{request, selection, storage_row};

#[gpui::test]
fn filter_change_invalidates_pending_action_and_inspector(cx: &mut TestAppContext) {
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
    settling.wait(cx, |_| 0).unwrap();
    let prompt = manager
        .read_with(cx, |store, _| store.begin_action(BridgeReleaseStorageAction::Upload).unwrap());
    let old_inspector = storage.inspector_read();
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
        id: Some("rel-1".into()),
        value: Some(bae_gpui_bae_kit::BridgeStorageInspector {
            transfers: Vec::new(),
            waiting_file: None,
            has_files: false,
            files: Vec::new(),
        }),
    }));
    line.release("storage_ids");
    settling.wait(cx, |_| count.value()).unwrap();
    let upload = enqueue_upload(line.clone(), cx.update(|cx| cx.foreground_executor().clone()));
    manager.update(cx, |store, cx| store.confirm_action(prompt, upload, cx));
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
    assert!(line.call_count("upload_releases") == 0);

    WorkBudget::discrete("Change the storage filter with a prompt open")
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
        Self::reporting(cx, |error| panic!("{error}"))
    }

    /// [`Self::new`], with a store that reports its errors to `on_error`.
    fn reporting(cx: &mut TestAppContext, on_error: impl Fn(BridgeError) + 'static) -> Self {
        let line = OwedAnswers::default();
        let mut storage = FakeStorage::new(line.clone());
        storage.rows = ["rel-1", "rel-2", "rel-3"].into_iter().map(storage_row).collect();
        storage.total_size = 7;
        storage.upload_queue = Some(BridgeUploadQueueRun { wait: None, paused: false });
        storage.download_queue =
            Some(BridgeReleaseQueueRun { wait: None, paused: false, active: Some("rel-1".into()) });
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let manager =
            cx.new(|_| StorageManagerStore::new(storage.manager_reads(), count.clone(), on_error));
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
        assert_eq!(store.sole_release(), None);
    });
    assert_eq!(test.calls("storage_selection.set_selected"), [r#"["rel-1", "rel-2"]"#]);
    test.select(cx, &["rel-1", "rel-2", "rel-3"]);
    assert!(test.manager.read_with(cx, |store, _| store.held_selection().is_none()));
    test.check("Read the actions for a storage selection");
}

#[gpui::test]
fn sole_release_is_cores_answer(cx: &mut TestAppContext) {
    let test = ManagerTest::new(cx);
    test.open(cx, request(BridgeStorageFilter::All));
    test.select(cx, &["rel-1"]);
    test.answer(cx, &["rel-1"], &["rel-1"]);
    test.manager.read_with(cx, |store, _| assert_eq!(store.sole_release(), Some("rel-1")));
    test.select(cx, &["rel-1", "rel-2"]);
    test.answer_retarget(cx, &["rel-1", "rel-2"], &["rel-1", "rel-2"]);
    test.manager.read_with(cx, |store, _| assert_eq!(store.sole_release(), None));
    test.check("Read the release for the storage inspector");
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
    test.answer_retarget(cx, &["rel-1", "rel-3"], &["rel-1", "rel-3"]);
    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.selected(), &BTreeSet::from(["rel-1".into(), "rel-3".into()]));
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

#[gpui::test]
fn sole_release_stays_through_a_sort_and_a_search(cx: &mut TestAppContext) {
    let test = ManagerTest::listing(cx);
    test.select(cx, &["rel-1"]);
    test.answer(cx, &["rel-1"], &["rel-1"]);
    let selection_reads = test.calls("subscribe_storage_selection");

    test.open(cx, request(BridgeStorageFilter::All));

    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.sole_release(), Some("rel-1"));
        assert!(store.begin_action(BridgeReleaseStorageAction::Upload).is_some());
    });
    assert_eq!(test.calls("subscribe_storage_selection"), selection_reads);

    // The inspector keeps its release while core owes the answer about the search.
    test.open(cx, by_size(BridgeStorageFilter::All, "tide"));

    test.manager.read_with(cx, |store, _| {
        assert_eq!(store.sole_release(), Some("rel-1"));
        assert!(store.begin_action(BridgeReleaseStorageAction::Upload).is_none());
    });
    assert_eq!(test.calls("subscribe_storage_selection").len(), selection_reads.len() + 1);
    test.answer(cx, &["rel-1"], &[]);
    test.manager.read_with(cx, |store, _| assert_eq!(store.sole_release(), None));
    test.check("Read the storage inspector's release across a sort and a search");
}

#[gpui::test]
fn a_failed_selection_read_drops_the_sole_release(cx: &mut TestAppContext) {
    let failures: Rc<RefCell<Vec<String>>> = Rc::default();
    let reported = failures.clone();
    let test =
        ManagerTest::reporting(cx, move |error| reported.borrow_mut().push(error.to_string()));
    test.open(cx, by_size(BridgeStorageFilter::All, ""));
    test.answer(cx, &[], &[]);
    test.select(cx, &["rel-1"]);
    test.answer(cx, &["rel-1"], &["rel-1"]);
    test.manager.read_with(cx, |store, _| assert_eq!(store.sole_release(), Some("rel-1")));

    test.open(cx, by_size(BridgeStorageFilter::All, "tide"));
    let failure = BridgeError::internal("The selection could not be read");
    test.storage.selection_read().owe(Err(failure.clone()));
    test.settling.wait(cx, |_| test.count.value()).unwrap();

    assert_eq!(*failures.borrow(), [failure.to_string()]);
    test.manager.read_with(cx, |store, _| assert_eq!(store.sole_release(), None));
    test.check("Drop the storage inspector's release when its read fails");
}

/// Another sort lists the same releases, so Select All and an accepted prompt still apply. A Shift
/// range follows the list's order, so the sort ends its read.
#[gpui::test]
fn another_sort_ends_a_range_and_keeps_select_all_and_an_accepted_prompt(cx: &mut TestAppContext) {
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
    let prompt = test
        .manager
        .read_with(cx, |store, _| store.begin_action(BridgeReleaseStorageAction::Upload).unwrap());
    let accepted: Rc<RefCell<Vec<String>>> = Rc::default();
    let acted = accepted.clone();
    test.manager.update(cx, |store, cx| {
        store.confirm_action(prompt, move |ids| acted.borrow_mut().extend(ids), cx);
    });
    test.open(cx, by_size(BridgeStorageFilter::All, ""));
    test.answer(cx, &["rel-1"], &["rel-1"]);
    assert_eq!(*accepted.borrow(), ["rel-1"]);

    test.line.hold("storage_ids");
    test.manager.update(cx, |store, cx| store.select_all(cx));
    test.open(cx, request(BridgeStorageFilter::All));
    test.line.release("storage_ids");
    test.hand_on(cx);
    test.manager.read_with(cx, |store, _| assert_eq!(store.selected().len(), 3));
    test.answer(cx, &["rel-1", "rel-2", "rel-3"], &["rel-1", "rel-2", "rel-3"]);
    test.check("Sort the storage list while the selection waits");
}

fn enqueue_upload(line: OwedAnswers, foreground: ForegroundExecutor) -> impl FnOnce(Vec<String>) {
    let editor = Arc::new(FakeReleaseEditor::new(line));
    move |ids| {
        foreground
            .spawn(async move {
                editor.move_releases_to_cloud(ids).await.unwrap();
            })
            .detach()
    }
}
