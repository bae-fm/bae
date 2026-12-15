//! The reads of the import list against a records, each its own live query:
//! what reruns each, what it withholds, how Done follows what this device
//! imported, and that the windows of a chain hold every row exactly once.

use super::*;
use crate::tests::*;
use bae_import_tables::tests::scan_candidate;
use bae_import_tables::tests::*;
use bae_records::test_fixtures::live_query::{live_db, RELEASE_ID};
use bae_store::list_windows::OrderKey;
use bae_store::test_fixtures::empty_db;
use bae_store::test_fixtures::window_cost::{offsets, report, LIMIT, RUNS};
use bae_store::ListWindow;
use bae_util::test_channels::HANG_GUARD;
use std::time::Duration;
use std::time::Instant;

fn candidate_names(items: &[crate::ImportListItem]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            crate::ImportListItem::Candidate { row, .. } => Some(row.folder_name.clone()),
            _ => None,
        })
        .collect()
}

/// The first `limit` items of the list, with no end.
fn first(limit: u64) -> ListWindow {
    ListWindow::top(limit)
}

/// Up to `limit` items, starting at `key`, with no end key.
fn from(key: &OrderKey, limit: u64) -> ListWindow {
    ListWindow { from: Some(key.clone()), limit }
}

/// The next value of `live` that `accept` admits.
async fn next_until<T, Request: Clone + PartialEq + Send + Sync + 'static>(
    live: &mut coven::ReconfigurableLiveQuery<Request, T, DbError>,
    what: &str,
    accept: impl Fn(&T) -> bool,
) -> T
where
    T: Clone + PartialEq + Send + 'static,
{
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = live.next_inline().await.expect("the query stays open").result.unwrap();
            if accept(&value) {
                return value;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the list reaches {what}"))
}

/// The next count of `live` that `accept` admits.
async fn count_until(
    live: &mut coven::LiveQuery<crate::list::ImportListCount, DbError>,
    what: &str,
    accept: impl Fn(&crate::list::ImportListCount) -> bool,
) -> crate::list::ImportListCount {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = live.next_inline().await.expect("the query stays open").unwrap();
            if accept(&value) {
                return value;
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("the count reaches {what}"))
}

#[tokio::test]
async fn import_list_moves_a_row_to_done_when_this_device_imports_its_files() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let candidate = scan_finished(&db, root, "release").await;

    let list = in_path_order(bae_import_base::TriageTab::Pending);
    let mut window = import_list.subscribe_import_window(list.clone(), first(50));
    let mut count = import_list.subscribe_import_count(list.clone());
    let initial = window.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&initial.rows)), ["release"]);
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 1);
    let initial_counts = import_list.load_tab_counts().await.unwrap();
    assert_eq!((initial_counts.pending, initial_counts.done), (1, 0));

    imported_release(&db, &candidate).await;

    let imported = next_until(&mut window, "an empty Pending", |read| read.rows.is_empty()).await;
    assert!(imported.rows.is_empty(), "Pending no longer holds the row");
    assert_eq!(count_until(&mut count, "no rows", |count| count.rows == 0).await.rows, 0);
    assert_eq!(import_list.load_tab_counts().await.unwrap().done, 1);
}

/// A release in the library that this device did not import — one another
/// device imported from the same files and synced here — leaves the folder in
/// Found like any other.
#[tokio::test]
async fn a_release_this_device_did_not_import_leaves_the_folder_in_found() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let candidate = scan_finished(&db, root, "release").await;
    assert!(records.find_release_by_id(RELEASE_ID).await.unwrap().is_some());

    let counts = import_list.load_tab_counts().await.unwrap();
    assert_eq!((counts.pending, counts.done), (1, 0));
    let detail = import_list.load_import_candidate(&candidate.key()).await.unwrap().unwrap();
    assert!(detail.draft().is_some(), "the folder holds a draft, as one nobody imported does");
}

/// Done is keyed by the folder's hash, not its path: a folder imported here
/// and then moved or renamed is Done where it is now.
#[tokio::test]
async fn a_moved_folder_stays_done() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let imported = scan_finished(&db, root, "release").await;
    imported_release(&db, &imported).await;

    let moved = scan_finished(&db, root, "renamed").await;
    assert_eq!(moved.files.content_hash(), imported.files.content_hash());
    let list = in_path_order(bae_import_base::TriageTab::Done);
    let read = import_list.read_import_window(list.clone(), first(50)).await.unwrap();
    assert_eq!(candidate_names(&unkeyed(&read.rows)), vec!["renamed".to_string()]);
    assert_eq!(import_list.load_tab_counts().await.unwrap().pending, 0);
}

