//! This device's preferences, as the settings screens read them.

use super::*;
use crate::types::{BridgeAlbumHeadDetail, BridgeLoudness, BridgeSourceAvailability};
use bae_bridge_shared::{BridgeCastTranscodeFormat, BridgeImportDestination, BridgeLookupCatalog};
use bae_preferences::{Preferences, PreferencesRow};
use bae_store::test_fixtures::temp_db;

const DIRECTORY: &str = "/library";

/// A new library's store.
async fn library() -> (Store, bae_util::test_files::TestFolder) {
    temp_db(bae_app_base::SCHEMA).await
}

/// Edit the preferences as a setter does.
async fn set(store: &Store, edit: impl FnOnce(&mut Preferences) + Send + 'static) {
    PreferencesRow::new(store.clone())
        .edit(|prefs| {
            edit(prefs);
            Ok(())
        })
        .await
        .unwrap();
}

async fn shown(store: &Store) -> crate::types::BridgeConfig {
    config(store, std::path::Path::new(DIRECTORY)).await.unwrap()
}

#[tokio::test]
async fn a_new_librarys_preferences_show_the_defaults() {
    let (store, _tmp) = library().await;
    let config = shown(&store).await;
    assert_eq!(config.library_id, store.store_id().to_string());
    assert_eq!(config.library_path, DIRECTORY);
    assert!(config.pause_between_sides);
    assert_eq!(config.loudness, BridgeLoudness::Album);
    assert_eq!(config.side_pause_countdown, BridgeSidePauseCountdown::Off);
    assert_eq!(config.max_concurrent_uploads, 3);
    assert_eq!(config.max_concurrent_downloads, 3);
    assert_eq!(config.max_concurrent_transfers, bae_preferences::MAX_CONCURRENT_TRANSFERS);
    assert!(config.identify_automatically);
    assert!(!config.import_when_identified);
    assert_eq!(config.import_destination, BridgeImportDestination::Cloud);
    assert!(config.has_source_to_search);
    assert!(!config.show_remaining_time);
    assert!(!config.library_full_width);
    assert_eq!(config.album_head_detail, BridgeAlbumHeadDetail::Less);
    assert!(config.ask_before_unpinning);
    assert!(config.save_extras.embed_cover);
    assert!(config.save_extras.cover_file);
    assert!(config.save_extras.loudness_tags);
    assert!(!config.cast_enabled);
    assert_eq!(config.cast_transcode_format, BridgeCastTranscodeFormat::Mp3);
    assert!(!config.mcp.enabled);
    assert_eq!(config.mcp.port, 47777);
    assert!(!config.subsonic.enabled);
    assert_eq!(config.subsonic.port, 4533);
    assert_eq!(config.subsonic.username, "");
    assert_eq!(config.subsonic.network, BridgeSubsonicNetwork::ThisMachine);
    assert_eq!(config.discogs_token_status, BridgeDiscogsTokenStatus::NotConfigured);
    assert!(!config.discogs_usable);
}

/// Every preference set away from its default shows as set.
#[tokio::test]
async fn each_preference_shows_as_set() {
    let (store, _tmp) = library().await;
    set(&store, |prefs| {
        prefs.pause_between_sides = false;
        prefs.replay_gain_mode = bae_preferences::ReplayGainMode::Track;
        prefs.side_pause_countdown = bae_preferences::SidePauseCountdown::Seconds30;
        prefs.max_concurrent_uploads = std::num::NonZeroU32::new(7).unwrap();
        prefs.max_concurrent_downloads = std::num::NonZeroU32::new(4).unwrap();
        prefs.identification.automatic = false;
        prefs.identification.import_when_identified = true;
        prefs.import_destination = bae_preferences::ImportDestination::ThisDevice;
        prefs.show_remaining_time = true;
        prefs.library_full_width = true;
        prefs.album_head_detail = bae_preferences::AlbumHeadDetail::More;
        prefs.ask_before_unpinning = false;
        prefs.save_extras.cover_file = false;
        prefs.cast_enabled = true;
        prefs.cast_transcode_format = bae_preferences::CastTranscodeFormat::Wav;
        prefs.mcp.enabled = true;
        prefs.mcp.port = 47778;
        prefs.subsonic.enabled = true;
        prefs.subsonic.port = 70000;
        prefs.subsonic.username = "listener".to_string();
        prefs.subsonic.network = bae_preferences::SubsonicNetwork::Interface("en0".to_string());
    })
    .await;

    let config = shown(&store).await;
    assert!(!config.pause_between_sides);
    assert_eq!(config.loudness, BridgeLoudness::Track);
    assert_eq!(config.side_pause_countdown, BridgeSidePauseCountdown::Seconds30);
    assert_eq!(config.max_concurrent_uploads, 7);
    assert_eq!(config.max_concurrent_downloads, 4);
    assert!(!config.identify_automatically);
    assert!(config.import_when_identified);
    assert_eq!(config.import_destination, BridgeImportDestination::ThisDevice);
    assert!(config.show_remaining_time);
    assert!(config.library_full_width);
    assert_eq!(config.album_head_detail, BridgeAlbumHeadDetail::More);
    assert!(!config.ask_before_unpinning);
    assert!(config.save_extras.embed_cover);
    assert!(!config.save_extras.cover_file);
    assert!(config.cast_enabled);
    assert_eq!(config.cast_transcode_format, BridgeCastTranscodeFormat::Wav);
    assert!(config.mcp.enabled);
    assert_eq!(config.mcp.port, 47778);
    assert!(config.subsonic.enabled);
    assert_eq!(config.subsonic.port, 70000);
    assert_eq!(config.subsonic.username, "listener");
    assert_eq!(
        config.subsonic.network,
        BridgeSubsonicNetwork::Interface { interface: "en0".to_string() }
    );
}

/// The sources Find online asks follow the switches and the Discogs key.
#[tokio::test]
async fn the_lookup_catalogs_follow_the_switches_and_the_key() {
    let (store, _tmp) = library().await;
    let states = |config: &crate::types::BridgeConfig| {
        config
            .lookup_catalogs
            .iter()
            .map(|setting| (setting.catalog, setting.availability, setting.can_change))
            .collect::<Vec<_>>()
    };

    let config = shown(&store).await;
    assert_eq!(
        states(&config),
        [
            (BridgeLookupCatalog::MusicBrainz, BridgeSourceAvailability::On, false),
            (BridgeLookupCatalog::Discogs, BridgeSourceAvailability::NotConfigured, true),
        ]
    );

    set(&store, |prefs| prefs.discogs = Some(DiscogsValidation::Unvalidated)).await;
    let config = shown(&store).await;
    assert_eq!(config.discogs_token_status, BridgeDiscogsTokenStatus::Unvalidated);
    assert!(config.discogs_usable);
    assert_eq!(
        states(&config),
        [
            (BridgeLookupCatalog::MusicBrainz, BridgeSourceAvailability::On, true),
            (BridgeLookupCatalog::Discogs, BridgeSourceAvailability::On, true),
        ]
    );

    set(&store, |prefs| {
        prefs.discogs = Some(DiscogsValidation::Rejected);
        prefs.identification.catalogs.musicbrainz = false;
    })
    .await;
    let config = shown(&store).await;
    assert_eq!(config.discogs_token_status, BridgeDiscogsTokenStatus::Rejected);
    assert!(!config.discogs_usable);
    assert!(!config.has_source_to_search);
}
