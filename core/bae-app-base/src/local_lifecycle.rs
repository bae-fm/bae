//! Removing a library from this device. bae first counts the files it keeps
//! for the library and records the removal in its own app directory; coven
//! then deletes the store; bae deletes the saved restore code of a library
//! that this computer keeps, whose storage went with the store; bae clears the
//! active-library pointer if it names the library, deletes the library's
//! directory of preferences and caches, and deletes the record last. bae and
//! coven can't commit together, so the record is what says a removal started:
//! a removal that stops partway is found from its record, never from bae
//! files that coven's store list lacks, and finished with
//! [`finish_removals`]. Every step succeeds when already done. A removal,
//! a lookup and finishing each hold the removal lock for their whole run, so
//! a lookup never sees a removal that is still waiting on coven.

use crate::LibraryError;
use bae_app_dir::{AppDir, AppDirError, RemovalLock, SavedCode};
use bae_diagnostics::Diagnostics;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tracing::warn;

#[derive(Debug, thiserror::Error)]
pub enum LibraryRemovalError {
    /// The library's services did not stop, so nothing was removed.
    #[error("the library's services didn't stop, so nothing was removed: {0}")]
    Stop(#[source] LibraryError),
    /// Listing the library's files here, to count them, failed, so nothing
    /// was removed.
    #[error("couldn't count the library's files, so nothing was removed: {0}")]
    Count(#[source] LibraryError),
    /// Recording the removal failed, so nothing was removed.
    #[error("couldn't record the removal, so nothing was removed: {0}")]
    Record(#[source] LibraryError),
    /// coven didn't delete the store; bae's files for it are untouched. When
    /// Windows refused because files in the store's directory are open, coven's
    /// error names them.
    #[error(transparent)]
    Store(Box<coven::StoreDeletionError>),
    /// This device left the library, but closing its store failed and
    /// discarding the closed store then failed too: the library's files are
    /// still on this device.
    #[error(
        "this device left the library, but closing its store failed ({closing}) and discarding it failed, so its files are still on this device: {discard}"
    )]
    Closing {
        closing: Box<coven::SyncError>,
        #[source]
        discard: Box<coven::StoreDeletionError>,
    },
    /// coven took the store off this device's list, and then could not delete
    /// all of its files, such as the storage of a library that this computer
    /// keeps. The record keeps it an [`UnfinishedRemoval`] until
    /// [`finish_removals`] completes it.
    #[error("the library was removed, but deleting its files failed: {0}")]
    Deleting(#[source] Box<coven::StoreDeletionError>),
    /// coven deleted the store, but deleting its saved restore code, bae's
    /// files for it or its record failed. The record keeps it an [`UnfinishedRemoval`] until
    /// [`finish_removals`] completes it.
    #[error("the store was removed, but deleting the rest of the library failed: {0}")]
    Unfinished(#[source] LibraryError),
}

impl TypedError for LibraryRemovalError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            LibraryRemovalError { Stop, Count, Record, Store, Closing, Deleting, Unfinished }
        ));
        match self {
            Self::Stop(error)
            | Self::Count(error)
            | Self::Record(error)
            | Self::Unfinished(error) => error.record(fields),
            Self::Store(error) | Self::Deleting(error) => fields.cause(error.as_ref()),
            Self::Closing { discard, .. } => fields.cause(discard.as_ref()),
        }
    }
}

impl LibraryRemovalError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Store(error) | Self::Closing { discard: error, .. } | Self::Deleting(error) => {
                bae_diagnostics::deletion_category(error)
            }
            Self::Stop(source)
            | Self::Count(source)
            | Self::Record(source)
            | Self::Unfinished(source) => source.category(),
        }
    }
}

/// Removals recorded on this device that never finished, as their records
/// and coven's store list show them.
#[derive(Debug)]
pub struct UnfinishedRemoval {
    /// coven deleted these stores; bae's files for them may remain, and
    /// [`finish_removals`] deletes them.
    files_remain: Vec<coven::StoreId>,
    /// These removals stopped before coven deleted the store: the libraries
    /// are still on this device, and their records are already cleared.
    not_removed: Vec<coven::StoreId>,
}