/// Deleting the release takes this device's record of the import with it, so
/// its folder is back in Found.
#[tokio::test]
async fn deleting_the_release_puts_its_folder_back_in_found() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let candidate = scan_finished(&db, root, "release").await;
    let release = imported_release(&db, &candidate).await;

    let list = in_path_order(bae_import_base::TriageTab::Done);
    let mut count = import_list.subscribe_import_count(list.clone());
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 1);

    bae_records::test_fixtures::delete_release(
        &bae_records::test_fixtures::test_records(&db),
        &release.id,
    )
    .await;
    count_until(&mut count, "no rows in Done", |count| count.rows == 0).await;
    assert_eq!(import_list.load_tab_counts().await.unwrap().pending, 1);
}

/// Folders scanned into a list of `names`, in path order, and the list.
async fn scanned_list(names: &[&str]) -> (Library, ImportListRequest) {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(scanned_with_states(&lib, names)).await;
    let list = ImportListRequest::of(ordered(
        bae_import_base::TriageTab::Pending,
        crate::ImportListOrder::PathAscending,
    ));
    (lib, list)
}

/// Wait for the window's next value, so the window has no pending rerun when
/// the next write commits.
async fn settled<T: Clone + PartialEq + Send + 'static, Request>(
    window: &mut coven::ReconfigurableLiveQuery<Request, T, DbError>,
) where
    Request: Clone + PartialEq + Send + Sync + 'static,
{
    window.next_inline().await.expect("the query stays open");
}

/// A scan item reruns the window that holds it and the count, and every
/// other window of the list too: a window keeps a group's header while any
/// member matches (`Kept`), which reads the placement through a correlated
/// subquery, so coven cannot bound a window's rerun at its last row, and
/// only the rows the window delivers tell a rerun apart.
/// The test checks that coven reruns both windows for a scan item; a write
/// the list does not read
/// (`import_list_withholds_a_commit_that_changes_nothing_it_reads`) reruns
/// nothing.
#[tokio::test]
async fn a_scan_item_reruns_the_windows_and_the_count() {
    let (lib, list) = scanned_list(&["A", "B", "C", "D", "E", "F"]).await;
    let import_list = lib.import_list();
    let middle = import_list.import_key_at(list.clone(), 3).await.unwrap().unwrap();
    let mut above = import_list.subscribe_import_window(list.clone(), first(3));
    let mut below = import_list.subscribe_import_window(list.clone(), from(&middle, 50));
    let mut count = import_list.subscribe_import_count(list.clone());
    settled(&mut above).await;
    settled(&mut below).await;
    count.next_inline().await.expect("the query stays open").unwrap();

    lib.run(lib.scan("Z")).await;
    assert!(below.is_marked_for_rerun(), "Z sorts into the lower window");
    assert!(above.is_marked_for_rerun(), "coven bounds neither window's rerun at its last row");
    assert!(count.is_marked_for_rerun());
    let grown = below.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&grown.rows)).last().map(String::as_str), Some("Z"));
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 7);

    lib.run(lib.scan("A0")).await;
    assert!(above.is_marked_for_rerun(), "A0 sorts into the upper window");
    let grown = above.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&grown.rows)), ["A", "A0", "B"]);
}

/// Scans the folders and opens a list that shows the ones whose name contains
/// "wanted".
async fn searching_list(names: &[&str]) -> (Library, ImportListRequest) {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(scanned_with_states(&lib, names)).await;
    let list = ImportListRequest::of(crate::ImportListView {
        search: crate::SearchText::of("wanted"),
        ..ordered(bae_import_base::TriageTab::Pending, crate::ImportListOrder::PathAscending)
    });
    (lib, list)
}

/// A search's window is a live query of its own: it delivers the matching
/// rows with no count subscribed, and the count, read after, holds the same
/// rows.
#[tokio::test]
async fn a_search_window_delivers_without_its_count() {
    let (lib, list) =
        searching_list(&["A wanted", "B other", "C wanted", "D other", "E wanted"]).await;
    let import_list = lib.import_list();
    let mut window = import_list.subscribe_import_window(list.clone(), first(50));
    let delivered = window.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&delivered.rows)), ["A wanted", "C wanted", "E wanted"]);
    let count =
        import_list.subscribe_import_count(list.clone()).next_inline().await.unwrap().unwrap();
    assert_eq!(count.rows, 3);
}

