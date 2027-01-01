use super::*;

/// Poll `work` one step at a time and drop it at the first step after which
/// `stopped` holds, as when the app quits there.
async fn stop_once<T, Stopped: std::future::Future<Output = bool>>(
    work: impl std::future::Future<Output = T>,
    stopped: impl Fn() -> Stopped,
) {
    let mut work = std::pin::pin!(work);
    loop {
        let step = std::future::poll_fn(|cx| {
            std::task::Poll::Ready(std::future::Future::poll(work.as_mut(), cx))
        })
        .await;
        assert!(step.is_pending(), "the work finished before it was seen to stop");
        if stopped().await {
            return;
        }
        tokio::task::yield_now().await;
    }
}

/// Whether a restore or a reset has reported that it registers the device.
/// Coven records the replacement only after that report, so a test that
/// stops the work at its record lists the installation's stores only from
/// then on, not at each of the work's earlier steps.
#[derive(Default)]
struct RegisteringSeen(std::sync::atomic::AtomicBool);

impl RegisteringSeen {
    fn seen(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// The work's `on_status`.
    fn watch(&self, status: impl Into<BootstrapStatus>) {
        if status.into() == coven::BootstrapStatus::Registering.into() {
            self.0.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// Drop `replacing` at the first step after which coven lists its
/// replacement as unfinished: its record. `registering` is the status
/// watcher that `replacing` reports to.
async fn stop_once_recorded<T>(
    installation: &coven::Coven,
    registering: &RegisteringSeen,
    replacing: impl std::future::Future<Output = T>,
) {
    stop_once(replacing, || async {
        registering.seen()
            && installation.stores().await.unwrap().iter().any(|listed| {
                matches!(
                    listed,
                    coven::ListedStore::Readable(coven::StoreInfo {
                        unfinished: Some(coven::Unfinished::Replacement(_)),
                        ..
                    })
                )
            })
    })
    .await;
}

/// A restore that stops right after it recorded itself, as when the app
/// quits there, leaves the library listed as waiting for that restore, and
/// opening it says that only restoring again finishes it. Restoring again with the code finishes it, and the library
/// opens as the restored device.
#[test]
fn a_restore_stopped_after_its_record_is_listed_and_finished_by_restoring_again() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let (storage, replaced) = keys_replaced_elsewhere(&installation).await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let (_sender, cancel) = watch::channel(false);
        let store = replaced.store;
        let registering = RegisteringSeen::default();
        let registering = &registering;
        let restore = || {
            let cancel = cancel.clone();
            let code = replaced.current_code.clone();
            async move {
                restore_replacing_device(
                    builder(),
                    store,
                    &code,
                    Some(owner_key()),
                    "Laptop",
                    |status| registering.watch(status),
                    |_| {},
                    &cancel,
                    &bae_diagnostics::Diagnostics::noop(),
                )
                .await
            }
        };

        stop_once_recorded(&installation, registering, restore()).await;

        let libraries = app_dir
            .discover_libraries(&installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap()
            .libraries;
        assert_eq!(libraries.len(), 1);
        assert_eq!(libraries[0].id, store.to_string());
        assert_eq!(libraries[0].name.as_deref(), Some("Household"));
        assert!(
            matches!(
                libraries[0].state,
                bae_app_dir::LibraryState::ReplacementUnfinished(coven::ReplacedBy::Restore)
            ),
            "{:?}",
            libraries[0].state
        );

        let opening = configure_store(builder(), crate::SCHEMA).open(store, |_| ()).await;
        assert!(
            matches!(
                opening,
                Err(coven::CovenError::Lock(coven::StoreLockError::ReplacementUnfinished {
                    by: coven::ReplacedBy::Restore,
                    ..
                }))
            ),
            "{:?}",
            opening.err()
        );

        let restored = restore().await.unwrap();
        let device = restored.device_id();
        assert_ne!(device, replaced.device);
        restored.close().await.unwrap();
        let libraries = app_dir
            .discover_libraries(&installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap()
            .libraries;
        assert!(
            matches!(
                libraries[..],
                [bae_app_dir::LibraryInfo {
                    state: bae_app_dir::LibraryState::Openable(Some(_)),
                    ..
                }]
            ),
            "{libraries:?}"
        );
        opens_as(builder(), store, device).await;
    });
}

/// A restore that stopped after its record finishes from what coven kept on
/// the device, without the person's restore code, and the library opens as
/// the restored device.
#[test]
fn a_restore_stopped_after_its_record_finishes_without_the_code() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let (storage, replaced) = keys_replaced_elsewhere(&installation).await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let (_sender, cancel) = watch::channel(false);
        let store = replaced.store;
        let registering = RegisteringSeen::default();
        stop_once_recorded(
            &installation,
            &registering,
            restore_replacing_device(
                builder(),
                store,
                &replaced.current_code,
                Some(owner_key()),
                "Laptop",
                |status| registering.watch(status),
                |_| {},
                &cancel,
                &bae_diagnostics::Diagnostics::noop(),
            ),
        )
        .await;

        let finished = super::resume_replacement(
            builder(),
            store,
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        let device = finished.device_id();
        assert_ne!(device, replaced.device);
        finished.close().await.unwrap();
        let libraries = app_dir
            .discover_libraries(&installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap()
            .libraries;
        assert!(
            matches!(
                libraries[..],
                [bae_app_dir::LibraryInfo {
                    state: bae_app_dir::LibraryState::Openable(Some(_)),
                    ..
                }]
            ),
            "{libraries:?}"
        );
        opens_as(builder(), store, device).await;
    });
}

/// A reset that stopped after its record finishes from what coven kept on the
/// device, and the library opens as the reset device. The reset loads the
/// store from storage, which needs a deeper stack than a test thread's.
#[test]
fn a_reset_stopped_after_its_record_finishes_from_what_coven_kept() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (store, device, _) = connected_library(&installation, &storage, "Household").await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let registering = RegisteringSeen::default();
        stop_once_recorded(
            &installation,
            &registering,
            reset_device(
                builder(),
                store,
                "Replacement",
                |status| registering.watch(status),
                &bae_diagnostics::Diagnostics::noop(),
            ),
        )
        .await;
        let libraries = app_dir
            .discover_libraries(&installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap()
            .libraries;
        assert!(
            matches!(
                libraries[..],
                [bae_app_dir::LibraryInfo {
                    state: bae_app_dir::LibraryState::ReplacementUnfinished(
                        coven::ReplacedBy::Reset
                    ),
                    ..
                }]
            ),
            "{libraries:?}"
        );

        let (_sender, cancel) = watch::channel(false);
        let finished = super::resume_replacement(
            builder(),
            store,
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        let reset = finished.device_id();
        assert_ne!(reset, device);
        finished.close().await.unwrap();
        opens_as(builder(), store, reset).await;
    });
}

/// A cancel stops finishing a restore, which coven honors, and not a
/// reset, which coven goes on with once it is under way.
#[test]
fn only_finishing_a_restore_can_be_cancelled() {
    assert!(replacement_cancellable(coven::ReplacedBy::Restore));
    assert!(!replacement_cancellable(coven::ReplacedBy::Reset));
}

/// A restore cancelled after this device registered stays unfinished, and
/// says so: not a settings fault, which the person can't fix.
#[test]
fn a_restore_cancelled_after_registering_says_it_stays_unfinished() {
    let error = restore_error(coven::BootstrapError::RestoreRegistered);
    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::RestoreRegistered);
}