impl std::fmt::Display for UnfinishedRemoval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ids = |ids: &[coven::StoreId]| {
            ids.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
        };
        let mut parts = Vec::new();
        if !self.files_remain.is_empty() {
            parts.push(format!(
                "this device still has files for removed libraries: {}",
                ids(&self.files_remain)
            ));
        }
        if !self.not_removed.is_empty() {
            parts.push(format!(
                "removing these libraries stopped before they were deleted, so they are still on this device: {}",
                ids(&self.not_removed)
            ));
        }
        f.write_str(&parts.join("; "))
    }
}

impl UnfinishedRemoval {
    /// The recorded removals that never finished. A record whose store coven
    /// still lists is a removal that stopped before the delete: it is cleared
    /// here and reported, and the library can be removed again.
    pub async fn find(
        app_dir: &AppDir,
        coven: &coven::Coven,
        diagnostics: &Diagnostics,
    ) -> Result<Option<Self>, LibraryError> {
        let _lock = lock_removals(app_dir, diagnostics).await?;
        let records = removal_records(app_dir, diagnostics).await?;
        if records.is_empty() {
            return Ok(None);
        }
        let listed = listed_stores(coven, diagnostics).await?;
        let (not_removed, files_remain): (Vec<_>, Vec<_>) =
            records.into_keys().partition(|id| listed.contains(id));
        for &id in &not_removed {
            delete_record(app_dir, diagnostics, id).await?;
        }
        Ok(Some(Self { files_remain, not_removed }))
    }

    /// Whether [`finish_removals`] has files left to delete.
    pub fn files_remain(&self) -> bool {
        !self.files_remain.is_empty()
    }

    /// Files that remain are a deletion to run again; a removal that stopped
    /// before the delete leaves nothing to run.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        if self.files_remain() {
            C::Storage(coven::StorageFailure::File)
        } else {
            C::Config
        }
    }
}

/// Complete every recorded removal: for a store coven no longer lists, whose
/// own deletion the listing finishes, delete its saved restore code where the
/// record says so, bae's files for it, then its record; for one coven still lists, only the
/// record, since the delete never happened. `finished` hears how many of the
/// recorded removals are done of how many there are, when there are any: none
/// of them once they are read, then each as it finishes.
pub async fn finish_removals(
    app_dir: &AppDir,
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
    finished: &(dyn Fn(u64, u64) + Send + Sync),
) -> Result<(), LibraryError> {
    let _lock = lock_removals(app_dir, diagnostics).await?;
    let records = removal_records(app_dir, diagnostics).await?;
    if records.is_empty() {
        return Ok(());
    }
    let total = records.len() as u64;
    finished(0, total);
    let listed = listed_stores(coven, diagnostics).await?;
    for (done, (id, code)) in (1..).zip(records) {
        if !listed.contains(&id) {
            delete_saved_code(coven, diagnostics, id, code).await?;
            delete_library_directory(app_dir, diagnostics, id).await?;
        }
        delete_record(app_dir, diagnostics, id).await?;
        finished(done, total);
    }
    Ok(())
}

/// Remove a library that can't open, its settings unreadable or a reset or
/// restore of its copy unfinished, without opening it: coven deletes this
/// device's keychain entries for it and its directory, and bae's files and
/// the record follow as in any removal. Whatever this device hadn't sent is
/// lost uncounted, since counting needs the library open, and this device
/// stays among the library's members, since leaving needs it open too.
/// For a reset or restore that stopped after its swap, coven deletes both
/// copies, the one it loaded and the one it replaced. `steps` hears leaving
/// as it starts, then the files as they are deleted.
pub async fn remove_unopenable_library(
    app_dir: &AppDir,
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    steps: &(dyn Fn(super::ClosingStep) + Send + Sync),
) -> Result<(), LibraryRemovalError> {
    let directory = coven.store_dir(&store_id);
    remove_recorded(app_dir, coven, diagnostics, store_id, steps, |count| {
        coven.discard_store(&directory, move |progress| count.hear(progress))
    })
    .await
}

