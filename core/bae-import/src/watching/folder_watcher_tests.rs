use super::*;
use bae_util::test_files::TestFolder;

/// Which watch a call reached — the root it was started for, and the
/// how-manyth watch it was — and the call.
#[derive(Debug, Clone, PartialEq)]
enum Call {
    Watch(PathBuf, usize, PathBuf),
    Unwatch(PathBuf, usize, PathBuf),
    Stop(PathBuf, usize),
}

#[derive(Clone, Default)]
struct FakeWatches {
    calls: Arc<Mutex<Vec<Call>>>,
    opened: Arc<Mutex<usize>>,
    fail_watch: Arc<Mutex<bool>>,
    unwatch_not_found: Arc<Mutex<bool>>,
}

struct FakeBackend {
    root: PathBuf,
    serial: usize,
    watches: FakeWatches,
}

impl WatchBackend for FakeBackend {
    fn watch(&mut self, path: &Path, _mode: RecursiveMode) -> notify::Result<()> {
        self.watches.calls.lock().unwrap().push(Call::Watch(
            self.root.clone(),
            self.serial,
            path.to_path_buf(),
        ));
        if *self.watches.fail_watch.lock().unwrap() {
            Err(notify::Error::generic("watch failed"))
        } else {
            Ok(())
        }
    }

    fn unwatch(&mut self, path: &Path) -> notify::Result<()> {
        self.watches.calls.lock().unwrap().push(Call::Unwatch(
            self.root.clone(),
            self.serial,
            path.to_path_buf(),
        ));
        if *self.watches.unwatch_not_found.lock().unwrap() {
            Err(notify::Error::watch_not_found())
        } else {
            Ok(())
        }
    }
}

impl Drop for FakeBackend {
    fn drop(&mut self) {
        self.watches.calls.lock().unwrap().push(Call::Stop(self.root.clone(), self.serial));
    }
}

impl FakeWatches {
    fn calls(&self) -> Vec<Call> {
        self.calls.lock().unwrap().clone()
    }
}

fn watcher(fake: &FakeWatches) -> FolderWatcher {
    let fake = fake.clone();
    FolderWatcher {
        diagnostics: bae_diagnostics::Diagnostics::noop(),
        state: Arc::new(Mutex::new(Ok(Watches {
            open: Box::new(move |root: &Path| {
                let mut opened = fake.opened.lock().unwrap();
                *opened += 1;
                Ok(Box::new(FakeBackend {
                    root: root.to_path_buf(),
                    serial: *opened,
                    watches: fake.clone(),
                }) as Box<dyn WatchBackend>)
            }),
            roots: HashMap::new(),
        }))),
    }
}

fn installed(watcher: &FolderWatcher, root: &Path) -> Option<HashSet<PathBuf>> {
    let state = watcher.state.lock().unwrap();
    state.as_ref().unwrap().roots.get(root).map(|watch| watch.installed.clone())
}

#[test]
fn platform_watch_policy_avoids_userspace_prewalk() {
    let root = Path::new("/music");
    let child = root.join("artist");
    if uses_recursive_root_watch() {
        assert_eq!(watch_mode(root, root), Some(RecursiveMode::Recursive));
        assert_eq!(watch_mode(root, &child), None);
    } else {
        assert_eq!(watch_mode(root, root), Some(RecursiveMode::NonRecursive));
        assert_eq!(watch_mode(root, &child), Some(RecursiveMode::NonRecursive));
    }
}

#[test]
fn backend_calls_follow_platform_policy_and_removal_stops_the_watch() {
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");
    let child = root.join("artist");

    watcher.install_directory(&root, &root).unwrap();
    watcher.install_directory(&root, &child).unwrap();
    let snapshot = watcher.uninstall(&root);

    let mut directories = snapshot.directories;
    directories.sort();
    if uses_recursive_root_watch() {
        assert_eq!(
            fake.calls(),
            [Call::Watch(root.clone(), 1, root.clone()), Call::Stop(root.clone(), 1),]
        );
        assert_eq!(directories, vec![root.clone()]);
    } else {
        assert_eq!(
            fake.calls(),
            [
                Call::Watch(root.clone(), 1, root.clone()),
                Call::Watch(root.clone(), 1, child.clone()),
                Call::Stop(root.clone(), 1),
            ]
        );
        assert_eq!(directories, [root.clone(), child]);
    }
    assert_eq!(installed(&watcher, &root), None);
}

