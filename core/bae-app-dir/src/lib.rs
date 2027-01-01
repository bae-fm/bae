//! bae's own directory and what it holds before any library's store opens:
//! the libraries registered on this device, the one last opened, the
//! installation id, coven's installation of bae's stores under bae's keyring
//! namespace, and the transfer limits a library runs under before its
//! preferences can be read.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
#[cfg(any(test, feature = "test-utils", bae_phone))]
mod files_copy;
mod removals;
#[cfg(any(test, feature = "test-utils"))]
mod test_support;

#[cfg(any(test, feature = "test-utils", bae_phone))]
pub use files_copy::AppDirFiles;
pub use removals::{RemovalLock, SavedCode};

use std::num::{NonZeroU32, NonZeroUsize};
use std::path::{Path, PathBuf};

/// bae-owned preferences and caches, separate from coven's `stores` directory.
const LIBRARIES_DIRNAME: &str = "libraries";

/// The name every temporary app directory's folder starts with.
#[cfg(any(test, feature = "test-utils"))]
const TEMPORARY_PREFIX: &str = "bae-";
/// The file in a temporary app directory's folder that its process keeps
/// locked while the directory lives.
#[cfg(any(test, feature = "test-utils"))]
const TEMPORARY_MARKER: &str = ".in-use";
/// The folder in a temporary app directory's folder that is the app
/// directory, beside the marker, so that the app directory holds only bae's
/// and coven's files.
#[cfg(any(test, feature = "test-utils"))]
const TEMPORARY_APP_DIRNAME: &str = "app";

/// A temporary app directory's folder, which holds the marker and the app
/// directory, and the lock that marks it in use. The folder is removed
/// first, then the lock released.
#[cfg(any(test, feature = "test-utils"))]
#[derive(Debug)]
struct TemporaryFolder {
    _folder: tempfile::TempDir,
    _lock: coven::FileLock,
}

/// Remove each folder of `parent` that a temporary app directory made and
/// whose process ended: it starts with the prefix, holds a marker, and its
/// marker lock is free. A folder with no marker or a locked one stays. A
/// folder that cannot be removed stays too, for the next call.
#[cfg(any(test, feature = "test-utils"))]
#[expect(
    clippy::disallowed_methods,
    reason = "file system: temporary bae directories of ended tests and previews, which coven does not own"
)]
fn remove_abandoned_temporary_folders(parent: &Path) {
    let entries = match std::fs::read_dir(parent) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::warn!(parent = %parent.display(), %error, "the temporary folder cannot be read, so no ended test's folder is removed");
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                tracing::warn!(parent = %parent.display(), %error, "an entry of the temporary folder cannot be read");
                continue;
            }
        };
        if !entry.file_name().to_string_lossy().starts_with(TEMPORARY_PREFIX) {
            continue;
        }
        let folder = entry.path();
        let marker = folder.join(TEMPORARY_MARKER);
        let file = match std::fs::OpenOptions::new().write(true).open(&marker) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                tracing::debug!(folder = %folder.display(), "a bae- folder with no marker stays");
                continue;
            }
            Err(error) => {
                tracing::warn!(folder = %folder.display(), %error, "a folder's marker cannot be opened, so the folder stays");
                continue;
            }
        };
        let _lock = match coven::FileLock::try_lock(file, coven::LockMode::Exclusive) {
            Ok(lock) => lock,
            Err(std::fs::TryLockError::WouldBlock) => {
                tracing::debug!(folder = %folder.display(), "a running process holds the folder's lock, so it stays");
                continue;
            }
            Err(std::fs::TryLockError::Error(error)) => {
                tracing::warn!(folder = %folder.display(), %error, "a folder's marker cannot be locked, so the folder stays");
                continue;
            }
        };
        if let Err(error) = std::fs::remove_dir_all(&folder) {
            tracing::warn!(folder = %folder.display(), %error, "an ended test's folder stays");
        }
    }
}

