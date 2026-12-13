//! The apps' reads: each screen's SQL over the domains' fragments, with the
//! record the read generates for the app.

pub mod admin_changes;
pub mod album_grid;
pub mod album_head;
pub mod album_release;
pub mod album_release_choices;
pub mod album_track_list;
pub mod artist_list;
pub mod artist_search;
pub mod browse_tracks;
pub mod composer_list;
pub mod composer_page;
pub mod download_queue;
pub mod invites;
mod list_sort;
#[cfg(test)]
mod list_window_cost_tests;
pub mod members;
#[cfg(desktop)]
pub mod output_rows;
pub mod person_albums;
pub mod person_members;
pub mod person_page;
pub mod person_pictures;
pub mod person_text;
pub mod phone_releases;
pub mod preferences;
pub mod recorded_storage;
pub mod release_details;
#[cfg(desktop)]
pub mod release_files;
pub mod release_gallery;
pub mod release_storage;
pub mod saving;
#[cfg(desktop)]
pub mod storage_inspector;
pub(crate) mod storage_list;
pub mod storage_queues;
pub mod storage_row;
pub mod storage_selection;
pub mod sync_activity;
pub mod sync_status;
pub mod transfer_rows;
pub mod work_page;
pub mod work_rows;

/// A person's image at the version a row read; `None` when the person has
/// none.
fn person_image(
    person_id: String,
    version: Option<String>,
) -> Option<bae_bridge_shared::BridgeImageRef> {
    bae_records::person_image_ref(&person_id, version)
}

#[cfg(test)]
mod tests {
    use bae_records::test_fixtures::bulk_library;
    use bae_store::test_fixtures::kept_store::KeptSeeds;
    use bae_store::Store;
    use std::future::Future;
    use std::path::Path;
    use std::pin::Pin;

    /// Rows `start..end` of the records' [`bulk_library`], as a kept seed's
    /// rows: albums, each with an artist, a release and a work.
    pub(super) fn seed<'a>(
        store: &'a Store,
        _originals: &'a Path,
        start: u64,
        end: u64,
    ) -> Pin<Box<dyn Future<Output = ()> + 'a>> {
        Box::pin(async move {
            store.write(move |sql| bulk_library::insert_on(&sql, start, end)).await.unwrap()
        })
    }

    /// A library of 300 albums, made once and copied by each test.
    const LIBRARY: KeptSeeds =
        KeptSeeds { schema: bae_app_base::SCHEMA, version: 1, sizes: &[300], seed };

    /// A copy of [`LIBRARY`].
    pub(super) async fn library() -> (Store, bae_util::test_files::TestFolder) {
        LIBRARY.seeded_copy(300).await
    }
}
