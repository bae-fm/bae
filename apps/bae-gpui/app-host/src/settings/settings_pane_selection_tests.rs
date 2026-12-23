use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

#[gpui::test]
async fn clicking_a_pane_shows_its_contents(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    assert!(settings.texts().contains(&"Theme".to_string()));

    settings.interaction(WorkBudget::discrete("clicking_a_pane_shows_its_contents"), |window| {
        window.click("settings-pane-1")
    });
    let texts = settings.texts();
    assert!(!texts.contains(&"Theme".to_string()), "{texts:?}");
    assert_eq!(texts.iter().filter(|text| *text == "Library").count(), 2, "{texts:?}");
    assert_eq!(settings.node("Tab", "Library")["aria"]["selected"], true);

    // The arrows choose the pane after and before, from the pane in focus.
    settings.window.shortcut("down");
    settings.app.settle().expect("the pane changes");
    assert_eq!(settings.node("Tab", "Playback")["aria"]["selected"], true);
    settings.window.shortcut("up");
    settings.window.shortcut("up");
    settings.window.shortcut("up");
    settings.app.settle().expect("the pane changes");
    assert_eq!(settings.node("Tab", "Appearance")["aria"]["selected"], true);
    settings.finish();
}
