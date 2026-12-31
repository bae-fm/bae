//! The setters of the `preferences` row: what each refuses, what it stores, and
//! what it applies to the open store.

use crate::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{BuildServers, CatalogServer};
use bae_networks::ChosenNetwork;
use bae_store::test_fixtures::*;

/// The last-used format must name a preset that exists; any format can be it,
/// whichever kind of save used it.
#[tokio::test]
async fn set_last_save_preset_rejects_unknown_and_takes_any_format() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());

    let wav_16 = SavePreset {
        id: "wav-16".to_string(),
        name: "WAV 16-bit".to_string(),
        codec: SaveCodec::Wav { bit_depth: SaveBitDepth::Bits16 },
    };
    assert!(
        row.set_last_save_preset(wav_16.clone()).await.is_err(),
        "the schema refuses a preset no stored preset has the id of"
    );

    let ids = std::sync::Arc::new(coven::SequentialIds::new());
    let id = row.add_new_save_preset(ids, Numerals::LATIN).await.unwrap();
    let wav_16 = SavePreset { id: id.clone(), ..wav_16 };
    row.change_save_preset_format(id.clone(), SaveFormat::Wav, Numerals::LATIN).await.unwrap();
    let bits_16 = SaveQuality::BitDepth(SaveBitDepth::Bits16);
    row.change_save_preset_quality(id.clone(), bits_16).await.unwrap();
    row.rename_save_preset(id.clone(), wav_16.name.clone()).await.unwrap();

    row.set_last_save_preset(wav_16).await.unwrap();
    assert_eq!(save_settings(&db).await.unwrap().last_save_preset.id, id);
}

#[tokio::test]
async fn mcp_config_rejects_port_zero_and_persists_valid_config() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());
    let invalid = McpConfig { enabled: true, port: 0 };
    assert!(row.set_mcp_config(invalid).await.is_err());
    assert_eq!(preferences(&db).await.unwrap().mcp, McpConfig::disabled_default());

    let valid = McpConfig { enabled: true, port: MCP_DEFAULT_PORT + 1 };
    row.set_mcp_config(valid).await.unwrap();
    assert_eq!(preferences(&db).await.unwrap().mcp, valid);
}

/// Each Subsonic setting is stored on its own and as set, so a setting saved
/// after another never writes the other back, and nothing is refused for
/// what the server can't run on.
#[tokio::test]
async fn each_subsonic_setting_is_stored_on_its_own_and_as_set() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());

    row.set_subsonic_enabled(true).await.unwrap();
    assert_eq!(
        preferences(&db).await.unwrap().subsonic,
        SubsonicConfig { enabled: true, ..SubsonicConfig::disabled_default() },
        "switched on with no username"
    );

    row.set_subsonic_port(70000).await.unwrap();
    row.set_subsonic_username("listener".to_string()).await.unwrap();
    row.set_subsonic_network(ChosenNetwork::Interface("en0".to_string())).await.unwrap();
    assert_eq!(
        preferences(&db).await.unwrap().subsonic,
        SubsonicConfig {
            enabled: true,
            port: 70000,
            username: "listener".to_string(),
            network: ChosenNetwork::Interface("en0".to_string()),
        }
    );
}

const BAE: BuildServers = BuildServers::MirrorsAndOfficial;
const BAEIUM: BuildServers = BuildServers::Official;
const MB: LookupCatalog = LookupCatalog::MusicBrainz;
const DG: LookupCatalog = LookupCatalog::Discogs;

/// Record a Discogs key Discogs accepted, in a build with `build`'s servers.
async fn record_a_key(row: &PreferencesRow, build: BuildServers) {
    row.edit(move |prefs| {
        prefs.record_discogs_key(build, DiscogsValidation::Valid);
        Ok(())
    })
    .await
    .unwrap();
}

/// Something has to be asked. The row refuses the write that would leave
/// nothing, whichever catalog is last.
#[tokio::test]
async fn the_last_catalog_being_asked_cannot_be_switched_off() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());
    record_a_key(&row, BAEIUM).await;

    row.set_catalog_enabled(BAEIUM, MB, false).await.expect("Discogs is still asked");
    let before = preferences(&db).await.unwrap();

    let refused = row
        .set_catalog_enabled(BAEIUM, DG, false)
        .await
        .expect_err("the only catalog being asked cannot be switched off");

    assert!(refused.to_string().contains("Discogs"), "the refusal names it: {refused}");
    assert_eq!(preferences(&db).await.unwrap(), before, "the refused write changed nothing");
}

/// Switching Discogs off clears the stored key's state in the same write.
#[tokio::test]
async fn switching_discogs_off_clears_the_key() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());
    record_a_key(&row, BAEIUM).await;

    row.set_catalog_enabled(BAEIUM, DG, false).await.unwrap();

    let stored = preferences(&db).await.unwrap();
    assert_eq!(stored.discogs, None);
    assert_eq!(stored.identification.catalogs.discogs, Some(ServerChoice::Off));
}

/// Picking a server says whether it is another than the one picked until now,
/// and keeps the stored key's state.
#[tokio::test]
async fn picking_a_server_keeps_the_key_and_says_whether_it_is_another() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());
    record_a_key(&row, BAE).await;
    let pick = |server| row.set_catalog_server(BAE, DG, server);

    assert!(!pick(CatalogServer::Mirror).await.unwrap(), "the mirror is the default");
    assert!(pick(CatalogServer::Official).await.unwrap());
    assert!(!pick(CatalogServer::Official).await.unwrap());
    assert!(pick(CatalogServer::Mirror).await.unwrap());

    let stored = preferences(&db).await.unwrap();
    assert_eq!(stored.discogs, Some(DiscogsValidation::Valid));
    assert_eq!(stored.identification.catalogs.discogs, Some(ServerChoice::Mirror));
    assert_eq!(stored.identification.catalogs.musicbrainz, None);
}

/// The concurrency settings reach the open store when they are written, not
/// at the next open: the limit the next upload drain and pin read is the one
/// just set.
#[tokio::test]
async fn transfer_concurrency_settings_apply_to_the_open_store() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let row = PreferencesRow::new(db.clone());
    let before = db.transfer_limits();

    row.set_max_concurrent_uploads(5).await.unwrap();
    row.set_max_concurrent_downloads(2).await.unwrap();

    let after = db.transfer_limits();
    assert_eq!(after.uploads.get(), 5);
    assert_eq!(after.downloads.get(), 2);
    assert_ne!((before.uploads, before.downloads), (after.uploads, after.downloads));
    let stored = preferences(&db).await.unwrap();
    assert_eq!(stored.max_concurrent_uploads.get(), 5);
    assert_eq!(stored.max_concurrent_downloads.get(), 2);

    assert!(row.set_max_concurrent_uploads(0).await.is_err());
    assert_eq!(db.transfer_limits().uploads.get(), 5, "a rejected value changes nothing");
}
