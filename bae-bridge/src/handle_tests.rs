use std::sync::Arc;

fn listed_track(duration_ms: u64) -> bae_members::profiles::ListedTrack {
    bae_members::profiles::ListedTrack {
        track_id: "track-1".to_string(),
        display: bae_playback::TrackDisplay {
            title: "Track".to_string(),
            artist_line: Some(bae_types::credits::CreditLine::of_name("Artist")),
            album_id: "album-1".to_string(),
            release_id: "release-1".to_string(),
            album_title: "Album".to_string(),
            cover_image: None,
        },
        duration_ms,
        rating: bae_members::profiles::TrackRating::Hidden,
    }
}

#[test]
fn listed_track_precomputes_duration_clock() {
    // A track's length renders a clock; the raw number does not cross.
    let present = crate::types::BridgeListedTrack::from_core(listed_track(187_000));
    let clock = present.duration_clock;
    assert_eq!((clock.minutes, clock.seconds), (3, 7));
}

/// Pull `next` until `wanted` takes a value, failing the test if none ever
/// does.
pub(super) fn pull_until<T, F>(
    handle: &super::AppHandle,
    next: impl Fn() -> F,
    wanted: impl Fn(&T) -> bool,
) -> T
where
    F: std::future::Future<Output = Result<T, bae_bridge_shared::BridgeError>>,
{
    handle.runtime.block_on(async {
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let value = next().await.expect("the pull reads");
                if wanted(&value) {
                    return value;
                }
            }
        })
        .await
        .expect("the values get there")
    })
}

/// A handle over a fresh, empty library, built the way the app builds one.
pub(super) fn fresh_bridge_handle() -> TestHandle {
    let (runtime, library, root) = fresh_test_library();
    start_test_handle(runtime, library, root)
}

/// A started handle together with the directory its library lives in. The
/// handle field comes first so it drops, and shuts down, before the directory
/// is removed.
pub(super) struct TestHandle {
    handle: Arc<super::AppHandle>,
    root: bae_util::test_files::TestFolder,
}

impl TestHandle {
    /// The started handle.
    pub(super) fn handle(&self) -> &Arc<super::AppHandle> {
        &self.handle
    }

    /// The directory holding the handle's library and bae directory.
    pub(super) fn root(&self) -> &bae_util::test_files::TestFolder {
        &self.root
    }
}

/// A fresh library opened in its own temporary directory, on the runtime a
/// handle over it runs on. The directory goes when the returned `TestFolder`
/// drops.
pub(super) fn fresh_test_library() -> (
    tokio::runtime::Runtime,
    bae_app_base::test_libraries::TestLibrary,
    bae_util::test_files::TestFolder,
) {
    fresh_test_library_asking(&bae_catalogs::fake_catalogs::FakeCatalogs::offline())
}

/// [`fresh_test_library`] asking `fakes`, the test's own seeded catalogs,
/// rather than catalogs that answer nothing.
pub(super) fn fresh_test_library_asking(
    fakes: &bae_catalogs::fake_catalogs::FakeCatalogs,
) -> (
    tokio::runtime::Runtime,
    bae_app_base::test_libraries::TestLibrary,
    bae_util::test_files::TestFolder,
) {
    let root = bae_util::test_files::TestFolder::new();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .expect("test runtime");
    let app_dir = bae_app_dir::AppDir::under_home(root.path()).unwrap();
    let sources = bae_app_base::test_libraries::TestSources::system();
    let (_installation, handle) =
        runtime.block_on(bae_store::test_fixtures::kept_store::blank_store_in(
            bae_app_base::SCHEMA,
            &app_dir.coven_app_dir(),
            &sources,
            |builder| builder,
        ));
    let library = runtime.block_on(bae_app_base::test_libraries::test_library_from_handle(
        handle,
        root.path(),
        fakes.providers(),
        bae_util::http::Http::for_test(),
        &sources,
    ));
    (runtime, library, root)
}

