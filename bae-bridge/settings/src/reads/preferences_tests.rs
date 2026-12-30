//! This device's preferences, as the settings screens read them.

use super::*;
use crate::types::{
    BridgeAlbumHeadDetail, BridgeCatalogService, BridgeLoudness, BridgeSourceAvailability,
};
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

/// What a build without mirrors shows.
async fn shown(store: &Store) -> crate::types::BridgeConfig {
    config(store, std::path::Path::new(DIRECTORY), BuildSources::Official).await.unwrap()
}

/// What a build with mirrors shows.
async fn shown_with_mirrors(store: &Store) -> crate::types::BridgeConfig {
    config(store, std::path::Path::new(DIRECTORY), BuildSources::MirrorsAndOfficial).await.unwrap()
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

/// Each source's switch as the settings show it: its catalog, service, state
/// and whether it moves.
fn switches(
    config: &crate::types::BridgeConfig,
) -> Vec<(BridgeLookupCatalog, BridgeCatalogService, BridgeSourceAvailability, bool)> {
    config
        .lookup_catalogs
        .iter()
        .flat_map(|catalog| {
            catalog.sources.iter().map(|source| {
                (catalog.catalog, source.service, source.availability, source.can_change)
            })
        })
        .collect()
}

/// A build with no mirrors offers the official services alone, and the
/// sources follow the switches and the Discogs key.
#[tokio::test]
async fn a_build_without_mirrors_shows_the_official_services() {
    use BridgeCatalogService::Official;
    use BridgeLookupCatalog::{Discogs, MusicBrainz};
    use BridgeSourceAvailability::{NotConfigured, On};

    let (store, _tmp) = library().await;
    let config = shown(&store).await;
    assert!(!config.has_mirrors);
    assert_eq!(
        switches(&config),
        [(MusicBrainz, Official, On, false), (Discogs, Official, NotConfigured, true)]
    );
    assert!(config.discogs_key_needed);

    set(&store, |prefs| prefs.record_discogs_key(DiscogsValidation::Unvalidated)).await;
    let config = shown(&store).await;
    assert_eq!(config.discogs_token_status, BridgeDiscogsTokenStatus::Unvalidated);
    assert!(!config.discogs_key_needed);
    assert_eq!(
        switches(&config),
        [(MusicBrainz, Official, On, true), (Discogs, Official, On, true)]
    );

    set(&store, |prefs| {
        prefs.record_discogs_key(DiscogsValidation::Rejected);
        prefs.identification.catalogs.musicbrainz.official = Some(false);
    })
    .await;
    let config = shown(&store).await;
    assert_eq!(config.discogs_token_status, BridgeDiscogsTokenStatus::Rejected);
    assert!(!config.has_source_to_search);
}

/// A build with mirrors lists each catalog's sources in the person's order,
/// and needs no Discogs key while the mirror of Discogs is on.
#[tokio::test]
async fn a_build_with_mirrors_shows_each_catalogs_sources_in_order() {
    use BridgeCatalogService::{Mirror, Official};
    use BridgeLookupCatalog::{Discogs, MusicBrainz};
    use BridgeSourceAvailability::{NotConfigured, Off, On};

    let (store, _tmp) = library().await;
    set(&store, |prefs| {
        prefs.identification.catalogs.musicbrainz.first =
            Some(bae_catalogs::sources::CatalogService::Official);
    })
    .await;
    let config = shown_with_mirrors(&store).await;
    assert!(config.has_mirrors);
    assert_eq!(
        switches(&config),
        [
            (MusicBrainz, Official, On, true),
            (MusicBrainz, Mirror, On, true),
            (Discogs, Mirror, On, true),
            (Discogs, Official, Off, true),
        ]
    );
    assert!(!config.discogs_key_needed);

    set(&store, |prefs| {
        prefs.identification.catalogs.discogs.official = Some(true);
    })
    .await;
    let config = shown_with_mirrors(&store).await;
    assert_eq!(switches(&config)[3], (Discogs, Official, NotConfigured, true));
    assert!(!config.discogs_key_needed, "the mirror answers for Discogs");

    set(&store, |prefs| prefs.identification.catalogs.discogs.mirror = Some(false)).await;
    assert!(shown_with_mirrors(&store).await.discogs_key_needed);
}