/// Installing, reading again, and removing one root reaches only that
/// root's watch: another root's watch is started once and never touched.
#[test]
fn each_root_has_a_watch_of_its_own() {
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let first = PathBuf::from("/music");
    let second = PathBuf::from("/more music");

    watcher.install_directory(&first, &first).unwrap();
    watcher.install_directory(&second, &second).unwrap();
    watcher.install_directory(&first, &first).unwrap();
    watcher.uninstall(&first);

    let second_calls: Vec<Call> = fake
        .calls()
        .into_iter()
        .filter(|call| {
            matches!(call, Call::Watch(root, ..) | Call::Unwatch(root, ..) | Call::Stop(root, ..) if *root == second)
        })
        .collect();
    assert_eq!(second_calls, [Call::Watch(second.clone(), 2, second.clone())]);
    assert_eq!(installed(&watcher, &second), Some(HashSet::from([second])));
}

#[test]
fn nonrecursive_backend_reissues_a_recreated_directory_watch() {
    if uses_recursive_root_watch() {
        return;
    }
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");
    let child = root.join("artist");

    watcher.install_directory(&root, &child).unwrap();
    watcher.install_directory(&root, &child).unwrap();

    assert_eq!(
        fake.calls(),
        [Call::Watch(root.clone(), 1, child.clone()), Call::Watch(root, 1, child),]
    );
}

/// Each authoritative reading binds the root a fresh watch, started
/// before the one it replaces stops.
#[test]
fn recursive_root_is_rebound_on_each_authoritative_scan() {
    if !uses_recursive_root_watch() {
        return;
    }
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");

    watcher.install_directory(&root, &root).unwrap();
    watcher.install_directory(&root, &root).unwrap();

    assert_eq!(
        fake.calls(),
        [
            Call::Watch(root.clone(), 1, root.clone()),
            Call::Watch(root.clone(), 2, root.clone()),
            Call::Stop(root, 1),
        ]
    );
}

/// A fresh watch that will not start leaves the one it would have
/// replaced in place, and the next reading binds again.
#[test]
fn failed_rebind_keeps_the_watch_there() {
    if !uses_recursive_root_watch() {
        return;
    }
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");

    watcher.install_directory(&root, &root).unwrap();
    *fake.fail_watch.lock().unwrap() = true;
    assert!(watcher.install_directory(&root, &root).is_err());
    assert_eq!(installed(&watcher, &root), Some(HashSet::from([root.clone()])));
    *fake.fail_watch.lock().unwrap() = false;
    watcher.install_directory(&root, &root).unwrap();

    assert_eq!(
        fake.calls(),
        [
            Call::Watch(root.clone(), 1, root.clone()),
            Call::Watch(root.clone(), 2, root.clone()),
            Call::Stop(root.clone(), 2),
            Call::Watch(root.clone(), 3, root.clone()),
            Call::Stop(root, 1),
        ]
    );
}

#[test]
fn failed_watch_is_retried_on_the_next_scan() {
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");

    *fake.fail_watch.lock().unwrap() = true;
    assert!(watcher.install_directory(&root, &root).is_err());
    *fake.fail_watch.lock().unwrap() = false;
    watcher.install_directory(&root, &root).unwrap();

    assert_eq!(fake.calls().iter().filter(|call| matches!(call, Call::Watch(..))).count(), 2);
    assert_eq!(installed(&watcher, &root), Some(HashSet::from([root])));
}

#[test]
fn missing_nonrecursive_watch_is_removed_during_reconciliation() {
    if uses_recursive_root_watch() {
        return;
    }
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");
    let child = root.join("artist");
    watcher.install_directory(&root, &child).unwrap();

    *fake.unwatch_not_found.lock().unwrap() = true;
    watcher.retain_directories(&root, &HashSet::new()).unwrap();

    assert_eq!(installed(&watcher, &root), Some(HashSet::new()));
}

/// A removal that does not land puts back the watches it stopped.
#[test]
fn reinstall_puts_back_what_uninstall_stopped() {
    let fake = FakeWatches::default();
    let watcher = watcher(&fake);
    let root = PathBuf::from("/music");
    let child = root.join("artist");
    watcher.install_directory(&root, &root).unwrap();
    watcher.install_directory(&root, &child).unwrap();
    let before = installed(&watcher, &root);

    let snapshot = watcher.uninstall(&root);
    watcher.reinstall(&root, &snapshot).unwrap();

    assert_eq!(installed(&watcher, &root), before);
    assert!(fake
        .calls()
        .iter()
        .any(|call| matches!(call, Call::Watch(_, 2, path) if *path == root)));
}