/// A host over the bae directory under `home`, which a test starts a handle
/// for.
pub(crate) fn test_host(home: &std::path::Path) -> Arc<crate::BridgeHost> {
    crate::BridgeHost::with_test_keyring(
        crate::BridgeDiagnostics::noop(),
        crate::BridgeAppDir::new(home.to_str().unwrap().into()).unwrap(),
    )
    .unwrap()
}

/// A library named `name` created through `host`, run on `caller`, as a host
/// app creates one.
pub(crate) fn create_opened_library(
    host: &Arc<crate::BridgeHost>,
    caller: &tokio::runtime::Runtime,
    name: &str,
) -> Arc<crate::OpenedLibrary> {
    caller
        .block_on(host.clone().create_library(
            Some(name.into()),
            "Creator".into(),
            "Test Device".into(),
            crate::BridgeLibrarySetup::new(host.clone()),
        ))
        .unwrap()
}

/// Open the library `id` on `host` once a close of it under way has ended, as
/// the host's calls open one.
pub(crate) fn open_by_id(
    host: &Arc<crate::BridgeHost>,
    id: String,
    opening: &crate::BridgeLibraryOpening,
) -> Result<Arc<crate::AppHandle>, bae_bridge_shared::BridgeOpenError> {
    host.wait_for_closing(bae_bridge_shared::from_app::store(&id).unwrap());
    host.open_app(id, opening)
}

/// Start a handle over `library` on `runtime`, for a host over the bae
/// directory under `root`, as the app starts one.
pub(super) fn start_test_handle(
    runtime: tokio::runtime::Runtime,
    library: bae_app_base::test_libraries::TestLibrary,
    root: bae_util::test_files::TestFolder,
) -> TestHandle {
    let services = runtime.block_on(async move {
        bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start")
    });
    let handle = Arc::new(
        crate::host::start_handle(test_host(root.path()), bae_diagnostics::Diagnostics::noop())(
            crate::handle::root::over(
                services,
                &bae_app_dir::AppDir::under_home(root.path()).unwrap(),
                &runtime,
            ),
            runtime,
        )
        .expect("the bridge handle starts"),
    );
    TestHandle { handle, root }
}

/// The whole album grid, flat, in the order the grid shows it by default.
fn flat_albums() -> bae_bridge_albums::BridgeAlbumsList {
    bae_bridge_albums::BridgeAlbumsList::AlbumGrid { sort: Vec::new(), group_by_artist: false }
}

#[test]
fn an_album_view_answers_with_the_rows_from_the_top() {
    let handle = fresh_bridge_handle();
    let subscription = handle.handle().albums().subscribe_list_view(
        flat_albums(),
        bae_bridge_shared::lists::view::BridgeRowsOnScreen {
            first: 0,
            last: 9,
            keeps_top_row: false,
        },
    );

    let value =
        handle.handle().runtime.block_on(subscription.clone().next()).expect("album view value");

    assert_eq!(value.start, 0);
    assert!(
        matches!(value.rows, bae_bridge_albums::BridgeAlbumsListRows::Albums { ref rows } if rows.is_empty())
    );
}

#[test]
fn an_album_count_pulls_before_any_window() {
    let handle = fresh_bridge_handle();
    let count = handle.handle().albums().subscribe_list_count(flat_albums());
    let value = handle.handle().runtime.block_on(count.clone().next()).expect("album count");
    assert_eq!(value.rows, 0);
    assert_eq!(value.items, 0);
    assert!(matches!(
        value.extra,
        bae_bridge_albums::BridgeAlbumsListCountExtra::AlbumGrid {
            can_shuffle: false,
            grouped: false,
            every_card_shows_artist_line: true,
        }
    ));
}

