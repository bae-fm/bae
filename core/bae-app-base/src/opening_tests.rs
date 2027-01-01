use super::{classify_key_state_error, BootstrapError, OpenFailure};
use crate::LibraryError;
use bae_sync_status::StoredAt;

#[tokio::test]
async fn a_keychain_that_refused_right_now_is_not_a_config_failure() {
    let temp = bae_util::test_files::TestFolder::new();
    let installation =
        coven::Coven::in_memory(bae_app_dir::AppDir::at(temp.path()).unwrap().coven_app_dir());
    installation.fail_next_keychain_operation();
    let failure = bae_store::test_devices::create_test_store(
        bae_store::test_devices::test_builder(&installation),
        crate::SCHEMA,
        "Unavailable Keychain",
        "Test Device",
    )
    .await
    .err()
    .unwrap();
    let coven::StoreCreationError::Store(coven::CovenError::Key(key)) = failure else {
        panic!("unexpected failure: {failure}")
    };
    let error = LibraryError::Keyring(key);

    assert!(matches!(classify_key_state_error(error), BootstrapError::KeyringUnavailable));
}

#[tokio::test]
async fn opening_with_a_locked_keychain_remains_retryable() {
    let temp = bae_util::test_files::TestFolder::new();
    let installation =
        coven::Coven::in_memory(bae_app_dir::AppDir::at(temp.path()).unwrap().coven_app_dir());
    installation.fail_next_keychain_operation();
    let failure = bae_store::test_devices::create_test_store(
        bae_store::test_devices::test_builder(&installation),
        crate::SCHEMA,
        "Keychain test",
        "Test Device",
    )
    .await
    .err()
    .unwrap();
    let coven::StoreCreationError::Store(error) = failure else {
        panic!("unexpected failure: {failure}")
    };
    assert!(matches!(super::classify_open_error(error.into()), BootstrapError::KeyringUnavailable));
}

fn missing_entitlement() -> coven::KeyError {
    coven::KeyError::MissingKeychainEntitlement(
        keyring_core::Error::BadStoreFormat("errSecMissingEntitlement".into()).into(),
    )
}

/// A build signed without its keychain entitlement fails every keychain
/// read the same way. Opening reports that, not a broken library or a
/// locked keychain to wait out.
#[test]
fn a_missing_keychain_entitlement_is_reported_as_itself() {
    assert!(matches!(
        classify_key_state_error(LibraryError::Keyring(missing_entitlement())),
        BootstrapError::KeychainEntitlementMissing(_)
    ));
    assert!(matches!(
        super::classify_open_error(bae_store::DbError::from(coven::CovenError::Key(
            missing_entitlement()
        ))),
        BootstrapError::KeychainEntitlementMissing(_)
    ));
}

/// A step that fails once the library manager has started closes the
/// library before the bootstrap's runtime ends: nothing of it is left
/// running for the runtime's shutdown to cancel under it.
#[test]
fn a_bootstrap_that_fails_after_the_library_starts_closes_it() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .unwrap();
    let temp = bae_util::test_files::TestFolder::new();
    let app_dir = bae_app_dir::AppDir::at(temp.path()).unwrap();
    let (_installation, handle) =
        runtime.block_on(bae_store::test_fixtures::kept_store::blank_store_in(
            crate::SCHEMA,
            &app_dir.coven_app_dir(),
            &bae_store::TestSources::system(),
            |builder| builder,
        ));
    let library_id = handle.store_id().to_string();

    let failed = super::bootstrap_opening(
        // A release of an album the fixture lacks fails the write.
        super::Opening::Fixture(Box::new(crate::LibraryFixture {
            albums: Vec::new(),
            releases: vec![crate::FixtureRelease {
                album: "Album Title".to_string(),
                tracks: crate::FixtureTracks::OneDisc(Vec::new()),
                pictures: Vec::new(),
            }],
            #[cfg(desktop)]
            watched_folders: Vec::new(),
            playing: None,
            playlists: Vec::new(),
            works: Vec::new(),
            track_seconds: 1,
        })),
        app_dir,
        library_id,
        50,
        false,
        super::PlaybackOutput::Device(Box::new(bae_playback::audio_output::FailingAudioDevice)),
        bae_cast::renderer::RendererDiscovery::reported(),
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        coven::Coven::in_memory(temp.path().join("device-keychain")),
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        super::LibraryOpening::Open(handle.clone()),
        |_services, _runtime| -> Result<(), BootstrapError> {
            unreachable!("the bootstrap fails before it composes an owner")
        },
        |error, _| error,
    );

    assert!(
        matches!(failed, Err(BootstrapError::Internal(_))),
        "the fixture step fails: {failed:?}"
    );
    let read = runtime.block_on(handle.pending());
    assert!(
        matches!(read, Err(coven::CovenError::Database(coven::DbError::StoreClosed))),
        "the library's store is closed: {read:?}"
    );
}

