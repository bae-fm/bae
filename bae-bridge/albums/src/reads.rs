//! Live reads for the album grid, browse lists, album page and release details.

pub mod album_grid;
pub mod album_head;
pub mod album_release;
pub mod album_release_choices;
pub mod album_track_list;
pub mod artist_list;
pub mod browse_tracks;
pub mod composer_list;
pub mod lacked_album;
mod list_sort;
#[cfg(any(test, feature = "test-utils"))]
pub(crate) mod list_window_cost;
pub mod release_details;
#[cfg(desktop)]
pub mod release_files;
pub mod release_gallery;
pub mod release_storage;

#[cfg(test)]
mod tests {
    use super::list_window_cost::{seed, SEED_NAME};
    use bae_store::test_fixtures::kept_store::KeptSeeds;
    use bae_store::Store;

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