/// Finish removing a library whose removal stopped partway, which coven
/// lists as being deleted and refuses to open: coven opens it and goes on as
/// the removal would, publishing this device's leaving if it hadn't, and
/// bae's files and the record follow as in any removal. `builder` carries
/// the sign-in a provider asks for. When the computer that keeps the library
/// does not answer, this device leaves without telling it. `steps` hears leaving as it starts, then
/// the files as they are deleted.
pub async fn finish_deletion(
    app_dir: &AppDir,
    coven: &coven::Coven,
    builder: coven::CovenBuilder,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    steps: &(dyn Fn(super::ClosingStep) + Send + Sync),
) -> Result<(), LibraryRemovalError> {
    remove_recorded(app_dir, coven, diagnostics, store_id, steps, |count| async move {
        let left = bae_store::configure_store(builder, crate::SCHEMA)
            .resume_deletion(store_id, |progress| count.hear(progress))
            .await;
        match left {
            Err(error) if keeping_computer_gone(&error) => {
                warn!("leaving without telling the computer that keeps the library: {error}");
                coven
                    .discard_store(&coven.store_dir(&store_id), |progress| count.hear(progress))
                    .await
            }
            left => left,
        }
    })
    .await
}

/// Whether this device could not tell the computer that keeps the library that
/// it leaves, because the computer does not answer. It may be gone for good, so
/// the removal goes on without it. A computer that answers with a refusal is
/// there to be told, so that failure reaches the person.
pub(crate) fn keeping_computer_gone(error: &coven::StoreDeletionError) -> bool {
    matches!(
        bae_diagnostics::deletion_category(error),
        bae_diagnostics::UiErrorCategory::Storage(coven::StorageFailure::ComputerNotReached)
    )
}

/// What the person should know before removing a library from this device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeforeRemoval {
    /// What the removal would lose.
    pub unsent: coven::UnsentWork,
    /// The name of the computer that keeps the library, when it last did not
    /// answer: the removal then goes on without telling it.
    pub computer_away: Option<String>,
}

/// What the person should know before removing a library that isn't open, read
/// by opening its store for the read alone. The open reports its steps to
/// `on_open_progress`, as any open does, and sync does not start, so whether
/// the computer answers is what the last pass found.
///
/// The open, and the store's calls, report a bug they carry back to
/// `diagnostics`.
pub async fn before_removal(
    builder: coven::CovenBuilder,
    store: coven::StoreId,
    on_open_progress: impl Fn(coven::Progress<coven::OpenStep>),
    clock: coven::ClockRef,
    diagnostics: &Diagnostics,
) -> Result<BeforeRemoval, LibraryError> {
    let handle = bae_store::configure_store(builder, crate::SCHEMA)
        .open(store, on_open_progress)
        .await
        .map_err(|error| bae_store::DbError::from(coven::task::reported(diagnostics, error)))?;
    let store = bae_store::Store::new(handle, clock, diagnostics.bug_sink());
    let unsent = store.unsent_before_removal().await;
    let sync = store.read(|sql| bae_sync_status::sync_status_on(&sql)).await;
    let closed = store.close().await;
    let (unsent, sync) = (unsent?, sync?);
    closed?;
    Ok(BeforeRemoval { unsent, computer_away: sync.computer_away().map(str::to_string) })
}

/// One count of the files a removal deletes: coven's, in the store's
/// directory, then bae's own. coven's call tells it how far coven has got, and
/// `steps` hears that share of both.
#[derive(Clone)]
pub(crate) struct RemovalCount<'a> {
    steps: &'a (dyn Fn(super::ClosingStep) + Send + Sync),
    /// How many of bae's own files the removal deletes, counted before the
    /// first file of either goes.
    own: u64,
    /// How many files coven said it deletes; zero until it says.
    covens: Arc<AtomicU64>,
}

impl RemovalCount<'_> {
    /// coven has deleted `progress.done` of its `progress.total` files.
    pub(crate) fn hear(&self, progress: coven::Progress<coven::DeletionStep>) {
        self.covens.store(progress.total, Ordering::Relaxed);
        self.tell(progress.done);
    }

    /// `done` of all the removal's files are deleted.
    fn tell(&self, done: u64) {
        let total = self.covens.load(Ordering::Relaxed) + self.own;
        (self.steps)(super::ClosingStep::DeletingFiles { done, total });
    }
}

