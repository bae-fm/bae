//! The files bae keeps in its own directory about removing a library from
//! this device: one record per removal that started and has not finished, the
//! lock that orders removals, and the deletion of a removed library's
//! directory and active-library pointer. Every call blocks on file system
//! work, so an async caller runs it on a blocking thread.

use crate::{parse_library_id, read_optional_file, sync_directory, AppDir, AppDirError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use tracing::debug;

/// The removal lock: an exclusive OS lock on one file in the app directory,
/// released when dropped. Separate opens of the file exclude each other, so
/// it orders removals and lookups within this process and across processes.
#[derive(Debug)]
pub struct RemovalLock {
    _file: coven::FileLock,
}

/// What a removal does with the restore code saved for the person, as its
/// record says: once the store is gone, nothing else tells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavedCode {
    /// The library's storage stays, and the code restores it.
    Stays,
    /// This computer keeps the library, so its storage goes with it, and the
    /// code would restore nothing.
    Goes,
}

impl SavedCode {
    /// What the record of a removal contains.
    fn recorded(self) -> &'static str {
        match self {
            Self::Stays => "the saved restore code stays",
            Self::Goes => "the saved restore code goes",
        }
    }

    fn read(record: &str) -> Option<Self> {
        [Self::Stays, Self::Goes].into_iter().find(|code| code.recorded() == record)
    }
}

impl AppDir {
    /// Wait for the removal lock: take it at once if no one holds it, else
    /// block until its holder lets it go.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn lock_removals(&self) -> Result<RemovalLock, AppDirError> {
        let path = self.removal_lock();
        let file = std::fs::OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(|error| io_at(&path, error))?;
        let attempt = file.try_clone().map_err(|error| io_at(&path, error))?;
        match coven::FileLock::try_lock(attempt, coven::LockMode::Exclusive) {
            Ok(file) => return Ok(RemovalLock { _file: file }),
            Err(std::fs::TryLockError::WouldBlock) => {
                #[cfg(any(test, feature = "test-utils"))]
                self.removal_lock_waits.tell();
            }
            Err(std::fs::TryLockError::Error(error)) => return Err(io_at(&path, error)),
        }
        let file = coven::FileLock::lock(file, coven::LockMode::Exclusive)
            .map_err(|error| io_at(&path, error))?;
        Ok(RemovalLock { _file: file })
    }

    /// Record that the removal of `store` has started, and what it does with
    /// the saved restore code, synced along with the directories naming the
    /// record.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn record_removal(
        &self,
        store: coven::StoreId,
        code: SavedCode,
    ) -> Result<(), AppDirError> {
        let records = self.removal_records();
        std::fs::create_dir_all(&records).map_err(|error| io_at(&records, error))?;
        let parent = records.parent().expect("the records directory has a parent");
        sync_directory(parent).map_err(|error| io_at(parent, error))?;
        coven::write_atomic(&records.join(store.to_string()), code.recorded().as_bytes())?;
        Ok(())
    }

    /// Delete the record of `store`'s removal; succeeds when there is none.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn clear_removal_record(&self, store: coven::StoreId) -> Result<(), AppDirError> {
        let record = self.removal_records().join(store.to_string());
        match std::fs::remove_file(&record) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_at(&record, error)),
        }
    }

    /// The recorded removals, by library, each with what it does with the
    /// saved restore code. Anything else in the records directory (a temporary
    /// file an interrupted write left) is passed over.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn recorded_removals(&self) -> Result<BTreeMap<coven::StoreId, SavedCode>, AppDirError> {
        let root = self.removal_records();
        let entries = match std::fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(BTreeMap::new())
            }
            Err(error) => return Err(io_at(&root, error)),
        };
        let mut records = BTreeMap::new();
        for entry in entries {
            let entry = entry.map_err(|error| io_at(&root, error))?;
            let path = entry.path();
            let is_file = entry.file_type().map_err(|error| io_at(&path, error))?.is_file();
            match entry.file_name().to_str().and_then(canonical_library_id) {
                Some(id) if is_file => {
                    let record =
                        std::fs::read_to_string(&path).map_err(|error| io_at(&path, error))?;
                    let code = SavedCode::read(&record).ok_or_else(|| {
                        AppDirError::Invalid(format!("{}: no removal record", path.display()))
                    })?;
                    records.insert(id, code);
                }
                _ => debug!(path = %path.display(), "not a removal record"),
            }
        }
        Ok(records)
    }

    /// The files in the directory bae keeps for `store`, at any depth, for a
    /// removal to count before [`Self::delete_library_files`] deletes them.
    /// Folders and links aren't counted, and a link isn't followed. A
    /// directory that is already gone has none.
    pub fn library_files(&self, store: coven::StoreId) -> Result<Vec<PathBuf>, AppDirError> {
        let mut files = Vec::new();
        collect_files(&self.registered_library(&store.to_string()), &mut files)?;
        Ok(files)
    }

    /// Delete `counted`, the files [`Self::library_files`] listed for `store`,
    /// one at a time, `deleted` hearing after each, then the rest as
    /// [`Self::delete_library_directory`] does. The active-library pointer is
    /// cleared before the first file goes. Succeeds when all of it is already
    /// gone.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn delete_library_files(
        &self,
        store: coven::StoreId,
        counted: &[PathBuf],
        deleted: &mut dyn FnMut(),
    ) -> Result<(), AppDirError> {
        self.forget_active_library(store)?;
        for file in counted {
            already_gone(file, std::fs::remove_file(file))?;
            deleted();
        }
        // The folders, and what isn't counted.
        self.delete_library_directory(store)
    }

    /// Clear the active-library pointer if it names `store`, then delete the
    /// library's directory of preferences and caches. Succeeds when all of it
    /// is already gone.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn delete_library_directory(&self, store: coven::StoreId) -> Result<(), AppDirError> {
        self.forget_active_library(store)?;
        let directory = self.registered_library(&store.to_string());
        already_gone(&directory, std::fs::remove_dir_all(&directory))
    }

    /// Clear the active-library pointer if it names `store`.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    fn forget_active_library(&self, store: coven::StoreId) -> Result<(), AppDirError> {
        let pointer = self.active_library_pointer();
        let named = read_optional_file(&pointer)?;
        if named.is_some_and(|current| current.trim() == store.to_string()) {
            std::fs::remove_file(&pointer).map_err(|error| io_at(&pointer, error))?;
        }
        Ok(())
    }
}