#[test]
fn cancelling_an_album_view_finishes_pending_next() {
    let handle = fresh_bridge_handle();
    let subscription = handle.handle().albums().subscribe_list_view(
        flat_albums(),
        bae_bridge_shared::lists::view::BridgeRowsOnScreen {
            first: 0,
            last: 9,
            keeps_top_row: false,
        },
    );
    handle
        .handle()
        .runtime
        .block_on(subscription.clone().next())
        .expect("initial album view value");

    let result = handle.handle().runtime.block_on(async {
        let pending = bae_util::test_spawn::task({
            let subscription = subscription.clone();
            async move { subscription.next().await }
        });
        subscription.clone().cancel().await.expect("cancel album view subscription");
        pending.await.expect("next task joins")
    });

    assert!(matches!(result, Err(bae_bridge_shared::BridgeError::Cancelled)));
}

#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn save_sync_config_survives_the_uniffi_worker_stack() {
    const CHILD: &str = "BAE_BRIDGE_SAVE_SYNC_CONFIG_STACK_CHILD";

    if std::env::var_os(CHILD).is_some() {
        let runtime_drop_panicked = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let panic_flag = runtime_drop_panicked.clone();
        std::panic::set_hook(Box::new(move |_| {
            panic_flag.store(true, std::sync::atomic::Ordering::SeqCst);
        }));
        let handle = fresh_bridge_handle();
        let caller_runtime = tokio::runtime::Runtime::new().expect("create caller runtime");
        bae_util::test_spawn::thread_with(
            std::thread::Builder::new().name("uniffi-worker".to_string()).stack_size(544 * 1024),
            move || {
                caller_runtime
                    .block_on(handle.handle().sync().save_sync_config(
                        bae_bridge_sync::BridgeSaveSyncConfig {
                            bucket: "bucket".to_string(),
                            region: "us-east-1".to_string(),
                            endpoint: Some("http://127.0.0.1:1".to_string()),
                            access_key: "access-key".to_string(),
                            secret_key: "secret-key".to_string(),
                            profile: None,
                        },
                        None,
                    ))
                    .err()
                    .expect("an unreachable endpoint must fail the probe");
            },
        )
        .expect("start UniFFI-sized worker")
        .join()
        .expect("UniFFI-sized worker survives the sync configuration call");
        assert!(
            !runtime_drop_panicked.load(std::sync::atomic::Ordering::SeqCst),
            "releasing the last app handle on its runtime worker must not panic"
        );
        return;
    }

    let status = std::process::Command::new(
        std::env::current_exe().expect("locate bae-bridge test executable"),
    )
    .arg("save_sync_config_survives_the_uniffi_worker_stack")
    .arg("--nocapture")
    .env(CHILD, "1")
    .status()
    .expect("run sync configuration stack subprocess");
    assert!(
        status.success(),
        "sync configuration exhausted the UniFFI-sized worker stack: {status}"
    );
}

#[test]
fn enqueue_export_missing_release_does_not_panic() {
    let handle = fresh_bridge_handle();
    let result = handle.handle().runtime.block_on(async {
        handle
            .handle()
            .transfers()
            .enqueue_export(
                "missing-release".to_string(),
                coven::path_bytes(&handle.root().join("exports")),
            )
            .await
    });

    assert!(matches!(
        result,
        Err(bae_bridge_shared::BridgeError::Diagnostic {
            category: bae_bridge_shared::BridgeErrorCategory::Export,
            ..
        })
    ));
}

/// A start that failed crosses as sync failed, its cause the category line
/// the UI localizes, with Reconnect, which starts sync again.
#[test]
fn a_failed_start_crosses_as_sync_failed_with_its_category_line() {
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: Some(bae_diagnostics::UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::Internal,
            "sync cycle: pull Store commits",
        )),
        coven: coven::SyncStatus { state: coven::SyncState::Synced, last_synced: None },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(s3_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    assert_eq!(shown.status.key, "core.sync.failed");
    assert_eq!(shown.tone, bae_bridge_shared::BridgeSyncTone::Danger);
    assert_eq!(
        shown.cause.map(|cause| match cause {
            bae_bridge_shared::BridgeSyncCause::Message { message, .. } => message.key,
            other => panic!("expected a catalog message, got {other:?}"),
        }),
        Some("core.error.category.internal".to_string())
    );
    assert_eq!(shown.fix, Some(bae_bridge_shared::BridgeSyncFix::Reconnect));
}