/// bae's own directory: `.bae` under the home directory the host passes in.
/// Every registered library and the active-library pointer live under it. Built once at process start and passed to whatever reads or
/// writes under it.
///
/// Building one creates the directory, so everything under it — coven's
/// stores, which coven creates only inside an existing app directory, and
/// bae's own files — can rely on it existing.
#[derive(Debug, Clone)]
pub struct AppDir {
    path: PathBuf,
    /// The temporary folder a test's or a preview's directory is, removed
    /// once the last clone of the directory is gone.
    #[cfg(any(test, feature = "test-utils"))]
    _temporary: Option<std::sync::Arc<TemporaryFolder>>,
    /// What tests listening for a wait on the removal lock hear.
    #[cfg(any(test, feature = "test-utils"))]
    removal_lock_waits: removals::LockWaits,
}

impl AppDir {
    /// The app directory under `home`, `home/.bae`, created if missing.
    pub fn under_home(home: &Path) -> std::io::Result<Self> {
        Self::create(home.join(".bae"))
    }

    /// An app directory at exactly `path`, created if missing, for tests that
    /// treat a temp dir as the app directory itself.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn at(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        Self::create(path.into())
    }

    /// An app directory in a new folder of the system's temporary
    /// directory, removed with everything in it once the last clone of this
    /// directory is gone: the home of a test's or a preview's host. The
    /// folder holds the app directory and a marker file beside it. The
    /// process holds a lock on the marker while the directory lives, and a
    /// process that ends without dropping it (an exit or a kill) leaves the
    /// folder for the next call to remove: before it makes its folder, this
    /// call removes each sibling whose marker lock it can take.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn temporary() -> std::io::Result<Self> {
        Self::temporary_in(&std::env::temp_dir())
    }

    /// `temporary`, with its folder made in `parent`, which it sweeps first.
    #[cfg(any(test, feature = "test-utils"))]
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: a temporary bae directory for a test or a preview, which coven does not own"
    )]
    fn temporary_in(parent: &Path) -> std::io::Result<Self> {
        use std::io::Write;

        remove_abandoned_temporary_folders(parent);
        let folder = tempfile::Builder::new().prefix(TEMPORARY_PREFIX).tempdir_in(parent)?;
        let marker = folder.path().join(TEMPORARY_MARKER);
        // Windows denies writes through a second handle after we lock the
        // file. Give the sweeper the marker's name once we hold the lock.
        let pending = marker.with_extension("pending");
        let mut file = std::fs::OpenOptions::new().create_new(true).write(true).open(&pending)?;
        file.write_all(b"in use")?;
        let lock = coven::FileLock::lock(file, coven::LockMode::Exclusive)?;
        std::fs::rename(pending, marker)?;
        let path = folder.path().join(TEMPORARY_APP_DIRNAME);
        std::fs::create_dir(&path)?;
        Ok(Self {
            path,
            _temporary: Some(std::sync::Arc::new(TemporaryFolder { _folder: folder, _lock: lock })),
            removal_lock_waits: removals::LockWaits::default(),
        })
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    fn create(path: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&path).map_err(|error| bae_util::fs::io_error_at(&path, error))?;
        Ok(Self {
            path,
            #[cfg(any(test, feature = "test-utils"))]
            _temporary: None,
            #[cfg(any(test, feature = "test-utils"))]
            removal_lock_waits: removals::LockWaits::default(),
        })
    }

    /// Delete everything under the app directory, leaving it empty: a dev
    /// reset's fresh start.
    #[cfg(feature = "dev-reset")]
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn clear(&self) -> std::io::Result<()> {
        std::fs::remove_dir_all(&self.path)?;
        std::fs::create_dir(&self.path)
    }

    /// The directory every registered library's own directory is in.
    pub fn libraries(&self) -> PathBuf {
        self.path.join(LIBRARIES_DIRNAME)
    }

    /// The directory the library `library_id` is registered at.
    pub fn registered_library(&self, library_id: &str) -> PathBuf {
        self.libraries().join(library_id)
    }

    /// The file with the serving preferences of the library `library_id`,
    /// which this computer has from before it comes to keep the library and no
    /// other device has. A reset and a restore in place leave it, and the
    /// library's removal deletes it with its directory.
    pub fn serving_preferences(&self, library_id: &str) -> PathBuf {
        self.registered_library(library_id).join("serving.json")
    }

    /// Whether this computer keeps the library `library_id`, which has the
    /// storage `storage`, as [`Self::discover_libraries`] says for each.
    pub fn keeps(
        &self,
        library_id: &str,
        storage: Option<&coven::StorageConfig>,
    ) -> Result<bool, AppDirError> {
        self.keeps_library(library_id, SettingsRead::Storage(storage))
    }

    /// Whether this computer keeps `store`, which is about to be removed, as
    /// [`Self::discover_libraries`] says for each library. Settings that name no
    /// storage are read as ones that an earlier removal deleted: a library that
    /// never had storage has no saved code to lose by it. A bug that coven
    /// returns is reported to `bugs`.
    pub async fn keeps_before_removal(
        &self,
        coven: &coven::Coven,
        store: coven::StoreId,
        bugs: &dyn coven::task::BugSink,
    ) -> Result<bool, AppDirError> {
        let storage = coven::Coven::storage_config(&coven.store_dir(&store))
            .await
            .map_err(|error| coven::task::reported(bugs, error));
        let read = match &storage {
            Ok(None) => SettingsRead::Gone,
            storage => SettingsRead::of(storage),
        };
        self.keeps_library(&store.to_string(), read)
    }

    /// Whether this computer keeps the library `library_id`, read without opening
    /// it: its storage is a computer's folder, and this computer has the
    /// serving preferences of one that keeps it. `storage` is the library's
    /// storage as its settings give it. With settings that can't be read, or
    /// that a removal has deleted already, the preferences alone say so.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own file beside the library, which coven does not own"
    )]
    fn keeps_library(
        &self,
        library_id: &str,
        storage: SettingsRead<'_>,
    ) -> Result<bool, AppDirError> {
        match storage {
            SettingsRead::Storage(Some(storage))
                if storage.provider() == coven::CloudProvider::OwnComputer => {}
            SettingsRead::Storage(_) => return Ok(false),
            SettingsRead::Gone => {}
        }
        let preferences = self.serving_preferences(library_id);
        preferences
            .try_exists()
            .map_err(|error| bae_util::fs::io_error_at(&preferences, error).into())
    }

    /// Where a fixture writes the audio files its library plays: inside the
    /// app directory, so a temporary directory's removal takes them too.
    #[cfg(any(test, feature = "test-utils", debug_assertions))]
    pub fn fixture_files(&self) -> PathBuf {
        self.path.join("fixture-files")
    }

    /// Where a test that seeds release files writes the originals it stages
    /// them from.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn test_originals(&self) -> PathBuf {
        self.path.join("test-originals")
    }

    /// The file naming the library this device last opened.
    pub fn active_library_pointer(&self) -> PathBuf {
        self.path.join("active-library")
    }

    /// Name `store` as the library this device last opened.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn save_active_library(&self, store: coven::StoreId) -> Result<(), AppDirError> {
        coven::write_atomic(&self.active_library_pointer(), store.to_string().as_bytes())?;
        Ok(())
    }

    /// The directory of removal records: one file per library whose removal
    /// from this device has started and not finished, named by its id.
    fn removal_records(&self) -> PathBuf {
        self.path.join("removals")
    }

    /// The file a removal, or a lookup of unfinished removals, holds locked
    /// for its whole run, in every process using this directory.
    fn removal_lock(&self) -> PathBuf {
        self.path.join("removals.lock")
    }

    /// Where a test that damages or watches the removal records finds them.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn test_removal_records(&self) -> PathBuf {
        self.removal_records()
    }

    /// This device's libraries as coven keeps them: each library's store in
    /// its own directory under the app directory, their keys and secrets in
    /// the OS keychain under bae's service. Built once at process start, so
    /// a keychain coven can't reach fails the start, and held while the
    /// process runs. coven reports its bugs in work nobody waits for to
    /// `bugs`, the app's crash reporter, and opens the person's files within
    /// `files`, the installation's budget of open files.
    #[cfg(not(bae_phone))]
    #[expect(
        clippy::disallowed_methods,
        reason = "keychain: this is the one place bae builds an installation over the person's own keychain"
    )]
    pub fn coven(
        &self,
        bugs: coven::task::BugSinkRef,
        files: coven::FileBudget,
    ) -> Result<coven::Coven, coven::KeyError> {
        coven::Coven::new(self.path.clone(), KEYRING_SERVICE, bugs, files)
    }

    /// This device's libraries as coven keeps them, in the phones' build on a
    /// desktop host (`bae_phone`), which the Android app's host tests load:
    /// that build has no phone's keychain, and the host's is the person's
    /// own, so the keys and secrets stay in memory for the process.
    #[cfg(bae_phone)]
    pub fn coven(
        &self,
        bugs: coven::task::BugSinkRef,
        files: coven::FileBudget,
    ) -> Result<coven::Coven, coven::KeyError> {
        Ok(coven::Coven::in_memory_sharing(self.path.clone(), bugs, files))
    }

    /// The app directory coven keeps this device's stores under, which a
    /// test builds its own installation over (`coven::Coven::in_memory`, and
    /// the person's other devices from it).
    #[cfg(any(test, feature = "test-utils"))]
    pub fn coven_app_dir(&self) -> PathBuf {
        self.path.clone()
    }

    /// A bae-owned installation id shared by this installation's libraries.
    /// Publishing without replacement makes concurrent first launches agree.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )]
    pub fn install_id(&self, ids: &dyn coven::IdSource) -> Result<String, AppDirError> {
        use std::io::Write;
        let path = self.path.join("install-id");
        let read = || -> Result<String, AppDirError> {
            let text = std::fs::read_to_string(&path)
                .map_err(|error| bae_util::fs::io_error_at(&path, error))?;
            let id = uuid::Uuid::parse_str(text.trim())
                .map_err(|error| AppDirError::Invalid(format!("{}: {error}", path.display())))?;
            Ok(id.to_string())
        };
        match read() {
            Ok(id) => return Ok(id),
            Err(AppDirError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let id = ids.new_id().to_string();
        let mut staged = tempfile::NamedTempFile::new_in(&self.path)
            .map_err(|error| bae_util::fs::io_error_at(&self.path, error))?;
        staged
            .write_all(id.as_bytes())
            .map_err(|error| bae_util::fs::io_error_at(staged.path(), error))?;
        staged
            .as_file()
            .sync_all()
            .map_err(|error| bae_util::fs::io_error_at(staged.path(), error))?;
        match staged.persist_noclobber(&path) {
            Ok(_) => {
                sync_directory(&self.path)
                    .map_err(|error| bae_util::fs::io_error_at(&self.path, error))?;
                Ok(id)
            }
            Err(error) if error.error.kind() == std::io::ErrorKind::AlreadyExists => read(),
            Err(error) => Err(bae_util::fs::io_error_at(&path, error.error).into()),
        }
    }

    /// The libraries registered on this device, the active one first and then
    /// by name, with a library whose name coven can't read at the end, each
    /// with whether it opens: the stores that `coven`, this directory's
    /// installation, lists. `discover_libraries` reports to `bugs`, the crash
    /// reporter, any bug that coven returns when it lists the stores or reads
    /// a library's settings.
    pub async fn discover_libraries(
        &self,
        coven: &coven::Coven,
        bugs: &dyn coven::task::BugSink,
    ) -> Result<LibraryListing, AppDirError> {
        let active_id = self.active_library_id()?;
        let mut libraries = Vec::new();
        let listed = coven.stores().await.map_err(|error| coven::task::reported(bugs, error))?;
        for listed in listed {
            let storage = coven::Coven::storage_config(&coven.store_dir(&listed.id()))
                .await
                .map_err(|error| coven::task::reported(bugs, error));
            let store = match listed {
                coven::ListedStore::Readable(store) => store,
                coven::ListedStore::Unreadable { id, reason } => {
                    coven::task::report_carried(bugs, &reason);
                    tracing::warn!(store = %id, %reason, "a library's name can't be read");
                    let id = id.to_string();
                    libraries.push(LibraryInfo {
                        kept_here: self.keeps_library(&id, SettingsRead::of(&storage))?,
                        is_active: active_id.as_deref() == Some(id.as_str()),
                        path: self.registered_library(&id),
                        id,
                        name: None,
                        state: LibraryState::NameUnreadable,
                    });
                    continue;
                }
            };
            let id = store.id.to_string();
            let read = match (&storage, store.unfinished) {
                // The removal deletes the settings before it ends.
                (Ok(None), Some(coven::Unfinished::Deletion)) => SettingsRead::Gone,
                (storage, _) => SettingsRead::of(storage),
            };
            let kept_here = self.keeps_library(&id, read)?;
            let state = match store.unfinished {
                // Whatever its settings say, only finishing the restore, whose
                // code names its storage, or the removal ends it.
                Some(coven::Unfinished::Replacement(coven::ReplacedBy::Restore)) => {
                    LibraryState::RestoreUnfinished
                }
                Some(coven::Unfinished::Deletion) => LibraryState::DeletionUnfinished,
                unfinished @ (None | Some(coven::Unfinished::Replacement(_))) => {
                    match (storage, unfinished) {
                        (Ok(storage), None) => LibraryState::Openable(storage),
                        (Ok(Some(storage)), Some(_)) => LibraryState::ResetUnfinished(storage),
                        // bae offers a reset only of a library that records where it
                        // is stored, and the reset keeps the record.
                        (Ok(None), Some(_)) => {
                            let detail =
                                "a reset stopped partway, and the library records no storage";
                            tracing::warn!(store = %store.id, "{detail}");
                            LibraryState::Unreadable(bae_diagnostics::UiError::diagnostic(
                                bae_diagnostics::UiErrorCategory::Config,
                                detail,
                            ))
                        }
                        (Err(error), _) => {
                            tracing::warn!(store = %store.id, %error, "a library's settings can't be read");
                            LibraryState::Unreadable(bae_diagnostics::UiError::Diagnostic {
                                category: bae_diagnostics::sync_category(&error),
                                detail: format!("Storage error: {error}"),
                                fields: bae_diagnostics::ErrorFields::of(&error),
                            })
                        }
                    }
                }
            };
            libraries.push(LibraryInfo {
                is_active: active_id.as_deref() == Some(id.as_str()),
                path: self.registered_library(&id),
                id,
                name: Some(store.name),
                state,
                kept_here,
            });
        }
        libraries.sort_by(|a, b| {
            b.is_active
                .cmp(&a.is_active)
                .then_with(|| (a.name.is_none(), &a.name).cmp(&(b.name.is_none(), &b.name)))
        });
        Ok(LibraryListing::of(libraries))
    }

    /// The library this device last opened, as its pointer names it.
    pub fn active_library_id(&self) -> Result<Option<String>, AppDirError> {
        let pointer_path = self.active_library_pointer();
        let Some(content) = read_optional_file(&pointer_path)? else {
            return Ok(None);
        };
        let id = content.trim();
        let parsed = uuid::Uuid::parse_str(id).map_err(|error| {
            AppDirError::Invalid(format!("{}: {error}", pointer_path.display()))
        })?;
        Ok(Some(parsed.to_string()))
    }
}

/// The libraries registered on this device, the active one first and then by
/// name, and which ones the next and previous library commands open.
#[derive(Clone, Debug)]
pub struct LibraryListing {
    pub libraries: Vec<LibraryInfo>,
    /// The libraries the next and previous library commands open, when
    /// the active library opens and another listed library opens too.
    pub active_neighbors: Option<LibraryNeighbors>,
}

/// The ids of the libraries that open after and before the active one,
/// among the listed libraries that open, in the listing's order and wrapping
/// at its ends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryNeighbors {
    pub next_id: String,
    pub previous_id: String,
}

