//! Libraries whose Import pane shots and tests draw, each with cloud storage.

use bae_gpui_bae_kit::{
    BridgeCatalogService, BridgeConfig, BridgeDiscogsSaveOutcome, BridgeDiscogsTokenStatus,
    BridgeError, BridgeErrorCategory, BridgeLookupCatalog, BridgeLookupCatalogSetting,
    BridgeRecordedStorage, BridgeSourceAvailability, BridgeStorageLocation,
};
use bae_gpui_fake_core::{with_storage, FakeBridgeHost, FakeLibrary};

/// The made-up key that a library with a saved one keeps.
pub const SAVED_KEY: &str = "3f9c0d1e7a2b45c8";

/// Has `library` sync to S3, so that it shows where imports go.
pub(crate) fn sync_to_s3(library: &mut FakeLibrary) {
    library.seed = Ok(with_storage(BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::S3 {
            bucket: "my-bucket".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        access: None,
    }));
}

/// A library synced to S3, so that it shows where imports go.
pub fn synced_library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    sync_to_s3(&mut library);
    library
}

fn config(library: &mut FakeLibrary) -> &mut BridgeConfig {
    library.config.as_mut().expect("the fixture has a config")
}

/// Sets the switches of the two catalogs, each as its availability and whether it can be moved.
pub fn set_catalogs(
    library: &mut FakeLibrary,
    music_brainz: (BridgeSourceAvailability, bool),
    discogs: (BridgeSourceAvailability, bool),
) {
    let catalogs =
        [(BridgeLookupCatalog::MusicBrainz, music_brainz), (BridgeLookupCatalog::Discogs, discogs)];
    let config = config(library);
    config.lookup_catalogs = catalogs
        .map(|(catalog, (availability, can_change))| BridgeLookupCatalogSetting {
            catalog,
            service: BridgeCatalogService::Official,
            availability,
            can_change,
        })
        .into();
    config.discogs_key_needed = discogs.0 == BridgeSourceAvailability::NotConfigured;
}

/// Sets what the config says of the Discogs key.
pub fn set_key_status(library: &mut FakeLibrary, status: BridgeDiscogsTokenStatus) {
    let config = config(library);
    config.discogs_token_status = status;
    let usable =
        matches!(status, BridgeDiscogsTokenStatus::Valid | BridgeDiscogsTokenStatus::Unvalidated);
    // As core answers it: discogs.com is on and wants a key.
    config.discogs_key_needed = !usable
        && config.lookup_catalogs.iter().any(|setting| {
            setting.catalog == BridgeLookupCatalog::Discogs
                && setting.availability != BridgeSourceAvailability::Off
        });
}

/// Both catalogs on, with a saved key that Discogs gave `status`.
pub fn saved_key(status: BridgeDiscogsTokenStatus) -> FakeLibrary {
    let mut library = synced_library();
    let on = (BridgeSourceAvailability::On, true);
    set_catalogs(&mut library, on, on);
    set_key_status(&mut library, status);
    library.discogs.lock().expect("the fake's key").token = Some(SAVED_KEY.into());
    library
}

/// The settings of a build with mirrors, which asks each catalog's mirror first, with the sources
/// in `on` switched on and discogs.com with no key.
pub fn set_sources(library: &mut FakeLibrary, on: &[(BridgeLookupCatalog, BridgeCatalogService)]) {
    let catalogs = [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];
    let services = [BridgeCatalogService::Mirror, BridgeCatalogService::Official];
    let config = config(library);
    config.lookup_catalogs = catalogs
        .into_iter()
        .flat_map(|catalog| services.map(|service| (catalog, service)))
        .map(|(catalog, service)| {
            let is_on = on.contains(&(catalog, service));
            let needs_key = catalog == BridgeLookupCatalog::Discogs
                && service == BridgeCatalogService::Official;
            let availability = match (is_on, needs_key) {
                (false, _) => BridgeSourceAvailability::Off,
                (true, true) => BridgeSourceAvailability::NotConfigured,
                (true, false) => BridgeSourceAvailability::On,
            };
            let can_change = !(is_on && on.len() == 1);
            BridgeLookupCatalogSetting { catalog, service, availability, can_change }
        })
        .collect();
    config.discogs_key_needed = false;
}

/// A library of a build with mirrors, synced to S3, with each source on and no key.
pub fn mirrored_library() -> FakeLibrary {
    let mut library = synced_library();
    let catalogs = [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];
    let services = [BridgeCatalogService::Mirror, BridgeCatalogService::Official];
    let each: Vec<_> = catalogs
        .into_iter()
        .flat_map(|catalog| services.map(|service| (catalog, service)))
        .collect();
    set_sources(&mut library, &each);
    library
}

/// Gives `library`'s catalogs a mirror each, asked first and switched on, as a build with mirrors
/// lists them.
pub fn add_mirrors(library: &mut FakeLibrary) {
    let config = config(library);
    config.lookup_catalogs = std::mem::take(&mut config.lookup_catalogs)
        .into_iter()
        .flat_map(|own| {
            let mirror = BridgeLookupCatalogSetting {
                catalog: own.catalog,
                service: BridgeCatalogService::Mirror,
                availability: BridgeSourceAvailability::On,
                can_change: true,
            };
            [mirror, BridgeLookupCatalogSetting { can_change: true, ..own }]
        })
        .collect();
    config.discogs_key_needed = false;
}

/// The host of `library` with mirrors, as the boards draw Import settings.
fn mirrored(mut library: FakeLibrary) -> FakeBridgeHost {
    add_mirrors(&mut library);
    FakeBridgeHost::with_library(library)
}

/// Each mirror and musicbrainz.org asked, and discogs.com off.
pub fn discogs_off() -> FakeBridgeHost {
    let mut library = synced_library();
    set_catalogs(
        &mut library,
        (BridgeSourceAvailability::On, true),
        (BridgeSourceAvailability::Off, true),
    );
    mirrored(library)
}

/// discogs.com switched on with no key.
pub fn no_key() -> FakeBridgeHost {
    mirrored(synced_library())
}

/// discogs.com switched on with no key, where a save is not answered.
pub fn checking_key() -> FakeBridgeHost {
    let host = no_key();
    host.line.hold("save_discogs_token");
    host
}

/// discogs.com switched on with no key, where Discogs turns the key down.
pub fn rejecting_key() -> FakeBridgeHost {
    let library = synced_library();
    library.discogs.lock().expect("the fake's key").save = BridgeDiscogsSaveOutcome::Rejected;
    mirrored(library)
}

/// A working key, with automatic import on.
pub fn connected() -> FakeBridgeHost {
    let mut library = saved_key(BridgeDiscogsTokenStatus::Valid);
    config(&mut library).import_when_identified = true;
    mirrored(library)
}

/// A working key, with automatic import off.
pub fn connected_importing_by_hand() -> FakeBridgeHost {
    mirrored(saved_key(BridgeDiscogsTokenStatus::Valid))
}

/// A saved key that Discogs has not checked.
pub fn unvalidated() -> FakeBridgeHost {
    mirrored(saved_key(BridgeDiscogsTokenStatus::Unvalidated))
}

/// A saved key that the keyring does not give back.
pub fn unreadable() -> FakeBridgeHost {
    let library = saved_key(BridgeDiscogsTokenStatus::Unvalidated);
    library.discogs.lock().expect("the fake's key").read_refusal =
        Some(BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The keyring is locked"));
    mirrored(library)
}

/// A build with no mirrors, with Discogs switched on and no key.
pub fn baeium() -> FakeBridgeHost {
    FakeBridgeHost::with_library(synced_library())
}
