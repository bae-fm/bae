use super::*;
use bae_networks::ChosenNetwork;
use std::time::Duration;

#[test]
fn validate_concurrency_bounds() {
    assert!(validate_concurrency(0).is_err(), "0 deadlocks coven's drain");
    assert_eq!(validate_concurrency(1).unwrap().get(), 1);
    assert_eq!(
        validate_concurrency(MAX_CONCURRENT_TRANSFERS).unwrap().get(),
        MAX_CONCURRENT_TRANSFERS
    );
    assert!(
        validate_concurrency(MAX_CONCURRENT_TRANSFERS + 1).is_err(),
        "above the range is refused"
    );
}

/// The wire this feature exists for: the stored values are what the open
/// store is handed. `transfer_limits` is the exact conversion opening the
/// library applies; if it dropped or clamped a value, the knob would move
/// nothing.
#[test]
fn stored_concurrency_widens_to_the_store_limits() {
    let prefs = Preferences {
        max_concurrent_uploads: NonZeroU32::new(5).unwrap(),
        max_concurrent_downloads: NonZeroU32::new(2).unwrap(),
        ..Preferences::default()
    };
    let limits = prefs.transfer_limits();
    assert_eq!(limits.uploads.get(), 5);
    assert_eq!(limits.downloads.get(), 2);
}

/// Nothing is imported on its own until the person says so.
#[test]
fn a_new_library_imports_nothing_on_its_own() {
    let prefs = IdentificationPreferences::default();
    assert!(!prefs.import_when_identified);
}

/// A new library keeps the Subsonic server off, on this machine, at the port
/// Subsonic apps expect, with nothing to sign in with yet.
#[test]
fn a_new_library_keeps_subsonic_off_on_this_machine() {
    let config = SubsonicConfig::disabled_default();
    assert!(!config.enabled);
    assert_eq!(config.port, SUBSONIC_DEFAULT_PORT);
    assert!(config.username.is_empty());
    assert_eq!(config.network, ChosenNetwork::ThisMachine);
}

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::servers::{BuildServers, CatalogServer};

const MB: LookupCatalog = LookupCatalog::MusicBrainz;
const DG: LookupCatalog = LookupCatalog::Discogs;
const BAE: BuildServers = BuildServers::MirrorsAndOfficial;
const BAEIUM: BuildServers = BuildServers::Official;

/// Each catalog's server and state, MusicBrainz first.
fn states(
    prefs: &Preferences,
    build: BuildServers,
) -> Vec<(Option<CatalogServer>, SourceAvailability)> {
    prefs
        .catalog_availability(build)
        .into_iter()
        .map(|entry| (prefs.identification.catalogs.server(build, entry.catalog), entry.state))
        .collect()
}

/// bae asks both mirrors until the person picks a server.
#[test]
fn baes_defaults_ask_both_mirrors() {
    use SourceAvailability::On;

    let prefs = Preferences::default();
    let mirror = Some(CatalogServer::Mirror);
    assert_eq!(states(&prefs, BAE), [(mirror, On), (mirror, On)]);
}

/// baeium has no mirrors, and starts with both official services on.
#[test]
fn baeiums_defaults_ask_both_official_services() {
    use SourceAvailability::{NotConfigured, On};

    let official = Some(CatalogServer::Official);
    assert_eq!(
        states(&Preferences::default(), BAEIUM),
        [(official, On), (official, NotConfigured)]
    );
}

/// Each build reads a choice only the other one writes as its own default.
#[test]
fn a_choice_the_other_build_writes_reads_as_the_default() {
    let server = |choice, build| {
        let mut prefs = Preferences::default();
        prefs.identification.catalogs.discogs = Some(choice);
        prefs.identification.catalogs.server(build, DG)
    };

    assert_eq!(server(ServerChoice::Off, BAE), Some(CatalogServer::Mirror));
    assert_eq!(server(ServerChoice::Mirror, BAEIUM), Some(CatalogServer::Official));
    assert_eq!(server(ServerChoice::Official, BAE), Some(CatalogServer::Official));
    assert_eq!(server(ServerChoice::Off, BAEIUM), None);
}

/// Recording a key leaves the server bae asks as it is, and switches Discogs
/// on in baeium, where its switch is how a key comes and goes.
#[test]
fn recording_a_key_keeps_the_server_bae_asks() {
    let mut prefs = Preferences::default();
    prefs.record_discogs_key(BAE, DiscogsValidation::Valid);
    assert_eq!(prefs.identification.catalogs.discogs, None);

    prefs.identification.catalogs.discogs = Some(ServerChoice::Off);
    prefs.record_discogs_key(BAEIUM, DiscogsValidation::Valid);
    assert_eq!(prefs.identification.catalogs.discogs, Some(ServerChoice::Official));
}

/// discogs.com wants a key while it is the server picked and has no working
/// one. A rejected key is no working key.
#[test]
fn discogs_com_wants_a_key_only_while_it_is_picked() {
    use crate::discogs_wants_a_key;
    use SourceAvailability::{NotConfigured, On};

    let discogs = |prefs: &Preferences| prefs.catalog_availability(BAE)[1].state;
    let wants_a_key = |prefs: &Preferences| discogs_wants_a_key(&prefs.catalog_availability(BAE));
    let mut prefs = Preferences::default();
    assert!(!wants_a_key(&prefs), "the mirror needs none");

    prefs.identification.catalogs.discogs = Some(ServerChoice::Official);
    assert_eq!(discogs(&prefs), NotConfigured);
    assert!(wants_a_key(&prefs));
    assert_eq!(prefs.asked_servers(BAE).of(DG), None);

    prefs.record_discogs_key(BAE, DiscogsValidation::Valid);
    assert_eq!(discogs(&prefs), On);
    assert!(!wants_a_key(&prefs));
    assert_eq!(prefs.asked_servers(BAE).of(DG), Some(CatalogServer::Official));

    prefs.record_discogs_key(BAE, DiscogsValidation::Rejected);
    assert!(wants_a_key(&prefs));
}