impl LibraryListing {
    /// Whether the listing has the library `id` names.
    pub fn lists(&self, id: &str) -> bool {
        self.libraries.iter().any(|library| library.id == id)
    }

    /// The listing of `libraries`, in their order.
    fn of(libraries: Vec<LibraryInfo>) -> Self {
        let openable: Vec<&LibraryInfo> = libraries
            .iter()
            .filter(|library| matches!(library.state, LibraryState::Openable(_)))
            .collect();
        let active = openable.iter().position(|library| library.is_active);
        let active_neighbors = match active {
            Some(active) if openable.len() > 1 => Some(LibraryNeighbors {
                next_id: openable[(active + 1) % openable.len()].id.clone(),
                previous_id: openable[(active + openable.len() - 1) % openable.len()].id.clone(),
            }),
            Some(_) | None => None,
        };
        Self { active_neighbors, libraries }
    }
}

/// A store discovered through coven, with its current committed name, or
/// while a replacement of this device's copy is unfinished, the name the new
/// copy loaded.
#[derive(Clone, Debug)]
pub struct LibraryInfo {
    pub id: String,
    /// The store's name, or `None` when coven can't read it
    /// ([`LibraryState::NameUnreadable`]).
    pub name: Option<String>,
    pub path: PathBuf,
    pub is_active: bool,
    pub state: LibraryState,
    /// Whether this computer keeps the library, so that deleting it here
    /// deletes its storage too.
    pub kept_here: bool,
}

