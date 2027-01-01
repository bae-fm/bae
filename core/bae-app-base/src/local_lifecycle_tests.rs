use super::{
    finish_deletion, finish_removals, remove_unopenable_library, LibraryRemovalError,
    UnfinishedRemoval,
};
use bae_app_dir::{AppDir, SavedCode};
use bae_diagnostics::Diagnostics;
use bae_util::test_files::TestFolder;
use coven::Storage;
use std::sync::Arc;

struct Home {
    temp: TestFolder,
    app_dir: AppDir,
    installation: coven::Coven,
    /// Each library's storage: every S3 library has its bucket to itself.
    storages:
        std::sync::Mutex<std::collections::HashMap<coven::StoreId, Arc<coven::MemoryStorage>>>,
}

impl Home {
    fn new() -> Self {
        let temp = TestFolder::new();
        let app_dir = AppDir::under_home(temp.path()).unwrap();
        Self {
            temp,
            installation: coven::Coven::in_memory(app_dir.coven_app_dir()),
            app_dir,
            storages: std::sync::Mutex::new(std::collections::HashMap::new()),
        }
    }

    /// Remove `handle`'s library as `LibraryManager::remove_library` does: the
    /// store is deleted through the database, which discards what this device
    /// hasn't uploaded.
    async fn remove(&self, handle: &coven::CovenHandle) -> Result<(), LibraryRemovalError> {
        let store =
            bae_store::test_devices::store_under(handle.clone(), Arc::new(coven::SystemClock));
        super::remove_recorded(
            &self.app_dir,
            &self.installation,
            &Diagnostics::noop(),
            handle.store_id(),
            &|_| (),
            |count| async move { store.delete_store(move |p| count.hear(p)).await },
        )
        .await
    }

    /// A library with bae's own directory for it, as one this device has
    /// opened.
    async fn library(&self, name: &str) -> coven::CovenHandle {
        let storage = Arc::new(
            coven::MemoryStorage::builder().clock(Arc::new(coven::SystemClock)).build().unwrap(),
        );
        let handle = bae_store::test_devices::create_test_store(
            bae_store::test_devices::test_builder(&self.installation)
                .storage_connector(storage.clone()),
            crate::SCHEMA,
            name,
            "Test Device",
        )
        .await
        .unwrap();
        self.storages.lock().unwrap().insert(handle.store_id(), storage);
        self.app_dir.seed_registered_library(handle.store_id());
        handle
    }

    /// Give `handle`'s library storage, which saves the person's
    /// restore code, and wait for it to sync.
    async fn connect(&self, handle: &coven::CovenHandle) {
        handle
            .setup_s3_storage(
                self.storage(handle.store_id()).config(),
                "key".into(),
                coven::SecretText::new("secret".into()),
                &|_| (),
            )
            .await
            .unwrap();
        handle.test_sync_status().wait_for(|s| s.state == coven::SyncState::Synced).await;
    }

    /// The libraries whose saved restore codes this device offers, with the
    /// name each is offered under.
    async fn offered_codes(&self) -> Vec<(coven::StoreId, String)> {
        crate::saved_restore_codes(&self.installation, &bae_diagnostics::Diagnostics::noop())
            .await
            .unwrap()
            .into_iter()
            .map(|entry| match entry {
                coven::SavedRestoreEntry::Readable(code) => (code.store_id, code.name),
                coven::SavedRestoreEntry::Unreadable { store_id, reason } => {
                    panic!("{store_id}'s saved code is unreadable: {reason:?}")
                }
            })
            .collect()
    }

    /// The libraries that have a saved restore code, on this device or not.
    async fn saved_codes(&self) -> Vec<coven::StoreId> {
        let saved = self.installation.saved_restore_codes().await.unwrap();
        saved.iter().map(coven::SavedRestoreEntry::store_id).collect()
    }

    /// Have `id`'s library look like one that this computer keeps and whose
    /// settings can't be read.
    fn keep_unreadable(&self, id: coven::StoreId) {
        self.temp.write(self.app_dir.serving_preferences(&id.to_string()), "{}");
        self.installation.store_dir(&id).damage_storage_settings();
    }

    /// The storage `id`'s library was created with.
    fn storage(&self, id: coven::StoreId) -> Arc<coven::MemoryStorage> {
        self.storages.lock().unwrap()[&id].clone()
    }

