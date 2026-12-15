//! The receivers discovery found on this device. bae-cast replaces the
//! device-local `cast_receiver` rows in one write when discovery changes.

use bae_store::DbError;
use bae_store::Store;
use bae_store::WriteStatements;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

use super::receiver::{CastReceiver, RendererKind};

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

// Receivers found by this device's latest discovery.
coven::fragment!(
    DiscoveredReceivers complete { kind: RendererKind, takes_volume: bool },
    r#"
    SELECT receiver.id, receiver.name, receiver.kind, receiver.model,
           receiver.address, receiver.takes_volume
    FROM cast_receiver AS receiver
"#
);

#[cfg(feature = "test-utils")]
impl From<DiscoveredReceivers> for CastReceiver {
    fn from(receiver: DiscoveredReceivers) -> Self {
        Self {
            id: receiver.id,
            name: receiver.name,
            kind: receiver.kind,
            model: receiver.model,
            address: receiver.address,
            takes_volume: receiver.takes_volume,
        }
    }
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

/// The receivers discovery last found on this device.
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
}