/// What a closed library's settings say of its storage.
enum SettingsRead<'s> {
    Storage(Option<&'s coven::StorageConfig>),
    /// They can't be read, or a removal has deleted them.
    Gone,
}

impl<'s> SettingsRead<'s> {
    fn of<E>(storage: &'s Result<Option<coven::StorageConfig>, E>) -> Self {
        match storage {
            Ok(storage) => Self::Storage(storage.as_ref()),
            Err(_) => Self::Gone,
        }
    }
}

/// Whether a library on this device opens, and where it is stored.
#[derive(Clone, Debug)]
pub enum LibraryState {
    /// It opens: stored in its storage, or on this device only (`None`).
    Openable(Option<coven::StorageConfig>),
    /// Its storage settings can't be read, which keeps it from opening, and
    /// keeps a reset that stopped partway from finishing.
    Unreadable(bae_diagnostics::UiError),
    /// coven can't read the store's name, which keeps it from opening; it is
    /// listed by its id, and removing it deletes its files.
    NameUnreadable,
    /// A reset of this device's copy put the new copy in place of the old one
    /// but stopped before it finished. The library opens once the reset runs
    /// again and finishes, from the storage here; coven refuses a restore.
    ResetUnfinished(coven::StorageConfig),
    /// A restore of this device's copy put the new copy in place of the old
    /// one but stopped before it finished. The library opens once the restore
    /// runs again and finishes; coven refuses a reset.
    RestoreUnfinished,
    /// This device is removing it, and the removal stopped partway: coven
    /// refuses to open it, and finishing the removal ends it.
    DeletionUnfinished,
}

