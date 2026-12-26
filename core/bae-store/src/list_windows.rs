//! A paged list's window and pages. A list's screen reads one window of it:
//! the rows from one key of the list's order on, at most a limit of them, with
//! the position of the first. Each list reads its window, the rows before a
//! key and the key at a position with generated statements of its own; these
//! types say what such a read is asked for and what it answers, and pair a
//! window's rows with the count that says where they start.

/// Which way a list runs its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

/// One sort value of a row: what an order term evaluates to for it.
use crate::{exactly_one, DbError};
pub use rusqlite::types::Value as SortValue;

/// The values a row has for its list's order terms, which say where it sits,
/// and what names the row.
///
/// Two keys are equal when they hold the same values and name the row the same
/// way: a window's request and the request a read answers compare so.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderKey {
    values: Vec<SortValue>,
    named_by: NamedBy,
}

/// What names the row of an [`OrderKey`].
#[derive(Debug, Clone, PartialEq)]
enum NamedBy {
    /// The key's sort values, which tell any two of the list's rows apart.
    SortValues,
    /// An id the list gives beside the sort values, which the row keeps while
    /// writes change its sort values.
    Id(i64),
}

impl OrderKey {
    /// A key whose sort values name its row.
    pub fn new(values: Vec<SortValue>) -> Self {
        Self { values, named_by: NamedBy::SortValues }
    }

    /// A key of the row that `id` names, which has the sort values `values`.
    pub fn with_id(id: i64, values: Vec<SortValue>) -> Self {
        Self { values, named_by: NamedBy::Id(id) }
    }

    pub fn values(&self) -> &[SortValue] {
        &self.values
    }

    /// The key's `N` values, or `None` when it holds another number.
    pub fn values_array<const N: usize>(&self) -> Option<[SortValue; N]> {
        <[SortValue; N]>::try_from(self.values.clone()).ok()
    }

    /// Whether `other` is a key of the same row, wherever each key has it.
    pub fn names_row_of(&self, other: &Self) -> bool {
        match (&self.named_by, &other.named_by) {
            (NamedBy::SortValues, NamedBy::SortValues) => self.values == other.values,
            (NamedBy::Id(id), NamedBy::Id(other_id)) => id == other_id,
            (NamedBy::SortValues, NamedBy::Id(_)) | (NamedBy::Id(_), NamedBy::SortValues) => false,
        }
    }
}

impl Eq for OrderKey {}

/// A list's row with its key.
pub type Keyed<R> = (R, OrderKey);

/// The key of a row with the value `sorts` for each criterion, the name key
/// `name` and the id `id`.
pub fn key<const N: usize>(sorts: [SortValue; N], name: Vec<u8>, id: String) -> OrderKey {
    let mut values = Vec::from(sorts);
    values.extend([SortValue::Blob(name), SortValue::Text(id)]);
    OrderKey::new(values)
}

/// The values `key` holds, as the statements bind them: each criterion's, the
/// name key's and the id.
pub fn key_values<const N: usize>(
    key: &OrderKey,
) -> Result<([SortValue; N], SortValue, String), DbError> {
    let unreadable = || DbError::unreadable("a list key", key.values());
    let [sorts @ .., name, SortValue::Text(id)] = key.values() else {
        return Err(unreadable());
    };
    let Ok(sorts) = <[SortValue; N]>::try_from(sorts.to_vec()) else {
        return Err(unreadable());
    };
    Ok((sorts, name.clone(), id.clone()))
}

/// A window's bound as SQLite's LIMIT and OFFSET take it: a bound past the
/// largest is no bound at all, since no list holds that many rows.
pub fn sql_bound(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// A window of a list: the `limit` rows at or after `from` in the list's
/// order, or from the list's top when `from` is `None`. `from` need not
/// belong to a row that still exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListWindow {
    pub from: Option<OrderKey>,
    pub limit: u64,
}

impl ListWindow {
    /// The window from the list's top.
    pub fn top(limit: u64) -> Self {
        Self { from: None, limit }
    }
}

/// How many rows of a list come before a row, and before the row's group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowsBefore {
    /// The rows before the row.
    pub row: u64,
    /// The rows before the row's group: 0 in a list with no groups, which is
    /// one group.
    pub group: u64,
}

/// The rows before a row of a list with no groups, after `row` rows.
impl From<u64> for RowsBefore {
    fn from(row: u64) -> Self {
        Self { row, group: 0 }
    }
}

/// A window as one read found it.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowRead<R> {
    /// The request this answers, so a screen that has replaced it drops the
    /// value.
    pub window: ListWindow,
    /// The rows before the window's first row, which is that row's position,
    /// and before the group of the window's key: none for a window from the
    /// top.
    pub before: RowsBefore,
    /// The window's rows in the list's order, each with its key, from which
    /// the list's screen moves the window to a row it holds.
    pub rows: Vec<Keyed<R>>,
}

/// What a list's live query reads for a window, on one snapshot: the window's
/// rows, `Rows`, and, for a window that starts at a key, the count of the
/// list's rows that come before the key, `Before`: the number of them, or the
/// [`RowsBefore`] of a list with groups.
pub type WindowWithStart<Rows, Before = u64> =
    coven::Both<Rows, coven::Maybe<OrderKey, coven::ReadAs<Before>>>;

/// What a [`WindowWithStart`] whose rows are `R` returns.
pub type RowsWithStart<R, Before = u64> = (Vec<R>, Option<(OrderKey, Vec<Before>)>);

/// The read of `window`: `rows`, the read of its rows, with `rows_before`,
/// the read of how many rows come before its key. A window from the top has
/// no key and counts nothing.
pub fn window_with_start<Rows, Before>(
    window: &ListWindow,
    rows: Rows,
    rows_before: impl FnOnce(&OrderKey) -> Result<coven::ReadAs<Before>, DbError>,
) -> Result<WindowWithStart<Rows, Before>, DbError> {
    Ok(coven::Both(rows, coven::Maybe::try_new(window.from.clone(), rows_before)?))
}

impl<R> WindowRead<R> {
    /// The window `window` from what its [`WindowWithStart`] returned, each
    /// row made a keyed row of the list by `keyed`, or the first error it
    /// gives.
    pub fn of<Row, Before: Into<RowsBefore>>(
        window: &ListWindow,
        (rows, rows_before): RowsWithStart<Row, Before>,
        keyed: impl FnMut(Row) -> Result<Keyed<R>, DbError>,
    ) -> Result<Self, DbError> {
        let before = match rows_before {
            Some((_, counted)) => exactly_one::<coven::ReadAs<Before>, _>(counted)?.into(),
            None => RowsBefore::from(0),
        };
        let rows = rows.into_iter().map(keyed).collect::<Result<_, _>>()?;
        Ok(Self { window: window.clone(), before, rows })
    }

    /// The window with each row made into another by `convert`, or the first
    /// error it gives.
    pub fn try_map_rows<Other, E>(
        self,
        mut convert: impl FnMut(R) -> Result<Other, E>,
    ) -> Result<WindowRead<Other>, E> {
        Ok(WindowRead {
            window: self.window,
            before: self.before,
            rows: self
                .rows
                .into_iter()
                .map(|(row, key)| Ok((convert(row)?, key)))
                .collect::<Result<_, E>>()?,
        })
    }
}

/// A page of a list: the `limit` rows from the row at `offset` in the list's
/// order. A page that starts past the list's end holds no rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListPage {
    pub offset: u64,
    pub limit: u64,
}
