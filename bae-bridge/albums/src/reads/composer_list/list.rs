//! The composer list's reads: its windows, pages, positions and jumps under
//! the person's sort of up to 3 criteria, and its length.
//!
//! Each term of an order sorts ascending and none is NULL, and the id comes
//! last, which tells every two rows apart. The first criterion's term is a
//! column: a descending one is generated to sort ascending (`composer.sql`), a
//! count negated, and the name's key written in hex, which sorts ascending in
//! the `descending` collation. A key is a row's value for each term, and its
//! id.
//!
//! SQLite fixes the columns a statement's index leads with, so each read takes
//! the first criterion's column as its choice, and there is a read for each
//! kind of order:
//!
//! - `ByName`: the name, then the counts in the order the person stacks them.
//!   The index has the name and the id, and few composers share a name.
//! - `ByCount` and `ByCountNameBack`: one count, then the name ascending or
//!   descending, then the other count when the person stacks it after the name.
//!   The index has the count, the name and the id.
//!
//! One count and then the other is a column of its own, which has both counts in
//! one number (`composer.sql`), so an order by both counts and then the name is
//! `ByCount` too.
//!
//! So a window reads its own rows and those that tie with them on the
//! index's columns, which are few, however many composers have one count.
//!
//! A window has a statement that reads from a key, and one with no key that
//! reads from the order's first row, for a window from the list's top. Its live
//! query reads the window's rows and, for a window that starts at a key, counts
//! the rows before the key, and coven reruns both statements for a write that
//! either one reads. coven narrows a WHERE by stored columns alone. The name
//! ascending and one count alone ascending are stored, so under those each
//! statement depends on its own side of the key, and a full window's rows end
//! at its last row. A descending count and both counts together are generated,
//! so under those the rows' statement depends on the rows before the window's
//! start too, and the count depends on the whole list. Under the name
//! descending, whose generated column is in a collation of its own, coven
//! narrows neither bound, so any write to the list reruns a window's query.

use super::place_reads::{
    ComposerBeforeByCountNameBackParams, ComposerBeforeByCountParams, ComposerBeforeByNameParams,
    ComposerKeyAtByCountNameBackParams, ComposerKeyAtByCountParams, ComposerKeyAtByNameParams,
    ComposerRowsByCountNameBackParams, ComposerRowsByCountParams, ComposerRowsByNameParams,
};
use super::window_reads::{
    ComposerTopByCountNameBackParams, ComposerTopByCountParams, ComposerTopByNameParams,
    ComposerWindowByCountNameBackParams, ComposerWindowByCountParams, ComposerWindowByNameParams,
};
use super::*;
use crate::reads::list_sort::{count_sign, row_key, row_key_values, stacked};
use bae_store::list_windows::{
    sql_bound, window_with_start, Keyed, RowsWithStart, WindowWithStart,
};
use bae_store::statement_optional;

// The columns that sort the names each way.
coven::choice!(ComposerNames { Ascending = name_sort_key, Descending = sort_name_back });

// The columns that sort each count each way, alone and followed by the other
// count.
coven::choice!(ComposerCounts {
    Works = work_count,
    WorksBack = sort_works_back,
    Releases = linked_release_count,
    ReleasesBack = sort_releases_back,
    WorksThenReleases = sort_works_releases,
    WorksThenReleasesBack = sort_works_releases_back,
    WorksBackThenReleases = sort_works_back_releases,
    WorksBackThenReleasesBack = sort_works_back_releases_back,
    ReleasesThenWorks = sort_releases_works,
    ReleasesThenWorksBack = sort_releases_works_back,
    ReleasesBackThenWorks = sort_releases_back_works,
    ReleasesBackThenWorksBack = sort_releases_back_works_back
});

/// A count that a statement sorts by after the name: it sorts by
/// the works `by_works` times and the releases `by_releases` times. One of the
/// two is 1, or -1 for descending, and the other 0; both are 0 where the
/// person stacks no such count.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ComposerCount {
    by_works: i64,
    by_releases: i64,
}

