use bae_gpui_bae_kit::BridgeScreen;
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;

/// The budget of an input that opens the Library pane, whose reads answer after it.
fn opens_library(interaction: &'static str) -> WorkBudget {
    WorkBudget::discrete(interaction)
        .allow_draws(5, "the name, the rating systems and the admin changes each answer once")
}

#[gpui::test]
async fn clicking_a_pane_shows_its_contents(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.library.name = Some("Home music".into());
    let mut settings = Settings::open(library).await;
    assert!(settings.texts().contains(&"Theme".to_string()));

    let budget = opens_library("clicking_a_pane_shows_its_contents");
    settings.interaction(budget, |window| window.click("settings-pane-1"));
    let texts = settings.texts();
    assert!(!texts.contains(&"Theme".to_string()), "{texts:?}");
    assert_eq!(texts.iter().filter(|text| *text == "Library").count(), 2, "{texts:?}");
    assert_eq!(settings.node("Tab", "Library")["aria"]["selected"], true);
    // The window reports its screen as it opens, and a pane is no screen.
    assert_eq!(*settings.app.screens.borrow(), [BridgeScreen::Settings]);
    settings.finish();
}

/// The arrows choose the pane after and before, from the pane in focus.
#[gpui::test]
async fn an_arrow_key_chooses_the_next_pane(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    settings.window.click("settings-pane-0");
    settings.app.settle().expect("the pane takes the keyboard");

    let budget = opens_library("an_arrow_key_chooses_the_next_pane");
    settings.interaction(budget, |window| window.shortcut("down"));
    assert_eq!(settings.node("Tab", "Library")["aria"]["selected"], true);
    assert!(!settings.texts().contains(&"Theme".to_string()));
    settings.finish();
}

/// The pane list comes before the caption buttons and the pane in the keyboard
/// order.
#[gpui::test]
async fn tab_first_reaches_the_pane_list(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.read_aloud();

    let budget = WorkBudget::discrete("tab_first_reaches_the_pane_list");
    settings.interaction(budget, |window| window.shortcut("tab"));
    let tree = settings.window.tree();
    let focused = tree["gpui_focus"].as_str().expect("a control takes the keyboard");
    assert_eq!(tree["nodes"][focused]["aria"]["label"], "Appearance", "{tree}");
    settings.finish();
}