/// A library whose restore stopped after its record can't open, so removing it
/// can't count what it hasn't sent and goes to coven's delete of a closed
/// store. That delete takes both copies, the one the restore loaded and the
/// one it replaced: nothing of the library is left listed, its files and the
/// pointer naming it are gone, and no removal record is left.
#[test]
fn removing_a_library_whose_restore_stopped_after_its_record_deletes_both_copies() {
    bae_store::test_devices::on_device_runtime(async || {
        let temp = bae_util::test_files::TestFolder::new();
        let app_dir = AppDir::at(temp.path()).unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let (storage, replaced) = keys_replaced_elsewhere(&installation).await;
        let builder = || {
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let store = replaced.store;
        app_dir.save_active_library(store).unwrap();
        let (_sender, cancel) = watch::channel(false);
        let registering = RegisteringSeen::default();
        stop_once_recorded(
            &installation,
            &registering,
            restore_replacing_device(
                builder(),
                store,
                &replaced.current_code,
                Some(owner_key()),
                "Laptop",
                |status| registering.watch(status),
                |_| {},
                &cancel,
                &bae_diagnostics::Diagnostics::noop(),
            ),
        )
        .await;
        let counted = unsent_before_removal(
            builder(),
            store,
            |_| (),
            std::sync::Arc::new(coven::SystemClock),
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .expect_err("counting opens the library, which only finishing the restore allows");
        assert!(format!("{counted:?}").contains("ReplacementUnfinished"), "{counted:?}");

        // The store's files are on disk, and the restored copy with them.
        assert!(installation.store_dir(&store).files_exist());

        remove_unopenable_library(
            &app_dir,
            &installation,
            &bae_diagnostics::Diagnostics::noop(),
            store,
            &|_| (),
        )
        .await
        .unwrap();
        assert!(installation.stores().await.unwrap().is_empty());
        assert!(!installation.store_dir(&store).files_exist());
        assert!(!app_dir.has_registered_library(store));
        assert!(app_dir
            .discover_libraries(&installation, coven::task::HeardBugs::shared().as_ref())
            .await
            .unwrap()
            .libraries
            .is_empty());
        assert_eq!(app_dir.active_library_id().unwrap(), None);
        assert!(UnfinishedRemoval::find(
            &app_dir,
            &installation,
            &bae_diagnostics::Diagnostics::noop()
        )
        .await
        .unwrap()
        .is_none());
    });
}

/// A restore onto a new device that stopped after it recorded itself, as
/// when the app quits there, is listed as under way with its library's id,
/// and finishes from what coven kept, without the code. Nothing is listed
/// after.
#[test]
fn a_restore_onto_a_new_device_stopped_after_its_record_finishes_without_the_code() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (store, _, code) = connected_library(&installation, &storage, "Household").await;
        let phone_dir = bae_util::test_files::TestFolder::new();
        let phone =
            installation.another_device(AppDir::at(phone_dir.path()).unwrap().coven_app_dir());
        let builder = || {
            bae_store::test_devices::test_builder(&phone)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let (_sender, cancel) = watch::channel(false);
        stop_once(
            restore_from_code(
                builder(),
                &code,
                Some(owner_key()),
                "Phone",
                |_| {},
                &cancel,
                &bae_diagnostics::Diagnostics::noop(),
            ),
            || async {
                !unfinished_restores(&builder(), &bae_diagnostics::Diagnostics::noop())
                    .await
                    .unwrap()
                    .is_empty()
            },
        )
        .await;

        let [restore] = &unfinished_restores(&builder(), &bae_diagnostics::Diagnostics::noop())
            .await
            .unwrap()[..]
        else {
            panic!("one restore under way");
        };
        assert_eq!(restore.store_id, store);
        let restored = resume_restore(
            builder,
            restore,
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        assert_eq!(restored.store_id(), store);
        assert_eq!(restored.store_name().await.unwrap(), "Household");
        restored.close().await.unwrap();
        assert!(unfinished_restores(&builder(), &bae_diagnostics::Diagnostics::noop())
            .await
            .unwrap()
            .is_empty());
    });
}

/// A phone with a join waiting for one library and a restore of another
/// stopped after it recorded itself: as bae starts the join goes on, and a
/// look for a library finds that library's setup alone.
#[test]
fn the_unfinished_setup_is_a_join_first_and_of_the_named_library() {
    crate::test_libraries::on_app_runtime(async {
        let household = crate::test_libraries::Household::new().await;
        let joined = household.owner.store_id();
        let invite = household.invite("guest-key").await;
        let phone_dir = bae_util::test_files::TestFolder::new();
        let phone = crate::test_libraries::installation_in(&phone_dir);
        let (waiting, mut waits) = watch::channel(false);
        let control = JoinControl::checking_often();
        let diagnostics = bae_diagnostics::Diagnostics::noop();
        let joining = join_with_invite(
            || household.device(&phone),
            &invite.code,
            bae_store::EnteredName::parse("Rowan").unwrap(),
            "Phone",
            household.sources.clock().clone(),
            |status| {
                if matches!(
                    status,
                    BootstrapStatus::Coven(coven::BootstrapStatus::WaitingForApproval { .. })
                ) {
                    waiting.send_replace(true);
                }
            },
            &control,
            bae_own_computer::LocalNetwork::empty(bae_diagnostics::Diagnostics::noop()),
            &diagnostics,
        );
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            tokio::select! {
                result = joining => panic!("the join ended while waiting: {:?}", result.err()),
                changed = waits.wait_for(|waiting| *waiting) => drop(changed.unwrap()),
            }
        })
        .await
        .unwrap();

        let laptop_dir = bae_util::test_files::TestFolder::new();
        let laptop = crate::test_libraries::installation_in(&laptop_dir);
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (restored, _, code) = connected_library(&laptop, &storage, "Attic").await;
        let builder = || {
            bae_store::test_devices::test_builder(&phone)
                .storage_connector(std::sync::Arc::new(storage.for_device()))
        };
        let (_sender, cancel) = watch::channel(false);
        let registering = RegisteringSeen::default();
        stop_once(
            restore_from_code(
                builder(),
                &code,
                Some(owner_key()),
                "Phone",
                |status| registering.watch(status),
                &cancel,
                &diagnostics,
            ),
            || async {
                registering.seen()
                    && !unfinished_restores(&builder(), &diagnostics).await.unwrap().is_empty()
            },
        )
        .await;

        let look = |library| {
            let (builder, diagnostics) = (builder(), &diagnostics);
            async move {
                unfinished_setup(&builder, library, diagnostics).await.unwrap().map(|setup| {
                    match setup {
                        UnfinishedSetup::Join(join) => ("join", join.metadata.store_id),
                        UnfinishedSetup::Restore(restore) => ("restore", restore.store_id),
                    }
                })
            }
        };
        assert_eq!(look(None).await, Some(("join", joined)));
        assert_eq!(look(Some(joined)).await, Some(("join", joined)));
        assert_eq!(look(Some(restored)).await, Some(("restore", restored)));
        let another = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
        assert_eq!(look(Some(another)).await, None);
        household.owner.close().await.unwrap();
    });
}

