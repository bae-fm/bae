use super::*;
use crate::{remove_unopenable_library, unsent_before_removal, UnfinishedRemoval};
use bae_app_dir::AppDir;
use coven::Storage as _;

#[path = "bootstrap_tests/codes.rs"]
mod codes;
#[path = "bootstrap_tests/restores_and_resets.rs"]
mod restores_and_resets;
#[path = "bootstrap_tests/settings.rs"]
mod settings;

#[tokio::test]
async fn creating_a_library_establishes_its_identity_without_marking_it_active() {
    let app_dir = AppDir::temporary().unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let handle = create_library(
        bae_store::test_devices::test_builder(&installation),
        bae_store::EnteredName::parse("Created Library").unwrap(),
        bae_store::EnteredName::parse("Creator").unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    let store = handle.store_id();
    let device = handle.device_id();
    assert_eq!(handle.store_name().await.unwrap(), "Created Library");
    assert!(app_dir.active_library_id().unwrap().is_none());
    handle.close().await.unwrap();
    let reopened =
        configure_store(bae_store::test_devices::test_builder(&installation), crate::SCHEMA)
            .open(store, |_| ())
            .await
            .unwrap();
    assert_eq!(reopened.device_id(), device);
    assert_eq!(reopened.store_name().await.unwrap(), "Created Library");
    reopened.close().await.unwrap();
}

/// The waiting screen holds the join's checks exactly while it shows: a
/// repeated show or hide changes nothing, and showing again holds anew.
#[test]
fn the_waiting_screen_holds_the_checks_while_it_shows() {
    let control = JoinControl::new();
    assert!(!control.holds_checks_often());
    control.set_screen_shown(true);
    control.set_screen_shown(true);
    assert!(control.holds_checks_often());
    control.set_screen_shown(false);
    control.set_screen_shown(false);
    assert!(!control.holds_checks_often());
    control.set_screen_shown(true);
    assert!(control.holds_checks_often());
}

/// A join's cancel takes the join back only until its request may have been
/// sent: while it signs in, opens its database and connects and sends.
#[test]
fn a_join_can_be_cancelled_until_its_request_may_have_been_sent() {
    let open = coven::Progress { step: coven::OpenStep::Migrating, done: 1, total: 4 };
    let load = coven::Progress { step: coven::LoadStep::FindingKeys, done: 0, total: 1 };
    let provider = coven::CloudProvider::Dropbox;
    assert!(join_cancellable(&BootstrapStatus::SigningIn { provider }));
    assert!(join_cancellable(&coven::BootstrapStatus::Opening(open).into()));
    assert!(join_cancellable(&coven::BootstrapStatus::Connecting.into()));
    for status in [
        coven::BootstrapStatus::WaitingForApproval {
            confirmation: coven::ConfirmationNumber(41_778),
        },
        coven::BootstrapStatus::Loading(load),
        coven::BootstrapStatus::Committing,
        coven::BootstrapStatus::Pending(Vec::new()),
    ] {
        assert!(!join_cancellable(&status.clone().into()), "{status:?}");
    }
}

#[tokio::test]
async fn a_library_s_connections_keep_bae_s_page_cache_size() {
    let app_dir = AppDir::temporary().unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let handle = create_library(
        bae_store::test_devices::test_builder(&installation),
        bae_store::EnteredName::parse("Cached Library").unwrap(),
        bae_store::EnteredName::parse("Creator").unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    #[cfg(desktop)]
    let mebibytes = 64;
    #[cfg(not(desktop))]
    let mebibytes = 16;
    assert_eq!(
        handle.sqlite_settings().await.unwrap().cache_size,
        coven::CacheSize::Kibibytes(mebibytes * 1024)
    );
    handle.close().await.unwrap();
}

/// A created library holds its creator's profile from its first read, offline
/// and with no storage: the name they typed, trimmed, private history, and a
/// private circle named for their member id with them as its only member.
#[tokio::test]
async fn a_created_library_holds_its_creator_s_profile_from_its_first_read() {
    let app_dir = AppDir::temporary().unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let sources = bae_store::TestSources::system();
    let handle = create_library(
        sources.builder(&installation),
        bae_store::EnteredName::parse("Created Library").unwrap(),
        bae_store::EnteredName::parse("  Robin ").unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    let store = bae_store::test_devices::store_under(handle.clone(), sources.clock().clone());
    let profiles = bae_members::Profiles::new(store.clone(), coven::FileBudget::for_test());
    let profile =
        profiles.own_profile().await.unwrap().expect("the creation wrote the creator's profile");
    assert_eq!(profile.name, "Robin");
    assert_eq!(profile.history_sharing, bae_members::profiles::HistorySharing::Private);
    let circle = bae_members::test_fixtures::circle_names(&store, profile.private_circle).await;
    assert_eq!(circle, [bae_members::profiles::private_circle_name(&profile.id)]);
    let members = handle.circles().members(profile.private_circle).await.unwrap();
    assert_eq!(members.iter().map(|member| member.member).collect::<Vec<_>>(), [profile.id]);
    handle.close().await.unwrap();
}

#[tokio::test]
async fn failed_creation_removes_the_partial_library() {
    let app_dir = AppDir::temporary().unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    installation.fail_next_keychain_operation();
    let error = create_library(
        bae_store::test_devices::test_builder(&installation),
        bae_store::EnteredName::parse("Failed Library").unwrap(),
        bae_store::EnteredName::parse("Creator").unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .err()
    .unwrap();
    assert_eq!(
        bae_diagnostics::creation_category(&error),
        bae_diagnostics::UiErrorCategory::KeyringLocked
    );
    assert!(installation.stores().await.unwrap().is_empty());
    assert!(app_dir.active_library_id().unwrap().is_none());
}

/// Coven refuses to reset a library that never set up storage, since there is
/// nothing in storage to load, and changes nothing: the library keeps its
/// device.
#[tokio::test]
async fn resetting_an_unconnected_store_is_refused_and_changes_nothing() {
    let app_dir = AppDir::temporary().unwrap();
    let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
    let handle = create_library(
        bae_store::test_devices::test_builder(&installation),
        bae_store::EnteredName::parse("Local Library").unwrap(),
        bae_store::EnteredName::parse("Creator").unwrap(),
        "Test Device",
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    let store = handle.store_id();
    let device = handle.device_id();
    handle.close().await.unwrap();
    let refused = reset_device(
        bae_store::test_devices::test_builder(&installation),
        store,
        "Replacement",
        |_| {},
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .expect_err("a library with no storage has nothing to reset from");
    assert!(
        matches!(&refused, RestoreFromCodeError::Restore(error)
            if matches!(**error, coven::BootstrapError::Sync(coven::SyncError::NoStorage))),
        "{refused:?}"
    );
    let reopened =
        configure_store(bae_store::test_devices::test_builder(&installation), crate::SCHEMA)
            .open(store, |_| ())
            .await
            .unwrap();
    assert_eq!(reopened.device_id(), device);
    reopened.close().await.unwrap();
}

/// A library with S3 storage set up on `installation`, closed, with the
/// restore code its setup returned.
async fn connected_library(
    installation: &coven::Coven,
    storage: &std::sync::Arc<coven::MemoryStorage>,
    name: &str,
) -> (coven::StoreId, coven::DeviceId, String) {
    let handle = bae_store::test_devices::create_test_store(
        bae_store::test_devices::test_builder(installation).storage_connector(storage.clone()),
        crate::SCHEMA,
        name,
        "Test Device",
    )
    .await
    .unwrap();
    let setup = handle
        .setup_s3_storage(
            storage.config(),
            "owner-key".into(),
            coven::SecretText::new("owner-secret".into()),
            &|_| (),
        )
        .await
        .unwrap();
    let ids = (handle.store_id(), handle.device_id());
    handle.close().await.unwrap();
    (ids.0, ids.1, setup.restore_code.as_str().to_string())
}

fn owner_key() -> coven::S3Credentials {
    coven::S3Credentials {
        access_key_id: "owner-key".into(),
        secret_access_key: coven::SecretText::new("owner-secret".into()),
    }
}

/// One person's library on S3, held by two of their devices: this device's
/// copy, and their phone, which then replaced their keys. This copy has synced
/// since and still holds the keys the phone replaced, so it can no longer
/// send; it is closed.
///
/// Building it takes over a second: a library that sets up S3 storage and
/// closes (about 0.5 s), the phone's restore from the code and its key
/// replacement (about 0.6 s), and the laptop's sync until it learns of the
/// replacement (about 0.2 s). A test process builds it once, and each test
/// that starts from it gets its own copy of the closed library's files, its
/// keychain and the storage's objects, so a restore over one copy changes no
/// other test's.
#[derive(Clone)]
struct KeysReplacedElsewhere {
    store: coven::StoreId,
    /// This device's id in its copy.
    device: coven::DeviceId,
    /// The restore code this copy was made with, which no longer restores.
    stale_code: String,
    /// The person's current restore code, from the phone.
    current_code: String,
}

/// What [`build_keys_replaced_elsewhere`] left, as plain data a test process
/// builds once and every test that starts from it copies into its own
/// installation and storage: the closed copy's files and keychain, the
/// storage's objects, and the answers a test reads.
struct KeysReplacedTemplate {
    installation: coven::InstallationCopy,
    storage: coven::MemoryLocationsCopy,
    /// Where the storage is, so a copy of it is found at the same place.
    config: coven::StorageConfig,
    replaced: KeysReplacedElsewhere,
}

/// [`KeysReplacedElsewhere`] in `installation`, which is empty, and the
/// storage it syncs with, each a copy of the state this process built once.
async fn keys_replaced_elsewhere(
    installation: &coven::Coven,
) -> (std::sync::Arc<coven::MemoryStorage>, KeysReplacedElsewhere) {
    static TEMPLATE: tokio::sync::OnceCell<KeysReplacedTemplate> =
        tokio::sync::OnceCell::const_new();
    let template = TEMPLATE
        .get_or_init(|| async {
            let app_dir = AppDir::temporary().unwrap();
            let built = coven::Coven::in_memory(app_dir.coven_app_dir());
            let locations = coven::MemoryLocations::new(std::sync::Arc::new(coven::SystemClock));
            let config = coven::MemoryStorage::builder().build().unwrap().config();
            let storage = std::sync::Arc::new(locations.storage(&config).unwrap());
            let replaced = build_keys_replaced_elsewhere(&built, &storage).await;
            KeysReplacedTemplate {
                installation: built.copy().await.unwrap(),
                storage: locations.copy().await,
                config,
                replaced,
            }
        })
        .await;
    installation.add_copy(&template.installation).unwrap();
    let locations = coven::MemoryLocations::new(std::sync::Arc::new(coven::SystemClock));
    locations.add_copy(&template.storage).unwrap();
    let storage = std::sync::Arc::new(locations.storage(&template.config).unwrap());
    (storage, template.replaced.clone())
}

async fn build_keys_replaced_elsewhere(
    installation: &coven::Coven,
    storage: &std::sync::Arc<coven::MemoryStorage>,
) -> KeysReplacedElsewhere {
    let (store, device, stale_code) = connected_library(installation, storage, "Household").await;
    let phone_app_dir = AppDir::temporary().unwrap();
    let (_sender, cancel) = watch::channel(false);
    let phone = restore_from_code(
        bae_store::test_devices::test_builder(
            &installation.another_device(phone_app_dir.coven_app_dir()),
        )
        .storage_connector(std::sync::Arc::new(storage.for_device())),
        &stale_code,
        Some(owner_key()),
        "Phone",
        |_| {},
        &cancel,
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    let current_code = phone.replace_member_keys().await.unwrap();
    phone.close().await.unwrap();
    // This copy learns of the replacement the way the app does, from sync.
    let laptop =
        configure_store(bae_store::test_devices::test_builder(installation), crate::SCHEMA)
            .storage_connector(std::sync::Arc::new(storage.for_device()))
            .open(store, |_| ())
            .await
            .unwrap();
    laptop.start_sync().await.unwrap();
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        let mut status = laptop.test_sync_status();
        while !matches!(
            laptop.restore_code().await,
            Err(coven::SyncError::MemberKeysReplaced { .. })
        ) {
            laptop.sync_now();
            status.next().await;
        }
    })
    .await
    .unwrap();
    laptop.close().await.unwrap();
    KeysReplacedElsewhere {
        store,
        device,
        stale_code,
        current_code: current_code.as_str().to_string(),
    }
}

/// The library opens on this device as `device`, named Household.
async fn opens_as(builder: coven::CovenBuilder, store: coven::StoreId, device: coven::DeviceId) {
    let handle = configure_store(builder, crate::SCHEMA).open(store, |_| ()).await.unwrap();
    assert_eq!(handle.device_id(), device);
    assert_eq!(handle.store_name().await.unwrap(), "Household");
    handle.close().await.unwrap();
}

/// A restore over this device's copy that fails, whether the code is another
/// library's, is the one the replaced keys made, or storage can't be reached,
/// leaves the copy as it was: it opens under its old device id, and restoring
/// again with the current code then succeeds.
#[test]
fn a_failed_restore_over_this_devices_copy_leaves_it_to_open_or_retry() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let other_storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (storage, replaced) = keys_replaced_elsewhere(&installation).await;
        let (_, _, other_code) =
            connected_library(&installation, &other_storage, "Elsewhere").await;
        let laptop = std::sync::Arc::new(storage.for_device());
        let builder = || {
            bae_store::test_devices::test_builder(&installation).storage_connector(laptop.clone())
        };
        let (_sender, cancel) = watch::channel(false);
        let store = replaced.store;
        let restore = |code: String| {
            let cancel = cancel.clone();
            async move {
                restore_replacing_device(
                    builder(),
                    store,
                    &code,
                    Some(owner_key()),
                    "Laptop",
                    |_| {},
                    |_| {},
                    &cancel,
                    &bae_diagnostics::Diagnostics::noop(),
                )
                .await
            }
        };

        let Err(RestoreFromCodeError::Restore(refused)) = restore(other_code).await else {
            panic!("another library's code restores nothing here");
        };
        assert!(
            matches!(
                *refused,
                coven::BootstrapError::Code(coven::CodeError::WrongStore { expected, .. })
                    if expected == replaced.store
            ),
            "{refused:?}"
        );
        opens_as(builder(), replaced.store, replaced.device).await;

        let Err(RestoreFromCodeError::Restore(stale)) = restore(replaced.stale_code.clone()).await
        else {
            panic!("the code the replaced keys made restores nothing");
        };
        assert!(
            matches!(
                *stale,
                coven::BootstrapError::Sync(coven::SyncError::MemberKeysReplaced { .. })
            ),
            "{stale:?}"
        );
        assert_eq!(
            bae_diagnostics::bootstrap_category(&stale),
            bae_diagnostics::UiErrorCategory::MemberKeysReplaced
        );
        opens_as(builder(), replaced.store, replaced.device).await;

        laptop.set_online(false);
        assert!(restore(replaced.current_code.clone()).await.is_err());
        laptop.set_online(true);
        opens_as(builder(), replaced.store, replaced.device).await;

        let restored = restore(replaced.current_code.clone()).await.unwrap();
        assert_ne!(restored.device_id(), replaced.device);
        restored.close().await.unwrap();
    });
}

/// The person's current code restores the library in place of this device's
/// copy: a new device id holds it, the copy that couldn't send is gone, and
/// the library opens as the restored one from then on.
#[test]
fn restoring_with_the_current_code_leaves_the_restored_copy() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let (storage, replaced) = keys_replaced_elsewhere(&installation).await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let (_sender, cancel) = watch::channel(false);

        let restored = restore_replacing_device(
            builder(),
            replaced.store,
            &replaced.current_code,
            Some(owner_key()),
            "Laptop",
            |_| {},
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        let device = restored.device_id();
        assert_ne!(device, replaced.device);
        assert_eq!(restored.store_name().await.unwrap(), "Household");
        assert_eq!(
            restored.device_reset().await.unwrap(),
            Some(coven::DeviceReset { old_device: replaced.device, new_device: device })
        );
        assert_eq!(restored.restore_code().await.unwrap(), replaced.current_code);
        restored.close().await.unwrap();
        assert_eq!(
            installation
                .stores()
                .await
                .unwrap()
                .into_iter()
                .map(|listed| listed.id())
                .collect::<Vec<_>>(),
            vec![replaced.store]
        );
        opens_as(builder(), replaced.store, device).await;
    });
}
