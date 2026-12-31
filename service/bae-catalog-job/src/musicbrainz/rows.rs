//! The rows of an extracted table, and the stores their values are kept in.

use super::extract::{table_file, TABLES};
use crate::{files, BuildError};
use std::borrow::Cow;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// One row: the kept columns, as the dump writes them.
pub(super) struct Row<'a> {
    table: &'a str,
    cells: Vec<&'a [u8]>,
}

impl Row<'_> {
    fn bad(&self, what: &str, at: usize) -> BuildError {
        BuildError::Malformed(format!(
            "column {at} of a row of {} is {what}: {:?}",
            self.table,
            String::from_utf8_lossy(self.cells[at])
        ))
    }

    /// The number at `at`, or `None` where the row states none.
    pub(super) fn optional(&self, at: usize) -> Result<Option<u32>, BuildError> {
        match self.cells[at] {
            b"\\N" => Ok(None),
            cell => std::str::from_utf8(cell)
                .ok()
                .and_then(|text| text.parse().ok())
                .map(Some)
                .ok_or_else(|| self.bad("no number", at)),
        }
    }

    /// The number at `at`, which may be below zero, as a year is, or `None`
    /// where the row states none.
    pub(super) fn signed(&self, at: usize) -> Result<Option<i32>, BuildError> {
        match self.cells[at] {
            b"\\N" => Ok(None),
            cell => std::str::from_utf8(cell)
                .ok()
                .and_then(|text| text.parse().ok())
                .map(Some)
                .ok_or_else(|| self.bad("no number", at)),
        }
    }

    pub(super) fn number(&self, at: usize) -> Result<u32, BuildError> {
        self.optional(at)?.ok_or_else(|| self.bad("empty", at))
    }

    pub(super) fn flag(&self, at: usize) -> bool {
        self.cells[at] == b"t"
    }

    /// The text at `at`, empty where the row states none.
    pub(super) fn text(&self, at: usize) -> Result<Cow<'_, str>, BuildError> {
        let cell = self.cells[at];
        if cell == b"\\N" {
            return Ok(Cow::Borrowed(""));
        }
        let bytes = unescaped(cell);
        match bytes {
            Cow::Borrowed(bytes) => std::str::from_utf8(bytes).map(Cow::Borrowed).ok(),
            Cow::Owned(bytes) => String::from_utf8(bytes).map(Cow::Owned).ok(),
        }
        .ok_or_else(|| self.bad("no UTF-8", at))
    }
}

/// A value of the dump's text format, whose backslashes escape.
fn unescaped(cell: &[u8]) -> Cow<'_, [u8]> {
    if !cell.contains(&b'\\') {
        return Cow::Borrowed(cell);
    }
    let mut out = Vec::with_capacity(cell.len());
    let mut bytes = cell.iter().copied();
    while let Some(byte) = bytes.next() {
        if byte != b'\\' {
            out.push(byte);
            continue;
        }
        out.extend(bytes.next().map(|escaped| match escaped {
            b't' => b'\t',
            b'n' => b'\n',
            b'r' => b'\r',
            b'b' => 8,
            b'f' => 12,
            b'v' => 11,
            other => other,
        }));
    }
    Cow::Owned(out)
}

/// Give each row of `table` to `each`.
pub(super) fn rows(
    directory: &Path,
    table: &str,
    mut each: impl FnMut(&Row) -> Result<(), BuildError>,
) -> Result<(), BuildError> {
    let columns = TABLES
        .iter()
        .find(|(name, _)| *name == table)
        .map(|(_, columns)| columns.len())
        .ok_or_else(|| BuildError::Malformed(format!("the table {table} isn't extracted")))?;
    let file = files::open(&table_file(directory, table))?;
    let decoder = zstd::stream::read::Decoder::new(file).map_err(BuildError::Dump)?;
    let mut reader = BufReader::with_capacity(1 << 20, decoder);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line).map_err(BuildError::Dump)? == 0 {
            return Ok(());
        }
        let cells = line.strip_suffix(b"\n").unwrap_or(&line).split(|byte| *byte == b'\t');
        let row = Row { table, cells: cells.collect() };
        if row.cells.len() != columns {
            return Err(BuildError::Malformed(format!("a row of {table} isn't whole")));
        }
        each(&row)?;
    }
}

