//! The rows of the lists of the pressing, its labels and its barcodes, and
//! the changes a person or an automation makes to them.
//!
//! Each row has an id that no other row of its list has. A change and a removal
//! name their row by it, so they reach the row the caller named whatever
//! other writes did to the list. Once the list no longer has that row, a
//! removal changes nothing and a change of its text is refused. A reading of a
//! source states each row under an id made of its place and text. When a write
//! replaces a draft's list, a new row with the values of an old one keeps that
//! row's id and each other takes a new one, as a row added later does
//! ([`crate::pane::keep_pressing_row_identities`]).

use super::RawLabelEdit;
use bae_diagnostics::kind_only_error;

/// The id of the row a source states at `position` of the list `list`, reading
/// `text`: the same source states the same rows under the same ids each time.
pub(super) fn stated_row_id(list: &str, position: usize, text: &[&str]) -> String {
    let name = format!("{list}\0{position}\0{}", text.join("\0"));
    uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_OID, name.as_bytes()).to_string()
}

/// One barcode row of the form, as typed, empty meaning "not set".
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RawBarcodeEdit {
    pub id: String,
    pub code: String,
}

impl RawBarcodeEdit {
    /// The row a source states at `position`, reading `code`.
    pub fn stated(position: usize, code: String) -> Self {
        Self { id: stated_row_id("barcode", position, &[&code]), code }
    }
}

/// Why text that the person typed was not stored: the label, barcode or track
/// row that they typed it in is not there.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("there is no row {0} to take the typed text")]
pub struct TypedRowGone(pub String);

kind_only_error!(name TypedRowGone);

/// One change to the label rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LabelChange {
    /// Put a row with this text after the rows, blank when both are empty.
    Add { name: String, catalog_number: String },
    /// Type a row's label name.
    Name { id: String, name: String },
    /// Type a row's catalog number.
    CatalogNumber { id: String, catalog_number: String },
    /// Take a row out.
    Remove { id: String },
}

/// One change to the barcode rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarcodeChange {
    /// Put a row with this code after the rows, blank when it is empty.
    Add { code: String },
    /// Type a row's barcode.
    Code { id: String, code: String },
    /// Take a row out.
    Remove { id: String },
}

impl LabelChange {
    /// Make `changes` to `rows`, in order, as [`Self::apply`] makes each. At
    /// a refused one, `rows` keep the changes before it, and the caller drops
    /// them.
    pub fn apply_all(
        changes: Vec<Self>,
        rows: &mut Vec<RawLabelEdit>,
        new_id: &mut dyn FnMut() -> String,
    ) -> Result<(), TypedRowGone> {
        changes.into_iter().try_for_each(|change| change.apply(rows, new_id))
    }

    /// Make this change to `rows`; `new_id` names an added row.
    pub(super) fn apply(
        self,
        rows: &mut Vec<RawLabelEdit>,
        new_id: &mut dyn FnMut() -> String,
    ) -> Result<(), TypedRowGone> {
        match self {
            Self::Add { name, catalog_number } => {
                let row = RawLabelEdit { catalog_number, ..RawLabelEdit::added(new_id()) };
                rows.push(named(row, name, rows));
            }
            Self::Name { id, name } => {
                let at = position(rows, id, |row| &row.id)?;
                if rows[at].name != name {
                    rows[at] = named(rows[at].clone(), name, rows);
                }
            }
            Self::CatalogNumber { id, catalog_number } => {
                let at = position(rows, id, |row| &row.id)?;
                rows[at].catalog_number = catalog_number;
            }
            Self::Remove { id } => remove(rows, id, |row| &row.id),
        }
        Ok(())
    }
}

impl BarcodeChange {
    /// Make `changes` to `rows`, as [`LabelChange::apply_all`] does to the
    /// labels.
    pub fn apply_all(
        changes: Vec<Self>,
        rows: &mut Vec<RawBarcodeEdit>,
        new_id: &mut dyn FnMut() -> String,
    ) -> Result<(), TypedRowGone> {
        changes.into_iter().try_for_each(|change| change.apply(rows, new_id))
    }

    /// Make this change to `rows`; `new_id` names an added row.
    pub(super) fn apply(
        self,
        rows: &mut Vec<RawBarcodeEdit>,
        new_id: &mut dyn FnMut() -> String,
    ) -> Result<(), TypedRowGone> {
        match self {
            Self::Add { code } => rows.push(RawBarcodeEdit { id: new_id(), code }),
            Self::Code { id, code } => {
                let at = position(rows, id, |row| &row.id)?;
                rows[at].code = code;
            }
            Self::Remove { id } => remove(rows, id, |row| &row.id),
        }
        Ok(())
    }
}

/// `row` reading `name`. The catalog ids come with the name, from the row of
/// `rows` that has it.
fn named(row: RawLabelEdit, name: String, rows: &[RawLabelEdit]) -> RawLabelEdit {
    let source = rows.iter().find(|row| row.name == name);
    RawLabelEdit {
        musicbrainz_label_id: source.and_then(|source| source.musicbrainz_label_id.clone()),
        discogs_label_id: source.and_then(|source| source.discogs_label_id.clone()),
        name,
        ..row
    }
}

/// Where the row `id` is among `rows`.
fn position<Row>(rows: &[Row], id: String, of: fn(&Row) -> &String) -> Result<usize, TypedRowGone> {
    rows.iter().position(|row| *of(row) == id).ok_or(TypedRowGone(id))
}

/// Take the row `id` out of `rows`. A row that is gone, which is logged, is
/// what the removal asks for already.
fn remove<Row>(rows: &mut Vec<Row>, id: String, of: fn(&Row) -> &String) {
    match position(rows, id, of) {
        Ok(at) => {
            rows.remove(at);
        }
        Err(gone) => tracing::warn!("{gone}, so its removal changes nothing"),
    }
}