/// A scan item that matches a search reruns the count and the window that
/// holds it, and the other windows too, as for a list with no search
/// (`a_scan_item_reruns_the_windows_and_the_count`).
#[tokio::test]
async fn a_scan_item_reruns_the_search_window_holding_it_and_the_count() {
    let (lib, list) =
        searching_list(&["A wanted", "B wanted", "C wanted", "D wanted", "E wanted", "F wanted"])
            .await;
    let import_list = lib.import_list();
    let middle = import_list.import_key_at(list.clone(), 3).await.unwrap().unwrap();
    let mut above = import_list.subscribe_import_window(list.clone(), first(3));
    let mut below = import_list.subscribe_import_window(list.clone(), from(&middle, 50));
    let mut count = import_list.subscribe_import_count(list.clone());
    settled(&mut above).await;
    settled(&mut below).await;
    count.next_inline().await.expect("the query stays open").unwrap();

    lib.run(lib.scan("Z wanted")).await;
    assert!(below.is_marked_for_rerun(), "the lower window holds Z wanted");
    assert!(above.is_marked_for_rerun(), "coven bounds neither window's rerun at its last row");
    assert!(count.is_marked_for_rerun());
    let grown = below.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&grown.rows)).last().map(String::as_str), Some("Z wanted"));
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 7);
}

/// A commit that touches a table the windows do not read does not read them
/// again: the tab does not re-render for a write it cannot show.
#[tokio::test]
async fn import_list_withholds_a_commit_that_changes_nothing_it_reads() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for name in ["first", "second"] {
        tables.save_folder_scan_item(root, generation, &scan_candidate(root, name)).await.unwrap();
    }
    tables.finish_folder_scan(root, generation, None).await.unwrap();

    let list = in_path_order(bae_import_base::TriageTab::Pending);
    let mut window = import_list.subscribe_import_window(list.clone(), first(50));
    let mut count = import_list.subscribe_import_count(list.clone());
    settled(&mut window).await;
    count.next_inline().await.expect("the query stays open").unwrap();

    // What a walk records about the directories it read: the list projects
    // candidates, and never reads this.
    tables.record_folder_scan_directories(root, &[(root.to_path_buf(), 1234)]).await.unwrap();
    assert!(!window.is_marked_for_rerun());
    assert!(!count.is_marked_for_rerun());
}

/// The windows are live queries over the scan tables, so a scan item written
/// while someone is watching reruns the window that holds it. A
/// candidate's rows span several tables; a dependency missed on any of them
/// would leave the list showing the previous scan until something unrelated
/// changed.
#[tokio::test]
async fn import_list_wakes_on_a_scan_item() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "first")).await.unwrap();

    let list = in_path_order(bae_import_base::TriageTab::Pending);
    let mut window = import_list.subscribe_import_window(list.clone(), first(50));
    let initial = window.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(candidate_names(&unkeyed(&initial.rows)), vec!["first".to_string()]);

    tables.save_folder_scan_item(root, generation, &scan_candidate(root, "second")).await.unwrap();
    let grown = next_until(&mut window, "both folders", |read| read.rows.len() == 2).await;
    assert_eq!(
        candidate_names(&unkeyed(&grown.rows)),
        vec!["first".to_string(), "second".to_string()]
    );
}

