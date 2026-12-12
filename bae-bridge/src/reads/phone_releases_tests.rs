//! The phones' release list: its rows, their order, where each release's
//! files are, and the count under each filter, as releases are written and
//! uploaded.

use super::*;
use bae_records::test_fixtures::storage_listing::{
    insert_file, write_library, RELEASE_EARLY, RELEASE_LATE,
};
use bae_views::test_storage::{queue_upload, run_on_library_with_storage};

async fn window(
    store: &Store,
    filter: BridgePhoneReleaseFilter,
    window: ListWindow,
) -> WindowRead<BridgePhoneReleaseRow> {
    let mut query = subscribe_phone_release_window(store, filter, window);
    query.next_inline().await.expect("the query stays open").result.unwrap()
}

async fn rows(store: &Store, filter: BridgePhoneReleaseFilter) -> Vec<BridgePhoneReleaseRow> {
    window(store, filter, ListWindow::top(1_000))
        .await
        .rows
        .into_iter()
        .map(|(row, _)| row)
        .collect()
}

async fn counts(store: &Store, filter: BridgePhoneReleaseFilter) -> PhoneReleaseCounts {
    let mut query = subscribe_phone_release_counts(store, filter);
    query.next_inline().await.expect("the query stays open").unwrap()
}

/// A library of two releases, the first uploaded.
fn on_uploaded_library(test: impl AsyncFnOnce(&Store) + Send + 'static) {
    run_on_library_with_storage(bae_app_base::SCHEMA, async |store, _storage, originals| {
        write_library(&bae_records::test_fixtures::test_records(store)).await;
        insert_file(
            store,
            originals,
            ("d3edb846-9b0b-4a64-b0f6-3f117b686bc0", RELEASE_EARLY, "a.jpg", 10),
        )
        .await;
        insert_file(
            store,
            originals,
            ("161dd6f3-3bdd-4312-b5d3-8b9d83b53694", RELEASE_LATE, "b.jpg", 20),
        )
        .await;
        queue_upload(store, RELEASE_EARLY).await;
        store.set_uploads_paused(false).await.unwrap();
        store.retry_uploads_now().await.unwrap();
        store.set_uploads_paused(true).await.unwrap();
        test(store).await;
    });
}

/// The list lists releases by album title with their credits, size and place:
/// the uploaded one is stored here, the other is on this device only.
#[test]
fn the_list_shows_each_release_by_title_with_its_size_and_place() {
    on_uploaded_library(async |store| {
        let all = rows(store, BridgePhoneReleaseFilter::All).await;
        let titles: Vec<_> = all.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, ["Album Title A", "Album Title B"]);
        assert_eq!(all.iter().map(|row| row.total_size).collect::<Vec<_>>(), [10, 20]);
        assert_ne!(all[0].place, BridgePhoneReleasePlace::OnAnotherDevice);
        assert_eq!(all[1].place, BridgePhoneReleasePlace::OnAnotherDevice);
    });
}

/// Pinned keeps the releases whose place is Pinned, and Not pinned every other.
#[test]
fn the_filters_split_the_list_by_whether_the_phone_keeps_every_file() {
    on_uploaded_library(async |store| {
        let all = rows(store, BridgePhoneReleaseFilter::All).await;
        let pinned = rows(store, BridgePhoneReleaseFilter::Pinned).await;
        let not_pinned = rows(store, BridgePhoneReleaseFilter::NotPinned).await;
        assert!(pinned.iter().all(|row| row.place == BridgePhoneReleasePlace::Pinned));
        assert!(not_pinned.iter().all(|row| row.place != BridgePhoneReleasePlace::Pinned));
        assert_eq!(pinned.len() + not_pinned.len(), all.len());
    });
}

async fn counts_agree_with_rows(store: &Store, filter: BridgePhoneReleaseFilter) {
    let listed = rows(store, filter).await;
    assert_eq!(
        counts(store, filter).await,
        PhoneReleaseCounts {
            releases: listed.len() as u64,
            total_size: listed.iter().map(|row| row.total_size).sum(),
        }
    );
}

#[test]
fn the_count_under_all_is_its_rows_count_and_size() {
    on_uploaded_library(async |store| {
        counts_agree_with_rows(store, BridgePhoneReleaseFilter::All).await;
    });
}

#[test]
fn the_count_under_pinned_is_its_rows_count_and_size() {
    on_uploaded_library(async |store| {
        counts_agree_with_rows(store, BridgePhoneReleaseFilter::Pinned).await;
    });
}

#[test]
fn the_count_under_not_pinned_is_its_rows_count_and_size() {
    on_uploaded_library(async |store| {
        counts_agree_with_rows(store, BridgePhoneReleaseFilter::NotPinned).await;
    });
}

/// A window from a row's key starts at that row, the key at a position is that
/// row's, and the rows before a key are the rows above it.
#[test]
fn a_window_from_a_key_starts_at_its_row_and_the_key_at_a_position_names_it() {
    on_uploaded_library(async |store| {
        let all = window(store, BridgePhoneReleaseFilter::All, ListWindow::top(1_000)).await;
        let (second, key) = &all.rows[1];
        let from = ListWindow { from: Some(key.clone()), limit: 1_000 };
        let started = window(store, BridgePhoneReleaseFilter::All, from).await;
        assert_eq!(started.rows.len(), 1);
        assert_eq!(started.rows[0].0.release_id, second.release_id);

        let at = phone_release_key_at(store, BridgePhoneReleaseFilter::All, 1).await.unwrap();
        assert_eq!(at.as_ref(), Some(key));
        let past = phone_release_key_at(store, BridgePhoneReleaseFilter::All, 9).await.unwrap();
        assert_eq!(past.as_ref(), Some(key), "a position past the end names the last row");

        let mut before =
            subscribe_phone_release_position(store, BridgePhoneReleaseFilter::All, key.clone());
        assert_eq!(before.next_inline().await.expect("the query stays open").result.unwrap(), 1);
    });
}

/// An empty filter has no key at any position.
#[test]
fn a_list_with_no_rows_has_no_key() {
    on_uploaded_library(async |store| {
        let pinned = rows(store, BridgePhoneReleaseFilter::Pinned).await;
        let key = phone_release_key_at(store, BridgePhoneReleaseFilter::Pinned, 0).await.unwrap();
        assert_eq!(key.is_none(), pinned.is_empty());
    });
}