    /// The directory bae made for the library `id`. Only the test of a
    /// directory bae can't delete reads it, and that test runs only on Unix.
    #[cfg(unix)]
    fn directory(&self, id: coven::StoreId) -> std::path::PathBuf {
        self.app_dir.registered_library(&id.to_string())
    }

    fn point_at(&self, id: coven::StoreId) {
        self.app_dir.save_active_library(id).unwrap();
    }

    /// Whether the library's directory holds its cache folder.
    fn has_cache(&self, id: coven::StoreId) -> bool {
        self.app_dir
            .registered_library_entries(id)
            .is_some_and(|names| names.iter().any(|name| name == "cache"))
    }

    fn pointer(&self) -> Option<String> {
        self.app_dir.active_library_id().unwrap()
    }

    /// The unfinished removal the app finds when it next lists its libraries.
    async fn found(&self) -> UnfinishedRemoval {
        UnfinishedRemoval::find(&self.app_dir, &self.installation, &Diagnostics::noop())
            .await
            .unwrap()
            .expect("a removal is unfinished")
    }

    /// What the person is shown when the app next lists its libraries, and
    /// whether it has files to finish deleting.
    async fn unfinished(&self) -> Option<(String, bool)> {
        UnfinishedRemoval::find(&self.app_dir, &self.installation, &Diagnostics::noop())
            .await
            .unwrap()
            .map(|removal| (removal.to_string(), removal.files_remain()))
    }

    /// Run a removal and stop it, as the app quitting would, once `delete`
    /// (standing in for coven's delete) has run: everything before it is done,
    /// nothing after it.
    async fn stop_removal_after(
        &self,
        id: coven::StoreId,
        delete: impl std::future::Future<Output = Result<(), coven::StoreDeletionError>>,
    ) {
        let reached = tokio::sync::Notify::new();
        let diagnostics = Diagnostics::noop();
        let removal = super::remove_recorded(
            &self.app_dir,
            &self.installation,
            &diagnostics,
            id,
            &|_| (),
            |_| async {
                delete.await?;
                reached.notify_one();
                std::future::pending().await
            },
        );
        tokio::select! {
            result = removal => panic!("the removal was to stop partway: {result:?}"),
            () = reached.notified() => {}
        }
    }

    async fn stores(&self) -> usize {
        self.installation.stores().await.unwrap().len()
    }
}

/// A file bae couldn't delete can be deleted once its cause is gone, so the
/// failure's class offers Retry.
fn assert_retry_answers_a_failed_deletion(category: bae_diagnostics::UiErrorCategory) {
    assert_eq!(category, bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::File));
    assert!(category.retry_can_help());
}

/// A removal tells of leaving, then of one count of files that ends with all
/// of them deleted, and the count's total.
fn assert_leaves_then_deletes(steps: &[crate::ClosingStep]) -> u64 {
    let [crate::ClosingStep::LeavingLibrary, deleting @ ..] = steps else {
        panic!("the removal did not start by leaving: {steps:?}");
    };
    let counts: Vec<(u64, u64)> = deleting
        .iter()
        .map(|step| match step {
            crate::ClosingStep::DeletingFiles { done, total } => (*done, *total),
            other => panic!("{other:?} came after the deletion started"),
        })
        .collect();
    let total = counts.first().expect("the removal deletes files").1;
    assert!(counts.iter().all(|(_, of)| *of == total), "{counts:?}");
    assert!(counts.is_sorted_by_key(|(done, _)| *done), "{counts:?}");
    assert_eq!(counts.last(), Some(&(total, total)), "{counts:?}");
    total
}

