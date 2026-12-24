//! The key at a position of the import list, where a jump starts.

use super::key_at;
use bae_import::import_list::tests::{items_sequence, ordered, unkeyed, view, LibLibrary as _};
use bae_import::tables::test_library::Library;
use bae_import::{ImportListOrder, ImportListRequest, TriageTab};
use bae_store::list_windows::OrderKey;
use bae_store::ListWindow;

/// The key at `position` of the list `list` shows.
async fn read_key(lib: &Library, list: &ImportListRequest, position: u64) -> Option<OrderKey> {
    let list = list.clone();
    lib.db.read(move |sql| key_at(&sql, &list, position)).await.unwrap()
}

/// Check that a window from the key at each position of a list in `order`, a
/// group among its items, starts at that position's item.
async fn keys_start_windows_at_their_positions(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("A") + lib.scan("Box/1") + lib.scan("Box/2") + lib.scan("C")).await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, order));
    let import_list = lib.import_list();
    let top = import_list.read_import_window(list.clone(), ListWindow::top(10)).await.unwrap();
    let everything = unkeyed(&top.rows);
    assert_eq!(everything.len(), 5, "four releases and the group's header");
    for (position, item) in (0..).zip(&everything) {
        let key = read_key(&lib, &list, position).await.expect("the list has items");
        let from_key = ListWindow { from: Some(key), limit: 1 };
        let window = import_list.read_import_window(list.clone(), from_key).await.unwrap();
        assert_eq!(unkeyed(&window.rows), std::slice::from_ref(item), "position {position}");
    }
}

#[tokio::test]
async fn a_key_starts_a_window_at_its_position_newest_first() {
    keys_start_windows_at_their_positions(ImportListOrder::NewestFirst).await;
}

#[tokio::test]
async fn a_key_starts_a_window_at_its_position_oldest_first() {
    keys_start_windows_at_their_positions(ImportListOrder::OldestFirst).await;
}

#[tokio::test]
async fn a_key_starts_a_window_at_its_position_path_ascending() {
    keys_start_windows_at_their_positions(ImportListOrder::PathAscending).await;
}

#[tokio::test]
async fn a_key_starts_a_window_at_its_position_path_descending() {
    keys_start_windows_at_their_positions(ImportListOrder::PathDescending).await;
}

/// A jump past the end starts at the last item, and a list with no items has
/// no key.
#[tokio::test]
async fn a_jump_past_the_end_starts_at_the_last_item() {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    let list = ImportListRequest::of(view(TriageTab::Pending));
    assert_eq!(read_key(&lib, &list, 0).await, None);

    lib.write(lib.scan("A") + lib.scan("B") + lib.scan("C")).await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, ImportListOrder::PathAscending));
    let from = Some(read_key(&lib, &list, 5).await.expect("the list has items"));
    let window =
        lib.import_list().read_import_window(list, ListWindow { from, limit: 5 }).await.unwrap();
    assert_eq!(items_sequence(&unkeyed(&window.rows)), ["candidate C"]);
}

/// Check that the key at a position of a list in `order` is read in one
/// statement.
async fn the_key_is_read_in_one_statement(order: ImportListOrder) {
    let lib = Library::over(bae_app_base::SCHEMA).await;
    lib.write(lib.scan("A") + lib.scan("B")).await;
    let list = ImportListRequest::of(ordered(TriageTab::Pending, order));
    let log = lib.db.record_statements_for_test().await.unwrap();
    read_key(&lib, &list, 1).await.expect("the list has items");
    assert_eq!(log.take().len(), 1);
}

#[tokio::test]
async fn a_key_is_read_in_one_statement_newest_first() {
    the_key_is_read_in_one_statement(ImportListOrder::NewestFirst).await;
}

#[tokio::test]
async fn a_key_is_read_in_one_statement_oldest_first() {
    the_key_is_read_in_one_statement(ImportListOrder::OldestFirst).await;
}

#[tokio::test]
async fn a_key_is_read_in_one_statement_path_ascending() {
    the_key_is_read_in_one_statement(ImportListOrder::PathAscending).await;
}

#[tokio::test]
async fn a_key_is_read_in_one_statement_path_descending() {
    the_key_is_read_in_one_statement(ImportListOrder::PathDescending).await;
}
