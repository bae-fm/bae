//! A track's Save as: the sheet with the format, then the system's save dialog.

use std::{
    cell::{Cell, RefCell},
    path::PathBuf,
    rc::Rc,
};

use bae_gpui_album_tracks::ChooseSaveFile;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeError, BridgeErrorCategory, BridgeSaveBitDepth,
    BridgeSaveCodec,
};
use bae_gpui_fake_core::FakeFilePicker;
use bae_gpui_services::file_panels::{FilePanel, FilePanelError, FilePanelSession, FilePanels};
use gpui::TestAppContext;

use crate::{
    mac_components_tests::save_stage::{flac, mp3, preset, Saving},
    test_strings::english,
};

async fn one_sheet() -> Saving {
    let mut saving = Saving::open(vec![flac("a", "FLAC"), mp3("b", "Phone")], "a", |_| {}).await;
    saving.start("track-4");
    saving
}

fn in_music(name: &str) -> (Option<PathBuf>, String) {
    (Some("/music".into()), name.into())
}

#[gpui::test]
async fn save_keeps_stem_through_preset_change(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.start("track-7");
    let car = preset("c", "Car", BridgeSaveCodec::Aac { bitrate_kbps: 256 });
    saving.add(car);
    saving.stage.input("Continue", |window| window.click("save-continue"));
    assert_eq!(saving.dialog(), (None, "04 Low Tide Hours.m4a".into()));

    let travel =
        preset("d", "Travel", BridgeSaveCodec::Wav { bit_depth: BridgeSaveBitDepth::SameAsSource });
    saving.add(travel);
    saving.choose("/music/Tide.m4a");
    assert_eq!(saving.dialog(), in_music("Tide.wav"));
    saving.answer(Ok(None));
    assert!(saving.dialogs.borrow().is_empty());
    assert!(saving.saves().is_empty());

    saving.stage.input("Continue again", |window| window.click("save-continue"));
    assert_eq!(saving.dialog(), in_music("Tide.wav"));
    saving.choose("/music/Tide.wav");
    assert_eq!(saving.saves(), [Saving::saved("track-7", "/music/Tide.wav", "d")]);

    // The first sheet keeps its own name, and shows the format last used once
    // its chosen one is deleted.
    let delete = saving
        .outputs
        .read_with(&saving.stage.app.cx, |outputs, _| outputs.delete_save_preset("d".into()));
    saving.run(delete);
    saving.stage.input("Continue the first", |window| window.click("save-continue"));
    assert_eq!(saving.dialog(), (None, "04 Low Tide Hours.flac".into()));
    saving.choose("/music/04 Low Tide Hours.flac");
    assert_eq!(
        saving.saves()[1..],
        [Saving::saved("track-4", "/music/04 Low Tide Hours.flac", "a")]
    );
    assert!(saving.stage.input.visual.debug_bounds("sheet").is_none());
    saving.finish();
}

#[gpui::test]
async fn a_name_without_the_extension_is_asked_again(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    saving.choose("/music/song");
    assert_eq!(saving.dialog(), in_music("song.flac"));
    assert!(saving.saves().is_empty());
    saving.finish();
}

#[gpui::test]
async fn another_formats_extension_gives_way(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    // No format the person keeps writes this extension.
    saving.choose("/music/song.M4A");
    assert_eq!(saving.dialog(), in_music("song.flac"));
    saving.finish();
}

#[gpui::test]
async fn other_dots_stay_in_the_name(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    saving.choose("/music/04. Intro");
    assert_eq!(saving.dialog(), in_music("04. Intro.flac"));
    saving.finish();
}

#[gpui::test]
async fn a_cancelled_sheet_saves_nothing(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    saving.stage.input("Cancel", |window| window.click("save-cancel"));
    assert!(saving.stage.input.visual.debug_bounds("sheet").is_none());
    // The dialog that was open answers after the sheet has gone.
    saving.choose("/music/song.flac");
    assert!(saving.saves().is_empty());
    saving.finish();
}

#[gpui::test]
async fn a_second_press_leaves_the_sheets_dialog(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    saving.click("save-continue");
    assert_eq!(saving.dialog(), (None, "04 Low Tide Hours.flac".into()));
    assert!(saving.failures.borrow().is_empty());
    saving.finish();
}

#[gpui::test]
async fn another_sheets_dialog_is_reported(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    saving.click("save-cancel");
    saving.start("track-7");
    saving.click("save-continue");
    let line = FilePanelError::AlreadyOpen.message(&english()).into_owned();
    assert_eq!(*saving.failures.borrow(), [line]);
    saving.finish();
}

#[gpui::test]
async fn a_failed_name_read_shows_no_sheet(_cx: &mut TestAppContext) {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Network, "The fixture refused");
    let answer = Err(error.clone());
    let presets = vec![flac("a", "FLAC")];
    let mut saving =
        Saving::open(presets, "a", |commands| commands.suggested_name = Some(answer)).await;
    saving.start("track-4");
    assert_eq!(*saving.failures.borrow(), [error.localized_line(&english()).unwrap()]);
    assert!(saving.stage.input.visual.debug_bounds("sheet").is_none());
    saving.finish();
}

#[gpui::test]
async fn a_failed_write_is_reported(_cx: &mut TestAppContext) {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Network, "The fixture refused");
    let answer = Err(error.clone());
    let presets = vec![flac("a", "FLAC")];
    let mut saving = Saving::open(presets, "a", |commands| commands.write = Some(answer)).await;
    saving.start("track-4");
    saving.click("save-continue");
    saving.choose("/music/song.flac");
    assert_eq!(*saving.failures.borrow(), [error.localized_line(&english()).unwrap()]);
    saving.finish();
}

#[gpui::test]
async fn a_failed_dialog_leaves_the_sheet(_cx: &mut TestAppContext) {
    let mut saving = one_sheet().await;
    saving.click("save-continue");
    let error = FilePanelError::Portal("Connection closed".into());
    saving.answer(Err(FilePanelError::Portal("Connection closed".into())));
    assert_eq!(*saving.failures.borrow(), [error.message(&english()).into_owned()]);
    assert!(saving.stage.input.visual.debug_bounds("sheet").is_some());
    saving.finish();
}

/// The app's own file panels for a save dialog whose library session ends as
/// soon as it is asked for, as a switch to another library ends it.
fn ends_its_session(asked: Rc<Cell<usize>>) -> ChooseSaveFile {
    let panels = RefCell::new(None::<FilePanels>);
    let strings = english();
    Rc::new(move |folder, name, answer, window, cx| {
        asked.set(asked.get() + 1);
        let mut panels = panels.borrow_mut();
        let panels = panels.get_or_insert_with(|| FilePanels::new(window, cx));
        let session = FilePanelSession::new(FakeFilePicker::default().pick_path());
        Some(panels.open(&session, FilePanel::save(folder, name), &strings, answer))
    })
}

#[gpui::test]
async fn continue_asks_again_after_its_library_session_ended(_cx: &mut TestAppContext) {
    let mut saving = Saving::open(vec![flac("a", "FLAC")], "a", |_| {}).await;
    let asked = Rc::new(Cell::new(0));
    saving.choose_file = ends_its_session(asked.clone());
    saving.start("track-4");
    saving.click("save-continue");
    saving.click("save-continue");
    assert_eq!(asked.get(), 2);
    assert!(saving.failures.borrow().is_empty());
    saving.finish();
}