/// Count bae's files for `store_id`, record its removal and whether its saved
/// restore code goes with it, run `delete_store`, then delete that code, bae's
/// files and the record, telling `steps` as leaving starts
/// and as files are deleted. A delete that fails closing the store after this
/// device left it is finished by `coven` discarding the closed store. A
/// refused delete clears the record again. A bug coven's calls carry back is
/// reported to `diagnostics`.
pub(crate) async fn remove_recorded<'a, D>(
    app_dir: &AppDir,
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    steps: &'a (dyn Fn(super::ClosingStep) + Send + Sync),
    delete_store: impl FnOnce(RemovalCount<'a>) -> D,
) -> Result<(), LibraryRemovalError>
where
    D: std::future::Future<Output = Result<(), coven::StoreDeletionError>>,
{
    let _lock = lock_removals(app_dir, diagnostics).await.map_err(LibraryRemovalError::Record)?;
    let files =
        library_files(app_dir, diagnostics, store_id).await.map_err(LibraryRemovalError::Count)?;
    let code = match app_dir.keeps_before_removal(coven, store_id, diagnostics).await {
        Ok(true) => SavedCode::Goes,
        Ok(false) => SavedCode::Stays,
        Err(error) => return Err(LibraryRemovalError::Record(error.into())),
    };
    write_record(app_dir, diagnostics, store_id, code)
        .await
        .map_err(LibraryRemovalError::Record)?;
    steps(super::ClosingStep::LeavingLibrary);
    let count = RemovalCount { steps, own: files.len() as u64, covens: Arc::default() };
    let deleted = match delete_store(count.clone())
        .await
        .map_err(|error| coven::task::reported(diagnostics, error))
    {
        Err(coven::StoreDeletionError::Closing(closing)) => {
            warn!(%store_id, %closing, "closing the store failed after this device left it; discarding the closed store");
            coven
                .discard_store(&coven.store_dir(&store_id), |progress| count.hear(progress))
                .await
                .map_err(|discard| LibraryRemovalError::Closing {
                    closing: Box::new(closing),
                    discard: Box::new(coven::task::reported(diagnostics, discard)),
                })
        }
        Err(error) => Err(LibraryRemovalError::Store(Box::new(error))),
        Ok(()) => Ok(()),
    };
    if let Err(error) = deleted {
        refused_or_finished(app_dir, coven, diagnostics, store_id, error).await?;
    }
    delete_saved_code(coven, diagnostics, store_id, code)
        .await
        .map_err(LibraryRemovalError::Unfinished)?;
    // bae's own files go on from where coven's ended.
    let covens = count.covens.load(Ordering::Relaxed);
    count.tell(covens);
    delete_library_files(app_dir, diagnostics, store_id, files, |own| count.tell(covens + own))
        .await
        .map_err(LibraryRemovalError::Unfinished)?;
    delete_record(app_dir, diagnostics, store_id).await.map_err(LibraryRemovalError::Unfinished)
}

/// What became of a removal whose delete failed with `error`. While coven
/// still lists the store, the delete was refused: the record is cleared, and
/// the removal fails. Once coven has hidden the store, the listing finishes
/// its deletion, and the removal goes on; or the listing fails to, and the
/// record stays for [`finish_removals`].
async fn refused_or_finished(
    app_dir: &AppDir,
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    error: LibraryRemovalError,
) -> Result<(), LibraryRemovalError> {
    match listed_stores(coven, diagnostics).await {
        Ok(listed) if listed.contains(&store_id) => {
            if let Err(record) = delete_record(app_dir, diagnostics, store_id).await {
                warn!(%store_id, %record, "the removal record outlives coven's refusal; finding unfinished removals reports it");
            }
            Err(error)
        }
        Ok(_) => {
            warn!(%store_id, "listing the stores finished a deletion that failed: {error}");
            Ok(())
        }
        Err(AppDirError::Stores(listing)) => match *listing {
            coven::StoreListError::Deletion { store, source } if store == store_id => {
                Err(LibraryRemovalError::Deleting(Box::new(source)))
            }
            listing => {
                warn!(%store_id, %listing, "the removal record stays: whether coven still lists the store is unknown");
                Err(error)
            }
        },
        Err(listing) => {
            warn!(%store_id, %listing, "the removal record stays: whether coven still lists the store is unknown");
            Err(error)
        }
    }
}

