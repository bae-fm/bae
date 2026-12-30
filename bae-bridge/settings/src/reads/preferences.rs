//! This device's preferences for the library, as the settings screens and the
//! controls that follow a preference show them.

use crate::types::{BridgeDiscogsTokenStatus, BridgeLookupCatalogSetting, BridgeSubsonicNetwork};
use bae_bridge_shared::BridgeSidePauseCountdown;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::BuildSources;
use bae_preferences::{
    DiscogsTokenStatus, DiscogsValidation, LookupCatalogPreferences, SourceAvailability,
};
use bae_store::{DbError, Store};

// The cover and loudness settings every save format shares.
coven::fragment!(
    ShownSaveExtras { embed_cover: bool, cover_file: bool, loudness_tags: bool }
    record BridgeSaveExtras { embed_cover, cover_file, loudness_tags },
    r#"
    SELECT stored.save_embed_cover AS embed_cover, stored.save_cover_file AS cover_file,
        stored.save_loudness_tags AS loudness_tags
    FROM @bae_preferences::fragments::StoredPreferences AS stored
"#
);

// The MCP server's switch and port; its token is in the keyring.
coven::fragment!(
    ShownMcpConfig { enabled: bool, port: u16 }
    record BridgeMcpConfig { enabled, port },
    r#"
    SELECT stored.mcp_enabled AS enabled, stored.mcp_port AS port
    FROM @bae_preferences::fragments::StoredPreferences AS stored
"#
);

// The Subsonic server as the person set it; its password is in the keyring.
coven::fragment!(
    ShownSubsonicConfig { enabled: bool, port: u32 }
    record BridgeSubsonicConfig {
        enabled,
        port,
        username,
        network: crate::types::BridgeSubsonicNetwork =
            crate::reads::preferences::subsonic_network(network_kind, network_interface)?,
    },
    r#"
    SELECT stored.subsonic_enabled AS enabled, stored.subsonic_port AS port,
        stored.subsonic_username AS username, stored.subsonic_network AS network_kind,
        stored.subsonic_network_interface AS network_interface
    FROM @bae_preferences::fragments::StoredPreferences AS stored
"#
);

// Where the person chose each catalog is asked.
coven::fragment!(
    ShownCatalogChoices {
        ask_musicbrainz_mirror: Option<bool>,
        ask_musicbrainz_official: Option<bool>,
        ask_discogs_mirror: Option<bool>,
        ask_discogs_official: Option<bool>
    },
    r#"
    SELECT stored.ask_musicbrainz_mirror, stored.ask_musicbrainz_official,
        stored.ask_discogs_mirror, stored.ask_discogs_official,
        stored.musicbrainz_first, stored.discogs_first
    FROM @bae_preferences::fragments::StoredPreferences AS stored
"#
);

