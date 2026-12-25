use bae_gpui_bae_kit::{
    BridgeNamePatternError, BridgeSaveFilenamePattern, BridgeSaveFilenamePiece as File,
    BridgeSaveFilenameValue, BridgeSaveFolderPattern, BridgeSaveFolderPiece as Folder,
    BridgeSaveFolderValue, BridgeSaveNameNote, BridgeSaveNamePreviewPart,
};
use bae_gpui_fake_core::{FakeLibrary, FakeStoredSettings};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, TestAppContext};

use super::Settings;

fn preview(words: &str) -> BridgeSaveNameNote {
    BridgeSaveNameNote::Preview {
        parts: vec![BridgeSaveNamePreviewPart::Text { text: words.into() }],
    }
}

fn typed_file(words: &str) -> File {
    File::Text { text: words.into() }
}

fn typed_folder(words: &str) -> Folder {
    Folder::Text { text: words.into() }
}

fn file_pattern(pieces: Vec<File>, shown: &str) -> BridgeSaveFilenamePattern {
    BridgeSaveFilenamePattern { pieces, note: preview(shown), add_values: None }
}

fn folder_pattern(pieces: Vec<Folder>, shown: &str) -> BridgeSaveFolderPattern {
    BridgeSaveFolderPattern { pieces, note: preview(shown), add_values: None }
}

/// The file name pattern with the track number after its words.
fn with_track_number() -> Vec<File> {
    vec![typed_file("Copy "), File::Value { value: BridgeSaveFilenameValue::TrackNumber }]
}

/// The pane, taller than it is as it opens, so that both name fields show, over a library whose
/// file and folder patterns are `file` and the words "Copy ".
async fn open_names(mut library: FakeLibrary, file: Vec<File>, file_shown: &str) -> Settings {
    let saving = &mut library.seed.as_mut().expect("the library has a seed").saving;
    saving.filename_pattern = BridgeSaveFilenamePattern {
        add_values: saving.filename_pattern.add_values.clone(),
        ..file_pattern(file, file_shown)
    };
    saving.folder_pattern = BridgeSaveFolderPattern {
        add_values: saving.folder_pattern.add_values.clone(),
        ..folder_pattern(vec![typed_folder("Copy ")], "Copy ")
    };
    let mut settings = Settings::open(library).await;
    settings.window.click("settings-pane-6");
    settings.window.resize(size(px(690.), px(1000.)));
    settings.app.settle().expect("the Save as pane shows");
    settings
}

fn shows(settings: &mut Settings, text: &str) {
    let texts = settings.texts();
    assert!(texts.contains(&text.to_string()), "{texts:?}");
}

fn scripted(script: fn(&FakeStoredSettings)) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.script_saving = Some(script);
    library
}

#[gpui::test]
async fn adding_a_track_number_updates_the_file_name_preview(_cx: &mut TestAppContext) {
    let library = scripted(|stored| {
        let answer = file_pattern(with_track_number(), "Copy 04.flac");
        let mut filenames = stored.filenames.lock().unwrap();
        filenames.set(with_track_number(), vec![Ok(answer)]);
    });
    let mut settings = open_names(library, vec![typed_file("Copy ")], "Copy .flac").await;

    let budget = WorkBudget::discrete("adding_a_track_number_updates_the_file_name_preview")
        .allow_draws(4, "the press, the release, the chip and core's preview");
    settings.interaction(budget, |window| window.click("save-name-file-add-trackNumber"));

    assert_eq!(settings.writes("set_filename_pieces"), [format!("{:?}", with_track_number())]);
    shows(&mut settings, "Preview: Copy 04.flac");
    settings.finish();
}

#[gpui::test]
async fn adding_a_catalog_number_updates_the_folder_name_preview(_cx: &mut TestAppContext) {
    fn pieces() -> Vec<Folder> {
        let number = Folder::Value { value: BridgeSaveFolderValue::CatalogNumber };
        vec![typed_folder("Copy "), number]
    }
    let library = scripted(|stored| {
        let mut folders = stored.folders.lock().unwrap();
        folders.set(pieces(), vec![Ok(folder_pattern(pieces(), "Copy HR-1042"))]);
    });
    let mut settings = open_names(library, vec![typed_file("Copy ")], "Copy .flac").await;

    let budget = WorkBudget::discrete("adding_a_catalog_number_updates_the_folder_name_preview")
        .allow_draws(4, "the press, the release, the chip and core's preview");
    settings.interaction(budget, |window| window.click("save-name-folder-add-catalogNumber"));

    assert_eq!(settings.writes("set_folder_pieces"), [format!("{:?}", pieces())]);
    shows(&mut settings, "Preview: Copy HR-1042");
    settings.finish();
}