/// A switch moves unless its catalog is the only one still asked, since
/// switching it off would leave nothing to ask. A catalog without its key is
/// not asked, and its switch moves.
#[test]
fn a_switch_can_change_unless_its_catalog_is_the_last_one_asked() {
    let can_switch = |prefs: &Preferences| {
        crate::lookup_catalog_settings(&prefs.identification.catalogs, BAEIUM, prefs.discogs)
            .into_iter()
            .map(|setting| (setting.catalog, setting.can_switch))
            .collect::<Vec<_>>()
    };
    let mut prefs = Preferences::default();
    assert_eq!(can_switch(&prefs), [(MB, false), (DG, true)]);

    prefs.record_discogs_key(BAEIUM, DiscogsValidation::Valid);
    assert_eq!(can_switch(&prefs), [(MB, true), (DG, true)]);
}

/// A library asks no catalog once each is switched off or lacks what it needs.
#[test]
fn a_library_with_every_catalog_off_or_unreachable_asks_none() {
    use crate::asks_a_source;

    let asks = |prefs: &Preferences| asks_a_source(&prefs.catalog_availability(BAEIUM));
    let mut prefs = Preferences::default();
    assert!(asks(&prefs), "a new library asks MusicBrainz");

    prefs.identification.catalogs.musicbrainz = Some(ServerChoice::Off);
    assert!(!asks(&prefs), "discogs.com has no key to be asked with");

    prefs.record_discogs_key(BAEIUM, DiscogsValidation::Valid);
    assert!(asks(&prefs), "a key lets discogs.com be asked");
}

/// `is_usable` is the single source of truth for whether Discogs can be a
/// metadata source: a stored key is usable optimistically unless rejected.
#[test]
fn discogs_token_status_usability() {
    assert!(DiscogsTokenStatus::Valid.is_usable());
    assert!(DiscogsTokenStatus::Unvalidated.is_usable());
    assert!(!DiscogsTokenStatus::Rejected.is_usable());
    assert!(!DiscogsTokenStatus::NotConfigured.is_usable());
}

/// `DiscogsTokenStatus::of` derives `NotConfigured` from `None` and maps the
/// inner validation otherwise — no key means not configured, with no
/// sentinel validation standing in.
#[test]
fn discogs_token_status_derives_from_option() {
    assert!(matches!(DiscogsTokenStatus::of(None), DiscogsTokenStatus::NotConfigured));
    assert!(matches!(
        DiscogsTokenStatus::of(Some(DiscogsValidation::Unvalidated)),
        DiscogsTokenStatus::Unvalidated
    ));
    assert!(matches!(
        DiscogsTokenStatus::of(Some(DiscogsValidation::Rejected)),
        DiscogsTokenStatus::Rejected
    ));
}

#[test]
fn side_pause_countdown_duration_is_the_offered_length() {
    assert_eq!(SidePauseCountdown::Off.duration(), None);
    assert_eq!(SidePauseCountdown::Seconds5.duration(), Some(Duration::from_secs(5)));
    assert_eq!(SidePauseCountdown::Seconds15.duration(), Some(Duration::from_secs(15)));
    assert_eq!(SidePauseCountdown::Seconds30.duration(), Some(Duration::from_secs(30)));
    assert_eq!(SidePauseCountdown::Seconds45.duration(), Some(Duration::from_secs(45)));
    assert_eq!(SidePauseCountdown::Seconds60.duration(), Some(Duration::from_secs(60)));
}

/// A key is stored as Discogs' check of it left it: rejected only on a 401,
/// unvalidated only when Discogs could not be reached.
#[cfg(desktop)]
#[test]
fn validation_folds_validate_token_outcomes() {
    use bae_catalogs::discogs::client::DiscogsError;
    use bae_catalogs::providers::DiscogsCheck;

    let valid = DiscogsCheck::of(Ok(())).unwrap();
    assert_eq!(DiscogsValidation::of(&valid), DiscogsValidation::Valid);
    // A 401 is the one outcome that rejects the stored key.
    let rejected = DiscogsCheck::of(Err(DiscogsError::InvalidApiKey)).unwrap();
    assert_eq!(DiscogsValidation::of(&rejected), DiscogsValidation::Rejected);
    // The fold reads the variant; the cause it keeps is only for logs.
    let offline = DiscogsCheck::Offline(DiscogsError::Provider {
        status: reqwest::StatusCode::SERVICE_UNAVAILABLE,
        told_wait: None,
    });
    assert_eq!(DiscogsValidation::of(&offline), DiscogsValidation::Unvalidated);
}

/// An import goes where the stored choice says, and to the cloud only when
/// there is a home to go to.
#[test]
fn an_import_goes_to_the_cloud_only_where_there_is_storage() {
    assert_eq!(ImportDestination::default(), ImportDestination::Cloud);
    assert_eq!(ImportDestination::Cloud.with_storage(true), ImportDestination::Cloud);
    assert_eq!(
        ImportDestination::Cloud.with_storage(false),
        ImportDestination::ThisDevice,
        "without storage, imports stay on this device"
    );
    for storage in [true, false] {
        assert_eq!(
            ImportDestination::ThisDevice.with_storage(storage),
            ImportDestination::ThisDevice
        );
    }
}

/// Only the cloud choice uploads the files.
#[test]
fn only_the_cloud_choice_goes_to_the_cloud() {
    assert!(!ImportDestination::ThisDevice.goes_to_cloud());
    assert!(ImportDestination::Cloud.goes_to_cloud());
}