/// The share of files deleted counts coven's directory and bae's together,
/// both before the first file is deleted.
#[tokio::test]
async fn one_share_covers_both_directories() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    for name in ["one", "two", "three"] {
        home.temp.write(home.app_dir.registered_library(&id.to_string()).join(name), name);
    }
    let own = home.app_dir.library_files(id).unwrap().len() as u64;
    let covens = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let steps = std::sync::Mutex::new(Vec::new());
    super::remove_recorded(
        &home.app_dir,
        &home.installation,
        &Diagnostics::noop(),
        id,
        &|step| steps.lock().unwrap().push(step),
        |count| {
            let covens = covens.clone();
            let handle = handle.clone();
            async move {
                handle
                    .delete_store(coven::IfUnsent::Refuse, move |progress| {
                        covens.store(progress.total, std::sync::atomic::Ordering::Relaxed);
                        count.hear(progress);
                    })
                    .await
            }
        },
    )
    .await
    .unwrap();
    let covens = covens.load(std::sync::atomic::Ordering::Relaxed);
    assert!(covens > 0, "coven deletes the store's files");
    assert!(own >= 3, "bae deletes the files planted in its directory");
    assert_eq!(assert_leaves_then_deletes(&steps.lock().unwrap()), covens + own);
}

#[tokio::test]
async fn removing_an_inactive_library_preserves_the_active_pointer() {
    let home = Home::new();
    let active = home.library("Active").await;
    let removed = home.library("Removed").await;
    home.point_at(active.store_id());
    let id = removed.store_id();
    home.remove(&removed).await.unwrap();
    assert_eq!(home.stores().await, 1);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), Some(active.store_id().to_string()));
    assert!(home.app_dir.has_registered_library(active.store_id()));
    assert_eq!(home.unfinished().await, None);
}

#[tokio::test]
async fn removing_the_active_library_clears_its_pointer() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    home.remove(&handle).await.unwrap();
    assert_eq!(home.stores().await, 0);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), None);
    assert_eq!(home.unfinished().await, None);
}

/// Closing the store fails once this device has left the library: coven
/// discarding the store finishes the deletion, and the removal goes on to
/// delete bae's files, the pointer and the record.
#[tokio::test]
async fn a_close_failing_after_leaving_is_finished_by_discarding_the_store() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    super::remove_recorded(
        &home.app_dir,
        &home.installation,
        &Diagnostics::noop(),
        id,
        &|_| (),
        |_| async {
            handle.close().await.unwrap();
            Err(coven::StoreDeletionError::Closing(coven::SyncError::NoStorage))
        },
    )
    .await
    .unwrap();
    assert_eq!(home.stores().await, 0);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_removal_record(id));
}

/// Closing the store fails once this device has left the library, and
/// discarding it is refused while its store is still open: the removal fails
/// saying so, with the library's files still on this device, its pointer
/// kept and no removal recorded.
#[tokio::test]
async fn a_close_failing_after_leaving_whose_discard_fails_keeps_the_files_and_says_so() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    let error = super::remove_recorded(
        &home.app_dir,
        &home.installation,
        &Diagnostics::noop(),
        id,
        &|_| (),
        |_| async { Err(coven::StoreDeletionError::Closing(coven::SyncError::NoStorage)) },
    )
    .await
    .expect_err("the store is still open");
    assert!(
        matches!(
            &error,
            LibraryRemovalError::Closing { discard, .. }
                if matches!(**discard, coven::StoreDeletionError::Lock(_))
        ),
        "{error}"
    );
    assert!(error.to_string().contains("files are still on this device"), "{error}");
    assert_eq!(home.stores().await, 1);
    assert!(home.has_cache(id));
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(!home.app_dir.has_removal_record(id));
    handle.close().await.unwrap();
}

/// A removal coven refuses changes nothing of bae's; the same request
/// finishes once storage is back.
#[tokio::test]
async fn offline_removal_keeps_the_store_preferences_and_active_pointer() {
    let home = Home::new();
    let handle = home.library("Library").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    home.point_at(id);
    home.storage(id).set_online(false);
    let error = home.remove(&handle).await.expect_err("leaving needs reachable storage");
    assert!(matches!(error, LibraryRemovalError::Store(_)), "{error}");
    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::Network)
    );
    assert_eq!(handle.store_name().await.unwrap(), "Library");
    assert!(home.has_cache(id));
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
    home.storage(id).set_online(true);
    home.remove(&handle).await.unwrap();
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.unfinished().await, None);
}

/// The restore code saved for a library is the person's, not this device's:
/// removing the library from this device keeps it, and once the library is
/// gone from here this device offers restoring it again.
#[tokio::test]
async fn removing_a_library_keeps_its_saved_restore_code_to_offer_again() {
    let home = Home::new();
    let handle = home.library("Library").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    assert_eq!(home.offered_codes().await, Vec::new());
    home.remove(&handle).await.unwrap();
    assert_eq!(home.offered_codes().await, vec![(id, "Library".to_string())]);
}

