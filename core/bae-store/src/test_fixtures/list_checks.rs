//! The checks every long list's reads share: each window reads the index of its
//! order, and a window from the top holds the list's first rows.

use super::query_plan::{unbound_plan_steps_on, PlanOf};
use crate::list_windows::{OrderKey, SortDirection};
use crate::{DbError, ListWindow, Schema, WindowRead};

/// Assert that a list's window, the statement `plan_of` with the index of its
/// order, reads that index first and sorts at most the rows that tie on the
/// index's first column, which lets SQLite stop at the limit.
pub fn assert_window_reads_its_index(schema: &'static Schema, plan_of: PlanOf, index: &str) {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    schema.open_bare_library(&conn);
    let steps = unbound_plan_steps_on(&conn, plan_of);
    let own: Vec<&str> =
        steps.iter().filter(|step| step.own()).map(|step| step.detail.as_str()).collect();
    let reads = own.first().is_some_and(|step| {
        step.split(' ').skip_while(|word| *word != "INDEX").nth(1) == Some(index)
    });
    assert!(reads, "{index}: {steps:?}");
    assert!(
        !own.contains(&"USE TEMP B-TREE FOR ORDER BY"),
        "{index} sorts the whole list: {steps:?}"
    );
}

/// Both ways of each of `fields`, each alone and then before the next field:
/// the sorts a list's window from the top is checked under.
pub fn sorts_of<F: Copy>(fields: &[F]) -> Vec<Vec<(F, SortDirection)>> {
    let mut sorts = Vec::new();
    for (place, &field) in fields.iter().enumerate() {
        for direction in [SortDirection::Ascending, SortDirection::Descending] {
            sorts.push(vec![(field, direction)]);
            let next = fields[(place + 1) % fields.len()];
            sorts.push(vec![(field, direction), (next, SortDirection::Descending)]);
        }
    }
    sorts
}

/// Asserts that a list's window of 20 rows from the top, read by `window`,
/// holds rows, starting with the row at position 0, whose key `key_at`
/// reads, and holds the rows and keys of the window from that key.
pub fn assert_top_is_first_rows<R>(
    what: &str,
    key_at: impl Fn() -> Result<Option<OrderKey>, DbError>,
    window: impl Fn(&ListWindow) -> Result<WindowRead<R>, DbError>,
) -> Result<(), DbError> {
    let keys =
        |read: &WindowRead<R>| read.rows.iter().map(|(_, key)| key.clone()).collect::<Vec<_>>();
    let limit = 20;
    let first = key_at()?.unwrap_or_else(|| panic!("{what}: the list has rows"));
    let top = window(&ListWindow::top(limit))?;
    let from_first = window(&ListWindow { from: Some(first), limit })?;
    assert!(!top.rows.is_empty(), "{what}: the window from the top holds no rows");
    assert_eq!(keys(&top), keys(&from_first), "{what}");
    Ok(())
}
