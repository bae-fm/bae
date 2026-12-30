use super::*;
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
    assert_eq!(config.network, SubsonicNetwork::ThisMachine);
}

/// Each source and its state, in the order asked, as one line each.
fn states(
    prefs: &Preferences,
    build: BuildSources,
) -> Vec<(LookupCatalog, CatalogService, SourceAvailability)> {
    prefs
        .metadata_sources(build)
        .into_iter()
        .map(|entry| (entry.catalog, entry.service, entry.state))
        .collect()
}

use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::sources::{BuildSources, CatalogService};

const MB: LookupCatalog = LookupCatalog::MusicBrainz;
const DG: LookupCatalog = LookupCatalog::Discogs;
const MIRROR: CatalogService = CatalogService::Mirror;
const OFFICIAL: CatalogService = CatalogService::Official;
const BAE: BuildSources = BuildSources::MirrorsAndOfficial;
const BAEIUM: BuildSources = BuildSources::Official;

/// Set the switch of one source.
fn switch(prefs: &mut Preferences, catalog: LookupCatalog, service: CatalogService, on: bool) {
    prefs.identification.catalogs.of_mut(catalog).set(service, on);
}

/// bae starts with both mirrors on and first, musicbrainz.org on and second,
/// and discogs.com off and second.
#[test]
fn baes_defaults_ask_the_mirrors_first_and_not_discogs_com() {
    use SourceAvailability::{Off, On};

    assert_eq!(
        states(&Preferences::default(), BAE),
        [(MB, MIRROR, On), (MB, OFFICIAL, On), (DG, MIRROR, On), (DG, OFFICIAL, Off)]
    );
}

/// baeium has no mirrors, and starts with both official services on.
#[test]
fn baeiums_defaults_ask_both_official_services() {
    use SourceAvailability::{NotConfigured, On};

    assert_eq!(
        states(&Preferences::default(), BAEIUM),
        [(MB, OFFICIAL, On), (DG, OFFICIAL, NotConfigured)]
    );
}

/// A choice the person made stays where the build's default differs.
#[test]
fn a_choice_the_person_made_stays_over_the_default() {
    use SourceAvailability::{NotConfigured, Off};

    let mut prefs = Preferences::default();
    switch(&mut prefs, DG, OFFICIAL, true);
    switch(&mut prefs, MB, MIRROR, false);
    assert_eq!(states(&prefs, BAE)[3], (DG, OFFICIAL, NotConfigured));
    assert_eq!(states(&prefs, BAE)[0], (MB, MIRROR, Off));

    switch(&mut prefs, DG, OFFICIAL, false);
    assert_eq!(states(&prefs, BAEIUM)[1], (DG, OFFICIAL, Off));
}

/// The person's order puts a source first; a source the build lacks has no
/// place in it.
#[test]
fn the_person_chooses_which_source_is_asked_first() {
    let mut prefs = Preferences::default();
    prefs.identification.catalogs.musicbrainz.first = Some(OFFICIAL);

    assert_eq!(prefs.asked_sources(BAE).of(MB), [OFFICIAL, MIRROR]);
    assert_eq!(prefs.asked_sources(BAE).of(DG), [MIRROR]);

    prefs.identification.catalogs.musicbrainz.first = Some(MIRROR);
    assert_eq!(prefs.asked_sources(BAEIUM).of(MB), [OFFICIAL]);
}

/// A stored key means that discogs.com is switched on. A rejected key is no
/// key: switched on, discogs.com needs another.
#[test]
fn a_recorded_key_switches_discogs_com_on() {
    use SourceAvailability::{NotConfigured, On};

    let mut prefs = Preferences::default();
    prefs.record_discogs_key(DiscogsValidation::Valid);
    assert_eq!(states(&prefs, BAE)[3], (DG, OFFICIAL, On));

    prefs.record_discogs_key(DiscogsValidation::Rejected);
    assert_eq!(states(&prefs, BAE)[3], (DG, OFFICIAL, NotConfigured));
}

/// A catalog is asked while one of its sources is, and waits for a key only
/// where none is and one switched on lacks it.
#[test]
fn a_catalog_needs_a_key_only_while_no_source_of_it_is_asked() {
    use crate::discogs_wants_a_key;
    use SourceAvailability::{NotConfigured, Off, On};

    let discogs = |prefs: &Preferences| prefs.catalog_availability(BAE)[1].state;
    let wants_a_key = |prefs: &Preferences| discogs_wants_a_key(&prefs.catalog_availability(BAE));
    let mut prefs = Preferences::default();
    switch(&mut prefs, DG, OFFICIAL, true);
    assert_eq!(discogs(&prefs), On, "the mirror answers");

    assert!(!wants_a_key(&prefs));

    switch(&mut prefs, DG, MIRROR, false);
    assert_eq!(discogs(&prefs), NotConfigured);
    assert!(wants_a_key(&prefs));

    switch(&mut prefs, DG, OFFICIAL, false);
    assert_eq!(discogs(&prefs), Off);
    assert!(!wants_a_key(&prefs));
}

/// A switch moves unless its source is the only one still asked, since
/// switching it off would leave nothing to ask. A source without its key is
/// not asked, and its switch moves.
#[test]
fn a_switch_can_change_unless_it_is_the_last_source_asked() {
    let can_change = |prefs: &Preferences| {
        crate::lookup_catalog_settings(&prefs.metadata_sources(BAEIUM))
            .into_iter()
            .flat_map(|catalog| {
                let name = catalog.catalog;
                catalog.sources.into_iter().map(move |source| (name, source.can_change))
            })
            .collect::<Vec<_>>()
    };
    let mut prefs = Preferences::default();
    assert_eq!(can_change(&prefs), [(MB, false), (DG, true)]);

    prefs.record_discogs_key(DiscogsValidation::Valid);
    assert_eq!(can_change(&prefs), [(MB, true), (DG, true)]);
}

/// A library asks no source once every source is switched off or lacks what it
/// needs.
#[test]
fn a_library_with_every_source_off_or_unreachable_asks_none() {
    use crate::asks_a_source;

    let asks = |prefs: &Preferences| asks_a_source(&prefs.catalog_availability(BAEIUM));
    let mut prefs = Preferences::default();
    assert!(asks(&prefs), "a fresh library asks MusicBrainz");

    switch(&mut prefs, MB, OFFICIAL, false);
    assert!(!asks(&prefs), "discogs.com has no key to be asked with");

    prefs.record_discogs_key(DiscogsValidation::Valid);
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