impl LibraryState {
    /// Whether opening the library goes on: it opens, or opening it finishes
    /// the reset, restore or removal that stopped partway. A library whose
    /// settings or name can't be read offers nothing to open.
    pub fn offers_open(&self) -> bool {
        match self {
            Self::Openable(_)
            | Self::ResetUnfinished(_)
            | Self::RestoreUnfinished
            | Self::DeletionUnfinished => true,
            Self::Unreadable(_) | Self::NameUnreadable => false,
        }
    }
}

/// The library a registered id names: a UUID, never a path.
pub fn parse_library_id(library_id: &str) -> Result<coven::StoreId, AppDirError> {
    Ok(coven::StoreId(uuid::Uuid::parse_str(library_id).map_err(|error| {
        AppDirError::Invalid(format!("invalid library id {library_id}: {error}"))
    })?))
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: bae's own directory, which coven does not own"
)]
fn read_optional_file(path: &std::path::Path) -> Result<Option<String>, AppDirError> {
    match std::fs::read_to_string(path) {
        Ok(content) => Ok(Some(content)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        // Keep the path in the error: "Access is denied" without the file it
        // was denied on is undiagnosable from a user report.
        Err(e) => Err(AppDirError::Io(bae_util::fs::io_error_at(path, e))),
    }
}

/// Make the entries just created in `directory` durable. Unix makes a new
/// entry durable only once its directory is synced, which std does by opening
/// the directory as a file. std's `File::open` can't open a directory on
/// Windows (access is denied); `OpenOptionsExt::custom_flags` with
/// `FILE_FLAG_BACKUP_SEMANTICS` can, which bae doesn't do, so there the synced
/// file is all bae syncs; coven syncs directories on Unix only as well.
#[cfg_attr(
    unix,
    expect(
        clippy::disallowed_methods,
        reason = "file system: bae's own directory, which coven does not own"
    )
)]
fn sync_directory(directory: &std::path::Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::fs::File::open(directory)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = directory;
        Ok(())
    }
}