// The settings screens show the preferences with the library's id and path,
// and the catalog sources of the app's build.
coven::read!(
    PreferencesShown(library: String, directory: String, mirrors: bool) {
        library_id: String,
        library_path: String,
        pause_between_sides: bool,
        replay_gain_mode: bae_preferences::ReplayGainMode,
        side_pause_countdown_seconds: Option<bae_preferences::SidePauseCountdown>,
        max_concurrent_uploads: u32,
        max_concurrent_downloads: u32,
        identify_automatically: bool,
        import_when_identified: bool,
        import_destination: bae_preferences::ImportDestination,
        has_mirrors: bool,
        discogs_key: Option<bae_preferences::DiscogsValidation>,
        show_remaining_time: bool,
        library_full_width: bool,
        album_head_detail: bae_preferences::AlbumHeadDetail,
        ask_before_unpinning: bool,
        cast_enabled: bool,
        cast_transcode_format: bae_preferences::CastTranscodeFormat,
    }
    record Option<BridgeConfig> {
        library_id,
        library_path,
        pause_between_sides,
        loudness: crate::types::BridgeLoudness =
            crate::types::BridgeLoudness::from_core(replay_gain_mode),
        side_pause_countdown: bae_bridge_shared::BridgeSidePauseCountdown =
            crate::reads::preferences::side_pause_countdown(side_pause_countdown_seconds),
        max_concurrent_uploads,
        max_concurrent_downloads,
        max_concurrent_transfers: u32 =
            crate::reads::preferences::max_concurrent_transfers(),
        identify_automatically,
        import_when_identified,
        import_destination: bae_bridge_shared::BridgeImportDestination =
            bae_bridge_shared::BridgeImportDestination::from_core(import_destination),
        lookup_catalogs: Vec<crate::types::BridgeLookupCatalogSetting> =
            crate::reads::preferences::lookup_catalogs(choices, has_mirrors, discogs_key)?,
        has_source_to_search: bool =
            crate::reads::preferences::has_source_to_search(choices, has_mirrors, discogs_key)?,
        discogs_key_needed: bool =
            crate::reads::preferences::discogs_key_needed(choices, has_mirrors, discogs_key)?,
        show_remaining_time,
        library_full_width,
        album_head_detail: crate::types::BridgeAlbumHeadDetail =
            crate::types::BridgeAlbumHeadDetail::from_core(album_head_detail),
        ask_before_unpinning,
        save_extras,
        cast_enabled,
        cast_transcode_format: bae_bridge_shared::BridgeCastTranscodeFormat =
            bae_bridge_shared::BridgeCastTranscodeFormat::from_core(cast_transcode_format),
        mcp,
        subsonic,
        discogs_token_status: crate::types::BridgeDiscogsTokenStatus =
            crate::reads::preferences::discogs_token_status(discogs_key),
    },
    r#"
    SELECT :library AS library_id, :directory AS library_path,
        stored.pause_between_sides, stored.replay_gain_mode,
        stored.side_pause_countdown_seconds, stored.max_concurrent_uploads,
        stored.max_concurrent_downloads, stored.identify_automatically,
        stored.import_when_identified, stored.import_destination, :mirrors AS has_mirrors,
        stored.discogs_key, stored.show_remaining_time,
        stored.library_full_width, stored.album_head_detail, stored.ask_before_unpinning,
        stored.cast_enabled, stored.cast_transcode_format,
        choices.*, save_extras.*, mcp.*, subsonic.*
    FROM @bae_preferences::fragments::StoredPreferences AS stored
    JOIN @crate::reads::preferences::ShownCatalogChoices AS choices ON 1
    JOIN @crate::reads::preferences::ShownSaveExtras AS save_extras ON 1
    JOIN @crate::reads::preferences::ShownMcpConfig AS mcp ON 1
    JOIN @crate::reads::preferences::ShownSubsonicConfig AS subsonic ON 1
"#
);

pub(crate) fn side_pause_countdown(
    seconds: Option<bae_preferences::SidePauseCountdown>,
) -> BridgeSidePauseCountdown {
    BridgeSidePauseCountdown::from_core(bae_preferences::SidePauseCountdown::stored(seconds))
}

pub(crate) fn subsonic_network(
    network: String,
    interface: Option<String>,
) -> Result<BridgeSubsonicNetwork, DbError> {
    bae_preferences::stored_subsonic_network(network, interface)
        .map(BridgeSubsonicNetwork::from_core)
}

/// The sources Find online asks, from the person's choices, the stored Discogs
/// key and whether the app's build has mirrors.
fn sources(
    choices: ShownCatalogChoices,
    has_mirrors: bool,
    discogs_key: Option<DiscogsValidation>,
) -> Result<Vec<bae_preferences::ServiceAvailability>, DbError> {
    let ShownCatalogChoices {
        ask_musicbrainz_mirror,
        ask_musicbrainz_official,
        ask_discogs_mirror,
        ask_discogs_official,
        musicbrainz_first,
        discogs_first,
    } = choices;
    let choices = LookupCatalogPreferences {
        musicbrainz: bae_preferences::stored_catalog_choices(
            ask_musicbrainz_mirror,
            ask_musicbrainz_official,
            musicbrainz_first,
        )?,
        discogs: bae_preferences::stored_catalog_choices(
            ask_discogs_mirror,
            ask_discogs_official,
            discogs_first,
        )?,
    };
    let build = if has_mirrors { BuildSources::MirrorsAndOfficial } else { BuildSources::Official };
    Ok(bae_preferences::metadata_sources(&choices, build, discogs_key))
}

