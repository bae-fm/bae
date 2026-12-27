use bae_gpui_bae_kit::{BridgeError, BridgeStorageFailure, BridgeStorageFolder};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, TestAppContext};

use super::folder_picker_window::{dropbox, one_drive, FolderPickerWindow};
use crate::storage_fixtures::storage_refusal;

const TAKEN: &str = "That name is taken";
const NOT_EMPTY: &str = "Folder occupied";

fn shows(picker: &mut FolderPickerWindow, word: &str) -> bool {
    picker.words().iter().any(|painted| painted == word)
}

#[gpui::test]
async fn a_press_chooses_a_folder_and_its_chevron_opens_it(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_one_drive(vec![one_drive("Music")]).await;
    let inside = one_drive("Music").location;
    picker.fake.replies.lock().unwrap().onedrive_folders.set(inside, vec![Ok(Vec::new())]);

    picker.click("Press the row", "folder-0");
    assert_eq!(picker.chosen().as_deref(), Some("Music"));
    assert_eq!(picker.marks("Music"), [true]);
    assert_eq!(picker.path(), ["OneDrive"]);

    let reason = "the answer draws once, and the focused chevron leaving with its list once more";
    let budget = WorkBudget::discrete("Press the chevron").allow_draws(4, reason);
    picker.window.component.counted(budget, |window| window.click("folder-open-0"));
    assert_eq!(picker.path(), ["OneDrive", "Music"]);
    assert!(shows(&mut picker, "No folders here yet"));

    let root = one_drive("OneDrive").location;
    let folders = vec![Ok(vec![one_drive("Music")])];
    picker.fake.replies.lock().unwrap().onedrive_folders.set(root, folders);
    picker.click_for_answer("Press Up", "folder-up");
    assert_eq!(picker.path(), ["OneDrive"]);
    picker.finish();
}

#[gpui::test]
async fn two_folders_with_one_name_are_two_rows(_cx: &mut TestAppContext) {
    let first = dropbox("Music");
    let second = BridgeStorageFolder { location: dropbox("Shared").location, ..first.clone() };
    let mut picker = FolderPickerWindow::open_dropbox(vec![first, second.clone()]).await;

    picker.click("Press the second row", "folder-1");

    let chosen = picker.chosen_folder().map(|folder| folder.location);
    assert_eq!(chosen, Some(second.location));
    assert_eq!(picker.marks("Music"), [false, true]);
    picker.finish();
}

#[gpui::test]
async fn a_new_folder_is_made_and_chosen(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("Music")]).await;
    let made = vec![Ok(dropbox("b"))];
    picker.fake.replies.lock().unwrap().make_dropbox_folder.set("b".into(), made);

    picker.start_naming();
    picker.window.component.input("Type the name", |window| window.type_text("b"));
    picker.click_for_answer("Press Create", "folder-create");

    assert_eq!(picker.chosen().as_deref(), Some("b"));
    assert_eq!(picker.marks("Music"), [false]);
    assert_eq!(picker.marks("b"), [true]);
    assert!(!shows(&mut picker, "Create"), "the name field left");
    assert!(!picker.is_naming());
    picker.finish();
}

#[gpui::test]
async fn a_taken_name_is_said_and_keeps_the_field(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("M")]).await;
    let taken = vec![Err(storage_refusal(BridgeStorageFailure::AlreadyExists))];
    picker.fake.replies.lock().unwrap().make_dropbox_folder.set("M".into(), taken);

    picker.start_naming();
    picker.window.component.input("Type the name", |window| window.type_text("M"));
    let budget = WorkBudget::discrete("Press Enter").allow_draws(3, "the answer draws once");
    picker.window.component.counted(budget, |window| window.shortcut("enter"));

    assert!(shows(&mut picker, TAKEN));
    assert!(!shows(&mut picker, NOT_EMPTY));
    assert!(picker.is_naming());
    picker.finish();
}

#[gpui::test]
async fn escape_leaves_the_name_field(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("Music")]).await;
    picker.start_naming();
    assert!(shows(&mut picker, "Create"));
    picker.window.component.input("Press Escape", |window| window.shortcut("escape"));
    assert!(!shows(&mut picker, "Create"), "the name field left");
    assert!(!picker.is_naming());
    picker.finish();
}