/// A healthy cycle crosses as Synced, green, with nothing to say or do and no
/// time of its last sync.
#[test]
fn a_healthy_sync_status_crosses_as_synced() {
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: None,
        coven: coven::SyncStatus {
            state: coven::SyncState::Synced,
            last_synced: Some(std::time::UNIX_EPOCH),
        },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(dropbox_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    assert_eq!(shown.status.key, "core.sync.synced");
    assert_eq!(shown.tone, bae_bridge_shared::BridgeSyncTone::Success);
    assert_eq!(shown.cause, None);
    assert_eq!(shown.fix, None);
    assert_eq!(shown.last_synced, None);
}

/// A start that failed with sync not running crosses with Reconnect offered
/// beside why.
#[test]
fn a_failed_start_crosses_offering_reconnect() {
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: Some(bae_diagnostics::UiError::diagnostic(
            bae_diagnostics::UiErrorCategory::Internal,
            "the store key is missing",
        )),
        coven: coven::SyncStatus { state: coven::SyncState::Synced, last_synced: None },
        retry_effect: coven::RetryEffect::NotSyncing,
        storage_setup: None,
        location: Some(s3_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    assert_eq!(shown.status.key, "core.sync.failed");
    assert_eq!(shown.fix, Some(bae_bridge_shared::BridgeSyncFix::Reconnect));
}

/// A pass the provider failed crosses as sync failed with the provider's
/// error told as it told it.
#[test]
fn a_provider_failure_crosses_as_sync_failed_with_the_providers_words() {
    let failure = coven::StorageFailure::Protocol;
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: None,
        coven: coven::SyncStatus {
            state: coven::SyncState::Failed(coven::SyncCause::Pass(coven::LastPass::Failed {
                failure: coven::StatusFailure::Storage(failure),
                error: "storage refused the pass".into(),
            })),
            last_synced: Some(std::time::UNIX_EPOCH),
        },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(s3_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    let Some(bae_bridge_shared::BridgeSyncCause::Message { message, .. }) = shown.cause else {
        panic!("a failure says why in a catalog message");
    };
    assert_eq!(message.key, "core.sync.cause.provider_error_s3");
    assert_eq!(
        message.args,
        vec![bae_bridge_shared::BridgeMessageArg {
            name: "detail".into(),
            value: "storage refused the pass".into()
        }]
    );
    assert_eq!(shown.last_synced, Some(std::time::UNIX_EPOCH));
}

/// A refused request that coven kept no words of crosses as the sentence
/// without them. A device that opens already blocked has no error text until a
/// pass of its own meets the error.
#[test]
fn a_provider_failure_with_no_words_crosses_without_them() {
    let blocked = coven::LastPass::Blocked {
        slot: coven::Slot::new(3).unwrap(),
        reason: coven::PendingReason::Storage {
            provider: coven::CloudProvider::Dropbox,
            failure: coven::StorageFailure::Refused,
            answered: true,
        },
        error: None,
    };
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: None,
        coven: coven::SyncStatus {
            state: coven::SyncState::Failed(coven::SyncCause::Pass(blocked)),
            last_synced: None,
        },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(dropbox_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    assert_eq!(
        shown.cause,
        Some(bae_bridge_shared::BridgeSyncCause::Message {
            message: bae_bridge_shared::BridgeMessage {
                key: "core.sync.cause.provider_error_no_detail".into(),
                args: vec![bae_bridge_shared::BridgeMessageArg {
                    name: "provider".into(),
                    value: "Dropbox".into()
                }],
            },
            countdown: None,
        })
    );
}

/// The provider's wait crosses as a message that names the provider, with a
/// countdown to the moment coven's state says sync resumes.
#[test]
fn a_providers_wait_crosses_with_a_countdown_to_when_sync_resumes() {
    let until = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
    let snapshot = bae_sync_status::SyncStatusSnapshot {
        error: None,
        coven: coven::SyncStatus {
            state: coven::SyncState::WaitingToSync(coven::SyncWait::CoolingDown { until }),
            last_synced: None,
        },
        retry_effect: coven::RetryEffect::Pass,
        storage_setup: None,
        location: Some(dropbox_location()),
        kept_by: None,
        barriers: bae_sync_status::Barriers::default(),
    };

    let shown = bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown());

    assert_eq!(
        shown.cause,
        Some(bae_bridge_shared::BridgeSyncCause::Message {
            message: bae_bridge_shared::BridgeMessage {
                key: "core.sync.cause.provider_wait".into(),
                args: vec![bae_bridge_shared::BridgeMessageArg {
                    name: "provider".into(),
                    value: "Dropbox".into()
                }],
            },
            countdown: Some(bae_bridge_shared::BridgeCountdown {
                key: "core.sync.cause.provider_wait.countdown".into(),
                until,
            }),
        })
    );
}

/// A retry crosses as a message that names the provider, with a countdown to
/// the moment coven's state says sync tries again.
#[test]
fn a_retry_crosses_with_a_countdown_to_when_sync_tries_again() {
    let at = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
    let shown_at = |location| {
        let snapshot = bae_sync_status::SyncStatusSnapshot {
            error: None,
            coven: coven::SyncStatus {
                state: coven::SyncState::WaitingToSync(coven::SyncWait::Retrying { at }),
                last_synced: None,
            },
            retry_effect: coven::RetryEffect::Pass,
            storage_setup: None,
            location: Some(location),
            kept_by: None,
            barriers: bae_sync_status::Barriers::default(),
        };
        bae_bridge_shared::BridgeSyncShown::from_core(snapshot.shown()).cause
    };
    let cause = |key: &str, args| {
        Some(bae_bridge_shared::BridgeSyncCause::Message {
            message: bae_bridge_shared::BridgeMessage { key: key.into(), args },
            countdown: Some(bae_bridge_shared::BridgeCountdown {
                key: "core.sync.cause.retrying.countdown".into(),
                until: at,
            }),
        })
    };

    assert_eq!(
        shown_at(dropbox_location()),
        cause(
            "core.sync.cause.retrying",
            vec![bae_bridge_shared::BridgeMessageArg {
                name: "provider".into(),
                value: "Dropbox".into()
            }],
        )
    );
    assert_eq!(shown_at(s3_location()), cause("core.sync.cause.retrying_s3", Vec::new()));
}

/// Dropping a handle with its library syncing closes the library before the
/// runtime ends: sync stops, the manager's tasks end and the store closes, so
/// nothing of the library is left running for the runtime's shutdown to cancel
/// under it.
#[cfg(desktop)]
#[test]
fn dropping_a_handle_closes_its_library_before_its_runtime_ends() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .expect("test runtime");
    let directory = bae_util::test_files::TestFolder::new();
    let (library, storage) = runtime.block_on(bae_app_base::test_libraries::storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    ));
    runtime.block_on(async {
        bae_app_base::test_libraries::connect_storage(library.manager(), library.store(), &storage)
            .await;
        library.store().set_uploads_paused(false).await.expect("resume sync");
        library.manager().attach_and_start_sync_at_startup().await;
        let mut status = library.manager().subscribe_sync_status();
        bae_app_base::followed::value_matching(&mut status, |value| {
            value.coven.state == coven::SyncState::Synced
        })
        .await;
    });
    let db = library.store().clone();
    let app = start_test_handle(runtime, library, directory);

    drop(app);

    let read = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime to read the library from")
        .block_on(db.unsent_writes_for_test());
    assert!(
        matches!(
            &read,
            Err(bae_store::DbError::Coven(error))
                if matches!(**error, coven::CovenError::Database(coven::DbError::StoreClosed))
        ),
        "the library's store is closed: {read:?}"
    );
}

/// A handle whose last call ends on the library's own runtime is released
/// there, and its library closes on a thread of its own. Opening the
/// library again waits for that close, so it never finds the store still
/// held, and the store the handle had open ends closed.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn reopening_a_library_released_on_its_runtime_waits_for_its_close() {
    let root = bae_util::test_files::TestFolder::new();
    let host = test_host(root.path());
    let caller = tokio::runtime::Runtime::new().unwrap();
    let opened = create_opened_library(&host, &caller, "Released Library");
    let app = opened.open(false).unwrap();
    let id = opened.library_id();
    drop(opened);
    let library = app.library.clone();

    let runtime = app.runtime.clone();
    runtime
        .block_on(async move { bae_util::test_spawn::task(async move { drop(app) }).await })
        .expect("the handle is released on its runtime");
    let opening = crate::BridgeLibraryOpening::new(host.clone());
    let reopened = open_by_id(&host, id, &opening).expect("the library opens again");

    let read =
        caller.block_on(library.store().store_name()).map_err(bae_app_base::LibraryError::from);
    assert!(
        matches!(
            &read,
            Err(bae_app_base::LibraryError::Database(bae_store::DbError::Coven(error)))
                if matches!(**error, coven::CovenError::Database(coven::DbError::StoreClosed))
        ),
        "the released handle's store is closed: {read:?}"
    );
    reopened.close_library(None).unwrap();
}

