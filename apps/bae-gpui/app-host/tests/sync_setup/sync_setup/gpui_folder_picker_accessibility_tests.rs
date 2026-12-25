use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;
use serde_json::Value;

use super::folder_picker_window::{dropbox, one_drive, FolderPickerWindow};

fn activate(picker: &mut FolderPickerWindow) {
    picker.window.component.counted(
        WorkBudget::discrete("Activate accessibility")
            .allow_draws(1, "GPUI publishes the accessibility tree"),
        |input| input.activate_accessibility(),
    );
}

/// The words the screen reader says of each node that has any.
fn words(read: &[Value]) -> Vec<&str> {
    read.iter()
        .filter_map(|node| node["label"].as_str().or_else(|| node["value"].as_str()))
        .collect()
}

fn buttons(read: &[Value]) -> Vec<&str> {
    let buttons = read.iter().filter(|node| node["role"] == "Button");
    buttons.map(|node| node["label"].as_str().expect("a button has a name")).collect()
}

#[gpui::test]
async fn reads_heading_before_folder_rows(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("Music")]).await;
    picker.change(|browser, cx| browser.select(dropbox("Music"), cx));
    activate(&mut picker);

    let read = picker.window.component.input.read_aria();
    let heading = "Choose an empty shared folder for this library.";
    assert_eq!(words(&read), [heading, "Music"], "{read:?}");
    picker.finish();
}

#[gpui::test]
async fn reads_the_message_of_an_empty_list(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(Vec::new()).await;
    activate(&mut picker);

    let read = picker.window.component.input.read_aria();
    let heading = "Choose an empty shared folder for this library.";
    assert_eq!(words(&read), [heading, "No shared folders yet"], "{read:?}");
    picker.finish();
}

#[gpui::test]
async fn choosing_a_dropbox_folder(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_dropbox(vec![dropbox("Music")]).await;
    activate(&mut picker);
    let tree = picker.window.component.input.read_aria();
    assert_eq!(buttons(&tree), ["Music"], "{tree:?}");

    picker.window.component.input("Choose Music", |window| {
        window.screen_reader_click("Button", "Music");
    });
    assert_eq!(picker.chosen().as_deref(), Some("Music"));
    let tree = picker.window.component.input.read_aria();
    let music = tree.iter().find(|node| node["label"] == "Music" && node["role"] == "Button");
    assert_eq!(music.expect("the folder is a button")["selected"], true, "{tree:?}");
    picker.finish();
}

#[gpui::test]
async fn choosing_and_opening_the_folder(_cx: &mut TestAppContext) {
    let mut picker = FolderPickerWindow::open_one_drive(vec![one_drive("Music")]).await;
    let inside = one_drive("Music").location;
    picker.fake.replies.lock().unwrap().onedrive_folders.set(inside, vec![Ok(Vec::new())]);
    activate(&mut picker);
    let tree = picker.window.component.input.read_aria();
    assert_eq!(buttons(&tree), ["Music", "Open folder"], "{tree:?}");

    picker.window.component.input("Choose Music", |window| {
        window.screen_reader_click("Button", "Music");
    });
    assert_eq!(picker.chosen().as_deref(), Some("Music"));
    let tree = picker.window.component.input.read_aria();
    let music = tree.iter().find(|node| node["label"] == "Music" && node["role"] == "Button");
    assert_eq!(music.expect("the folder is a button")["selected"], true, "{tree:?}");

    let budget = WorkBudget::discrete("Open the folder").allow_draws(3, "the answer draws once");
    picker.window.component.counted(budget, |window| {
        window.screen_reader_click("Button", "Open folder");
    });
    assert_eq!(picker.path(), ["OneDrive", "Music"]);
    picker.finish();
}