async fn listed_stores(
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
) -> Result<HashSet<coven::StoreId>, AppDirError> {
    Ok(coven
        .stores()
        .await
        .map_err(|error| AppDirError::from(coven::task::reported(diagnostics, error)))?
        .into_iter()
        .map(|store| store.id())
        .collect())
}

/// Take the removal lock, held until the guard drops.
async fn lock_removals(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
) -> Result<RemovalLock, LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "take the removal lock", move || Ok(app_dir.lock_removals()?)).await
}

/// Delete the restore code saved for `store_id` where its removal takes it.
async fn delete_saved_code(
    coven: &coven::Coven,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    code: SavedCode,
) -> Result<(), LibraryError> {
    match code {
        SavedCode::Stays => Ok(()),
        SavedCode::Goes => {
            crate::saved_restore_codes::forget_saved_restore_code(coven, diagnostics, store_id)
                .await
                .map_err(LibraryError::SavedRestoreCode)
        }
    }
}

async fn write_record(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    code: SavedCode,
) -> Result<(), LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "write a removal record", move || {
        Ok(app_dir.record_removal(store_id, code)?)
    })
    .await
}

async fn delete_record(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
) -> Result<(), LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "delete a removal record", move || {
        app_dir.clear_removal_record(store_id).map_err(LibraryError::RemovedLibraryFiles)
    })
    .await
}

async fn removal_records(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
) -> Result<BTreeMap<coven::StoreId, SavedCode>, LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "list the removal records", move || Ok(app_dir.recorded_removals()?))
        .await
}

async fn library_files(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
) -> Result<Vec<PathBuf>, LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "list a removed library's files", move || {
        Ok(app_dir.library_files(store_id)?)
    })
    .await
}

/// Delete bae's directory for `store_id`, counting nothing.
async fn delete_library_directory(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
) -> Result<(), LibraryError> {
    let app_dir = app_dir.clone();
    file_work(diagnostics, "delete a removed library's files", move || {
        app_dir.delete_library_directory(store_id).map_err(LibraryError::RemovedLibraryFiles)
    })
    .await
}

/// Delete bae's files for `store_id`, `counted` one at a time, telling
/// `deleted` how many of them are gone as that grows.
async fn delete_library_files(
    app_dir: &AppDir,
    diagnostics: &Diagnostics,
    store_id: coven::StoreId,
    counted: Vec<PathBuf>,
    deleted: impl Fn(u64),
) -> Result<(), LibraryError> {
    let app_dir = app_dir.clone();
    let (gone, mut heard) = tokio::sync::watch::channel(0_u64);
    let deleting = file_work(diagnostics, "delete a removed library's files", move || {
        app_dir
            .delete_library_files(store_id, &counted, &mut || gone.send_modify(|n| *n += 1))
            .map_err(LibraryError::RemovedLibraryFiles)
    });
    // Ends once the deletion drops its sender, after its last count is heard.
    let hearing = async {
        while heard.changed().await.is_ok() {
            let count = *heard.borrow_and_update();
            deleted(count);
        }
    };
    let (result, ()) = tokio::join!(deleting, hearing);
    result
}

/// Run a removal's file work on a blocking thread. A panic in it is reported
/// as a bug and fails the step, which the removal's record lets run again.
async fn file_work<T: Send + 'static>(
    diagnostics: &Diagnostics,
    operation: &'static str,
    work: impl FnOnce() -> Result<T, LibraryError> + Send + 'static,
) -> Result<T, LibraryError> {
    diagnostics.blocking(operation, work).await?
}

#[cfg(test)]
#[path = "local_lifecycle_tests.rs"]
mod tests;