/// Forgetting a saved restore code deletes it from the person's keychain, so
/// no device offers it, and a second forget finds nothing to delete and
/// succeeds.
#[tokio::test]
async fn a_forgotten_restore_code_is_no_longer_offered() {
    let home = Home::new();
    let kept = home.library("Kept").await;
    home.connect(&kept).await;
    let forgotten = home.library("Forgotten").await;
    home.connect(&forgotten).await;
    let (kept_id, forgotten_id) = (kept.store_id(), forgotten.store_id());
    home.remove(&kept).await.unwrap();
    home.remove(&forgotten).await.unwrap();
    let mut offered = home.offered_codes().await;
    offered.sort_by(|a, b| a.1.cmp(&b.1));
    assert_eq!(
        offered,
        vec![(forgotten_id, "Forgotten".to_string()), (kept_id, "Kept".to_string()),]
    );

    home.installation.forget_saved_restore_code(forgotten_id).await.unwrap();
    assert_eq!(home.offered_codes().await, vec![(kept_id, "Kept".to_string())]);
    home.installation.forget_saved_restore_code(forgotten_id).await.unwrap();
    assert_eq!(home.offered_codes().await, vec![(kept_id, "Kept".to_string())]);
}

#[tokio::test]
async fn a_removal_that_cannot_be_recorded_removes_nothing() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    home.app_dir.block_removal_records();
    let error = home.remove(&handle).await.unwrap_err();
    assert!(matches!(error, LibraryRemovalError::Record(_)), "{error}");
    assert_eq!(handle.store_name().await.unwrap(), "Library");
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(home.app_dir.has_registered_library(id));
}

/// The app stops after recording the removal, before coven deletes the store:
/// the library is still here, the person is told the removal didn't finish,
/// and the record is cleared so it's reported once.
#[tokio::test]
async fn a_removal_stopped_before_the_delete_reports_the_library_still_here() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    home.stop_removal_after(id, async { Ok(()) }).await;
    assert!(home.app_dir.has_removal_record(id));

    let (shown, files_remain) = home.unfinished().await.unwrap();
    assert!(shown.contains("still on this device"), "{shown}");
    assert!(shown.contains(&id.to_string()), "{shown}");
    assert!(!files_remain);
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
    assert_eq!(home.stores().await, 1);
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(home.app_dir.has_registered_library(id));

    home.remove(&handle).await.unwrap();
    assert_eq!(home.stores().await, 0);
    assert!(!home.app_dir.has_registered_library(id));
}

/// The app stops right after coven deletes the store: the record finds the
/// removal again, and finishing it deletes bae's files and then the record.
#[tokio::test]
async fn a_removal_stopped_after_the_store_was_deleted_is_found_again() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    home.stop_removal_after(id, handle.delete_store(coven::IfUnsent::Refuse, |_| ())).await;
    drop(handle);

    let (shown, files_remain) = home.unfinished().await.unwrap();
    assert!(shown.contains(&id.to_string()), "{shown}");
    assert!(files_remain);
    assert!(home.app_dir.has_removal_record(id));
    let finished = std::sync::Mutex::new(Vec::new());
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|done, total| {
        finished.lock().unwrap().push((done, total))
    })
    .await
    .unwrap();
    assert_eq!(
        finished.into_inner().unwrap(),
        [(0, 1), (1, 1)],
        "finishing counts the one removal it finishes"
    );
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_registered_library(id));
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
}

/// The pointer can't be read: the store is gone, the record keeps the removal
/// listed, and a retry finishes it once the cause is fixed.
#[tokio::test]
async fn a_pointer_that_cannot_be_cleared_leaves_the_removal_to_retry() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.app_dir.block_active_library_pointer();
    let error = home.remove(&handle).await.unwrap_err();
    assert!(matches!(error, LibraryRemovalError::Unfinished(_)), "{error}");
    assert!(error.to_string().contains("store was removed"), "{error}");
    assert_retry_answers_a_failed_deletion(error.category());
    assert_eq!(home.stores().await, 0);
    assert!(home.app_dir.has_registered_library(id));
    assert!(home.app_dir.has_removal_record(id));
    assert!(home.unfinished().await.unwrap().1);
    assert_retry_answers_a_failed_deletion(home.found().await.category());

    let again =
        finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
            .await
            .unwrap_err();
    assert_retry_answers_a_failed_deletion(again.category());
    home.app_dir.unblock_active_library_pointer();
    home.point_at(id);
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_registered_library(id));
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
}