#[gpui::test]
async fn a_folder_that_holds_files_is_said(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("Music")]).await;
    picker.click("Press the row", "folder-0");
    let not_empty = storage_refusal(BridgeStorageFailure::OwnLocationRequired);
    picker.change(|browser, cx| assert!(browser.place(&not_empty, cx)));

    assert!(shows(&mut picker, NOT_EMPTY));
    assert!(shows(&mut picker, "Choose an empty folder or make a new one."));
    assert!(!shows(&mut picker, TAKEN));
    picker.finish();
}

#[gpui::test]
async fn a_folder_that_holds_files_replaces_a_taken_name(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("M")]).await;
    let taken = vec![Err(storage_refusal(BridgeStorageFailure::AlreadyExists))];
    picker.fake.replies.lock().unwrap().make_dropbox_folder.set("M".into(), taken);
    picker.start_naming();
    picker.window.component.input("Type the name", |window| window.type_text("M"));
    picker.window.component.input("Press Enter", |window| window.shortcut("enter"));
    assert!(shows(&mut picker, TAKEN));

    picker.click("Press the row", "folder-0");
    let not_empty = storage_refusal(BridgeStorageFailure::OwnLocationRequired);
    picker.change(|browser, cx| assert!(browser.place(&not_empty, cx)));

    assert!(shows(&mut picker, NOT_EMPTY));
    assert!(!shows(&mut picker, TAKEN));
    picker.finish();
}

#[gpui::test]
async fn a_failed_read_keeps_the_earlier_folders(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_one_drive(vec![one_drive("Music")]).await;
    let inside = one_drive("Music").location;
    let offline = BridgeError::diagnostic(
        bae_gpui_bae_kit::BridgeErrorCategory::Network,
        "The drive did not answer",
    );
    picker.fake.replies.lock().unwrap().onedrive_folders.set(inside, vec![Err(offline)]);

    picker.click_for_answer("Press the chevron", "folder-open-0");

    assert_eq!(picker.path(), ["OneDrive"]);
    assert!(shows(&mut picker, "Music"));
    assert!(shows(&mut picker, "Details"));
    picker.finish();
}

#[gpui::test]
async fn a_failed_first_read_shows_only_the_failure(_cx: &mut TestAppContext) {
    let offline = BridgeError::diagnostic(
        bae_gpui_bae_kit::BridgeErrorCategory::Network,
        "The drive did not answer",
    );
    let mut picker = FolderPickerWindow::open_dropbox_failing(offline).await;

    assert!(shows(&mut picker, "Details"));
    assert!(!shows(&mut picker, "Choose an empty shared folder for this library."));
    picker.finish();
}

#[gpui::test]
async fn a_long_folder_name_keeps_to_one_line(_cx: &mut TestAppContext) {
    let long = "A folder name too long for one line. ".repeat(6);
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox(&long), dropbox("Music")]).await;

    let painted = picker.window.component.input.painted_texts();
    let height = |words: &str| {
        let (_, bounds) = painted.iter().find(|(text, _)| text == words).expect("the row paints");
        bounds.size.height
    };
    assert_eq!(height(&long), height("Music"));
    picker.finish();
}

#[gpui::test]
async fn a_late_answer_for_a_folder_left_changes_no_row(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_one_drive(vec![one_drive("Music")]).await;
    let inside = one_drive("Music").location;
    let late = vec![Ok(vec![one_drive("Albums")])];
    picker.fake.replies.lock().unwrap().onedrive_folders.set(inside, late);
    let line = picker.window.component.app.host.line.clone();
    line.hold("onedrive_folders");
    picker.window.component.input.click("folder-open-0");

    picker.leave();
    line.release("onedrive_folders");
    line.hand_on_next();
    picker.window.component.app.settle().unwrap();

    assert_eq!(picker.path(), ["OneDrive"]);
    assert!(shows(&mut picker, "Music"));
    assert!(!shows(&mut picker, "Albums"));
    picker.finish();
}

#[gpui::test]
async fn a_long_list_scrolls_inside_the_picker(_cx: &mut TestAppContext) {
    let folders = (0..40).map(|number| dropbox(&format!("Folder {number}"))).collect();
    let mut picker = FolderPickerWindow::open_dropbox(folders).await;
    assert!(shows(&mut picker, "Folder 0"));
    assert!(!shows(&mut picker, "Folder 39"), "rows past the sixth are not read yet");

    picker.window.component.input("Scroll to the end", |window| {
        window.wheel(point(px(400.), px(120.)), point(0., -100.));
    });

    assert!(shows(&mut picker, "Folder 39"));
    assert!(!shows(&mut picker, "Folder 0"));
    picker.finish();
}
