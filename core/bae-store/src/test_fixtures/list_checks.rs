//! The checks every long list's reads share: each window seeks the index
//! leading with its first term, and a window from the top holds the list's
//! first rows.

use super::query_plan::{unbound_plan_steps, PlanOf, PlanStep};
use super::temp_db;
use crate::list_windows::{OrderKey, SortDirection};
use crate::{DbError, ListWindow, Schema, WindowRead};

/// Assert that each of a list's `windows`, a statement with the index leading
/// with its first term and that term's column, seeks to its key through that
/// index, and sorts at most the rows that tie on that term, which lets SQLite
/// stop at the limit.
pub async fn assert_windows_seek_their_first_term(
    schema: &'static Schema,
    windows: &[(PlanOf, &str, &str)],
) {
    let (db, _tmp) = temp_db(schema).await;
    for &(plan_of, index, column) in windows {
        let steps = unbound_plan_steps(&db, plan_of).await;
        let seek = format!("SEARCH listing USING INDEX {index} ({column}>?)");
        assert!(steps.iter().any(|step| step.detail == seek), "{index}: {steps:?}");
        assert_sorts_only_ties(index, &steps);
    }
}

/// Assert that each of a list's `tops`, a statement that reads from the
/// order's first row with the index leading with its first term, reads that
/// index in order and sorts at most the rows that tie on the first term,
/// which lets SQLite stop at the limit.
pub async fn assert_tops_read_their_first_term(schema: &'static Schema, tops: &[(PlanOf, &str)]) {
    let (db, _tmp) = temp_db(schema).await;
    for &(plan_of, index) in tops {
        let steps = unbound_plan_steps(&db, plan_of).await;
        let scan = format!("SCAN listing USING INDEX {index}");
        assert!(steps.iter().any(|step| step.detail == scan), "{index}: {steps:?}");
        assert_sorts_only_ties(index, &steps);
    }
}

/// Assert that the statement's own steps sort at most the rows that tie on
/// the first term of the order `index` leads with.
fn assert_sorts_only_ties(index: &str, steps: &[PlanStep]) {
    assert!(
        steps.iter().filter(|step| step.own()).all(|step| !step.detail.contains("TEMP B-TREE")
            || step.detail.contains("TERMS OF ORDER BY")
            || step.detail.contains("RIGHT PART OF ORDER BY")),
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