/// The directory can't be deleted: the pointer is already cleared, the record
/// keeps the removal listed, and a retry deletes the directory and record.
#[cfg(unix)]
#[tokio::test]
async fn a_directory_that_cannot_be_deleted_leaves_the_removal_to_retry() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    home.app_dir.set_libraries_writable(false);
    let error = home.remove(&handle).await.unwrap_err();
    assert!(matches!(error, LibraryRemovalError::Unfinished(_)), "{error}");
    assert!(error.to_string().contains(&home.directory(id).display().to_string()), "{error}");
    assert_retry_answers_a_failed_deletion(error.category());
    assert_eq!(home.stores().await, 0);
    assert_eq!(home.pointer(), None);
    assert!(home.app_dir.has_registered_library(id));
    assert!(home.unfinished().await.unwrap().1);

    home.app_dir.set_libraries_writable(true);
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
    assert!(!home.app_dir.has_registered_library(id));
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
}

/// bae files for a store coven doesn't list, with no removal record (a store
/// hidden from the list, or files left some other way), are never reported
/// or deleted by removal code.
#[tokio::test]
async fn files_without_a_removal_record_are_left_alone() {
    let home = Home::new();
    let kept = home.library("Kept").await;
    let hidden = coven::StoreId(coven::IdSource::new_id(&coven::UuidIds));
    home.app_dir.seed_registered_library(hidden);
    home.point_at(hidden);
    let removed = home.library("Removed").await;
    home.stop_removal_after(
        removed.store_id(),
        removed.delete_store(coven::IfUnsent::Refuse, |_| ()),
    )
    .await;

    let (shown, _) = home.unfinished().await.unwrap();
    assert!(shown.contains(&removed.store_id().to_string()), "{shown}");
    assert!(!shown.contains(&hidden.to_string()), "{shown}");
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
    assert!(!home.app_dir.has_registered_library(removed.store_id()));
    assert!(home.app_dir.has_registered_library(hidden));
    assert_eq!(home.pointer(), Some(hidden.to_string()));
    assert!(home.app_dir.has_registered_library(kept.store_id()));
    assert_eq!(home.unfinished().await, None);
}

/// A lookup started while a removal waits on coven's delete waits for the
/// removal and sees it finished, rather than reading its record mid-way.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lookup_during_a_removal_waits_for_it() {
    let home = Arc::new(Home::new());
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    let deleting = Arc::new(tokio::sync::Notify::new());
    let delete_may_finish = Arc::new(tokio::sync::Notify::new());

    let removal = bae_util::test_spawn::task({
        let home = home.clone();
        let deleting = deleting.clone();
        let delete_may_finish = delete_may_finish.clone();
        async move {
            super::remove_recorded(
                &home.app_dir,
                &home.installation,
                &Diagnostics::noop(),
                id,
                &|_| (),
                |_| async {
                    deleting.notify_one();
                    delete_may_finish.notified().await;
                    handle.delete_store(coven::IfUnsent::Refuse, |_| ()).await
                },
            )
            .await
        }
    });
    deleting.notified().await;
    assert!(home.app_dir.has_removal_record(id));

    let waiting = home.app_dir.when_removal_lock_waits();
    let lookup = bae_util::test_spawn::task({
        let home = home.clone();
        async move { home.unfinished().await }
    });
    // The lookup found the removal holding the lock and waits on it, which
    // only the removal letting go ends.
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, waiting)
        .await
        .expect("the lookup reaches the removal's lock")
        .unwrap();
    assert!(!lookup.is_finished(), "the lookup waits for the removal");

    delete_may_finish.notify_one();
    removal.await.unwrap().unwrap();
    assert_eq!(lookup.await.unwrap(), None);
    assert_eq!(home.stores().await, 0);
    assert!(!home.app_dir.has_removal_record(id));
    assert!(!home.app_dir.has_registered_library(id));
}

