//! The rows of the lists of the pressing, its labels and its barcodes, and
//! the changes a person or an automation makes to them.
//!
//! Each row has an id that no other row of its list has. A change and a removal
//! name their row by it, so they reach the row the caller named whatever
//! other writes did to the list, and change nothing once the list no longer has
//! that row. A row read from a source takes its id from its place and text, and
//! a row added later takes a new one from whoever keeps the list.

use super::RawLabelEdit;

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
    /// Make this change to `rows`; `new_id` names an added row.
    pub fn apply(self, rows: &mut Vec<RawLabelEdit>, new_id: &mut dyn FnMut() -> String) {
        match self {
            Self::Add { name, catalog_number } => {
                let row = RawLabelEdit { catalog_number, ..RawLabelEdit::added(new_id()) };
                rows.push(named(row, name, rows));
            }
            Self::Name { id, name } => {
                if let Some(at) = position(rows, &id, |row| &row.id) {
                    if rows[at].name != name {
                        rows[at] = named(rows[at].clone(), name, rows);
                    }
                }
            }
            Self::CatalogNumber { id, catalog_number } => {
                if let Some(at) = position(rows, &id, |row| &row.id) {
                    rows[at].catalog_number = catalog_number;
                }
            }
            Self::Remove { id } => {
                if let Some(at) = position(rows, &id, |row| &row.id) {
                    rows.remove(at);
                }
            }
        }
    }
}

impl BarcodeChange {
    /// Make this change to `rows`; `new_id` names an added row.
    pub fn apply(self, rows: &mut Vec<RawBarcodeEdit>, new_id: &mut dyn FnMut() -> String) {
        match self {
            Self::Add { code } => rows.push(RawBarcodeEdit { id: new_id(), code }),
            Self::Code { id, code } => {
                if let Some(at) = position(rows, &id, |row| &row.id) {
                    rows[at].code = code;
                }
            }
            Self::Remove { id } => {
                if let Some(at) = position(rows, &id, |row| &row.id) {
                    rows.remove(at);
                }
            }
        }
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

/// Where the row `id` is among `rows`. `None`, which is logged, once a removal
/// or another write of the list took the row out.
fn position<Row>(rows: &[Row], id: &str, of: fn(&Row) -> &String) -> Option<usize> {
    let position = rows.iter().position(|row| of(row) == id);
    if position.is_none() {
        tracing::warn!("the list lacks the row {id}, so it stays as it is");
    }
    position
}
