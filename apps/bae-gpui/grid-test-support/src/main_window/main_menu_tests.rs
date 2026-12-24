//! The menu bar's commands in the main window, sent as the person's keys and presses are.

use bae_gpui_app_host::FakeApp;
use bae_gpui_work_budgets::{
    companion_opens, open_main_window_menu, rename_library_from_file_menu, section_shortcut,
    show_section, storage_manager_opens_from_main_window, toggle_queue_shortcut,
};
use gpui::TestAppContext;

use super::app_stage::{at, choose, click, open, paints, FIRST_ALBUM};

/// Shows the section of `tab`, presses `shortcut`, and expects the albums to show or not, in
/// the one window, which stays active.
async fn shortcut_keeps_the_main_window(tab: &'static str, shortcut: &str, albums: bool) {
    let mut app = open(|_| {}).await;
    if tab != "section-tab-library" {
        app.interaction(show_section(), |window| window.click(tab));
    }
    app.interaction(section_shortcut(), |window| window.shortcut(shortcut));
    assert_eq!(paints(&mut app, FIRST_ALBUM), albums);
    assert_eq!(app.cx.windows().len(), 1);
    assert!(app.window.visual.update(|window, _| window.is_window_active()));
    app.finish();
}

#[gpui::test]
async fn library_shortcut_keeps_the_focused_main_window(_cx: &mut TestAppContext) {
    shortcut_keeps_the_main_window("section-tab-importing", "ctrl-1", true).await;
}

#[gpui::test]
async fn import_shortcut_keeps_the_focused_main_window(_cx: &mut TestAppContext) {
    shortcut_keeps_the_main_window("section-tab-library", "ctrl-2", false).await;
}

/// Runs `act`, which opens one window beside the main window.
fn opens_a_window(app: &mut FakeApp, interaction: &'static str, act: impl FnOnce(&mut FakeApp)) {
    app.counted(companion_opens(interaction), act);
    assert_eq!(app.cx.windows().len(), 2);
}

#[gpui::test]
async fn settings_shortcut_opens_the_settings_window(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    opens_a_window(&mut app, "Press the Settings shortcut", |app| app.window.shortcut("ctrl-,"));
    app.finish();
}

#[gpui::test]
async fn storage_manager_in_the_view_menu_opens_its_window(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let title = at(&mut app, "View");
    app.interaction(open_main_window_menu(), |window| click(window, title));
    let line = at(&mut app, "Storage manager");
    let budget = storage_manager_opens_from_main_window("Choose Storage manager");
    app.counted(budget, |app| click(&mut app.window, line));
    assert_eq!(app.cx.windows().len(), 2);
    app.finish();
}

#[gpui::test]
async fn rename_library_in_the_file_menu_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    choose(&mut app, "File", "Rename library…", rename_library_from_file_menu());
    assert!(app.window.visual.debug_bounds("library-rename-name").is_some());
    app.finish();
}

#[gpui::test]
async fn toggle_queue_shortcut_runs_once(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    app.interaction(toggle_queue_shortcut(), |window| window.shortcut("ctrl-shift-s"));
    assert!(paints(&mut app, "No tracks in the queue"));
    app.finish();
}