/// What removing a library that isn't open would lose is read by opening its
/// store briefly; the store is closed again, so it opens normally afterwards.
#[tokio::test]
async fn unsent_work_of_a_closed_library_leaves_it_closed() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    handle.close().await.unwrap();
    drop(handle);

    let before = super::before_removal(
        bae_store::test_devices::test_builder(&home.installation),
        id,
        |_| (),
        std::sync::Arc::new(coven::SystemClock),
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .unwrap();
    assert_eq!(
        before,
        super::BeforeRemoval {
            unsent: coven::UnsentWork { writes: 0, files: 0 },
            computer_away: None
        }
    );
    let reopened = bae_store::configure_store(
        bae_store::test_devices::test_builder(&home.installation),
        crate::SCHEMA,
    )
    .open(id, |_| ())
    .await
    .unwrap();
    assert_eq!(reopened.store_name().await.unwrap(), "Library");
}

/// A library whose settings can't be read doesn't open, so what it hasn't
/// sent can't be counted. It is removed without opening: its store, its
/// directory and the pointer naming it are gone, and the library beside it
/// stays.
#[tokio::test]
async fn a_library_whose_settings_cant_be_read_is_removed_without_opening() {
    let home = Home::new();
    let kept = home.library("Kept").await;
    let handle = home.library("Unreadable").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    handle.close().await.unwrap();
    drop(handle);
    home.point_at(id);
    home.installation.store_dir(&id).damage_storage_settings();
    let listed = home
        .app_dir
        .discover_libraries(&home.installation, coven::task::HeardBugs::shared().as_ref())
        .await
        .unwrap()
        .libraries;
    assert!(
        listed.iter().any(|library| library.id == id.to_string()
            && matches!(library.state, bae_app_dir::LibraryState::Unreadable(_))),
        "{listed:?}"
    );
    super::before_removal(
        bae_store::test_devices::test_builder(&home.installation),
        id,
        |_| (),
        std::sync::Arc::new(coven::SystemClock),
        &bae_diagnostics::Diagnostics::noop(),
    )
    .await
    .expect_err("counting opens the library, and its settings can't be read");

    let steps = std::sync::Mutex::new(Vec::new());
    remove_unopenable_library(
        &home.app_dir,
        &home.installation,
        &Diagnostics::noop(),
        id,
        &|step| steps.lock().unwrap().push(step),
    )
    .await
    .unwrap();
    assert_leaves_then_deletes(&steps.lock().unwrap());
    assert_eq!(home.stores().await, 1);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
    assert_eq!(kept.store_name().await.unwrap(), "Kept");
    assert!(home.app_dir.has_registered_library(kept.store_id()));
}

/// A library that this computer keeps takes its storage with it, so its saved
/// restore code goes too, also when the library can't open. Another library's
/// code stays.
#[tokio::test]
async fn deleting_an_unopenable_kept_library_deletes_its_saved_code() {
    let home = Home::new();
    let other = home.library("Other").await;
    home.connect(&other).await;
    let handle = home.library("Kept here").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    handle.close().await.unwrap();
    drop(handle);
    home.keep_unreadable(id);
    remove_unopenable_library(&home.app_dir, &home.installation, &Diagnostics::noop(), id, &|_| ())
        .await
        .unwrap();
    assert_eq!(home.saved_codes().await, [other.store_id()]);
}

/// A removal that stopped before coven deleted the store leaves the library on
/// this device, with its storage, so its saved restore code stays.
#[tokio::test]
async fn a_delete_stopped_before_the_store_went_keeps_the_saved_code() {
    let home = Home::new();
    let handle = home.library("Library").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    home.app_dir.record_removal(id, SavedCode::Goes).unwrap();
    finish_removals(&home.app_dir, &home.installation, &Diagnostics::noop(), &|_, _| ())
        .await
        .unwrap();
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.saved_codes().await, [id]);
}