#[test]
fn every_other_keyring_failure_still_reads_as_config() {
    // A keyring that is genuinely broken is not something unlocking fixes,
    // so it must not join the retry path.
    let error = LibraryError::Keyring(coven::KeyError::DeviceIdEncoding);

    assert!(matches!(classify_key_state_error(error), BootstrapError::Config(_)));
}

/// A binary with no build id for coven to read opens no store: the app's
/// packaging, which no retry or setting fixes.
#[test]
fn a_binary_without_a_build_id_fails_to_open_as_internal() {
    let error = bae_store::DbError::from(coven::CovenError::BuildIdentity(
        coven::BuildIdentityError::NoIdentifier,
    ));

    assert!(matches!(super::classify_open_error(error), BootstrapError::Internal(_)));
}

/// A store this device is removing doesn't open, and the bootstrap says its
/// removal didn't finish.
#[test]
fn an_unfinished_deletion_says_so() {
    let error = bae_store::DbError::from(coven::CovenError::Lock(
        coven::StoreLockError::DeletionUnfinished(coven::StoreId(uuid::Uuid::from_u128(1))),
    ));

    assert!(matches!(super::classify_open_error(error), BootstrapError::DeletionUnfinished));
}

/// A store whose copy another call is still replacing doesn't open, and
/// the bootstrap says which call finishes it.
#[test]
fn an_unfinished_replacement_names_the_call_that_finishes_it() {
    let error = bae_store::DbError::from(coven::CovenError::Lock(
        coven::StoreLockError::ReplacementUnfinished {
            store: coven::StoreId(uuid::Uuid::from_u128(1)),
            by: coven::ReplacedBy::Restore,
        },
    ));

    assert!(matches!(
        super::classify_open_error(error),
        BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Restore)
    ));
}

/// An open whose work panicked fails with the bug, which the open reported
/// as it returned; it shows as a bug, not as the database's failure. So
/// does the store failing on an earlier bug.
#[test]
fn an_open_that_failed_on_a_bug_shows_as_one() {
    let bug = || coven::task::Bug::new("open a store", "boom");
    for error in [coven::DbError::Bug(bug()), coven::DbError::StoreFailed(bug())] {
        assert!(matches!(
            super::classify_open_error(bae_store::DbError::from(error)),
            BootstrapError::Internal(_)
        ));
    }
}

/// When this device's database file is damaged, the open reports the
/// library as damaged, which a reset from the cloud fixes. The open does not
/// report that sync requires a reset of this device.
#[test]
fn a_damaged_database_file_opens_as_damaged() {
    let error =
        bae_store::DbError::from(coven::CovenError::Database(coven::DbError::DamagedDatabase));

    let failure = super::classify_open_error(error);

    assert!(matches!(failure, BootstrapError::Damaged(_)), "{failure:?}");
    let bae_diagnostics::UiError::Diagnostic { category, .. } = failure.ui_error().unwrap();
    assert_eq!(category, bae_diagnostics::UiErrorCategory::DatabaseDamaged);
    assert!(category.reset_from_cloud_replaces());
}

/// A database that can't take the call now takes it later: the open says it is
/// busy, which Retry answers and a reset from the cloud does not replace.
fn assert_opens_as_busy(error: coven::CovenError) {
    let failure = super::classify_open_error(bae_store::DbError::from(error));

    let bae_diagnostics::UiError::Diagnostic { category, .. } = failure.ui_error().unwrap();
    assert_eq!(category, bae_diagnostics::UiErrorCategory::DatabaseBusy);
    assert!(category.retry_can_help());
    assert!(!category.reset_from_cloud_replaces());
}

#[test]
fn a_database_waiting_on_covens_work_opens_as_busy() {
    assert_opens_as_busy(coven::CovenError::Database(coven::DbError::ClaimPending));
}

#[test]
fn a_database_another_holds_open_opens_as_busy() {
    assert_opens_as_busy(coven::CovenError::Lock(coven::StoreLockError::AlreadyOpen(
        coven::StoreId(uuid::Uuid::from_u128(1)),
    )));
}