/// An S3 location with no endpoint.
fn s3_location() -> coven::StorageConfig {
    coven::StorageConfig::S3 {
        bucket: "bucket".into(),
        region: "region".into(),
        endpoint: None,
        profile: None,
    }
}

/// A Dropbox app folder location with no labels.
fn dropbox_location() -> coven::StorageConfig {
    coven::StorageConfig::Dropbox {
        location: coven::DropboxLocation::AppFolder,
        account_label: None,
        folder_label: None,
    }
}

/// The Sync page's block for a state.
fn sync_shown(status: bae_sync_status::SyncStatusWord) -> bae_bridge_shared::BridgeSyncShown {
    bae_bridge_shared::BridgeSyncShown::from_core(bae_sync_status::SyncShown {
        status,
        tone: bae_sync_status::SyncTone::Warning,
        cause: None,
        fix: None,
        last_synced: None,
    })
}

/// A sign-out of any storage has Signed out as its short words, while the
/// full words name the provider.
fn assert_a_sign_out_is_short(provider: coven::CloudProvider) {
    let shown = sync_shown(bae_sync_status::SyncStatusWord::SignedOut(provider));
    assert_eq!(shown.short_status.key, "core.sync.status.signed_out");
    assert_ne!(shown.status.key, shown.short_status.key);
}

#[test]
fn a_dropbox_sign_out_says_only_signed_out_where_room_is_short() {
    assert_a_sign_out_is_short(coven::CloudProvider::Dropbox);
}

#[test]
fn a_onedrive_sign_out_says_only_signed_out_where_room_is_short() {
    assert_a_sign_out_is_short(coven::CloudProvider::OneDrive);
}

#[test]
fn an_icloud_sign_out_says_only_signed_out_where_room_is_short() {
    assert_a_sign_out_is_short(coven::CloudProvider::CloudKit);
}

#[test]
fn an_s3_sign_out_says_only_signed_out_where_room_is_short() {
    assert_a_sign_out_is_short(coven::CloudProvider::S3);
}

#[test]
fn waiting_to_sync_says_the_same_where_room_is_short() {
    let shown = sync_shown(bae_sync_status::SyncStatusWord::WaitingToSync);
    assert_eq!(shown.short_status.key, shown.status.key);
}

#[test]
fn a_failed_sync_says_the_same_where_room_is_short() {
    let shown = sync_shown(bae_sync_status::SyncStatusWord::SyncFailed);
    assert_eq!(shown.short_status.key, shown.status.key);
}