/// A rescan re-confirms every folder it walks by moving its row to the new
/// generation, and on an unchanged folder that is all it writes. Nothing the
/// list shows moves with it, so the list stays asleep: a whole-queue read per
/// re-confirmed folder kept the list reading back to back for as long as a
/// startup rescan of a large folder lasted.
#[tokio::test]
async fn import_list_sleeps_through_a_rescan_that_reconfirms_its_candidates() {
    let (db, _temp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = &bae_import_base::watched_path::host_root("/music");
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    for name in ["first", "second"] {
        tables.save_folder_scan_item(root, generation, &scan_candidate(root, name)).await.unwrap();
    }
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    let rescan = tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    tables
        .hold_root_scans(bae_import_base::folder_scan_status::HeldRootScans::from([(
            root.clone(),
            bae_import_base::folder_scan_status::HeldRootScan::Running,
        )]))
        .await
        .unwrap();

    let list = in_path_order(bae_import_base::TriageTab::Pending);
    let mut window = import_list.subscribe_import_window(list.clone(), first(50));
    let mut count = import_list.subscribe_import_count(list.clone());
    let mut scans = tables.subscribe_scanning_folders();
    settled(&mut window).await;
    count.next_inline().await.expect("the query stays open").unwrap();
    scans.next_inline().await.expect("the query stays open").unwrap();

    for name in ["first", "second"] {
        tables.save_folder_scan_item(root, rescan, &scan_candidate(root, name)).await.unwrap();
    }
    // The re-confirmed folders move the scan's found count, and nothing the
    // list's windows or count read.
    tokio::time::timeout(HANG_GUARD, scans.next_inline())
        .await
        .expect("the re-confirmed folders move the scanning folders' count")
        .expect("the query stays open")
        .unwrap();
    assert!(!window.is_marked_for_rerun());
    assert!(!count.is_marked_for_rerun());
}

/// Read the list as a view scrolling through it reads it: each window from
/// the key of the last one's last row, `page` items past it, to a window
/// that holds fewer rows than its limit.
async fn chain(
    import_list: &ImportList,
    list: &ImportListRequest,
    page: u64,
) -> Vec<crate::list::ImportListItem> {
    let mut items = Vec::new();
    let mut window = first(page);
    loop {
        // A window after the first starts at the row the last one ended at.
        let repeated = usize::from(window.from.is_some());
        let limit = window.limit;
        let rows = import_list.read_import_window(list.clone(), window).await.unwrap().rows;
        let last = rows.last().map(|(_, key)| key.clone());
        let full = rows.len() as u64 == limit;
        items.extend(rows.into_iter().skip(repeated).map(|(item, _key)| item));
        match last {
            Some(last) if full => window = from(&last, page + 1),
            _ => return items,
        }
    }
}

/// The whole list as one window reads it.
async fn whole(
    import_list: &ImportList,
    list: &ImportListRequest,
) -> Vec<crate::list::ImportListItem> {
    let rows = import_list.read_import_window(list.clone(), first(u64::MAX)).await.unwrap().rows;
    rows.into_iter().map(|(item, _key)| item).collect()
}

/// In each order, a list of grouped and ungrouped releases, some dated, read
/// as a chain of windows holds every item exactly once, in the order one
/// window over the whole list holds them, as many items as the list counts,
/// and a window from the key at any position starts at that position's item;
/// and so it does after a scan adds folders.
///
/// The time goes to the reads, not to the store: each of the four orders reads
/// 360 folders' list whole, in chains of 7 and 64 and by a jump at every
/// eleventh position, before and after the scan. Each read is a check of the
/// list at one position, so the test cannot read less and keep every order.
#[tokio::test(flavor = "multi_thread")]
async fn a_chain_of_windows_holds_every_item_once_across_a_scan() {
    use crate::ImportListOrder;
    use crate::ImportListView;
    use crate::PendingFilter;
    // The order is the list's request, not the store's state: one store holds
    // the folders, and each order reads it before and after the scan.
    let orders = [
        ImportListOrder::NewestFirst,
        ImportListOrder::OldestFirst,
        ImportListOrder::PathAscending,
        ImportListOrder::PathDescending,
    ];
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    let list_of = |order| {
        ImportListRequest::of(ImportListView {
            tab: bae_import_base::TriageTab::Pending,
            search: None,
            pending_filter: PendingFilter::All,
            order,
        })
    };
    grow_mixed_import_list(&db, &tmp, 0, 300).await;
    let mut before = Vec::new();
    for order in orders {
        let everything = every_position(&import_list, &list_of(order)).await;
        assert!(everything.len() > 300, "the groups' headers are items too");
        before.push(everything.len());
    }
    grow_mixed_import_list(&db, &tmp, 300, 360).await;
    for (order, before) in orders.into_iter().zip(before) {
        let grown = every_position(&import_list, &list_of(order)).await;
        assert!(grown.len() > before, "{order:?}, after the scan");
    }
}

/// The whole list, having checked that it counts as many items as one window
/// over it holds, that chains of windows hold the same items, and that the
/// key at each of a spread of positions starts a window at that item and
/// has that position.
async fn every_position(
    import_list: &ImportList,
    list: &ImportListRequest,
) -> Vec<crate::list::ImportListItem> {
    let order = list.view.order;
    let everything = whole(import_list, list).await;
    let count =
        import_list.read_import_list_for_test(list.clone(), Vec::new()).await.unwrap().count;
    assert_eq!(count.rows, everything.len() as u64, "{order:?}");
    for page in [7, 64] {
        assert_eq!(chain(import_list, list, page).await, everything, "{order:?}, pages of {page}");
    }
    let last = everything.len() as u64 - 1;
    let offsets = (0..last).step_by(11).chain([last]);
    assert_jumps_read(import_list, list, &everything, offsets).await;
    everything
}

/// A text-filtered list read as a chain holds what one window over it holds,
/// to its end: each window reads the tab's rows in order and tests them one
/// by one, and a jump reads the same rows the chain does.
#[tokio::test(flavor = "multi_thread")]
async fn a_chain_over_a_filtered_list_holds_what_a_jump_reads() {
    use crate::ImportListOrder;
    use crate::ImportListView;
    use crate::PendingFilter;
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    grow_import_list(&db, &tmp, 0, 500).await;
    let list = ImportListRequest::of(ImportListView {
        tab: bae_import_base::TriageTab::Pending,
        search: crate::SearchText::of("Album 1"),
        pending_filter: PendingFilter::All,
        order: ImportListOrder::PathAscending,
    });
    let everything = whole(&import_list, &list).await;
    assert!(everything.len() > 40, "the filter keeps enough rows to scroll through");
    assert_eq!(chain(&import_list, &list, 10).await, everything);
    let offsets = [0, 10, 25, 40, everything.len() as u64 - 1];
    assert_jumps_read(&import_list, &list, &everything, offsets).await;
}

/// Check that the key at each of `offsets` in `list`, which holds
/// `everything`, starts a window at that position's item and has that
/// position.
async fn assert_jumps_read(
    import_list: &ImportList,
    list: &ImportListRequest,
    everything: &[crate::list::ImportListItem],
    offsets: impl IntoIterator<Item = u64>,
) {
    let order = list.view.order;
    for offset in offsets {
        let key = import_list.import_key_at(list.clone(), offset).await.unwrap().unwrap();
        let window = import_list.read_import_window(list.clone(), from(&key, 10)).await.unwrap();
        let wanted: Vec<_> = everything.iter().skip(offset as usize).take(10).cloned().collect();
        let held: Vec<_> = window.rows.into_iter().map(|(item, _key)| item).collect();
        assert_eq!(held, wanted, "{order:?}, a window from the key at {offset}");
        let position = import_list
            .subscribe_import_position(list.clone(), key)
            .next_inline()
            .await
            .expect("the query stays open")
            .result
            .unwrap();
        assert_eq!(position, offset, "{order:?}, the position of the key at {offset}");
    }
}

/// A text-filtered list's count, which counts what its search finds, counts
/// again when a scan adds matching folders, and a request that folds every
/// group counts fewer items than the one that opens them, as a read with
/// nothing kept does.
#[tokio::test(flavor = "multi_thread")]
async fn a_filtered_import_lists_counts_follow_the_scan_and_the_folds() {
    use crate::ImportListOrder;
    use crate::ImportListView;
    use crate::PendingFilter;
    let (db, tmp) = empty_db(crate::TEST_SCHEMA).await;
    let import_list = crate::ImportList::new(db.clone());
    grow_grouped_import_list(&db, &tmp, 0, 100).await;
    let list = ImportListRequest::of(ImportListView {
        tab: bae_import_base::TriageTab::Pending,
        search: crate::SearchText::of("Album 1"),
        pending_filter: PendingFilter::All,
        order: ImportListOrder::PathAscending,
    });
    let mut query = import_list.subscribe_import_count(list.clone());
    let before = query.next_inline().await.unwrap().unwrap();
    assert_eq!(before.rows, whole(&import_list, &list).await.len() as u64);
    let folded = list.clone().folding_all();
    let hidden =
        import_list.read_import_list_for_test(folded.clone(), Vec::new()).await.unwrap().count;
    assert!(
        hidden.rows < before.rows,
        "folded groups hide their members: {hidden:?} of {before:?}"
    );
    assert_eq!(hidden.rows, whole(&import_list, &folded).await.len() as u64);
    grow_grouped_import_list(&db, &tmp, 100, 200).await;
    let fresh =
        import_list.read_import_list_for_test(list.clone(), Vec::new()).await.unwrap().count;
    let grown = count_until(&mut query, "the scan's folders", |count| *count == fresh).await;
    assert!(grown.rows > before.rows, "the scan's folders count: {grown:?} of {before:?}");
}

/// What the selected rows hold is a live query keyed by its request: new
/// keys read their rows on the same query, and a write to a row at the keys
/// reruns it.
#[tokio::test]
async fn the_selection_summary_follows_its_keys_and_their_rows() {
    let (lib, _list) = scanned_list(&["A", "B", "C"]).await;
    let import_list = lib.import_list();
    let mut selection = import_list.subscribe_import_selection();
    let requests = selection.requests();
    let first = selection.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(first.count, 0, "no key reads no row");
    requests.set([lib.key("A"), lib.key("B")].into_iter().collect()).unwrap();
    let read = selection.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(read.count, 2);
    lib.run(lib.skip("A")).await;
    assert!(selection.is_marked_for_rerun(), "a write to a selected row reruns the summary");
    let skipped = selection.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(skipped.count, 2, "the skipped row is still selected");
    assert!(skipped
        .offers
        .iter()
        .any(|offer| offer.action == bae_import_base::CandidateAction::Restore));
}

/// Scan `start..end` more folders into the import list, each its own album
/// folder under one of 100 artist folders, in a watched folder of their own.
pub(crate) async fn grow_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| {
        format!("Artist {:03}/Album {:06}", (i * 7) % 100, (i * 16807) % 999_983)
    })
    .await
}

