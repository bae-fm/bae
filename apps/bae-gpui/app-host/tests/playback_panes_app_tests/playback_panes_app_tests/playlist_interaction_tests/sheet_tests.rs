//! The New playlist and Edit playlist sheets while their writes run, and after a write fails.

use super::*;

#[gpui::test]
async fn a_blank_name_creates_nothing(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("  ");
    stage.window.input("Press Enter", |window| window.visual.simulate_keystrokes("enter"));
    assert!(stage.calls("create_of_picked").is_empty());
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_create_does_not_open_the_playlist(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.window.app.host.line.hold("create_of_picked");
    stage.confirm(playlist_command("Create"));
    assert_eq!(stage.calls("create_of_picked").len(), 1);
    stage.click(WorkBudget::discrete("Cancel"), "playlist-sheet-cancel");
    stage.window.app.host.line.release("create_of_picked");
    stage.settle();
    assert_eq!(stage.open_playlist(), None);
    assert!(!stage.shows("sheet") && stage.shows(THEIRS), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn escape_closes_the_sheet_while_create_runs(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.window.app.host.line.hold("create_of_picked");
    stage.confirm(playlist_command("Create"));
    stage.window.input("Press Escape", |window| window.visual.simulate_keystrokes("escape"));
    assert!(!stage.shows("sheet") && stage.shows(THEIRS), "{:?}", stage.words());
    assert_eq!(stage.calls("create_of_picked").len(), 1);
    stage.window.app.host.line.release("create_of_picked");
    stage.settle();
    stage.finish();
}

#[gpui::test]
async fn a_failed_create_stays_in_the_sheet(_cx: &mut TestAppContext) {
    let mut stage = Stage::list_over(|library| library.playlist_create = Some(Err(busy()))).await;
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    stage.confirm(playlist_command("Create"));
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.words().iter().any(|words| words == "Details"), "{:?}", stage.words());
    assert_eq!(stage.open_playlist(), None);
    stage.finish();
}

#[gpui::test]
async fn a_failed_create_after_cancel_shows_an_alert(_cx: &mut TestAppContext) {
    let mut stage = Stage::list().await;
    let line = stage.window.app.host.line.clone();
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    stage.type_words("Evening");
    line.hold("create_of_picked");
    line.refuse_next("create_of_picked", busy());
    stage.confirm(playlist_command("Create"));
    stage.click(WorkBudget::discrete("Cancel"), "playlist-sheet-cancel");
    stage.click(WorkBudget::discrete("New playlist…"), "new-playlist");
    assert!(stage.shown_error().is_none(), "the create has not failed yet");
    line.release("create_of_picked");
    stage.settle();
    assert!(stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.words().iter().all(|words| words != "Details"), "{:?}", stage.words());
    stage.click(WorkBudget::discrete("Cancel"), "playlist-sheet-cancel");
    let line = busy().localized_line(&english()).expect("a refusal has a line");
    assert_eq!(stage.shown_error(), Some(line), "{:?}", stage.words());
    stage.finish();
}

#[gpui::test]
async fn escape_closes_the_sheet_a_menu_opened_while_save_runs(_cx: &mut TestAppContext) {
    let mut stage = Stage::page(OWN).await;
    stage.click(WorkBudget::discrete("Playlist options"), "playlist-options");
    stage.click(playlist_edit("Edit playlist…"), "menu-line-1");
    stage.type_words("Renamed");
    stage.window.app.host.line.hold("edit");
    stage.confirm(playlist_command("Save"));
    stage.window.input("Press Escape", |window| window.visual.simulate_keystrokes("escape"));
    assert!(!stage.shows("sheet") && stage.shows("entry-position-1"), "{:?}", stage.words());
    assert_eq!(stage.calls("edit").len(), 1);
    stage.window.app.host.line.release("edit");
    stage.settle();
    stage.finish();
}