/// Add each file under `folder` to `files`, without following links. A folder
/// that is absent has none.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: bae's own directory, which coven does not own"
)]
fn collect_files(folder: &Path, files: &mut Vec<PathBuf>) -> Result<(), AppDirError> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_at(folder, error)),
    };
    for entry in entries {
        let entry = entry.map_err(|error| io_at(folder, error))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|error| io_at(&path, error))?;
        if kind.is_dir() {
            collect_files(&path, files)?;
        } else if kind.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

/// `removed`, the removal of `path`, where what was already absent counts as
/// removed.
fn already_gone(path: &Path, removed: std::io::Result<()>) -> Result<(), AppDirError> {
    match removed {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(io_at(path, error)),
        _ => Ok(()),
    }
}

/// A library id exactly as bae writes it: a canonical UUID.
fn canonical_library_id(name: &str) -> Option<coven::StoreId> {
    let id = parse_library_id(name).ok()?;
    (id.to_string() == name).then_some(id)
}

/// Keep the path in the error: a bare "Permission denied" names no file.
fn io_at(path: &Path, error: std::io::Error) -> AppDirError {
    AppDirError::Io(bae_util::fs::io_error_at(path, error))
}

/// The tests waiting to hear that a call found the removal lock held. The
/// clones of one app directory share it.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Debug, Default)]
pub(crate) struct LockWaits(
    std::sync::Arc<std::sync::Mutex<Vec<tokio::sync::oneshot::Sender<()>>>>,
);

#[cfg(any(test, feature = "test-utils"))]
impl LockWaits {
    fn listen(&self) -> tokio::sync::oneshot::Receiver<()> {
        let (told, telling) = tokio::sync::oneshot::channel();
        self.0.lock().unwrap().push(told);
        telling
    }

    fn tell(&self) {
        for told in std::mem::take(&mut *self.0.lock().unwrap()) {
            #[expect(
                clippy::let_underscore_must_use,
                reason = "a test that stopped listening has no use for it"
            )]
            let _ = told.send(());
        }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl AppDir {
    /// Told once a call on this directory, or a clone of it, finds the
    /// removal lock held and is about to wait for it.
    pub fn when_removal_lock_waits(&self) -> tokio::sync::oneshot::Receiver<()> {
        self.removal_lock_waits.listen()
    }
}
