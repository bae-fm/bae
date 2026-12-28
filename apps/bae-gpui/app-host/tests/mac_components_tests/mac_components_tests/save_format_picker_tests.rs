//! The format pop-up of a save over the fake core's formats.

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory, BridgeSavePreset,
};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_services::outputs::AddedSavePreset;
use gpui::TestAppContext;

use super::save_stage::{flac, mp3, Saving};
use crate::test_strings::english;

fn two() -> Vec<BridgeSavePreset> {
    vec![flac("a", "FLAC"), mp3("b", "Phone")]
}

/// The words the window paints, in paint order: the pop-up's value, then the
/// open menu's lines.
fn painted(saving: &mut Saving) -> Vec<String> {
    saving.stage.input.painted_texts().into_iter().map(|(text, _)| text).collect()
}

#[gpui::test]
async fn each_format_keeps_its_item(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "b", |_| {}).await;
    saving.add_picker();
    saving.open_formats();
    assert_eq!(painted(&mut saving), ["Phone", "FLAC", "Phone", "Edit formats…"]);

    saving.stage.input.activate_accessibility();
    saving.stage.app.settle().unwrap();
    let tree = saving.stage.input.tree();
    let toggled: Vec<_> = tree["nodes"]
        .as_object()
        .unwrap()
        .values()
        .filter(|node| node["aria"]["role"] == "MenuItemRadio")
        .filter(|node| node["aria"]["toggled"] == "True")
        .map(|node| node["aria"]["label"].clone())
        .collect();
    assert_eq!(toggled, ["Phone"], "{tree}");
    saving.finish();
}

#[gpui::test]
async fn menu_ends_in_edit_formats(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    saving.add_picker();
    saving.open_formats();
    assert_eq!(painted(&mut saving), ["FLAC", "FLAC", "Edit formats…"]);
    // The line between them is the second of three.
    let line = |saving: &mut Saving, id| saving.stage.input.visual.debug_bounds(id);
    assert!(line(&mut saving, "menu-line-2").is_some());
    assert!(line(&mut saving, "menu-line-3").is_none());
    saving.finish();
}

#[gpui::test]
async fn edit_formats_opens_and_keeps_the_choice(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "a", |_| {}).await;
    let picker = saving.add_picker();
    saving.open_formats();
    saving.choose_line("Choose Edit formats", 3, "menu-line-3");
    assert_eq!(painted(&mut saving), ["FLAC"]);
    assert_eq!(*saving.edited.borrow(), 1);
    assert_eq!(saving.chosen(&picker).0, "a");
    saving.finish();
}

#[gpui::test]
async fn picking_reports_the_format(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "a", |_| {}).await;
    let picker = saving.add_picker();
    saving.open_formats();
    saving.choose_line("Pick a format", 4, "menu-line-1");
    assert_eq!(painted(&mut saving), ["Phone"]);
    assert_eq!(saving.chosen(&picker), ("b".into(), "mp3".into()));
    assert!(saving.has_called("save_choice.select", "b"));
    saving.finish();
}

#[gpui::test]
async fn an_added_format_is_chosen(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    let picker = saving.add_picker();
    saving.add(mp3("c", "Car"));
    assert_eq!(saving.chosen(&picker).0, "c");
    assert_eq!(painted(&mut saving), ["Car"]);
    saving.finish();
}

#[gpui::test]
async fn an_added_format_waits_for_its_row(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    let picker = saving.add_picker();
    let outputs = saving.outputs.clone();
    outputs.update(&mut saving.stage.app.cx, |_, cx| cx.emit(AddedSavePreset("c".into())));
    saving.stage.app.settle().unwrap();
    assert_eq!(saving.chosen(&picker).0, "a");

    let stored = saving.handle.clone();
    let new_presets = &stored.settings().stored.new_presets;
    new_presets.lock().unwrap().set("0".into(), vec![Ok(mp3("c", "Car"))]);
    saving
        .stage
        .app
        .cx
        .foreground_executor()
        .spawn(async move {
            stored.settings().stored.add_new_save_preset("0".into()).await.unwrap();
        })
        .detach();
    saving.stage.app.settle().unwrap();
    assert_eq!(saving.chosen(&picker).0, "c");
    assert_eq!(painted(&mut saving), ["Car"]);
    saving.finish();
}

#[gpui::test]
async fn an_added_format_is_chosen_in_every_panel(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    let first = saving.add_picker();
    let second = saving.add_picker();
    saving.add(mp3("c", "Car"));
    assert_eq!(saving.chosen(&first).0, "c");
    assert_eq!(saving.chosen(&second).0, "c");
    saving.finish();
}

#[gpui::test]
async fn a_later_panel_starts_with_the_last_used(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    saving.add(mp3("c", "Car"));
    let picker = saving.add_picker();
    assert_eq!(saving.chosen(&picker).0, "a");
    saving.finish();
}

#[gpui::test]
async fn a_closed_panel_ignores_an_addition(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    saving.add_picker();
    saving.close_pickers();
    saving.add(mp3("c", "Car"));
    assert!(!saving.has_called("save_choice.select", "c"));
    saving.finish();
}

#[gpui::test]
async fn a_rename_shows(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "b", |_| {}).await;
    let picker = saving.add_picker();
    let outputs = saving.outputs.clone();
    let write = outputs.read_with(&saving.stage.app.cx, |outputs, _| {
        outputs.rename_save_preset("b".into(), "Car".into())
    });
    saving.run(write);
    assert_eq!(saving.chosen(&picker).0, "b");
    assert_eq!(painted(&mut saving), ["Car"]);
    saving.finish();
}

#[gpui::test]
async fn deleting_the_chosen_format_shows_the_last_used(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "a", |_| {}).await;
    let picker = saving.add_picker();
    saving.open_formats();
    saving.choose_line("Pick a format", 4, "menu-line-1");
    assert_eq!(saving.chosen(&picker).0, "b");
    let write = saving
        .outputs
        .read_with(&saving.stage.app.cx, |outputs, _| outputs.delete_save_preset("b".into()));
    saving.run(write);
    assert_eq!(saving.chosen(&picker).0, "a");
    assert_eq!(painted(&mut saving), ["FLAC"]);
    saving.finish();
}

#[gpui::test]
async fn a_read_with_no_chosen_format_fails(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(two(), "b", |_| {}).await;
    let picker = saving.add_picker();

    saving.handle.settings().stored.mark_no_format_chosen();
    saving.stage.app.settle().unwrap();

    let failures = saving.formats_failures.take();
    let [failure] = failures.as_slice() else { panic!("one failed read: {failures:?}") };
    assert!(matches!(
        failure,
        BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. }
    ));
    assert_eq!(failure.localized_line(&english()).as_deref(), Some("Something went wrong."));
    let report = ("Read the save formats".into(), "the read marked no format chosen".into());
    assert_eq!(saving.bugs.reports(), [report]);
    assert_eq!(saving.chosen(&picker).0, "b");
    assert_eq!(painted(&mut saving), ["Phone"]);
    saving.finish();
}