/// Scan `start..end` more folders, in each ten of them five in a group of
/// their own and five in no group, most with a folder date several share and
/// every seventh with none. A later scan's dates are newer.
async fn grow_mixed_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) {
    scan_dated_folders(
        db,
        tmp,
        start,
        end,
        |i| match i % 10 {
            0..=4 => format!("Group {:05}/Album {i}", i / 10),
            _ => format!("Album {i}"),
        },
        |i| {
            (i % 7 != 0).then(|| {
                bae_import_base::folder_scanner::FolderDate::AddedToDirectory(
                    1_700_000_000 + (start + (i * 37) % 40) as i64,
                )
            })
        },
    )
    .await;
}

/// Scan `start..end` more folders as `Group {g:05}/Album {i}`, five albums to
/// a group, so every five albums have a header, all of them open.
async fn grow_grouped_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| format!("Group {:05}/Album {i}", i / 5)).await
}

/// Scan `start..end` more folders as `Album {i}`, none below another folder,
/// so the list holds no group.
async fn grow_flat_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| format!("Album {i}")).await
}

/// Scan the folders `name(start)..name(end)`, none with a folder date, into a
/// watched folder of their own.
async fn scan_folders(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
    name: impl Fn(u64) -> String,
) -> Duration {
    scan_dated_folders(db, tmp, start, end, name, |_| None).await
}

