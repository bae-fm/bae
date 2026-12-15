//! The files a test works with: a folder of its own, the fixture files
//! committed to the repo, and the open-files budget a test that opens a file
//! takes its places from.
//!
//! bae reads and writes a library's files only through coven, and a test
//! follows the same rule: [`TestFolder`], [`read_fixture`] and
//! [`fixture_entries`] are where a test touches the file system. A
//! `TestFolder` makes a fresh temporary folder and writes, reads and deletes
//! files inside it. `read_fixture` and `fixture_entries` read files and
//! folders committed to the repo. None of them reaches any other file. The
//! other test code that calls the file system is a function that carries a
//! `clippy::disallowed_methods` mark with its reason: a test home that no
//! library's file reaches, or a known violation that reads a library's file by
//! path.

use std::fs::{File, Metadata, OpenOptions, Permissions};
use std::path::{Component, Path, PathBuf};

use coven::{FileBudget, FileLease, LeasePlace, LeasedFile};

/// Creates a test budget and leases all its places.
pub fn lease() -> FileLease {
    let budget = FileBudget::for_test();
    budget.lease_blocking(budget.size()).expect("a test budget holds its own size")
}

/// Takes one place of a new test budget on a separate thread. tokio limits
/// how much a task runs before it must yield, and a long test can reach that
/// limit, which would stall a wait on the runtime's thread.
pub fn place() -> LeasePlace {
    let lease = lease();
    std::thread::scope(|threads| {
        threads
            .spawn(|| lease.place_blocking())
            .join()
            .expect("the thread that takes a place panicked")
    })
}

/// Opens the file at `path` in `place`, as the scan, the import or the preview
/// opens a file before it hands the open file to a reader.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test opens the files of its own folder or the repo's fixtures in a place, which no library holds"
)]
pub fn open_in(place: LeasePlace, path: &Path) -> std::io::Result<LeasedFile<File>> {
    place.open(path)
}

/// [`open_in`] for a reader that takes a file of tokio's.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test opens the files of its own folder or the repo's fixtures in a place, which no library holds"
)]
pub async fn open_async_in(
    place: LeasePlace,
    path: &Path,
) -> std::io::Result<LeasedFile<tokio::fs::File>> {
    place.open_async(path).await
}

/// The running test's crate folder, from the `CARGO_MANIFEST_DIR` that cargo,
/// nextest and Bazel set for each test and bench they run. Read at run time,
/// not compiled in with `env!`, so a crate compiled in one checkout holds no
/// checkout's path and the compile cache shares it between checkouts. Bazel
/// names the folder relative to the test's runfiles, where the test starts, so
/// a relative folder is taken from the working folder. Panics when no runner
/// set it.
pub fn crate_folder() -> PathBuf {
    let crate_folder = std::env::var_os("CARGO_MANIFEST_DIR")
        .expect("cargo and Bazel set CARGO_MANIFEST_DIR for the tests and benches they run");
    std::env::current_dir().expect("a test has a working folder").join(crate_folder)
}

/// The workspace's root, which is the repo's top folder: the nearest folder
/// above [`crate_folder`] whose `Cargo.toml` has a `[workspace]` table, as cargo
/// finds it, so a crate's tests find it in any folder of the workspace. Under
/// Bazel a test's runfiles hold the root `Cargo.toml` when its target's data
/// names it. Panics when no folder above the crate has one.
pub fn repo_root() -> PathBuf {
    let crate_folder = crate_folder();
    workspace_root_above(&crate_folder).unwrap_or_else(|| {
        panic!(
            "no folder above {} has a Cargo.toml with a [workspace] table",
            crate_folder.display()
        )
    })
}

/// The nearest folder above `folder` whose `Cargo.toml` has a `[workspace]`
/// table.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test looks for the workspace's manifest in the checkout, which no library holds"
)]
fn workspace_root_above(folder: &Path) -> Option<PathBuf> {
    folder
        .ancestors()
        .skip(1)
        .find(|above| {
            std::fs::read_to_string(above.join("Cargo.toml")).is_ok_and(|manifest| {
                manifest.lines().any(|line| {
                    let table = line.trim();
                    table == "[workspace]" || table.starts_with("[workspace.")
                })
            })
        })
        .map(Path::to_path_buf)
}

