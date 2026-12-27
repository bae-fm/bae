use std::{path::PathBuf, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    path_bytes,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_fake_core::{FakeImporter, OwedAnswers};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    import_folder_entry::{open_targets, ImportFolderEntry, OpenTarget},
    ui_store::{MainSection, UiStore},
};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext, WindowId};

struct Test {
    line: OwedAnswers,
    settling: Settling,
    importer: Arc<FakeImporter>,
    ui: Entity<UiStore>,
    alert: Entity<AppErrorAlert>,
    entry: ImportFolderEntry,
    directory: tempfile::TempDir,
    window: WindowId,
}

impl Test {
    #[expect(clippy::disallowed_methods, reason = "the test chooses folders outside any library")]
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let importer = FakeImporter::new(line.clone());
        let alert = cx.new(AppErrorAlert::new);
        let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
        let strings = cx.new(|_| {
            Strings::new(
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }
                    .resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            )
        });
        let entry = ImportFolderEntry::new(importer.clone(), ui.clone(), strings);
        let directory = tempfile::tempdir().unwrap();
        let window = WindowId::from(1);
        alert.update(cx, |alert, cx| alert.place_pending(window, cx));
        Self { line, settling, importer, ui, alert, entry, directory, window }
    }

    #[expect(clippy::disallowed_methods, reason = "the test chooses folders outside any library")]
    fn folder(&self, name: &str) -> PathBuf {
        let path = self.directory.path().join(name);
        std::fs::create_dir(&path).unwrap();
        path
    }

    fn take(&self, path: &std::path::Path, cx: &mut TestAppContext) {
        cx.update(|cx| self.entry.take(self.window, path, cx));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
    }

    fn added(&self) -> Vec<String> {
        self.line.arguments("add_watched_folder")
    }

    fn section(&self, cx: &TestAppContext) -> MainSection {
        self.ui.read_with(cx, |ui, _| ui.active_section())
    }

    fn error(&self, cx: &TestAppContext) -> Option<(String, Option<String>)> {
        self.alert.read_with(cx, |alert, _| {
            alert.shown_error(self.window).map(|error| (error.line.clone(), error.detail.clone()))
        })
    }
}

fn arguments(path: &std::path::Path) -> String {
    format!("{:?}", path_bytes(path))
}

#[gpui::test]
fn a_folder_goes_to_import_at_once(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let folder = test.folder("Album");
    test.take(&folder, cx);
    assert_eq!(test.section(cx), MainSection::Importing);
    test.settle(cx);
    assert_eq!(test.section(cx), MainSection::Importing);
    assert_eq!(test.added(), [arguments(&folder)]);
    assert_eq!(test.error(cx), None);
}

#[gpui::test]
fn failure_is_reported(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    *test.importer.add_failure.lock().unwrap() =
        Some(BridgeError::diagnostic(BridgeErrorCategory::Config, "refused"));
    let folder = test.folder("Album");
    test.take(&folder, cx);
    test.settle(cx);
    let (line, _) = test.error(cx).expect("the failed add is shown");
    assert!(line.starts_with("Could not add folder: "), "{line}");
}

#[gpui::test]
fn an_overlap_shows_both_folders(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let detail = "watched folders cannot overlap: /Music/Album conflicts with /Music";
    let overlap = BridgeError::diagnostic(BridgeErrorCategory::WatchedFolderOverlap, detail);
    let words = overlap.display_error(&crate::test_strings::english()).unwrap().line;
    *test.importer.add_failure.lock().unwrap() = Some(overlap);
    let folder = test.folder("Album");
    test.take(&folder, cx);
    test.settle(cx);
    let (line, shown) = test.error(cx).expect("the overlap is shown");
    assert!(line.starts_with("Could not add folder: "), "{line}");
    assert!(line.contains(&words), "{line}");
    assert_eq!(shown.as_deref(), Some(detail));
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the test chooses a file outside any library")]
fn a_file_is_refused(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let file = test.directory.path().join("01 Track.flac");
    std::fs::write(&file, []).unwrap();
    test.take(&file, cx);
    test.settle(cx);
    assert!(test.added().is_empty());
    assert_eq!(test.section(cx), MainSection::Library);
    assert_eq!(test.error(cx).unwrap().0, "Choose a folder to import, not a file");
}

/// Takes the folder at `path`, which can't be read: nothing is added, and the alert says `why`
/// in plain words, with the system's error as its details.
#[expect(clippy::disallowed_methods, reason = "the test chooses paths outside any library")]
fn take_unread(test: &Test, path: &std::path::Path, why: &str, cx: &mut TestAppContext) {
    let system = std::fs::metadata(path).unwrap_err().to_string();
    test.take(path, cx);
    test.settle(cx);
    assert!(test.added().is_empty());
    assert_eq!(test.section(cx), MainSection::Library);
    let line = format!("Could not add folder: {why}");
    assert_eq!(test.error(cx), Some((line, Some(system))));
}

#[gpui::test]
fn a_folder_that_is_gone_says_so(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let gone = test.directory.path().join("Gone");
    take_unread(&test, &gone, "The folder is no longer there.", cx);
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the test chooses paths outside any library")]
fn a_folder_that_cannot_be_read_says_so(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let file = test.directory.path().join("notes.txt");
    std::fs::write(&file, []).unwrap();
    take_unread(&test, &file.join("Album"), "bae could not read this folder.", cx);
}

#[gpui::test]
#[expect(clippy::disallowed_methods, reason = "the test chooses a file outside any library")]
fn every_dropped_folder_is_taken_in(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let first = test.folder("First");
    let second = test.folder("Second");
    let file = test.directory.path().join("notes.txt");
    std::fs::write(&file, []).unwrap();
    let targets =
        open_targets(test.directory.path(), &["First".into(), second.clone().into(), file.into()]);
    cx.update(|cx| test.entry.open(test.window, targets, cx));
    test.settle(cx);
    let mut added = test.added();
    added.sort();
    let mut expected = [arguments(&first), arguments(&second)];
    expected.sort();
    assert_eq!(added, expected);
}

#[gpui::test]
fn an_address_elsewhere_is_reported(cx: &mut TestAppContext) {
    let test = Test::new(cx);
    let targets = open_targets(test.directory.path(), &["https://example.com/music".into()]);
    cx.update(|cx| test.entry.open(test.window, targets, cx));
    test.settle(cx);
    assert!(test.added().is_empty());
    assert_eq!(
        test.error(cx).unwrap().0,
        "https://example.com/music is not a folder on this computer."
    );
}

#[gpui::test]
fn open_arguments_name_local_paths(_cx: &mut TestAppContext) {
    let targets = open_targets(
        std::path::Path::new("/home/listener"),
        &[
            "Music".into(),
            "/media/50%25 off".into(),
            "file:///media/50%25%20off".into(),
            "file://localhost/media/Music".into(),
            "file://elsewhere/media/Music".into(),
            "smb://elsewhere/Music".into(),
        ],
    );
    assert_eq!(
        targets,
        [
            OpenTarget::Path("/home/listener/Music".into()),
            OpenTarget::Path("/media/50%25 off".into()),
            OpenTarget::Path("/media/50% off".into()),
            OpenTarget::Path("/media/Music".into()),
            OpenTarget::Address("file://elsewhere/media/Music".into()),
            OpenTarget::Address("smb://elsewhere/Music".into()),
        ]
    );
}