/// A string in a [`Strings`]; the default is the empty one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Text(u32);

impl Text {
    pub(super) fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Strings one after another, which keeps tens of millions of them in far less
/// memory than as many allocations.
pub(super) struct Strings(Vec<u8>);

impl Default for Strings {
    fn default() -> Self {
        // The empty string is at 0.
        Self(vec![0])
    }
}

impl Strings {
    pub(super) fn put(&mut self, text: &str) -> Result<Text, BuildError> {
        if text.is_empty() {
            return Ok(Text::default());
        }
        let at = u32::try_from(self.0.len())
            .map_err(|error| BuildError::Malformed(format!("too much text: {error}")))?;
        bae_catalog_service::format::put_number(&mut self.0, text.len() as u64);
        self.0.extend_from_slice(text.as_bytes());
        Ok(Text(at))
    }

    pub(super) fn get(&self, text: Text) -> &str {
        let mut cursor = bae_catalog_service::format::Cursor(&self.0[text.0 as usize..]);
        let bytes = cursor.length_and_bytes().expect("a string this store put");
        std::str::from_utf8(bytes).expect("a string is put as text")
    }
}

/// Rows by their id.
pub(super) struct ById<T>(Vec<Option<T>>);

impl<T> Default for ById<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> ById<T> {
    pub(super) fn put(&mut self, id: u32, row: T) {
        let at = id as usize;
        if self.0.len() <= at {
            self.0.resize_with(at + 1, || None);
        }
        self.0[at] = Some(row);
    }

    pub(super) fn get(&self, id: u32) -> Option<&T> {
        self.0.get(id as usize)?.as_ref()
    }

    pub(super) fn get_mut(&mut self, id: u32) -> Option<&mut T> {
        self.0.get_mut(id as usize)?.as_mut()
    }

    /// The row another row names, which the dump must have.
    pub(super) fn named(&self, id: u32, what: &str) -> Result<&T, BuildError> {
        self.get(id).ok_or_else(|| {
            BuildError::Malformed(format!("the dump names {what} {id} and lacks it"))
        })
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (u32, &T)> {
        self.0.iter().enumerate().filter_map(|(id, row)| Some((id as u32, row.as_ref()?)))
    }
}

/// Values grouped under an id, in one sorted list.
pub(super) struct Grouped<T> {
    starts: Vec<u32>,
    values: Vec<T>,
}

impl<T: Send> Grouped<T> {
    /// Group `values`, ordering those of one id by `order`.
    pub(super) fn new<K: Ord>(mut values: Vec<(u32, T)>, order: impl Fn(&T) -> K + Sync) -> Self {
        use rayon::prelude::*;
        values.par_sort_unstable_by_key(|(id, value)| (*id, order(value)));
        let ids = values.last().map_or(0, |(id, _)| *id as usize + 1);
        let mut starts = vec![0u32; ids + 1];
        for (id, _) in &values {
            starts[*id as usize + 1] += 1;
        }
        for at in 1..starts.len() {
            starts[at] += starts[at - 1];
        }
        Self { starts, values: values.into_iter().map(|(_, value)| value).collect() }
    }

    /// Each id that has values, with them.
    pub(super) fn iter(&self) -> impl Iterator<Item = (u32, &[T])> {
        self.starts
            .windows(2)
            .enumerate()
            .filter(|(_, span)| span[0] < span[1])
            .map(|(id, span)| (id as u32, &self.values[span[0] as usize..span[1] as usize]))
    }

    pub(super) fn get(&self, id: u32) -> &[T] {
        let at = id as usize;
        match self.starts.get(at..at + 2) {
            Some(&[start, end]) => &self.values[start as usize..end as usize],
            _ => &[],
        }
    }
}
