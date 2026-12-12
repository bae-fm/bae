//! The apps' reads: each screen's SQL over the domains' fragments, with the
//! record the read generates for the app.

pub mod admin_changes;
pub mod album_grid;
pub mod album_release;
pub mod artist_list;
pub mod composer_list;
pub mod invites;
mod list_sort;
#[cfg(test)]
mod list_window_cost_tests;
pub mod members;
pub mod person_text;
pub mod preferences;
pub mod recorded_storage;
pub mod release_details;
pub mod release_storage;
pub mod saving;
pub mod storage_queues;
pub mod work_rows;

/// A person's image at the version a row read; `None` when the person has
/// none.
fn person_image(
    person_id: String,
    version: Option<String>,
) -> Option<crate::types::BridgeImageRef> {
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

    /// `page`'s values, one per pull, as a media browser pulls a page.
    pub(super) fn page_values<Row: Clone + PartialEq + Send + 'static>(
        page: coven::LiveQuery<Vec<Row>, bae_store::DbError>,
    ) -> bae_store::live_query::LiveValues<Vec<Row>> {
        bae_store::live_query::LiveValues::new(
            page,
            tokio_util::sync::CancellationToken::new(),
            coven::task::HeardBugs::shared(),
            bae_store::live_query::UnreturnedResults::new(),
        )
    }

    /// The page's next value.
    pub(super) async fn next_page<Row: Clone + PartialEq + Send + 'static>(
        values: &bae_store::live_query::LiveValues<Vec<Row>>,
    ) -> Vec<Row> {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, values.next())
            .await
            .expect("a page answers")
            .expect("the page reads")
    }

    /// A library of 300 albums, made once and copied by each test.
    const LIBRARY: KeptSeeds =
        KeptSeeds { schema: bae_app_base::SCHEMA, version: 1, sizes: &[300], seed };

    /// A copy of [`LIBRARY`].
    pub(super) async fn library() -> (Store, bae_util::test_files::TestFolder) {
        LIBRARY.seeded_copy(300).await
    }
}
