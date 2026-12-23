//! What a screen reader finds in the Settings window after one part of it
//! redraws and the window reuses the others.

use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

const PANE_LIST: &str = "bae_gpui_settings_window::settings_sidebar_view::SettingsSidebarView";
const APPEARANCE: &str = "bae_gpui_settings_window::settings_appearance::GpuiSettingsAppearance";

/// Chooses the pane that the window already shows, which redraws the pane list
/// and reuses the pane.
fn redraw_the_pane_list(settings: &mut Settings) {
    let budget = WorkBudget::discrete("Choose the pane the window shows").allow_renders(
        APPEARANCE,
        0,
        "The pane did not change",
    );
    settings.interaction(budget, |window| window.screen_reader_click("Tab", "Appearance"));
}

#[gpui::test]
async fn the_pane_stays_after_the_pane_list_redraws(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.window.click("settings-detail-more");
    settings.app.settle().expect("the pane shows the choice");
    let before = settings.window.tree();
    let focused = before["gpui_focus"].as_str().expect("the click focuses the picture");
    assert_eq!(before["nodes"][focused]["aria"]["label"], "More", "{before}");

    redraw_the_pane_list(&mut settings);
    let after = settings.window.tree();
    assert_eq!(after["nodes"], before["nodes"]);
    assert_eq!(after["gpui_focus"], before["gpui_focus"]);
    settings.finish();
}

#[gpui::test]
async fn the_pane_list_stays_after_the_pane_redraws(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    let before = settings.window.accessible_node("TabList", "Settings panes");
    let chosen = settings.window.accessible_node("Tab", "Appearance");

    let budget = WorkBudget::discrete("Choose the picture as a screen reader").allow_renders(
        PANE_LIST,
        0,
        "The pane list did not change",
    );
    settings.interaction(budget, |window| window.screen_reader_click("RadioButton", "More"));
    assert_eq!(settings.window.accessible_node("TabList", "Settings panes"), before);
    assert_eq!(settings.window.accessible_node("Tab", "Appearance"), chosen);
    settings.finish();
}

#[gpui::test]
async fn a_screen_reader_clicks_a_control_of_a_reused_pane(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    redraw_the_pane_list(&mut settings);

    settings.window.screen_reader_click("RadioButton", "More");
    settings.app.settle().expect("the pane shows the choice");
    assert_eq!(settings.writes("set_album_head_detail"), ["More"]);
    assert_eq!(settings.window.accessible_node("RadioButton", "More")["aria"]["toggled"], "True");
    settings.finish();
}
