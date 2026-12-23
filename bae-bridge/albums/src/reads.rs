//! Live reads for the album grid, browse lists, album page and release details.

pub mod album_grid;
pub mod album_head;
pub mod album_release;
pub mod album_release_choices;
pub mod album_track_list;
pub mod artist_list;
pub mod browse_tracks;
pub mod composer_list;
mod list_sort;
#[cfg(test)]
mod list_window_cost_tests;
pub mod release_details;
#[cfg(desktop)]
pub mod release_files;
pub mod release_gallery;
pub mod release_storage;

#[cfg(test)]
mod tests {
    use bae_records::test_fixtures::bulk_library;
    use bae_store::test_fixtures::kept_store::KeptSeeds;
    use bae_store::Store;
    use std::future::Future;
    use std::path::Path;
    use std::pin::Pin;

    /// The name of [`seed`] in a [`KeptSeeds`].
    pub(super) const SEED_NAME: &str = concat!(module_path!(), "::seed");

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
    static LIBRARY: KeptSeeds = KeptSeeds {
        schema: bae_app_base::SCHEMA,
        version: 1,
        sizes: &[300],
        seed,
        seed_name: SEED_NAME,
    };

    /// A copy of [`LIBRARY`].
    pub(super) async fn library() -> (Store, bae_util::test_files::TestFolder) {
        LIBRARY.seeded_copy(300).await
    }
}