/// A library restored onto a new device reads its history from storage under
/// the transfer limits a library starts at, which it opens under too.
#[test]
fn a_restore_onto_a_new_device_loads_at_a_new_librarys_transfer_limits() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (_, _, code) = connected_library(&installation, &storage, "Household").await;
        let phone_app_dir = AppDir::temporary().unwrap();
        let (_sender, cancel) = watch::channel(false);

        let phone = restore_from_code(
            bae_store::test_devices::test_builder(
                &installation.another_device(phone_app_dir.coven_app_dir()),
            )
            .storage_connector(std::sync::Arc::new(storage.for_device())),
            &code,
            Some(owner_key()),
            "Phone",
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        let default =
            std::num::NonZeroUsize::new(bae_app_dir::DEFAULT_CONCURRENT_TRANSFERS as usize);
        assert_eq!(
            phone.transfer_limits(),
            coven::TransferLimits { uploads: default.unwrap(), downloads: default.unwrap() }
        );
        phone.close().await.unwrap();
    });
}

/// The code a device shows, in the groups it shows it in, restores a library
/// as typed or pasted: the spaces drop before it decodes.
#[test]
fn a_restore_code_in_the_groups_it_is_shown_in_restores_the_library() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        let storage = std::sync::Arc::new(coven::MemoryStorage::builder().build().unwrap());
        let (store, _, code) = connected_library(&installation, &storage, "Household").await;
        let shown = bae_members::membership::grouped(&code);
        assert!(shown.contains(' '));
        assert!(matches!(
            crate::sync::decode_code_info(&shown, &[coven::CloudProvider::S3]).unwrap(),
            coven::CodeInfo::Restore(metadata) if metadata.store_id == store
        ));
        let phone_app_dir = AppDir::temporary().unwrap();
        let (_sender, cancel) = watch::channel(false);

        let phone = restore_from_code(
            bae_store::test_devices::test_builder(
                &installation.another_device(phone_app_dir.coven_app_dir()),
            )
            .storage_connector(std::sync::Arc::new(storage.for_device())),
            &shown,
            Some(owner_key()),
            "Phone",
            |_| {},
            &cancel,
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        assert_eq!(phone.store_id(), store);
        phone.close().await.unwrap();
    });
}