/// Scan the folders `name(start)..name(end)`, each with the folder date `date`
/// gives it, into a watched folder of their own.
async fn scan_dated_folders(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
    name: impl Fn(u64) -> String,
    date: impl Fn(u64) -> Option<bae_import_base::folder_scanner::FolderDate>,
) -> Duration {
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = tmp.create_folder(format!("watched-{start}"));
    let root = tmp.canonicalize(&root).to_str().unwrap().to_string();
    let started = Instant::now();
    tables.add_watched_import_folder(std::path::Path::new(&root)).await.unwrap();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(&root), bae_import_base::VolumeKind::Local)
        .await
        .unwrap();
    // In batches, as the scan writes what it reads.
    let ends: Vec<u64> = (start..end).step_by(1_000).map(|at| (at + 1_000).min(end)).collect();
    for (from, to) in (start..end).step_by(1_000).zip(ends) {
        let items = (from..to)
            .map(|i| {
                bae_import_tables::folder_scans::FolderEntryToWrite::Release(
                    bae_import_tables::folder_scans::ScanItemToWrite {
                        item: bae_import_base::folder_scanner::ScanItem::Valid(candidate(
                            std::path::Path::new(&root),
                            &name(i),
                        )),
                        seed: bae_import_tables::folder_scans::ScanItemSeed::Tags(None),
                        folder_date: date(i),
                    },
                )
            })
            .collect();
        tables
            .save_folder_scan_items(std::path::Path::new(&root), generation, items)
            .await
            .unwrap()
            .expect("the open scan takes the entries");
    }
    tables
        .finish_folder_scan(std::path::Path::new(&root), generation, None)
        .await
        .unwrap()
        .unwrap();
    started.elapsed()
}

#[path = "read_tests/cost.rs"]
pub mod cost;