#[gpui::test]
async fn editing_filename_updates_its_preview(_cx: &mut TestAppContext) {
    let library = scripted(|stored| {
        let mut filenames = stored.filenames.lock().unwrap();
        for words in ["Copy C", "Copy CD"] {
            let pieces = vec![typed_file(words)];
            let answer = file_pattern(pieces.clone(), &format!("{words}.flac"));
            filenames.set(pieces, vec![Ok(answer)]);
        }
    });
    let mut settings = open_names(library, vec![typed_file("Copy ")], "Copy .flac").await;
    settings.window.click("save-name-file");
    settings.window.shortcut("end");
    settings.app.settle().expect("the field takes the keys");

    let budget = WorkBudget::discrete("editing_filename_updates_its_preview")
        .allow_draws(6, "two keys, and core's preview of each");
    settings.interaction(budget, |window| window.type_text("CD"));

    let sent = ["Copy C", "Copy CD"].map(|words| format!("{:?}", vec![typed_file(words)]));
    assert_eq!(settings.writes("set_filename_pieces"), sent);
    shows(&mut settings, "Preview: Copy CD.flac");
    settings.finish();
}

#[gpui::test]
async fn editing_folder_name_updates_its_preview(_cx: &mut TestAppContext) {
    let library = scripted(|stored| {
        let mut folders = stored.folders.lock().unwrap();
        for words in ["Copy L", "Copy LP"] {
            let pieces = vec![typed_folder(words)];
            folders.set(pieces.clone(), vec![Ok(folder_pattern(pieces, words))]);
        }
    });
    let mut settings = open_names(library, vec![typed_file("Copy ")], "Copy .flac").await;
    settings.window.click("save-name-folder");
    settings.window.shortcut("end");
    settings.app.settle().expect("the field takes the keys");

    let budget = WorkBudget::discrete("editing_folder_name_updates_its_preview")
        .allow_draws(6, "two keys, and core's preview of each");
    settings.interaction(budget, |window| window.type_text("LP"));

    let sent = ["Copy L", "Copy LP"].map(|words| format!("{:?}", vec![typed_folder(words)]));
    assert_eq!(settings.writes("set_folder_pieces"), sent);
    shows(&mut settings, "Preview: Copy LP");
    settings.finish();
}

/// The pane over the pattern with a chip, after `keys` with the caret in the file name field.
async fn remove_the_chip(name: &'static str, keys: &str) {
    let library = scripted(|stored| {
        let pieces = vec![typed_file("Copy ")];
        let mut filenames = stored.filenames.lock().unwrap();
        filenames.set(pieces.clone(), vec![Ok(file_pattern(pieces, "Copy .flac"))]);
    });
    let mut settings = open_names(library, with_track_number(), "Copy 04.flac").await;
    settings.window.click("save-name-file");
    settings.window.shortcut("end");
    settings.app.settle().expect("the field takes the keys");
    shows(&mut settings, "Preview: Copy 04.flac");

    let budget = WorkBudget::discrete(name).allow_draws(3, "the key and core's preview");
    settings.interaction(budget, |window| window.shortcut(keys));

    let sent = format!("{:?}", vec![typed_file("Copy ")]);
    assert_eq!(settings.writes("set_filename_pieces"), [sent]);
    shows(&mut settings, "Preview: Copy .flac");
    settings.finish();
}

#[gpui::test]
async fn deleting_after_a_chip_removes_the_value(_cx: &mut TestAppContext) {
    remove_the_chip("deleting_after_a_chip_removes_the_value", "backspace").await;
}

#[gpui::test]
async fn deleting_before_a_chip_removes_the_value(_cx: &mut TestAppContext) {
    remove_the_chip("deleting_before_a_chip_removes_the_value", "left delete").await;
}

