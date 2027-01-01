//! Libraries whose Import pane shots and tests draw, each with cloud storage.

use bae_gpui_bae_kit::{
    BridgeCatalogServer, BridgeConfig, BridgeDiscogsSaveOutcome, BridgeDiscogsTokenStatus,
    BridgeError, BridgeErrorCategory, BridgeLookupCatalog, BridgeLookupCatalogSetting,
    BridgeRecordedStorage, BridgeStorageLocation,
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

/// Sets the switches of the two catalogs of a build with no mirrors, each as whether it is on and
/// whether it can be moved.
pub fn set_catalogs(library: &mut FakeLibrary, music_brainz: (bool, bool), discogs: (bool, bool)) {
    let catalogs =
        [(BridgeLookupCatalog::MusicBrainz, music_brainz), (BridgeLookupCatalog::Discogs, discogs)];
    let config = config(library);
    config.lookup_catalogs = catalogs
        .map(|(catalog, (on, can_switch))| BridgeLookupCatalogSetting {
            catalog,
            server: on.then_some(BridgeCatalogServer::Official),
            can_switch,
        })
        .into();
    say_whether_a_key_is_needed(config);
}

/// Sets what the config says of the Discogs key.
pub fn set_key_status(library: &mut FakeLibrary, status: BridgeDiscogsTokenStatus) {
    let config = config(library);
    config.discogs_token_status = status;
    say_whether_a_key_is_needed(config);
}

/// As core answers it: discogs.com is the server picked and wants a key.
fn say_whether_a_key_is_needed(config: &mut BridgeConfig) {
    let usable = matches!(
        config.discogs_token_status,
        BridgeDiscogsTokenStatus::Valid | BridgeDiscogsTokenStatus::Unvalidated
    );
    config.discogs_key_needed = !usable
        && config.lookup_catalogs.iter().any(|setting| {
            setting.catalog == BridgeLookupCatalog::Discogs
                && setting.server == Some(BridgeCatalogServer::Official)
        });
}

/// Both catalogs on, with a saved key that Discogs gave `status`.
pub fn saved_key(status: BridgeDiscogsTokenStatus) -> FakeLibrary {
    let mut library = synced_library();
    set_catalogs(&mut library, (true, true), (true, true));
    set_key_status(&mut library, status);
    library.discogs.lock().expect("the fake's key").token = Some(SAVED_KEY.into());
    library
}

/// A library of a build with mirrors, synced to S3, with each catalog asked at its mirror and no
/// key.
pub fn mirrored_library() -> FakeLibrary {
    let mut library = synced_library();
    add_mirrors(&mut library);
    library
}

/// Gives `library` the settings of a build with mirrors, with each catalog asked at its mirror.
pub fn add_mirrors(library: &mut FakeLibrary) {
    let config = config(library);
    for setting in &mut config.lookup_catalogs {
        setting.server = Some(BridgeCatalogServer::Mirror);
        setting.can_switch = true;
    }
    config.has_mirrors = true;
    say_whether_a_key_is_needed(config);
}

/// Picks discogs.com for Discogs in `library`.
pub fn pick_discogs_com(library: &mut FakeLibrary) {
    let config = config(library);
    for setting in &mut config.lookup_catalogs {
        if setting.catalog == BridgeLookupCatalog::Discogs {
            setting.server = Some(BridgeCatalogServer::Official);
        }
    }
    say_whether_a_key_is_needed(config);
}

/// The host of `library` with mirrors and discogs.com picked, as the boards draw the Discogs key.
fn asking_discogs_com(mut library: FakeLibrary) -> FakeBridgeHost {
    add_mirrors(&mut library);
    pick_discogs_com(&mut library);
    FakeBridgeHost::with_library(library)
}

/// Each catalog asked at its mirror, as a new library has them.
pub fn mirrors_picked() -> FakeBridgeHost {
    FakeBridgeHost::with_library(mirrored_library())
}

/// [`mirrors_picked`] in a library that this computer keeps.
pub fn kept_here() -> FakeBridgeHost {
    let mut library = mirrored_library();
    super::kept_library::keep_on(None, &mut library);
    FakeBridgeHost::with_library(library)
}

/// discogs.com picked with no key.
pub fn no_key() -> FakeBridgeHost {
    asking_discogs_com(synced_library())
}

/// discogs.com picked with no key, where a save is not answered.
pub fn checking_key() -> FakeBridgeHost {
    let host = no_key();
    host.line.hold("save_discogs_token");
    host
}

/// discogs.com picked with no key, where Discogs turns the key down.
pub fn rejecting_key() -> FakeBridgeHost {
    let library = synced_library();
    library.discogs.lock().expect("the fake's key").save = BridgeDiscogsSaveOutcome::Rejected;
    asking_discogs_com(library)
}

/// A working key, with automatic import on.
pub fn connected() -> FakeBridgeHost {
    let mut library = saved_key(BridgeDiscogsTokenStatus::Valid);
    config(&mut library).import_when_identified = true;
    asking_discogs_com(library)
}

/// A saved key that Discogs has not checked.
pub fn unvalidated() -> FakeBridgeHost {
    asking_discogs_com(saved_key(BridgeDiscogsTokenStatus::Unvalidated))
}

/// A saved key that the keyring does not give back.
pub fn unreadable() -> FakeBridgeHost {
    let library = saved_key(BridgeDiscogsTokenStatus::Unvalidated);
    library.discogs.lock().expect("the fake's key").read_refusal =
        Some(BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The keyring is locked"));
    asking_discogs_com(library)
}

/// A build with no mirrors, with Discogs switched on and no key.
pub fn baeium() -> FakeBridgeHost {
    FakeBridgeHost::with_library(synced_library())
}
