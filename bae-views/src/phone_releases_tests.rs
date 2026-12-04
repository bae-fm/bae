//! The phones' release list: its rows, their order, where each release's
//! files are, and the count under each filter, as releases are written and
//! uploaded.

use super::*;
use crate::sync_activity::tests::{queue_upload, run_on_library_with_storage};
use bae_records::test_fixtures::storage_listing::{
    insert_file, write_library, RELEASE_EARLY, RELEASE_LATE,
};

async fn rows(views: &LibraryViews, filter: PhoneReleaseFilter) -> Vec<PhoneReleaseRow> {
    let mut query = views.subscribe_phone_releases(filter);
    query.next_inline().await.expect("the query stays open").unwrap()
}

async fn counts(views: &LibraryViews, filter: PhoneReleaseFilter) -> PhoneReleaseCounts {
    let mut query = views.subscribe_phone_release_counts(filter);
    query.next_inline().await.expect("the query stays open").unwrap()
}

/// Each filter lists the releases it keeps by album title, with the album's
/// title and credits, the files' size and where they are, and its count and
/// size agree with its rows, before and after a release is uploaded.
#[test]
fn each_filter_lists_its_releases_and_counts_them() {
    run_on_library_with_storage(async |store, originals| {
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
        let views = LibraryViews::new(store.clone());

        let all = rows(&views, PhoneReleaseFilter::All).await;
        let titles: Vec<_> = all.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, ["Album Title A", "Album Title B"]);
        assert_eq!(all.iter().map(|row| row.total_size).collect::<Vec<_>>(), [10, 20]);
        assert!(all.iter().all(|row| row.place == PhoneReleasePlace::OnAnotherDevice));
        assert!(rows(&views, PhoneReleaseFilter::Pinned).await.is_empty());
        assert_eq!(rows(&views, PhoneReleaseFilter::NotPinned).await, all);
        assert_eq!(
            counts(&views, PhoneReleaseFilter::All).await,
            PhoneReleaseCounts { releases: 2, total_size: 30 }
        );
        assert_eq!(
            counts(&views, PhoneReleaseFilter::Pinned).await,
            PhoneReleaseCounts { releases: 0, total_size: 0 }
        );

        queue_upload(store, RELEASE_EARLY).await;
        store.set_uploads_paused(false).await.unwrap();
        store.retry_uploads_now().await.unwrap();
        store.set_uploads_paused(true).await.unwrap();

        let all = rows(&views, PhoneReleaseFilter::All).await;
        assert_eq!(all[1].place, PhoneReleasePlace::OnAnotherDevice);
        assert_ne!(all[0].place, PhoneReleasePlace::OnAnotherDevice);
        let pinned = rows(&views, PhoneReleaseFilter::Pinned).await;
        let not_pinned = rows(&views, PhoneReleaseFilter::NotPinned).await;
        assert_eq!(pinned.len() + not_pinned.len(), 2);
        assert!(pinned.iter().all(|row| row.place == PhoneReleasePlace::Pinned));
        assert!(not_pinned.iter().all(|row| row.place != PhoneReleasePlace::Pinned));
        for (filter, listed) in [
            (PhoneReleaseFilter::All, &all),
            (PhoneReleaseFilter::Pinned, &pinned),
            (PhoneReleaseFilter::NotPinned, &not_pinned),
        ] {
            assert_eq!(
                counts(&views, filter).await,
                PhoneReleaseCounts {
                    releases: listed.len() as u64,
                    total_size: listed.iter().map(|row| row.total_size).sum(),
                },
                "{filter:?}"
            );
        }
    });
}