impl ComposerCount {
    /// The count `criterion` names, if it names one.
    fn of(criterion: Option<&(BridgeComposerSortField, BridgeSortDirection)>) -> Self {
        match criterion {
            Some((BridgeComposerSortField::WorkCount, way)) => {
                Self { by_works: count_sign(*way), by_releases: 0 }
            }
            Some((BridgeComposerSortField::LinkedReleaseCount, way)) => {
                Self { by_works: 0, by_releases: count_sign(*way) }
            }
            Some((BridgeComposerSortField::Name, _)) | None => Self::default(),
        }
    }
}

/// The order of the composer list, as its statements take it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ComposerOrder {
    /// By name, then by `second` and `third`.
    Name { sort: ComposerNames, second: ComposerCount, third: ComposerCount },
    /// By one count or by both, then by name ascending, then by `third`.
    Count { sort: ComposerCounts, third: ComposerCount },
    /// By one count or by both, then by name descending, then by `third`.
    CountNameBack { sort: ComposerCounts, third: ComposerCount },
}

/// The composer list's sort as its statements take it. A sort of no criteria
/// is the names, ascending.
pub(crate) fn composer_sort(sort: &[BridgeComposerSortCriterion]) -> ComposerOrder {
    use BridgeComposerSortField::{LinkedReleaseCount, Name, WorkCount};
    use BridgeSortDirection::{Ascending, Descending};
    let criteria = stacked(sort.iter().map(|criterion| (criterion.field, criterion.direction)));
    let count = |place: usize| ComposerCount::of(criteria.get(place));
    let first = criteria.first().copied().unwrap_or((Name, Ascending));
    let second = criteria.get(1).copied();
    let sort = match (first, second) {
        ((Name, way), _) => {
            let sort = match way {
                Ascending => ComposerNames::Ascending,
                Descending => ComposerNames::Descending,
            };
            return ComposerOrder::Name { sort, second: count(1), third: count(2) };
        }
        ((WorkCount, Ascending), Some((LinkedReleaseCount, Ascending))) => {
            ComposerCounts::WorksThenReleases
        }
        ((WorkCount, Ascending), Some((LinkedReleaseCount, Descending))) => {
            ComposerCounts::WorksThenReleasesBack
        }
        ((WorkCount, Descending), Some((LinkedReleaseCount, Ascending))) => {
            ComposerCounts::WorksBackThenReleases
        }
        ((WorkCount, Descending), Some((LinkedReleaseCount, Descending))) => {
            ComposerCounts::WorksBackThenReleasesBack
        }
        ((LinkedReleaseCount, Ascending), Some((WorkCount, Ascending))) => {
            ComposerCounts::ReleasesThenWorks
        }
        ((LinkedReleaseCount, Ascending), Some((WorkCount, Descending))) => {
            ComposerCounts::ReleasesThenWorksBack
        }
        ((LinkedReleaseCount, Descending), Some((WorkCount, Ascending))) => {
            ComposerCounts::ReleasesBackThenWorks
        }
        ((LinkedReleaseCount, Descending), Some((WorkCount, Descending))) => {
            ComposerCounts::ReleasesBackThenWorksBack
        }
        ((WorkCount, Ascending), _) => ComposerCounts::Works,
        ((WorkCount, Descending), _) => ComposerCounts::WorksBack,
        ((LinkedReleaseCount, Ascending), _) => ComposerCounts::Releases,
        ((LinkedReleaseCount, Descending), _) => ComposerCounts::ReleasesBack,
    };
    // A count that `sort` does not have can come after the name alone.
    let third = match second {
        Some((Name, _)) => count(2),
        _ => ComposerCount::default(),
    };
    if criteria.contains(&(Name, Descending)) {
        ComposerOrder::CountNameBack { sort, third }
    } else {
        ComposerOrder::Count { sort, third }
    }
}

// How many composers the list has.
coven::read!(
    ComposerListLength { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM @bae_views::fragments::ComposerListing AS listing
"#
);

/// The composer list's `window` under `sort`, each row with its key.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn composer_window_on(
    sql: &ReadContext<'_>,
    sort: &ComposerOrder,
    window: &ListWindow,
) -> Result<WindowRead<BridgeComposerSummary>, DbError> {
    composer_window_of(window, sql.reads(&composer_window_read(sort, window)?)?)
}