#[test]
fn a_librarys_services_report_a_full_disk_to_its_row() {
    let runtime = crate::test_libraries::multi_thread_runtime();
    let temp = bae_util::test_files::TestFolder::new();
    let app_dir = bae_app_dir::AppDir::at(temp.path()).unwrap();
    let (_installation, handle) =
        runtime.block_on(bae_store::test_fixtures::kept_store::blank_store_in(
            crate::SCHEMA,
            &app_dir.coven_app_dir(),
            &bae_store::TestSources::system(),
            |builder| builder,
        ));
    let library_id = handle.store_id().to_string();
    let (library, opened_on) = super::bootstrap_opening(
        super::Opening::Stored,
        app_dir,
        library_id,
        50,
        false,
        super::PlaybackOutput::Device(Box::new(bae_playback::audio_output::FailingAudioDevice)),
        bae_cast::renderer::RendererDiscovery::reported(),
        bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
        coven::Coven::in_memory(temp.path().join("device-keychain")),
        bae_diagnostics::Diagnostics::noop(),
        std::sync::Arc::new(coven::SystemClock),
        coven::FileBudget::for_test(),
        std::sync::Arc::new(coven::SequentialIds::new()),
        super::LibraryOpening::Open(handle),
        |library, runtime| Ok::<_, BootstrapError>((library, runtime)),
        |error, _| error,
    )
    .expect("the library opens");

    let full = std::io::Error::from_raw_os_error(bae_diagnostics::FULL_DISK_SYSTEM_ERROR);
    let full = bae_store::DbError::from(full);
    let causes = full.to_string();
    library.diagnostics().report_failure("write a row", &full);

    let kept = opened_on.block_on(async {
        let store = library.store();
        let mut kept = store.results(bae_sync_status::test_fixtures::subscribe_full_disk(store));
        crate::followed::value_matching(&mut kept, Option::is_some).await
    });
    assert_eq!(kept, Some(causes));
    opened_on.block_on(library.close()).unwrap();
}

/// The store dir of a closed library created on `runtime` under `home`,
/// with storage set up when `stored`.
fn closed_library(
    runtime: &tokio::runtime::Runtime,
    home: &std::path::Path,
    stored: bool,
) -> coven::StoreDir {
    use coven::Storage;
    let app_dir = bae_app_dir::AppDir::at(home).unwrap();
    let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
    let (installation, id) = runtime.block_on(async {
        let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
            crate::SCHEMA,
            &app_dir.coven_app_dir(),
            &bae_store::TestSources::system(),
            |builder| builder.storage_connector(storage.clone()),
        )
        .await;
        if stored {
            handle
                .setup_s3_storage(
                    storage.config(),
                    "key".into(),
                    coven::SecretText::new("secret".into()),
                    &|_| (),
                )
                .await
                .unwrap();
        }
        let id = handle.store_id();
        handle.close().await.unwrap();
        (installation, id)
    });
    installation.store_dir(&id)
}

/// A failed open offers a reset only for a failure in this
/// device's copy of the library's data, and only when the library has
/// storage to load it from.
#[test]
fn only_a_failure_in_the_copy_of_a_stored_library_offers_the_reset() {
    let runtime = crate::test_libraries::multi_thread_runtime();
    let stored_home = bae_util::test_files::TestFolder::new();
    let stored = closed_library(&runtime, stored_home.path(), true);
    let local_home = bae_util::test_files::TestFolder::new();
    let local = closed_library(&runtime, local_home.path(), false);
    let in_the_copy =
        || [BootstrapError::Database("x".into()), BootstrapError::Damaged("x".into())];

    let in_cloud = StoredAt::Cloud(coven::CloudProvider::S3);

    for error in in_the_copy() {
        let failure = failure_of(error, &stored_home, &stored, &runtime);
        assert!(
            matches!(&failure, OpenFailure::ResetOffered { from, .. } if *from == in_cloud),
            "{failure:?}"
        );
    }
    for error in in_the_copy() {
        let failure = failure_of(error, &local_home, &local, &runtime);
        assert!(matches!(failure, OpenFailure::Failed(_)), "{failure:?}");
    }
    for error in [
        BootstrapError::Config("x".into()),
        BootstrapError::Internal("x".into()),
        BootstrapError::Busy("x".into()),
        // A reset replaces this device's copy and frees no space.
        BootstrapError::DiskFull("x".into()),
        BootstrapError::KeyringUnavailable,
    ] {
        let failure = failure_of(error, &stored_home, &stored, &runtime);
        assert!(matches!(failure, OpenFailure::Failed(_)), "{failure:?}");
    }
}

/// How the open of the library in `store_dir`, under `home`, fails on `error`.
fn failure_of(
    error: BootstrapError,
    home: &bae_util::test_files::TestFolder,
    store_dir: &coven::StoreDir,
    runtime: &tokio::runtime::Runtime,
) -> OpenFailure {
    let app_dir = bae_app_dir::AppDir::at(home.path()).unwrap();
    OpenFailure::of(error, &app_dir, store_dir, runtime)
}