#[gpui::test]
async fn an_undo_right_after_a_pattern_write_returns_is_stored(_cx: &mut TestAppContext) {
    let library = scripted(|stored| {
        let mut filenames = stored.filenames.lock().unwrap();
        for (pieces, shown) in
            [(vec![typed_file("Copy ")], "Copy .flac"), (with_track_number(), "Copy 04.flac")]
        {
            filenames.set(pieces.clone(), vec![Ok(file_pattern(pieces, shown))]);
        }
    });
    let mut settings = open_names(library, with_track_number(), "Copy 04.flac").await;
    settings.window.click("save-name-file");
    settings.window.shortcut("end");
    settings.app.settle().expect("the field takes the keys");

    let line = settings.app.host.line.clone();
    let budget = WorkBudget::discrete("an_undo_right_after_a_pattern_write_returns_is_stored")
        .allow_draws(6, "two keys, and core's preview of each");
    settings.interaction(budget, |window| {
        window.shortcut("backspace");
        // The write stores, the pane takes core's preview and the write returns. The next key
        // follows at once.
        line.drawn_at_each_answer(|| window.visual.run_until_parked());
        assert_eq!(line.snapshot().pending_calls, []);
        window.shortcut("ctrl-z");
    });

    let sent = [vec![typed_file("Copy ")], with_track_number()].map(|sent| format!("{sent:?}"));
    assert_eq!(settings.writes("set_filename_pieces"), sent);
    shows(&mut settings, "Preview: Copy 04.flac");
    settings.finish();
}

#[gpui::test]
async fn clearing_the_file_name_shows_its_error_line(_cx: &mut TestAppContext) {
    let library = scripted(|stored| {
        let note = BridgeSaveNameNote::Invalid { error: BridgeNamePatternError::Empty };
        let answer = BridgeSaveFilenamePattern { pieces: vec![], note, add_values: None };
        stored.filenames.lock().unwrap().set(vec![], vec![Ok(answer)]);
    });
    let mut settings = open_names(library, vec![typed_file("Copy ")], "Copy .flac").await;
    settings.window.click("save-name-file");
    settings.window.shortcut("ctrl-a");
    settings.app.settle().expect("the field takes the keys");

    let budget = WorkBudget::discrete("clearing_the_file_name_shows_its_error_line")
        .allow_draws(3, "the key and core's reason");
    settings.interaction(budget, |window| window.shortcut("backspace"));

    assert_eq!(settings.writes("set_filename_pieces"), ["[]"]);
    shows(&mut settings, "A name cannot be empty.");
    settings.finish();
}

/// Clicking into the name field `field` comes to rest, with the field taking the keys.
async fn focus_a_name_field(field: &'static str, label: &str) {
    let mut settings =
        open_names(FakeLibrary::new("library-1"), vec![typed_file("Copy ")], "Copy ").await;
    settings.read_aloud();
    settings.window.click(field);
    settings.app.settle().expect("the field's layout comes to rest");
    assert_eq!(settings.window.focused_aria()["label"], label);
    settings.finish();
}

#[gpui::test]
async fn focusing_the_file_name_field_settles_layout(_cx: &mut TestAppContext) {
    focus_a_name_field("save-name-file", "File name").await;
}

#[gpui::test]
async fn focusing_the_folder_name_field_settles_layout(_cx: &mut TestAppContext) {
    focus_a_name_field("save-name-folder", "Folder name").await;
}

#[gpui::test]
async fn a_refused_pattern_write_shows_why_and_the_stored_pattern(_cx: &mut TestAppContext) {
    // The fake refuses a pattern that the test gives it no answer for.
    let mut settings =
        open_names(FakeLibrary::new("library-1"), vec![typed_file("Copy ")], "Copy .flac").await;
    settings.read_aloud();
    settings.window.click("save-name-file");
    settings.window.shortcut("end");
    settings.window.type_text("x");
    settings.app.settle().expect("the refused write returns");

    assert!(settings.window.alert_message().is_some());
    let field = settings.node("TextInput", "File name");
    assert_eq!(field["aria"]["value"], "Copy ");
    settings.finish();
}
