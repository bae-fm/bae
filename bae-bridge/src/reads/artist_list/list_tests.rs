//! The plans of the artist list's windows, from a key and from the top, one
//! statement for each term a sort can lead with.

use super::*;
use bae_bridge_shared::BridgeSortDirection;
use bae_store::test_fixtures::query_plan::PlanOf;

/// Each window statement, the index leading with its first term, and that
/// term's column.
const ARTIST_WINDOWS: [(PlanOf, &str, &str); 4] = [
    (ArtistWindowByName::SQL, "idx_artist_listing_name", "name_sort_key"),
    (ArtistWindowByNameDescending::SQL, "idx_artist_listing_name_back", "sort_name_back"),
    (ArtistWindowByAlbums::SQL, "idx_artist_listing_albums", "album_count"),
    (ArtistWindowByAlbumsDescending::SQL, "idx_artist_listing_albums_back", "sort_albums_back"),
];

#[tokio::test]
async fn every_artist_window_seeks_the_index_leading_with_its_first_term() {
    bae_store::test_fixtures::list_checks::assert_windows_seek_their_first_term(
        bae_app_base::SCHEMA,
        &ARTIST_WINDOWS,
    )
    .await;
}

#[tokio::test]
async fn every_artist_window_from_the_top_reads_the_index_leading_with_its_first_term() {
    bae_store::test_fixtures::list_checks::assert_tops_read_their_first_term(
        bae_app_base::SCHEMA,
        &[
            (ArtistTopByName::SQL, "idx_artist_listing_name"),
            (ArtistTopByNameDescending::SQL, "idx_artist_listing_name_back"),
            (ArtistTopByAlbums::SQL, "idx_artist_listing_albums"),
            (ArtistTopByAlbumsDescending::SQL, "idx_artist_listing_albums_back"),
        ],
    )
    .await;
}

/// A window from the top holds the list's first rows under every sort.
#[tokio::test]
async fn every_artist_sorts_window_from_the_top_holds_its_first_rows() {
    let (db, _tmp) = crate::reads::tests::library().await;
    db.read(|sql| {
        for sort in bae_store::test_fixtures::list_checks::sorts_of(&[
            BridgeArtistSortField::Name,
            BridgeArtistSortField::AlbumCount,
        ]) {
            let criteria: Vec<_> = sort
                .iter()
                .map(|&(field, direction)| BridgeArtistSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                })
                .collect();
            let sort = artist_sort(&criteria);
            bae_store::test_fixtures::list_checks::assert_top_is_first_rows(
                &format!("{criteria:?}"),
                || artist_key_at_on(&sql, &sort, 0),
                |window| artist_window_on(&sql, &sort, window),
            )?;
        }
        Ok(())
    })
    .await
    .unwrap();
}