/// File transfers bae runs at once, per direction, on a fresh library, the
/// `preferences` row's default, and what adding this device, joining or
/// restoring reads the library from storage under, before the library's row
/// exists. Serial (1) is safe but slow; a small burst keeps a single stalled
/// transfer from holding up the rest.
pub const DEFAULT_CONCURRENT_TRANSFERS: u32 = 3;

pub fn default_transfer_concurrency() -> NonZeroU32 {
    NonZeroU32::new(DEFAULT_CONCURRENT_TRANSFERS).expect("DEFAULT_CONCURRENT_TRANSFERS is non-zero")
}

/// The file transfers a library runs at once before its own preferences can
/// be read: while it is loaded from storage by adding this device, a join or
/// a restore.
pub fn default_transfer_limits() -> coven::TransferLimits {
    coven::TransferLimits {
        uploads: usize_bound(default_transfer_concurrency()),
        downloads: usize_bound(default_transfer_concurrency()),
    }
}

/// Widen a stored concurrency setting to the [`NonZeroUsize`] coven's builder
/// takes. Non-zero is preserved: `usize` is at least 32 bits on every platform
/// bae targets, so a `NonZeroU32` never widens to zero.
pub fn usize_bound(n: NonZeroU32) -> NonZeroUsize {
    NonZeroUsize::new(n.get() as usize).expect("a NonZeroU32 widened to usize stays non-zero")
}

