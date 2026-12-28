//! The plans of the artist list's windows, from a key and from the top, one
//! statement for each order.

use super::*;
use bae_store::test_fixtures::list_checks::assert_window_reads_its_index;
use bae_store::test_fixtures::query_plan::sql_of;

/// The windows of each order, from the top and from a key, read the index of
/// the order: one module for each order, with a test for each window.
macro_rules! windows_read_their_index {
    ($($order:ident, $top:ident, $window:ident { $($field:ident: $value:expr),* }, $index:literal;)*) => {
        $(
            mod $order {
                use super::*;

                #[test]
                fn from_the_top() {
                    let window = sql_of(&$top { $($field: $value,)* limit: 0 });
                    assert_window_reads_its_index(bae_app_base::SCHEMA, window, $index);
                }

                #[test]
                fn from_a_key() {
                    let window = sql_of(&$window {
                        $($field: $value,)*
                        key_1: SortValue::Null,
                        key_2: SortValue::Null,
                        key_id: String::new(),
                        limit: 0,
                    });
                    assert_window_reads_its_index(bae_app_base::SCHEMA, window, $index);
                }
            }
        )*
    };
}

#[rustfmt::skip]
windows_read_their_index! {
    name, ArtistTopByNameParams, ArtistWindowByNameParams { sort: ArtistNames::Ascending, by_albums: 0 }, "idx_artist_listing_name";
    name_back, ArtistTopByNameParams, ArtistWindowByNameParams { sort: ArtistNames::Descending, by_albums: 0 }, "idx_artist_listing_name_back";
    albums, ArtistTopByAlbumsParams, ArtistWindowByAlbumsParams { sort: ArtistCounts::Ascending }, "idx_artist_listing_albums";
    albums_name_back, ArtistTopByAlbumsNameBackParams, ArtistWindowByAlbumsNameBackParams { sort: ArtistCounts::Ascending }, "idx_artist_listing_albums_name_back";
    albums_back, ArtistTopByAlbumsParams, ArtistWindowByAlbumsParams { sort: ArtistCounts::Descending }, "idx_artist_listing_albums_back";
    albums_back_name_back, ArtistTopByAlbumsNameBackParams, ArtistWindowByAlbumsNameBackParams { sort: ArtistCounts::Descending }, "idx_artist_listing_albums_back_name_back";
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