/// A reset that stopped partway says where it loads the library from. An open
/// that finds a restore unfinished says so as any other failure: the restore's
/// own code names the place.
#[test]
fn an_unfinished_reset_says_where_it_loads_the_library_from() {
    let runtime = crate::test_libraries::multi_thread_runtime();
    let home = bae_util::test_files::TestFolder::new();
    let stored = closed_library(&runtime, home.path(), true);

    let reset = BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Reset);
    let failure = failure_of(reset, &home, &stored, &runtime);
    let in_cloud = StoredAt::Cloud(coven::CloudProvider::S3);
    assert!(
        matches!(&failure, OpenFailure::ResetUnfinished { from, .. } if *from == in_cloud),
        "{failure:?}"
    );

    let restore = BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Restore);
    let failure = failure_of(restore, &home, &stored, &runtime);
    assert!(matches!(failure, OpenFailure::Failed(_)), "{failure:?}");
}

/// coven reads where the library is stored before it finishes a reset, so an
/// open that cannot read it offers no finish and fails with that read's error.
#[test]
fn an_unfinished_reset_of_a_library_stored_nowhere_bae_can_read_offers_no_finish() {
    let runtime = crate::test_libraries::multi_thread_runtime();
    let home = bae_util::test_files::TestFolder::new();
    let stored = closed_library(&runtime, home.path(), true);
    stored.damage_storage_settings();

    let reset = BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Reset);
    let failure = failure_of(reset, &home, &stored, &runtime);

    let OpenFailure::Failed(BootstrapError::Config(detail)) = &failure else {
        panic!("the open fails with the read's error: {failure:?}");
    };
    assert!(detail.starts_with("read the library's storage location"), "{detail}");
}

/// In a library that a computer keeps, a reset after a failed open loads from
/// the shared copy on that computer, and from the computer on another device.
#[test]
fn a_reset_of_a_kept_library_names_the_computer_that_keeps_it() {
    use crate::test_libraries::kept_computer::{KeepingComputer, NewDevice};
    let runtime = crate::test_libraries::multi_thread_runtime();
    let (computer, laptop, name) = runtime.block_on(async {
        let computer = Box::pin(KeepingComputer::new()).await;
        let code = computer.restore_code().await;
        let laptop = Box::pin(NewDevice::new().restored(&code)).await;
        let name = computer.device.library.membership().this_device_name().await.unwrap();
        (computer, laptop, name)
    });

    for (device, place) in
        [(&computer.device, StoredAt::ThisComputer), (&laptop, StoredAt::Computer(name))]
    {
        let store_dir = device.installation().store_dir(&device.library.store().store_id());
        let failure = |error| OpenFailure::of(error, &device.app_dir(), &store_dir, &runtime);

        let damaged = failure(BootstrapError::Damaged("x".into()));
        assert!(
            matches!(&damaged, OpenFailure::ResetOffered { from, .. } if *from == place),
            "{damaged:?}"
        );
        let unfinished = failure(BootstrapError::ReplacementUnfinished(coven::ReplacedBy::Reset));
        assert!(
            matches!(&unfinished, OpenFailure::ResetUnfinished { from, .. } if *from == place),
            "{unfinished:?}"
        );
    }
    runtime.block_on(async {
        laptop.close().await;
        computer.close().await;
    });
}

#[test]
fn an_open_on_a_full_disk_fails_as_a_full_disk() {
    let full = std::io::Error::from(std::io::ErrorKind::StorageFull);

    let failure = super::classify_open_error(bae_store::DbError::from(full));

    assert!(matches!(failure, BootstrapError::DiskFull(_)), "{failure:?}");
}

/// A server that answers each request with a 200 and `body`.
#[cfg(desktop)]
async fn answering(body: &str) -> bae_util::test_host::FakeHost {
    let host = bae_util::test_host::FakeHost::start().await;
    host.route("/", 200, body);
    host
}

/// The body `http` gets from `url`.
#[cfg(desktop)]
async fn fetched(http: &bae_util::http::Http, url: &str) -> String {
    let request = http.get(url).build().expect("the request builds");
    let response = http.execute(request).await.expect("the request is answered");
    response.text().await.expect("the answer has a body")
}

#[cfg(desktop)]
#[tokio::test]
async fn the_desktop_transport_sends_requests_to_their_destinations() {
    let server = answering("the addressed server").await;
    let clock: coven::ClockRef = std::sync::Arc::new(coven::SystemClock);

    let http = super::outbound_http(&clock).unwrap();

    assert_eq!(fetched(&http, server.base_url()).await, "the addressed server");
}
