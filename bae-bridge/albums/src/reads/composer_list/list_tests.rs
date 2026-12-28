//! The plans of the composer list's windows, from a key and from the top, one
//! statement for each order.

use super::*;
use bae_store::list_windows::SortValue;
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
                        key_3: SortValue::Null,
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
    name, ComposerTopByNameParams, ComposerWindowByNameParams { sort: ComposerNames::Ascending, by_works: 0, by_releases: 0, then_by_works: 0, then_by_releases: 0 }, "idx_composer_listing_name";
    name_back, ComposerTopByNameParams, ComposerWindowByNameParams { sort: ComposerNames::Descending, by_works: 0, by_releases: 0, then_by_works: 0, then_by_releases: 0 }, "idx_composer_listing_name_back";
    works, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::Works, by_works: 0, by_releases: 0 }, "idx_composer_listing_works";
    works_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::Works, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_name_back";
    works_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::WorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back";
    works_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::WorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back_name_back";
    releases, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::Releases, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases";
    releases_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::Releases, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_name_back";
    releases_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::ReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back";
    releases_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::ReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back_name_back";
    works_releases, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::WorksThenReleases, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_releases";
    works_releases_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::WorksThenReleases, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_releases_name_back";
    works_releases_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::WorksThenReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_releases_back";
    works_releases_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::WorksThenReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_releases_back_name_back";
    works_back_releases, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::WorksBackThenReleases, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back_releases";
    works_back_releases_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::WorksBackThenReleases, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back_releases_name_back";
    works_back_releases_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::WorksBackThenReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back_releases_back";
    works_back_releases_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::WorksBackThenReleasesBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_works_back_releases_back_name_back";
    releases_works, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::ReleasesThenWorks, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_works";
    releases_works_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::ReleasesThenWorks, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_works_name_back";
    releases_works_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::ReleasesThenWorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_works_back";
    releases_works_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::ReleasesThenWorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_works_back_name_back";
    releases_back_works, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::ReleasesBackThenWorks, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back_works";
    releases_back_works_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::ReleasesBackThenWorks, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back_works_name_back";
    releases_back_works_back, ComposerTopByCountParams, ComposerWindowByCountParams { sort: ComposerCounts::ReleasesBackThenWorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back_works_back";
    releases_back_works_back_name_back, ComposerTopByCountNameBackParams, ComposerWindowByCountNameBackParams { sort: ComposerCounts::ReleasesBackThenWorksBack, by_works: 0, by_releases: 0 }, "idx_composer_listing_releases_back_works_back_name_back";
}

/// A window from the top holds the list's first rows under every sort.
#[tokio::test]
async fn every_composer_sorts_window_from_the_top_holds_its_first_rows() {
    use crate::types::{BridgeComposerSortCriterion, BridgeComposerSortField};
    use bae_bridge_shared::BridgeSortDirection;
    let (db, _tmp) = crate::reads::tests::library().await;
    db.read(|sql| {
        for sort in bae_store::test_fixtures::list_checks::sorts_of(&[
            BridgeComposerSortField::Name,
            BridgeComposerSortField::WorkCount,
            BridgeComposerSortField::LinkedReleaseCount,
        ]) {
            let criteria: Vec<_> = sort
                .iter()
                .map(|&(field, direction)| BridgeComposerSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                })
                .collect();
            let sort = super::composer_sort(&criteria);
            bae_store::test_fixtures::list_checks::assert_top_is_first_rows(
                &format!("{criteria:?}"),
                || super::composer_key_at_on(&sql, &sort, 0),
                |window| super::composer_window_on(&sql, &sort, window),
            )?;
        }
        Ok(())
    })
    .await
    .unwrap();
}