/// The composer list's `window` from what its read returned.
pub(crate) fn composer_window_of(
    window: &ListWindow,
    read: RowsWithStart<Keyed<ComposerRow>>,
) -> Result<WindowRead<BridgeComposerSummary>, DbError> {
    WindowRead::of(window, read, |(shown, key)| Ok((shown.record()?, key)))
}

/// The read of the composer list's `window` under `sort`: its rows, and how many
/// composers come before its key.
pub(crate) fn composer_window_read(
    sort: &ComposerOrder,
    window: &ListWindow,
) -> Result<WindowWithStart<coven::ReadAs<Keyed<ComposerRow>>>, DbError> {
    let rows = composer_rows_read(*sort, window)?;
    window_with_start(window, rows, |key| composers_before_read(sort, key))
}

/// The read of the composer list's rows in `window` under `sort`, each row with
/// its key. A window from the top reads from the order's first row, and one
/// from a key from the key's row.
fn composer_rows_read(
    sort: ComposerOrder,
    window: &ListWindow,
) -> Result<coven::ReadAs<Keyed<ComposerRow>>, DbError> {
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr, [$($term:ident),+]) => {
            coven::ReadAs::new($statement, |row| {
                let key = row_key([$(row.$term),+], row.order_id);
                (row.shown, key)
            })
        };
    }
    let Some(from) = &window.from else {
        return Ok(match sort {
            ComposerOrder::Name {
                sort,
                second: ComposerCount { by_works, by_releases },
                third: ComposerCount { by_works: then_by_works, by_releases: then_by_releases },
            } => {
                rows!(
                    ComposerTopByNameParams {
                        sort,
                        by_works,
                        by_releases,
                        then_by_works,
                        then_by_releases,
                        limit
                    },
                    [order_1, order_2, order_3]
                )
            }
            ComposerOrder::Count { sort, third: ComposerCount { by_works, by_releases } } => {
                rows!(
                    ComposerTopByCountParams { sort, by_works, by_releases, limit },
                    [order_1, order_2, order_3]
                )
            }
            ComposerOrder::CountNameBack {
                sort,
                third: ComposerCount { by_works, by_releases },
            } => {
                rows!(
                    ComposerTopByCountNameBackParams { sort, by_works, by_releases, limit },
                    [order_1, order_2, order_3]
                )
            }
        });
    };
    Ok(match sort {
        ComposerOrder::Name {
            sort,
            second: ComposerCount { by_works, by_releases },
            third: ComposerCount { by_works: then_by_works, by_releases: then_by_releases },
        } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(from)?;
            rows!(
                ComposerWindowByNameParams {
                    sort,
                    by_works,
                    by_releases,
                    then_by_works,
                    then_by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                    limit
                },
                [order_1, order_2, order_3]
            )
        }
        ComposerOrder::Count { sort, third: ComposerCount { by_works, by_releases } } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(from)?;
            rows!(
                ComposerWindowByCountParams {
                    sort,
                    by_works,
                    by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                    limit
                },
                [order_1, order_2, order_3]
            )
        }
        ComposerOrder::CountNameBack { sort, third: ComposerCount { by_works, by_releases } } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(from)?;
            rows!(
                ComposerWindowByCountNameBackParams {
                    sort,
                    by_works,
                    by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                    limit
                },
                [order_1, order_2, order_3]
            )
        }
    })
}

/// The composer list's rows at `page`'s places under `sort`.
#[cfg(test)]
pub(crate) fn composer_page_on(
    sql: &ReadContext<'_>,
    sort: &ComposerOrder,
    page: ListPage,
) -> Result<Vec<BridgeComposerSummary>, DbError> {
    let rows = sql.reads(&composer_page_read(sort, page))?;
    Ok(rows.into_iter().map(ComposerRow::record).collect::<Result<_, _>>()?)
}

