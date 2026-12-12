//! The artist list and a composer page's rows, read once.

use crate::*;

/// Each artist the artist list shows, with its count of albums, by name.
pub(crate) async fn listed_people(db: &Store) -> Vec<(String, i64)> {
    db.read_rows(crate::fragments::EveryArtistListingParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.listed.person_id, row.listed.album_count))
        .collect()
}

/// How many artists the artist list holds.
pub(crate) async fn person_count(db: &Store) -> u64 {
    LibraryViews::new(db.clone()).listed_artist_count().await.unwrap()
}

/// The rows of the composer page of `person_id`, in the order it lists them:
/// each row's part of the page and the work or credit it shows.
pub(crate) async fn composer_page_items(db: &Store, person_id: &str) -> Vec<(i64, String)> {
    db.read_rows(crate::composer_detail::ComposerPageItemsParams { artist: person_id.to_string() })
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.section, row.item_id))
        .collect()
}