pub(crate) fn lookup_catalogs(
    choices: ShownCatalogChoices,
    has_mirrors: bool,
    discogs_key: Option<DiscogsValidation>,
) -> Result<Vec<BridgeLookupCatalogSetting>, DbError> {
    let sources = sources(choices, has_mirrors, discogs_key)?;
    Ok(bae_preferences::lookup_catalog_settings(&sources)
        .into_iter()
        .map(BridgeLookupCatalogSetting::from_core)
        .collect())
}

pub(crate) fn has_source_to_search(
    choices: ShownCatalogChoices,
    has_mirrors: bool,
    discogs_key: Option<DiscogsValidation>,
) -> Result<bool, DbError> {
    let sources = sources(choices, has_mirrors, discogs_key)?;
    Ok(bae_preferences::asks_a_source(&bae_preferences::catalog_availability(&sources)))
}

/// Whether Discogs can't be asked for want of a key: discogs.com is switched
/// on without a usable one, and no other source of Discogs is asked.
pub(crate) fn discogs_key_needed(
    choices: ShownCatalogChoices,
    has_mirrors: bool,
    discogs_key: Option<DiscogsValidation>,
) -> Result<bool, DbError> {
    let sources = sources(choices, has_mirrors, discogs_key)?;
    Ok(bae_preferences::catalog_availability(&sources).into_iter().any(|entry| {
        entry.catalog == LookupCatalog::Discogs && entry.state == SourceAvailability::NotConfigured
    }))
}

pub(crate) fn discogs_token_status(
    discogs_key: Option<DiscogsValidation>,
) -> BridgeDiscogsTokenStatus {
    BridgeDiscogsTokenStatus::from_core(DiscogsTokenStatus::of(discogs_key))
}

pub(crate) fn max_concurrent_transfers() -> u32 {
    bae_preferences::MAX_CONCURRENT_TRANSFERS
}

/// What the read takes of the library `store` holds, kept in `library_path`,
/// in a build with `build`'s catalog sources.
fn read_of(
    store: &Store,
    library_path: &std::path::Path,
    build: BuildSources,
) -> PreferencesShownParams {
    PreferencesShownParams {
        library: store.store_id().to_string(),
        directory: library_path.to_string_lossy().to_string(),
        mirrors: build == BuildSources::MirrorsAndOfficial,
    }
}

/// The preferences' row, which every library has.
fn preferences_of(rows: Vec<PreferencesShownRow>) -> Result<crate::types::BridgeConfig, DbError> {
    PreferencesShownRow::records(rows)?
        .ok_or_else(|| DbError::unreadable("the preferences", "no row"))
}

/// This device's preferences for the library `store` holds, kept in
/// `library_path`, as stored now.
pub async fn config(
    store: &Store,
    library_path: &std::path::Path,
    build: BuildSources,
) -> Result<crate::types::BridgeConfig, DbError> {
    let params = read_of(store, library_path, build);
    store.read(move |sql| preferences_of(bae_store::statement_rows(&sql, &params)?)).await
}

/// Follow [`config`]: the first value at once, then one after each write that
/// changes it.
pub fn subscribe_config(
    store: &Store,
    library_path: &std::path::Path,
    build: BuildSources,
) -> coven::LiveQuery<crate::types::BridgeConfig, DbError> {
    store.subscribe(read_of(store, library_path, build)).process(preferences_of)
}

#[cfg(test)]
#[path = "preferences_tests.rs"]
mod tests;