/// The read of the composer list's rows at `page`'s places under `sort`.
pub(crate) fn composer_page_read(
    sort: &ComposerOrder,
    page: ListPage,
) -> coven::ReadAs<ComposerRow> {
    let (offset, limit) = (sql_bound(page.offset), sql_bound(page.limit));
    match *sort {
        ComposerOrder::Name {
            sort,
            second: ComposerCount { by_works, by_releases },
            third: ComposerCount { by_works: then_by_works, by_releases: then_by_releases },
        } => coven::ReadAs::new(
            ComposerRowsByNameParams {
                sort,
                by_works,
                by_releases,
                then_by_works,
                then_by_releases,
                offset,
                limit,
            },
            |row| row.shown,
        ),
        ComposerOrder::Count { sort, third: ComposerCount { by_works, by_releases } } => {
            coven::ReadAs::new(
                ComposerRowsByCountParams { sort, by_works, by_releases, offset, limit },
                |row| row.shown,
            )
        }
        ComposerOrder::CountNameBack { sort, third: ComposerCount { by_works, by_releases } } => {
            coven::ReadAs::new(
                ComposerRowsByCountNameBackParams { sort, by_works, by_releases, offset, limit },
                |row| row.shown,
            )
        }
    }
}

/// How many composers come before the row at `at` under `sort`.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) fn composers_before_on(
    sql: &ReadContext<'_>,
    sort: &ComposerOrder,
    at: &OrderKey,
) -> Result<u64, DbError> {
    bae_store::exactly_one::<coven::ReadAs<u64>, _>(sql.reads(&composers_before_read(sort, at)?)?)
}

/// The read of how many composers come before the row at `at` under `sort`.
pub(crate) fn composers_before_read(
    sort: &ComposerOrder,
    at: &OrderKey,
) -> Result<coven::ReadAs<u64>, DbError> {
    Ok(match *sort {
        ComposerOrder::Name {
            sort,
            second: ComposerCount { by_works, by_releases },
            third: ComposerCount { by_works: then_by_works, by_releases: then_by_releases },
        } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(at)?;
            coven::ReadAs::new(
                ComposerBeforeByNameParams {
                    sort,
                    by_works,
                    by_releases,
                    then_by_works,
                    then_by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                },
                |row| row.entries,
            )
        }
        ComposerOrder::Count { sort, third: ComposerCount { by_works, by_releases } } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(at)?;
            coven::ReadAs::new(
                ComposerBeforeByCountParams {
                    sort,
                    by_works,
                    by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                },
                |row| row.entries,
            )
        }
        ComposerOrder::CountNameBack { sort, third: ComposerCount { by_works, by_releases } } => {
            let ([key_1, key_2, key_3], key_id) = row_key_values(at)?;
            coven::ReadAs::new(
                ComposerBeforeByCountNameBackParams {
                    sort,
                    by_works,
                    by_releases,
                    key_1,
                    key_2,
                    key_3,
                    key_id,
                },
                |row| row.entries,
            )
        }
    })
}

/// The key of the composer at `position` under `sort`, or of the last one.
pub(crate) fn composer_key_at_on(
    sql: &ReadContext<'_>,
    sort: &ComposerOrder,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let index = sql_bound(position);
    Ok(match *sort {
        ComposerOrder::Name {
            sort,
            second: ComposerCount { by_works, by_releases },
            third: ComposerCount { by_works: then_by_works, by_releases: then_by_releases },
        } => statement_optional(
            sql,
            &ComposerKeyAtByNameParams {
                sort,
                by_works,
                by_releases,
                then_by_works,
                then_by_releases,
                index,
            },
        )?
        .map(|row| row_key([row.order_1, row.order_2, row.order_3], row.order_id)),
        ComposerOrder::Count { sort, third: ComposerCount { by_works, by_releases } } => {
            statement_optional(
                sql,
                &ComposerKeyAtByCountParams { sort, by_works, by_releases, index },
            )?
            .map(|row| row_key([row.order_1, row.order_2, row.order_3], row.order_id))
        }
        ComposerOrder::CountNameBack { sort, third: ComposerCount { by_works, by_releases } } => {
            statement_optional(
                sql,
                &ComposerKeyAtByCountNameBackParams { sort, by_works, by_releases, index },
            )?
            .map(|row| row_key([row.order_1, row.order_2, row.order_3], row.order_id))
        }
    })
}

#[cfg(test)]
#[path = "list_tests.rs"]
mod tests;