/// The platform's own watch reaches the batches: a file written into a
/// watched folder arrives once that folder has gone quiet, in a batch
/// naming nothing outside it but the root, spelled as the root was given.
/// Where the platform has symlinks, the root is one: what FSEvents itself
/// reports is the folder it resolves to.
/// FSEvents can report the root's own creation, made just before the
/// watch, after the watch starts; a report of the root reads it whole and
/// takes the folder's events along.
#[tokio::test]
async fn a_written_file_arrives_as_its_folders_batch() {
    let temp = TestFolder::new();
    let library = temp.create_folder("library");
    #[cfg(unix)]
    let root = {
        let link = temp.join("link");
        temp.symlink(&library, &link);
        link
    };
    #[cfg(not(unix))]
    let root = library;
    let album = temp.create_folder(root.join("Album"));
    let (fs_tx, mut fs_rx) = mpsc::unbounded_channel();
    let watcher = FolderWatcher::new(fs_tx, bae_diagnostics::Diagnostics::noop());
    watcher.install_directory(&root, &root).unwrap();
    watcher.install_directory(&root, &album).unwrap();

    temp.write(album.join("01.flac"), b"audio");

    let deadline = tokio::time::Instant::now() + bae_util::test_channels::HANG_GUARD;
    loop {
        let report = tokio::time::timeout_at(deadline, fs_rx.recv())
            .await
            .expect("the written file was reported")
            .expect("the watch is still sending");
        let events = report.expect("the watch reports no error");
        if events.iter().flat_map(|event| &event.paths).any(|path| path.ends_with("01.flac")) {
            assert!(
                events
                    .iter()
                    .flat_map(|event| &event.paths)
                    .all(|path| path.starts_with(&album) || *path == root),
                "{events:?}"
            );
            break;
        }
    }
}

/// Reading a watched folder is no change to it, and a track then added to it
/// or taken out of it is one. The folder is written before the watch starts,
/// so on Windows its first reading is what brings the parent's listing of it
/// up to date. FSEvents can report writes made just before a watch starts, so
/// this is checked on the other platforms.
#[cfg(not(target_os = "macos"))]
#[tokio::test]
async fn reading_a_folder_reports_no_change_and_a_track_added_or_removed_does() {
    let temp = TestFolder::new();
    let root = temp.create_folder("library");
    let other = temp.create_folder(root.join("Other"));
    let album = temp.create_folder(other.join("Album"));
    let kept = temp.write(album.join("00.flac"), b"audio");
    let removed = temp.write(album.join("01.flac"), b"audio");
    let (fs_tx, mut fs_rx) = mpsc::unbounded_channel();
    let diagnostics = bae_diagnostics::Diagnostics::noop();
    let watcher = FolderWatcher::new(fs_tx, diagnostics.clone());
    for directory in [&root, &other, &album] {
        watcher.install_directory(&root, directory).unwrap();
    }

    // As a scan reads it: each folder listed, and a file read.
    assert_eq!(temp.entries(&other), ["Album"]);
    assert_eq!(temp.entries(&album), ["00.flac", "01.flac"]);
    temp.read(&kept);
    let added = temp.write(album.join("02.flac"), b"audio");
    temp.remove(&removed);

    // The watch reports in order and all of this is under `Other`, so what
    // the reading reported has arrived by the time both changes have.
    let mut changed = HashSet::new();
    let deadline = tokio::time::Instant::now() + bae_util::test_channels::HANG_GUARD;
    while !(changed.contains(&removed) && changed.contains(&added)) {
        let report = tokio::time::timeout_at(deadline, fs_rx.recv())
            .await
            .expect("both changes were reported")
            .expect("the watch is still sending");
        let events = report.expect("the watch reports no error");
        let events = super::super::without_late_records(events, &diagnostics).await;
        changed.extend(super::super::changed_paths(&events).into_iter().map(Path::to_path_buf));
    }
    assert_eq!(changed, HashSet::from([removed, added]));
}

/// The system's limit on watched directories is its own cause; any other
/// refusal is not.
#[test]
fn the_systems_limit_on_watched_directories_is_told_from_other_refusals() {
    let directory = Path::new("/music/a");
    let limit = watch_refusal(directory, &notify::Error::new(notify::ErrorKind::MaxFilesWatch));
    assert_eq!(limit.cause, UnwatchedCause::LimitReached);
    assert_eq!(limit.directory, directory);
    let other = watch_refusal(directory, &notify::Error::generic("no permission"));
    assert_eq!(other.cause, UnwatchedCause::Refused);
    assert_eq!(other.message, "no permission");
}