/// bae's keyring namespace: the OS keychain service every library's keys and
/// secrets are kept under. The phones' build on a desktop host keeps none
/// there (`AppDir::coven`).
#[cfg(not(bae_phone))]
const KEYRING_SERVICE: &str = "bae";

/// Why bae's directory, or what it holds, could not be read or written.
#[derive(Debug, thiserror::Error)]
pub enum AppDirError {
    #[error("invalid configuration: {0}")]
    Invalid(String),
    #[error("configuration file: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    File(#[from] coven::FileError),
    // Boxed, as the store listing's error and coven's are each larger than
    // the rest of this enum: every Result carrying it stays small.
    #[error(transparent)]
    Stores(Box<coven::StoreListError>),
}

impl TypedError for AppDirError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, AppDirError { Invalid, Io, File, Stores }));
        match self {
            Self::Io(error) => error.record(fields),
            Self::File(error) => fields.cause(error),
            Self::Stores(error) => fields.cause(error.as_ref()),
            Self::Invalid(_) => {}
        }
    }
}

/// The bug a coven call this directory's work made carried back, which its
/// caller reported as it returned.
impl coven::task::CarriesBug for AppDirError {
    fn bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Invalid(_) => None,
            Self::Io(error) => error.bug(),
            Self::File(error) => error.bug(),
            Self::Stores(error) => error.bug(),
        }
    }
}

impl From<coven::StoreListError> for AppDirError {
    fn from(error: coven::StoreListError) -> Self {
        Self::Stores(Box::new(error))
    }
}

impl AppDirError {
    /// The class the person is shown: a file or a store listing that can't
    /// be read or written is a configuration to fix; a panic in coven's work,
    /// or its runtime shutting down under it, is nothing the person can
    /// change but report.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        use coven::task::CarriesBug;
        match self {
            Self::Stores(error) => bae_diagnostics::store_list_category(error),
            Self::File(coven::FileError::Shutdown(_)) => C::Internal,
            Self::File(error) if error.bug().is_some() => C::Internal,
            Self::Invalid(_) | Self::Io(_) | Self::File(_) => C::Config,
        }
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
