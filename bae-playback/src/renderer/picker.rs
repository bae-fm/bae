//! The receivers the picker lists: the library's device-local `cast_receiver`
//! table, what discovery last found, written by bae-cast in one write per
//! change, after the receiver playback is cast to, which comes first and is
//! listed while a new search hasn't found it again. The Casting settings page
//! lists the same receivers. Its table is `picker.sql`; the functions here
//! read and write it.

use bae_store::DbError;
use bae_store::Store;
use bae_store::WriteStatements;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

use super::receiver::{CastReceiver, RendererKind};

/// A receiver the Play on picker and the Playback settings list, with whether
/// playback is cast to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedReceiver {
    pub receiver: CastReceiver,
    /// Whether playback is cast to this receiver. At most one listed receiver
    /// is.
    pub is_casting: bool,
}

/// `kind` as a `kind` column holds it.
pub(crate) fn kind_column(kind: RendererKind) -> &'static str {
    match kind {
        RendererKind::Cast => "cast",
        RendererKind::Dlna => "dlna",
        RendererKind::AirPlay => "airplay",
    }
}

impl FromSql for RendererKind {
    /// The kind a `kind` column holds.
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "cast" => Ok(Self::Cast),
            "dlna" => Ok(Self::Dlna),
            "airplay" => Ok(Self::AirPlay),
            other => Err(FromSqlError::Other(
                format!("cast device kind {other} names no renderer").into(),
            )),
        }
    }
}

// What the picker lists, one row per receiver: the receiver playback is cast
// to first, listed while a new search hasn't found it again, then every other
// receiver discovery found, by name in the device's language, then id. No rows
// when it lists nothing.
coven::read!(
    writer PickerList {
        id: Option<String>,
        name: Option<String>,
        kind: Option<RendererKind>,
        model: Option<String>,
        address: Option<String>,
        takes_volume: Option<bool>,
        is_casting: bool
    },
    r#"
    SELECT listed.id, listed.name, listed.kind, listed.model, listed.address,
           listed.takes_volume, listed.is_casting
    FROM (
        SELECT casting.cast_receiver_id AS id, casting.cast_receiver_name AS name,
               casting.cast_receiver_kind AS kind, casting.cast_receiver_model AS model,
               casting.cast_receiver_address AS address,
               casting.cast_receiver_takes_volume AS takes_volume,
               1 AS is_casting, NULL AS name_key
        FROM @crate::tables::now::Casting AS casting
        UNION ALL
        SELECT receiver.id, receiver.name, receiver.kind, receiver.model, receiver.address,
               receiver.takes_volume, 0, bae_name_key(receiver.name, sort.language)
        FROM cast_receiver AS receiver
        JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
        WHERE NOT EXISTS (SELECT 1 FROM @crate::tables::now::Casting AS casting
                          WHERE casting.cast_receiver_id = receiver.id)
    ) AS listed
    ORDER BY listed.is_casting DESC, listed.name_key, listed.id
"#
);

// Whether the picker lists nothing: no receiver playback is cast to and none
// discovery found. The apps show a spinner while it does.
coven::read!(
    writer PickerListsNothing { lists_nothing: bool },
    r#"
    SELECT NOT EXISTS (SELECT 1 FROM @crate::tables::now::Casting AS casting)
           AND NOT EXISTS (SELECT 1 FROM cast_receiver) AS lists_nothing
"#
);

/// The receivers the picker lists, as their rows hold them.
fn listed_receivers_of(rows: Vec<PickerListRow>) -> Result<Vec<ListedReceiver>, DbError> {
    rows.into_iter()
        .map(|row| {
            Ok(ListedReceiver {
                receiver: crate::tables::now::picker_receiver(
                    row.id,
                    row.name,
                    row.kind,
                    row.model,
                    row.address,
                    row.takes_volume,
                )?,
                is_casting: row.is_casting,
            })
        })
        .collect()
}

coven::write!(ForgetReceivers, r#"DELETE FROM cast_receiver"#);

coven::write!(
    ListReceiver(
        id: &'p str,
        name: &'p str,
        kind: &'static str,
        model: Option<&'p str>,
        address: &'p str,
        takes_volume: bool,
    ),
    r#"
    INSERT INTO cast_receiver (id, name, kind, model, address, takes_volume)
    VALUES (:id, :name, :kind, :model, :address, :takes_volume)
"#
);

/// The picker's list in the library's store: the receivers discovery last
/// found, after the one playback is cast to.
#[derive(Clone)]
pub struct CastPicker {
    store: Store,
}

impl CastPicker {
    /// The picker's list over the library's store, `store`.
    pub fn new(store: Store) -> Self {
        Self { store }
    }

    /// List `receivers` in place of every receiver listed, in one write.
    pub async fn show(&self, receivers: Vec<CastReceiver>) -> Result<(), DbError> {
        self.store
            .call(move |sql| {
                sql.run(&ForgetReceiversParams {})?;
                for receiver in &receivers {
                    sql.run(&ListReceiverParams {
                        id: &receiver.id,
                        name: &receiver.name,
                        kind: kind_column(receiver.kind),
                        model: receiver.model.as_deref(),
                        address: &receiver.address,
                        takes_volume: receiver.takes_volume,
                    })?;
                }
                Ok(())
            })
            .await
    }

    /// Follow the receivers the picker lists, the one playback is cast to
    /// first, then the rest by name in the device's language. The read reads
    /// `name_sort`, so coven reruns it when the device's language changes.
    pub fn subscribe(&self) -> coven::LiveQuery<Vec<ListedReceiver>, bae_store::DbError> {
        self.store.subscribe(PickerListParams {}).process(listed_receivers_of)
    }

    /// Follow whether the picker lists nothing, which the apps show as a
    /// spinner.
    pub fn subscribe_lists_nothing(&self) -> coven::LiveQuery<bool, bae_store::DbError> {
        self.store.subscribe_row(PickerListsNothingParams {}).process(|row| Ok(row.lists_nothing))
    }

    /// Empty the list: what the library opens with, since no discovery
    /// outlives the process that ran it.
    pub async fn clear(&self) -> Result<(), DbError> {
        self.store
            .call(|sql| {
                sql.run(&ForgetReceiversParams {})?;
                Ok(())
            })
            .await
    }

    /// The receivers the picker lists now.
    #[cfg(test)]
    async fn receivers(&self) -> Result<Vec<ListedReceiver>, DbError> {
        listed_receivers_of(self.store.read_rows(PickerListParams {}).await?)
    }
}

#[cfg(test)]
#[path = "picker_tests.rs"]
mod tests;
