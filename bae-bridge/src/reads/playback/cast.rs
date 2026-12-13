//! The receivers the apps list, with the current receiver first.

use crate::types::BridgeCastReceiver;
use bae_playback::renderer::RendererKind;
use bae_store::DbError;
#[cfg(feature = "cast")]
use bae_store::Store;

coven::fragment!(
    ShownCastReceiver {
        id: Option<String>,
        name: Option<String>,
        kind: Option<bae_playback::renderer::RendererKind>,
        model: Option<String>,
        address: Option<String>,
        takes_volume: Option<bool>,
        is_casting: bool,
        name_key: sql,
    }
    record BridgeListedCastReceiver {
        receiver: crate::types::BridgeCastReceiver =
            crate::reads::playback::cast::receiver(id, name, kind, model, address, takes_volume)?,
        is_casting,
    },
    r#"
    SELECT casting.cast_receiver_id AS id, casting.cast_receiver_name AS name,
           casting.cast_receiver_kind AS kind, casting.cast_receiver_model AS model,
           casting.cast_receiver_address AS address,
           casting.cast_receiver_takes_volume AS takes_volume,
           1 AS is_casting, NULL AS name_key
    FROM @bae_playback::tables::now::Casting AS casting
    UNION ALL
    SELECT receiver.id, receiver.name, receiver.kind, receiver.model,
           receiver.address, receiver.takes_volume, 0 AS is_casting,
           bae_name_key(receiver.name, sort.language)
    FROM @bae_playback::renderer::picker::DiscoveredReceivers AS receiver
    JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
    WHERE NOT EXISTS (SELECT 1 FROM @bae_playback::tables::now::Casting AS casting
                      WHERE casting.cast_receiver_id = receiver.id)
"#
);

#[cfg(feature = "cast")]
coven::read!(
    ListedCastReceivers,
    r#"
    SELECT shown.*
    FROM @crate::reads::playback::cast::ShownCastReceiver AS shown
    ORDER BY shown.is_casting DESC, shown.name_key, shown.id
"#
);

#[cfg(feature = "cast")]
coven::fragment!(
    PickerPresence { lists_nothing: bool },
    r#"
    SELECT NOT EXISTS (SELECT 1 FROM @bae_playback::tables::now::Casting)
           AND NOT EXISTS (SELECT 1 FROM @bae_playback::renderer::picker::DiscoveredReceivers)
           AS lists_nothing
"#
);

#[cfg(feature = "cast")]
coven::read!(
    CastPickerEmpty,
    r#"
    SELECT presence.*
    FROM @crate::reads::playback::cast::PickerPresence AS presence
"#
);

fn receiver(
    id: Option<String>,
    name: Option<String>,
    kind: Option<RendererKind>,
    model: Option<String>,
    address: Option<String>,
    takes_volume: Option<bool>,
) -> Result<BridgeCastReceiver, DbError> {
    Ok(BridgeCastReceiver::from_core(bae_playback::tables::now::picker_receiver(
        id,
        name,
        kind,
        model,
        address,
        takes_volume,
    )?))
}

#[cfg(feature = "cast")]
fn listed_records(
    rows: Vec<ListedCastReceiversRow>,
) -> Result<Vec<BridgeListedCastReceiver>, DbError> {
    rows.into_iter().map(|row| Ok(row.shown.record()?)).collect()
}

#[cfg(feature = "cast")]
pub(crate) fn subscribe(store: &Store) -> coven::LiveQuery<Vec<BridgeListedCastReceiver>, DbError> {
    store.subscribe(ListedCastReceiversParams {}).process(listed_records)
}

#[cfg(feature = "cast")]
pub(crate) fn subscribe_empty(store: &Store) -> coven::LiveQuery<bool, DbError> {
    store.subscribe_row(CastPickerEmptyParams {}).process(|row| Ok(row.presence.lists_nothing))
}

#[cfg(all(test, feature = "cast"))]
#[path = "cast_tests.rs"]
mod tests;