/// Resetting a connected library loads it from storage again, and tells its
/// caller how the load goes, as a restore does: its steps in the order they
/// run, through to the last slot applied. coven hands a caller slower than
/// the load its newest report, so a step that ends between two of the
/// caller's reads, such as reading a short history, may never reach it.
#[test]
fn a_reset_reports_loading_the_library_in_order_to_its_end() {
    bae_store::test_devices::on_device_runtime(async || {
        let app_dir = AppDir::temporary().unwrap();
        let installation = coven::Coven::in_memory(app_dir.coven_app_dir());
        // On the store's own clock: memory storage dates its objects 1970
        // unless told otherwise, and a sync pass before the close below would
        // find the history past its grace and take a snapshot of it.
        let storage = std::sync::Arc::new(
            coven::MemoryStorage::builder()
                .clock(std::sync::Arc::new(coven::SystemClock))
                .build()
                .unwrap(),
        );
        let (store, device, _) = connected_library(&installation, &storage, "Household").await;
        let statuses = std::sync::Mutex::new(Vec::new());

        let reset = reset_device(
            bae_store::test_devices::test_builder(&installation)
                .storage_connector(std::sync::Arc::new(storage.for_device())),
            store,
            "Replacement",
            |status| statuses.lock().unwrap().push(status),
            &bae_diagnostics::Diagnostics::noop(),
        )
        .await
        .unwrap();
        assert_ne!(reset.device_id(), device);
        reset.close().await.unwrap();
        let loading: Vec<coven::Progress<coven::LoadStep>> = statuses
            .into_inner()
            .unwrap()
            .into_iter()
            .filter_map(|status| match status {
                coven::BootstrapStatus::Loading(progress) => Some(progress),
                _ => None,
            })
            .collect();
        let order = |step: &coven::LoadStep| match step {
            coven::LoadStep::FindingKeys => 0,
            coven::LoadStep::Streaming(_) => 1,
            coven::LoadStep::Installing => 2,
            coven::LoadStep::InstallingSlots => 3,
            coven::LoadStep::Reading => 4,
            coven::LoadStep::Applying => 5,
        };
        assert!(
            loading.windows(2).all(|pair| order(&pair[0].step) <= order(&pair[1].step)),
            "{loading:?}"
        );
        // A library with no snapshot yet loads by applying its whole history,
        // and the report of the last slot applied always arrives.
        let last = loading.last().expect("the reset reports its load");
        assert_eq!(last.step, coven::LoadStep::Applying, "{loading:?}");
        assert_eq!(last.done, last.total, "{loading:?}");
    });
}