/// coven refusing the delete, here because the library is open, removes
/// nothing and leaves no record to report.
#[tokio::test]
async fn an_unopenable_removal_coven_refuses_removes_nothing() {
    let home = Home::new();
    let handle = home.library("Library").await;
    let id = handle.store_id();
    home.point_at(id);
    let error = remove_unopenable_library(
        &home.app_dir,
        &home.installation,
        &Diagnostics::noop(),
        id,
        &|_| (),
    )
    .await
    .expect_err("an open library holds its lock");
    assert!(matches!(error, LibraryRemovalError::Store(_)), "{error}");
    assert_eq!(handle.store_name().await.unwrap(), "Library");
    assert!(home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
}

/// Storage refuses the answer to this device's leaving after it stored it,
/// so the removal stops once the leaving is under way: coven lists the
/// library as being removed and refuses to open it. Finishing the removal
/// publishes the leaving, deletes the store, then bae's files, pointer and
/// record, as any removal does.
#[tokio::test]
async fn a_removal_stopped_after_leaving_is_listed_and_finished() {
    let home = Home::new();
    let handle = home.library("Library").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    home.point_at(id);
    handle.stop_sync().await.unwrap();
    let storage = home.storage(id);
    storage.set_faults(coven::Faults { refuse_after_storing: 1, ..coven::Faults::none() }).await;
    let error = home.remove(&handle).await.expect_err("storage refused the leaving's answer");
    storage.set_faults(coven::Faults::none()).await;
    assert!(
        matches!(
            &error,
            LibraryRemovalError::Store(store)
                if matches!(**store, coven::StoreDeletionError::Unfinished(_))
        ),
        "{error}"
    );
    drop(handle);
    let listed = home
        .app_dir
        .discover_libraries(&home.installation, coven::task::HeardBugs::shared().as_ref())
        .await
        .unwrap()
        .libraries;
    assert!(
        matches!(
            listed.as_slice(),
            [library] if library.id == id.to_string()
                && matches!(library.state, bae_app_dir::LibraryState::DeletionUnfinished)
        ),
        "{listed:?}"
    );
    let opened = bae_store::configure_store(
        bae_store::test_devices::test_builder(&home.installation),
        crate::SCHEMA,
    )
    .open(id, |_| ())
    .await;
    assert!(
        matches!(
            opened,
            Err(coven::CovenError::Lock(coven::StoreLockError::DeletionUnfinished(store)))
                if store == id
        ),
        "{:?}",
        opened.map(drop)
    );

    let steps = std::sync::Mutex::new(Vec::new());
    finish_deletion(
        &home.app_dir,
        &home.installation,
        bae_store::test_devices::test_builder(&home.installation).storage_connector(storage),
        &Diagnostics::noop(),
        id,
        &|step| steps.lock().unwrap().push(step),
    )
    .await
    .unwrap();
    assert_leaves_then_deletes(&steps.lock().unwrap());
    assert_eq!(home.stores().await, 0);
    assert!(!home.app_dir.has_registered_library(id));
    assert_eq!(home.pointer(), None);
    assert!(!home.app_dir.has_removal_record(id));
    assert_eq!(home.unfinished().await, None);
}

/// This device holds no credentials for the library's storage, so it can't
/// tell the library's other devices it left: the removal is refused as a
/// sign-in to do first, and nothing changes.
#[tokio::test]
async fn removing_a_signed_out_library_asks_for_the_sign_in() {
    let home = Home::new();
    let handle = home.library("Library").await;
    home.connect(&handle).await;
    let id = handle.store_id();
    home.point_at(id);
    handle.close().await.unwrap();
    home.installation.lose_storage_credentials(id).unwrap();
    let reopened = bae_store::configure_store(
        bae_store::test_devices::test_builder(&home.installation),
        crate::SCHEMA,
    )
    .open(id, |_| ())
    .await
    .unwrap();
    let error = home.remove(&reopened).await.expect_err("no credentials to publish the leaving");
    assert!(
        matches!(
            &error,
            LibraryRemovalError::Store(store)
                if matches!(**store, coven::StoreDeletionError::SignInRequired(coven::CloudProvider::S3))
        ),
        "{error}"
    );
    assert_eq!(error.category(), bae_diagnostics::UiErrorCategory::DeletionSignInRequired);
    assert_eq!(reopened.store_name().await.unwrap(), "Library");
    assert!(home.has_cache(id));
    assert_eq!(home.pointer(), Some(id.to_string()));
    assert!(!home.app_dir.has_removal_record(id));
    reopened.close().await.unwrap();
}