/// `path`, a file or folder committed to the repo, absolute or relative to
/// the running test's [`crate_folder`], made absolute with its `.` and `..`
/// parts resolved by name. cargo starts a test in its crate's folder and Bazel
/// in its runfiles' top, so a relative path is taken from the crate's folder,
/// not the working folder. Panics naming the path, and how to get it back,
/// when the checkout lacks it, and panics when `path` is outside the repo.
/// Links are not followed: Bazel gives a test the repo's files as links in its
/// runfiles.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test reads the fixture files committed to the repo, which no library holds"
)]
fn committed_path(path: &Path) -> PathBuf {
    let absolute = crate_folder().join(path);
    let mut resolved = PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                resolved.pop();
            }
            other => resolved.push(other),
        }
    }
    assert!(resolved.starts_with(repo_root()), "{} is not in the repo", path.display());
    if !resolved.exists() {
        panic!(
            "test fixture {} could not be found; it is committed, so restore it with \
             `git checkout -- {}`",
            path.display(),
            path.display()
        );
    }
    resolved
}

/// The names of the files and folders in the folder at `path`, sorted.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: lists a test's own temporary folder or a folder committed to the repo, which no library holds"
)]
fn sorted_entries(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(path)
        .unwrap_or_else(|error| panic!("list {}: {error}", path.display()))
        .map(|entry| {
            let entry = entry.unwrap_or_else(|error| panic!("list {}: {error}", path.display()));
            entry.file_name().to_string_lossy().into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The bytes of `path`, a file committed to the repo. Panics naming the file,
/// and how to get it back, when the checkout lacks it, and panics when `path`
/// is outside the repo.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a test reads the fixture files committed to the repo, which no library holds"
)]
pub fn read_fixture(path: impl AsRef<Path>) -> Vec<u8> {
    let path = path.as_ref();
    std::fs::read(committed_path(path)).unwrap_or_else(|error| {
        panic!("test fixture {} could not be read: {error}", path.display())
    })
}

/// The names of the files and folders in `folder`, a folder committed to the
/// repo, sorted. Panics when `folder` is outside the repo or can't be listed.
pub fn fixture_entries(folder: impl AsRef<Path>) -> Vec<String> {
    sorted_entries(&committed_path(folder.as_ref()))
}

/// A fresh folder in the system's temporary directory that a test owns,
/// removed with everything in it when the value drops.
///
/// Every method takes a path inside the folder: one relative to it, or a full
/// path that starts with [`TestFolder::path`], such as one the code under test
/// gave back. A path that leaves the folder, through `..` or by starting
/// elsewhere, panics, and so does every failure, naming the path.
#[derive(Debug)]
pub struct TestFolder {
    folder: tempfile::TempDir,
    /// The folder's path with its links resolved, which code that
    /// canonicalizes a path gives back: on macOS the temporary directory is
    /// under `/var`, a link to `/private/var`.
    resolved: PathBuf,
}

impl Default for TestFolder {
    fn default() -> Self {
        Self::new()
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "file system: the test folder is the one place a test touches files, all inside a temporary folder of its own that no library holds"
)]
impl TestFolder {
    /// A new, empty folder.
    pub fn new() -> Self {
        let folder = tempfile::Builder::new()
            .prefix("bae-test-")
            .tempdir()
            .expect("create a test's temporary folder");
        let resolved =
            std::fs::canonicalize(folder.path()).expect("the test's temporary folder resolves");
        Self { folder, resolved }
    }

    /// The folder itself, for the code under test to work in.
    pub fn path(&self) -> &Path {
        self.folder.path()
    }

    /// The full path of `path` in the folder: the folder itself for the
    /// folder's own path, with no separator after it, since Windows opens
    /// `folder\` as a path not found and `folder` as a directory. Panics
    /// when `path` leaves the folder.
    pub fn join(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();
        let relative = if path.is_absolute() {
            path.strip_prefix(self.folder.path())
                .or_else(|_| path.strip_prefix(&self.resolved))
                .unwrap_or_else(|_| {
                    panic!(
                        "{} is outside the test folder {}",
                        path.display(),
                        self.folder.path().display()
                    )
                })
        } else {
            path
        };
        assert!(
            relative
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
            "{} leaves the test folder",
            path.display()
        );
        if relative.as_os_str().is_empty() {
            return self.folder.path().to_path_buf();
        }
        self.folder.path().join(relative)
    }

    /// Write `contents` to the file at `path`, making the folders above it,
    /// and give back its full path.
    pub fn write(&self, path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> PathBuf {
        let path = self.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .unwrap_or_else(|error| panic!("create {}: {error}", parent.display()));
        }
        std::fs::write(&path, contents)
            .unwrap_or_else(|error| panic!("write {}: {error}", path.display()));
        path
    }

    /// Copy the fixture file `fixture`, committed to the repo, to `path`,
    /// making the folders above it, and give back its full path.
    pub fn copy_fixture(&self, fixture: impl AsRef<Path>, path: impl AsRef<Path>) -> PathBuf {
        self.write(path, read_fixture(fixture))
    }

    /// Copy the file at `from` to `to`, making the folders above `to`, and
    /// give back its full path.
    pub fn copy(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> PathBuf {
        let bytes = self.read(from);
        self.write(to, bytes)
    }

    /// Make the folder at `path` and every folder above it, and give back its
    /// full path.
    pub fn create_folder(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = self.join(path);
        std::fs::create_dir_all(&path)
            .unwrap_or_else(|error| panic!("create {}: {error}", path.display()));
        path
    }

    /// The bytes of the file at `path`.
    pub fn read(&self, path: impl AsRef<Path>) -> Vec<u8> {
        let path = self.join(path);
        std::fs::read(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
    }

    /// The text of the file at `path`.
    pub fn read_text(&self, path: impl AsRef<Path>) -> String {
        let path = self.join(path);
        std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
    }

    /// Whether a file or a folder is at `path`.
    pub fn exists(&self, path: impl AsRef<Path>) -> bool {
        let path = self.join(path);
        path.try_exists().unwrap_or_else(|error| panic!("look for {}: {error}", path.display()))
    }

    /// The names of the files and folders in the folder at `path`, sorted.
    pub fn entries(&self, path: impl AsRef<Path>) -> Vec<String> {
        sorted_entries(&self.join(path))
    }

    /// The metadata of the file or folder at `path`, following a link.
    pub fn metadata(&self, path: impl AsRef<Path>) -> Metadata {
        let path = self.join(path);
        Self::metadata_at(&path)
    }

    fn metadata_at(path: &Path) -> Metadata {
        std::fs::metadata(path).unwrap_or_else(|error| panic!("stat {}: {error}", path.display()))
    }

    /// Remove the file at `path`, or the folder at `path` with everything in
    /// it.
    pub fn remove(&self, path: impl AsRef<Path>) {
        let path = self.join(path);
        let removed = if Self::metadata_at(&path).is_dir() {
            std::fs::remove_dir_all(&path)
        } else {
            std::fs::remove_file(&path)
        };
        removed.unwrap_or_else(|error| panic!("remove {}: {error}", path.display()));
    }

    /// Move the file or folder at `from` to `to`.
    pub fn rename(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) {
        let from = self.join(from);
        let to = self.join(to);
        std::fs::rename(&from, &to)
            .unwrap_or_else(|error| panic!("move {} to {}: {error}", from.display(), to.display()));
    }

    /// Make `link` a second name of the file at `file`.
    pub fn hard_link(&self, file: impl AsRef<Path>, link: impl AsRef<Path>) {
        let file = self.join(file);
        let link = self.join(link);
        std::fs::hard_link(&file, &link).unwrap_or_else(|error| {
            panic!("link {} to {}: {error}", link.display(), file.display())
        });
    }

    /// Make `link` a symbolic link to `target`, which need not exist.
    #[cfg(unix)]
    pub fn symlink(&self, target: impl AsRef<Path>, link: impl AsRef<Path>) {
        let target = self.join(target);
        let link = self.join(link);
        std::os::unix::fs::symlink(&target, &link).unwrap_or_else(|error| {
            panic!("link {} to {}: {error}", link.display(), target.display())
        });
    }

    /// The full path of `path` with every link in it resolved, as code that
    /// canonicalizes a path gives it back.
    pub fn canonicalize(&self, path: impl AsRef<Path>) -> PathBuf {
        let path = self.join(path);
        std::fs::canonicalize(&path)
            .unwrap_or_else(|error| panic!("resolve {}: {error}", path.display()))
    }

    /// Set the permissions of the file or folder at `path`.
    pub fn set_permissions(&self, path: impl AsRef<Path>, permissions: Permissions) {
        let path = self.join(path);
        std::fs::set_permissions(&path, permissions)
            .unwrap_or_else(|error| panic!("set the permissions of {}: {error}", path.display()));
    }

    /// Open the file at `path` for reading.
    pub fn open(&self, path: impl AsRef<Path>) -> File {
        let path = self.join(path);
        File::open(&path).unwrap_or_else(|error| panic!("open {}: {error}", path.display()))
    }

    /// Open the file at `path` for reading, giving back the open's error, for
    /// a test that checks what a failed open reports.
    pub fn try_open(&self, path: impl AsRef<Path>) -> std::io::Result<File> {
        File::open(self.join(path))
    }

    /// Open the file at `path` as `options` say.
    pub fn open_with(&self, path: impl AsRef<Path>, options: &OpenOptions) -> File {
        let path = self.join(path);
        options.open(&path).unwrap_or_else(|error| panic!("open {}: {error}", path.display()))
    }
}

#[cfg(test)]
#[path = "test_files_tests.rs"]
mod tests;
